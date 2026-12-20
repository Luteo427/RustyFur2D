# Записи 678001–679000

[По модулям](README.md) · [Предыдущий том](symbols-0678.md) · [Следующий том](symbols-0680.md)

<a id="sym-678001"></a>

## UMetasoundEditorGraphMemberDefaultObjectArray::UpdatePreviewInstance

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphMemberDefaults.cpp, строка 1588 · function

```
void UMetasoundEditorGraphMemberDefaultObjectArray::UpdatePreviewInstance(const Metasound::FVertexName & InParameterName,TScriptInterface<IAudioParameterControllerInterface> & InParameterInterface) const
```

AST · строки 1588–1595

```
1590 Объявляет — FGuid PageID;
1591 Если (TryGetPreviewPageID(PageID))
1593   Вызывает InParameterInterface->SetObjectArrayParameter(InParameterName, GetDefaultAs<TArray<UObject*>>(PageID))
```

<a id="sym-678002"></a>

## UMetasoundEditorGraphNode::UMetasoundEditorGraphNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 67 · function

```
UMetasoundEditorGraphNode::UMetasoundEditorGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–70

```
68 Инициализирует — : Super(ObjectInitializer)
69 Пустое тело функции.
```

<a id="sym-678003"></a>

## UMetasoundEditorGraphNode::UpdateFrontendNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 72 · function

```
void UMetasoundEditorGraphNode::UpdateFrontendNodeLocation(const FVector2D & InLocation)
```

AST · строки 72–81

```
74 Объявляет — using namespace Metasound::Frontend;
76 Вызывает ensureMsgf(NodeGuid.IsValid(), TEXT("Cannot update frontend node location prior to node guid being finalized."))
78 Объявляет — const FGuid NodeID = GetNodeID();
79 Объявляет — UMetaSoundBuilderBase& Builder = GetBuilderChecked();
80 Вызывает Builder.GetBuilder().SetNodeLocation(NodeID, InLocation, &NodeGuid)
```

<a id="sym-678004"></a>

## UMetasoundEditorGraphNode::ShowNodeDebugData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 83 · function

```
bool UMetasoundEditorGraphNode::ShowNodeDebugData()
```

AST · строки 83–88

```
85 Объявляет — using namespace Metasound::Editor;
87 Возвращает GraphNodePrivate::ShowNodeDebugData != 0 || FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift)
```

<a id="sym-678005"></a>

## UMetasoundEditorGraphNode::RemoveFromDocument

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 90 · function

```
bool UMetasoundEditorGraphNode::RemoveFromDocument() const
```

AST · строки 90–96

```
92 Объявляет — UMetaSoundBuilderBase& Builder = GetBuilderChecked();
93 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
94 Вызывает Builder.RemoveNode({ GetNodeID() }, Result)
95 Возвращает Result == EMetaSoundBuilderResult::Succeeded
```

<a id="sym-678006"></a>

## UMetasoundEditorGraphNode::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 98 · function

```
void UMetasoundEditorGraphNode::SetNodeLocation(const FVector2D & InLocation)
```

AST · строки 98–104

```
100 Записывает в NodePosX значение UE::LWC::FloatToIntCastChecked<int32>(InLocation.X)
101 Записывает в NodePosY значение UE::LWC::FloatToIntCastChecked<int32>(InLocation.Y)
103 Вызывает UpdateFrontendNodeLocation(InLocation)
```

<a id="sym-678007"></a>

## UMetasoundEditorGraphNode::SyncCommentFromFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 106 · function

```
void UMetasoundEditorGraphNode::SyncCommentFromFrontendNode()
```

AST · строки 106–114

```
108 Объявляет — using namespace Metasound::Frontend;
110 Объявляет — FConstNodeHandle NodeHandle = GetConstNodeHandle();
111 Объявляет — const FMetasoundFrontendNodeStyle& Style = NodeHandle->GetNodeStyle();
112 Записывает в NodeComment значение Style.Display.Comment
113 Записывает в bCommentBubbleMakeVisible значение Style.Display.bCommentVisible
```

<a id="sym-678008"></a>

## UMetasoundEditorGraphNode::SyncLocationFromFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 116 · function

```
bool UMetasoundEditorGraphNode::SyncLocationFromFrontendNode(bool bUpdateEditorNodeID)
```

AST · строки 116–152

```
118 Объявляет — using namespace Metasound::Frontend;
120 Если (const FMetasoundFrontendNode* Node = GetFrontendNode())
122   Если (!Node->Style.Display.Locations.IsEmpty())
124     Если (bUpdateEditorNodeID)
126       Если (Node->Style.Display.Locations.Num() != 1)
128         Вызывает UE_LOGF(LogMetaSound, Warning, "Style location map for node %ls should only contain one location (legacy support for multiple location values should be migrated by this point)", *Node->GetID().ToString())
130       Перебор — for (const TPair<FGuid, FVector2D>& IDLocationPair : Node->Style.Display.Locations)
132         Если (ensureMsgf(IDLocationPair.Key.IsValid(), TEXT("Location cannot be updated for ed node with invalid guid")))
134           Записывает в NodeGuid значение IDLocationPair.Key
135           Записывает в NodePosX значение UE::LWC::FloatToIntCastChecked<int32>(IDLocationPair.Value.X)
136           Записывает в NodePosY значение UE::LWC::FloatToIntCastChecked<int32>(IDLocationPair.Value.Y)
137           Возвращает true
141     Если (const FVector2D* Location = Node->Style.Display.Locations.Find(NodeGuid))
143       Записывает в NodePosX значение UE::LWC::FloatToIntCastChecked<int32>(Location->X)
144       Записывает в NodePosY значение UE::LWC::FloatToIntCastChecked<int32>(Location->Y)
146       Возвращает true
151 Возвращает false
```

<a id="sym-678009"></a>

## UMetasoundEditorGraphNode::PostLoad

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 154 · function

```
void UMetasoundEditorGraphNode::PostLoad()
```

AST · строки 154–175

```
156 Вызывает Super::PostLoad()
158 Цикл — for (int32 Index = 0; Index < Pins.Num(); ++Index)
160   Объявляет — UEdGraphPin* Pin = Pins[Index];
161   Если (Pin->PinName.IsNone())
164     Если (Pin->Direction == EGPD_Input)
166       Записывает в Pin->PinName значение CreateUniquePinName("Input")
168     Иначе
170       Записывает в Pin->PinName значение CreateUniquePinName("Output")
172     Записывает в Pin->PinFriendlyName значение FText::GetEmpty()
```

<a id="sym-678010"></a>

## UMetasoundEditorGraphNode::CreateInputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 177 · function

```
void UMetasoundEditorGraphNode::CreateInputPin()
```

AST · строки 177–190

```
180 Вызывает ensure(false)
182 Объявляет — FString PinName;
183 Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Input, TEXT("MetasoundEditorGraphNode"), *PinName);
184 Если (NewPin->PinName.IsNone())
```

<a id="sym-678011"></a>

## UMetasoundEditorGraphNode::EstimateNodeWidth

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 192 · function

```
int32 UMetasoundEditorGraphNode::EstimateNodeWidth() const
```

AST · строки 192–204

```
194 Объявляет — const FString NodeTitle = GetNodeTitle(ENodeTitleType::FullTitle).ToString();
195 Если (const UFont* Font = GetDefault<UEditorEngine>()->EditorFont)
197   Возвращает Font->GetStringSize(*NodeTitle)
199 Иначе
201   Объявляет — static const int32 EstimatedCharWidth = 6;
202   Возвращает NodeTitle.Len() * EstimatedCharWidth
```

<a id="sym-678012"></a>

## UMetasoundEditorGraphNode::GetBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 206 · function

```
UMetaSoundBuilderBase & UMetasoundEditorGraphNode::GetBuilderChecked() const
```

Границы Ctags · строки 206–212

```
208 Объявляет — using namespace Metasound::Engine;
210 Объявляет — UMetasoundEditorGraph* EdGraph = CastChecked<UMetasoundEditorGraph>(GetGraph());
211 Возвращает FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(EdGraph->GetMetasoundChecked())
```

<a id="sym-678013"></a>

## UMetasoundEditorGraphNode::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 214 · function

```
const FMetasoundFrontendClass * UMetasoundEditorGraphNode::GetFrontendClass() const
```

AST · строки 214–229

```
216 Объявляет — using namespace Metasound::Engine;
218 Если (UObject* Outermost = GetOutermostObject())
220   Объявляет — const FGuid NodeID = GetNodeID();
221   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Outermost);
222   Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeID))
224     Возвращает Builder.FindDependency(Node->ClassID)
228 Возвращает nullptr
```

<a id="sym-678014"></a>

## UMetasoundEditorGraphNode::GetFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 231 · function

```
const FMetasoundFrontendNode * UMetasoundEditorGraphNode::GetFrontendNode() const
```

AST · строки 231–243

```
233 Объявляет — using namespace Metasound::Engine;
235 Если (UObject* Outermost = GetOutermostObject())
237   Объявляет — const FGuid NodeID = GetNodeID();
238   Объявляет — const UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(*Outermost);
239   Возвращает Builder.GetConstBuilder().FindNode(NodeID)
242 Возвращает nullptr
```

<a id="sym-678015"></a>

## UMetasoundEditorGraphNode::GetFrontendNodeChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 245 · function

```
const FMetasoundFrontendNode & UMetasoundEditorGraphNode::GetFrontendNodeChecked() const
```

Границы Ctags · строки 245–258

```
247 Объявляет — using namespace Metasound::Engine;
249 Объявляет — UObject* Outermost = GetOutermostObject();
250 Вызывает check(Outermost)
252 Объявляет — const FGuid NodeID = GetNodeID();
253 Объявляет — const UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(*Outermost);
255 Объявляет — const FMetasoundFrontendNode* FrontendNode = Builder.GetConstBuilder().FindNode(NodeID);
256 Вызывает check(FrontendNode)
257 Возвращает *FrontendNode
```

<a id="sym-678016"></a>

## UMetasoundEditorGraphNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 260 · function

```
const FMetasoundEditorGraphNodeBreadcrumb & UMetasoundEditorGraphNode::GetBreadcrumb() const
```

Границы Ctags · строки 260–264

```
262 Объявляет — static const FMetasoundEditorGraphNodeBreadcrumb StubCrumb;
263 Возвращает StubCrumb
```

<a id="sym-678017"></a>

## UMetasoundEditorGraphNode::GetMetasound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 266 · function

```
UObject * UMetasoundEditorGraphNode::GetMetasound() const
```

AST · строки 266–274

```
268 Если (UMetasoundEditorGraph* EdGraph = CastChecked<UMetasoundEditorGraph>(GetGraph()))
270   Возвращает EdGraph->GetMetasound()
273 Возвращает nullptr
```

<a id="sym-678018"></a>

## UMetasoundEditorGraphNode::GetMetasoundChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 276 · function

```
UObject & UMetasoundEditorGraphNode::GetMetasoundChecked() const
```

Границы Ctags · строки 276–280

```
278 Объявляет — UMetasoundEditorGraph* EdGraph = CastChecked<UMetasoundEditorGraph>(GetGraph());
279 Возвращает EdGraph->GetMetasoundChecked()
```

<a id="sym-678019"></a>

## UMetasoundEditorGraphNode::GetNodeFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 282 · function

```
const FMetasoundFrontendClass * UMetasoundEditorGraphNode::GetNodeFrontendClass() const
```

AST · строки 282–296

```
284 Объявляет — using namespace Metasound::Frontend;
286 Объявляет — UObject& MetaSound = GetMetasoundChecked();
287 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&MetaSound);
289 Объявляет — const FMetasoundFrontendNode* Node = DocBuilder.FindNode(GetNodeID());
290 Если (!Node)
292   Возвращает nullptr
295 Возвращает DocBuilder.FindDependency(Node->ClassID)
```

<a id="sym-678020"></a>

## UMetasoundEditorGraphNode::GetNodeAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 298 · function

```
const UClass * UMetasoundEditorGraphNode::GetNodeAssetClass() const
```

AST · строки 298–316

```
300 Объявляет — using namespace Metasound::Frontend;
302 Объявляет — const FMetasoundFrontendClass* NodeFrontendClass = GetNodeFrontendClass();
303 Если (!NodeFrontendClass || !IMetaSoundAssetManager::GetChecked().IsAssetClass(NodeFrontendClass->Metadata))
305   Возвращает nullptr
308 Объявляет — FMetasoundAssetBase* Asset = IMetaSoundAssetManager::GetChecked().FindAsset(NodeFrontendClass->Metadata);
309 Если (!Asset)
311   Возвращает nullptr
314 Объявляет — const IMetaSoundDocumentInterface* DocumentInterface = Cast<IMetaSoundDocumentInterface>(Asset->GetOwningAsset());
315 Возвращает DocumentInterface ? &DocumentInterface->GetBaseMetaSoundUClass() : nullptr
```

<a id="sym-678021"></a>

## UMetasoundEditorGraphNode::GetConstRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 318 · function

```
Metasound::Frontend::FConstGraphHandle UMetasoundEditorGraphNode::GetConstRootGraphHandle() const
```

AST · строки 318–322

```
320 Объявляет — const FMetasoundAssetBase* ConstMetasoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&GetMetasoundChecked());
321 Возвращает ConstMetasoundAsset->GetRootGraphHandle()
```

<a id="sym-678022"></a>

## UMetasoundEditorGraphNode::GetRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 324 · function

```
Metasound::Frontend::FGraphHandle UMetasoundEditorGraphNode::GetRootGraphHandle() const
```

AST · строки 324–331

```
326 Объявляет — const FMetasoundAssetBase* ConstMetasoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&GetMetasoundChecked());
327 Объявляет — FMetasoundAssetBase* MetasoundAsset = const_cast<FMetasoundAssetBase*>(ConstMetasoundAsset);
328 Вызывает check(MetasoundAsset)
330 Возвращает MetasoundAsset->GetRootGraphHandle()
```

<a id="sym-678023"></a>

## UMetasoundEditorGraphNode::GetConstNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 333 · function

```
Metasound::Frontend::FConstNodeHandle UMetasoundEditorGraphNode::GetConstNodeHandle() const
```

AST · строки 333–337

```
335 Объявляет — const FGuid NodeID = GetNodeID();
336 Возвращает GetConstRootGraphHandle()->GetNodeWithID(NodeID)
```

<a id="sym-678024"></a>

## UMetasoundEditorGraphNode::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 339 · function

```
Metasound::Frontend::FNodeHandle UMetasoundEditorGraphNode::GetNodeHandle() const
```

AST · строки 339–343

```
341 Объявляет — const FGuid NodeID = GetNodeID();
342 Возвращает GetRootGraphHandle()->GetNodeWithID(NodeID)
```

<a id="sym-678025"></a>

## UMetasoundEditorGraphNode::IteratePins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 345 · function

```
void UMetasoundEditorGraphNode::IteratePins(TUniqueFunction<void (UEdGraphPin &,int32)> InFunc,EEdGraphPinDirection InPinDirection)
```

AST · строки 345–354

```
347 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); PinIndex++)
349   Если (InPinDirection == EGPD_MAX || Pins[PinIndex]->Direction == InPinDirection)
351     Вызывает InFunc(*Pins[PinIndex], PinIndex)
```

<a id="sym-678026"></a>

## UMetasoundEditorGraphNode::AllocateDefaultPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 356 · function

```
void UMetasoundEditorGraphNode::AllocateDefaultPins()
```

AST · строки 356–375

```
358 Объявляет — using namespace Metasound;
360 Вызывает ensureAlways(Pins.IsEmpty())
362 Если (UObject* Outermost = GetOutermostObject())
364   Объявляет — const FGuid NodeID = GetNodeID();
365   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Engine::FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Outermost);
366   Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeID))
368     Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
370       Объявляет — constexpr bool bRemoveUnusedPins = false;
371       Вызывает Editor::FGraphBuilder::SynchronizeNodePins(Builder, *this, *Node, *Class, bRemoveUnusedPins)
```

<a id="sym-678027"></a>

## UMetasoundEditorGraphNode::SyncChangeIDs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 377 · function

```
void UMetasoundEditorGraphNode::SyncChangeIDs()
```

AST · строки 377–385

```
379 Объявляет — using namespace Metasound::Frontend;
380 Объявляет — FConstNodeHandle NodeHandle = GetConstNodeHandle();
382 Записывает в MetadataChangeID значение NodeHandle->GetClassMetadata().GetChangeID()
383 Записывает в InterfaceChangeID значение NodeHandle->GetClassInterface().GetChangeID()
384 Записывает в StyleChangeID значение NodeHandle->GetClassStyle().GetChangeID()
```

<a id="sym-678028"></a>

## UMetasoundEditorGraphNode::CacheTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 387 · function

```
void UMetasoundEditorGraphNode::CacheTitle()
```

AST · строки 387–394

```
389 Объявляет — using namespace Metasound;
390 Объявляет — using namespace Metasound::Frontend;
392 Объявляет — FConstNodeHandle NodeHandle = GetConstNodeHandle();
393 Записывает в CachedTitle значение NodeHandle->GetDisplayTitle()
```

<a id="sym-678029"></a>

## UMetasoundEditorGraphNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 396 · function

```
void UMetasoundEditorGraphNode::Validate(const FMetaSoundFrontendDocumentBuilder & InBuilder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

AST · строки 396–452

```
398 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMetasoundEditorGraphNode::Validate)
400 Объявляет — using namespace Metasound::Editor;
401 Объявляет — using namespace Metasound::Frontend;
403 Ветка препроцессора — #if WITH_EDITOR
405   Если (GetBreadcrumb().ClassName != FRerouteNodeTemplate::ClassName)
407     Перебор — for (UEdGraphPin* Pin : Pins)
409       Если (Pin)
411         Вызывает OutResult.SetPinOrphaned(*Pin, false)
412         Если (Pin->Direction == EGPD_Input)
414           Если (!Pin->LinkedTo.IsEmpty())
416             Объявляет — UEdGraphPin* ReroutedPin = FGraphBuilder::FindReroutedOutputPin(Pin->LinkedTo.Last());
417             Если (ReroutedPin)
419               Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(ReroutedPin->GetOwningNode()))
421                 Если (ExternalNode->GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName)
423                   Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(InBuilder, Pin))
425                     Объявляет — const FString Msg = FString::Format(*GraphNodePrivate::MissingConcreteOutputConnectionFormat, { Vertex->Name.ToString() });
426                     Вызывает OutResult.SetMessage(EMessageSeverity::Warning, Msg)
439   Объявляет — const FMetasoundFrontendNode* Node = InBuilder.FindNode(GetNodeID());
440   Если (Node)
442     Если (Node->Style.Display.Locations.Num() > 1)
444       Вызывает OutResult.SetMessage(EMessageSeverity::Info, FString::Format(TEXT("Frontend node with {0} locations found when there should only be 1. Moving this node and resaving the asset should fixup node locations."), { Node->Style.Display.Locations.Num() }))
447   Иначе
449     Вызывает OutResult.SetMessage(EMessageSeverity::Error, TEXT("No frontend node associated with this editor graph node. Please delete and readd it."))
```

<a id="sym-678030"></a>

## UMetasoundEditorGraphNode::ContainsClassChange

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 454 · function

```
bool UMetasoundEditorGraphNode::ContainsClassChange() const
```

AST · строки 454–462

```
456 Объявляет — using namespace Metasound::Frontend;
457 Объявляет — FConstNodeHandle NodeHandle = GetConstNodeHandle();
459 Возвращает InterfaceChangeID != NodeHandle->GetClassInterface().GetChangeID() || StyleChangeID != NodeHandle->GetClassStyle().GetChangeID() || MetadataChangeID != NodeHandle->GetClassMetadata().GetChangeID()
```

<a id="sym-678031"></a>

## UMetasoundEditorGraphNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 464 · function

```
void UMetasoundEditorGraphNode::ReconstructNode()
```

AST · строки 464–486

```
466 Объявляет — using namespace Metasound;
468 Если (UObject* Outermost = GetOutermostObject())
470   Объявляет — const FGuid NodeID = GetNodeID();
471   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Engine::FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(Outermost);
472   Если (const FMetasoundFrontendNode* Node = Builder.FindNode(NodeID))
474     Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
480       Вызывает Editor::FGraphBuilder::SynchronizeNodePins(Builder, *this, *Node, *Class, false /* bRemoveUnusedPins */)
485 Вызывает CacheTitle()
```

<a id="sym-678032"></a>

## UMetasoundEditorGraphNode::AutowireNewNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 488 · function

```
void UMetasoundEditorGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 488–525

```
490 Если (FromPin)
492   Объявляет — const UMetasoundEditorGraphSchema* Schema = CastChecked<UMetasoundEditorGraphSchema>(GetSchema());
494   Объявляет — TSet<UEdGraphNode*> NodeList;
497   Цикл — for (int32 i = 0; i < Pins.Num(); i++)
499     Объявляет — UEdGraphPin* Pin = Pins[i];
500     Вызывает check(Pin)
501     Объявляет — FPinConnectionResponse Response = Schema->CanCreateConnection(FromPin, Pin);
502     Если (ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE == Response.Response)
504       Если (Schema->TryCreateConnection(FromPin, Pin))
506         Вызывает NodeList.Add(FromPin->GetOwningNode())
507         Вызывает NodeList.Add(this)
509       Выходит из ближайшего цикла или switch — break;
511     Иначе
511       Если (ECanCreateConnectionResponse::CONNECT_RESPONSE_BREAK_OTHERS_A == Response.Response)
514         Выходит из ближайшего цикла или switch — break;
519   Цикл — for (auto It = NodeList.CreateConstIterator(); It; ++It)
521     Объявляет — UEdGraphNode* Node = (*It);
522     Вызывает Node->NodeConnectionListChanged()
```

<a id="sym-678033"></a>

## UMetasoundEditorGraphNode::CanCreateUnderSpecifiedSchema

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 527 · function

```
bool UMetasoundEditorGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 527–530

```
529 Возвращает Schema->IsA(UMetasoundEditorGraphSchema::StaticClass())
```

<a id="sym-678034"></a>

## UMetasoundEditorGraphNode::CanUserDeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 532 · function

```
bool UMetasoundEditorGraphNode::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 532–535

```
534 Возвращает true
```

<a id="sym-678035"></a>

## UMetasoundEditorGraphNode::GetDocumentationLink

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 537 · function

```
FString UMetasoundEditorGraphNode::GetDocumentationLink() const
```

Возвращает результат TEXT с аргументами "Shared/GraphNodes/Metasound". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–540

```
539 Возвращает TEXT("Shared/GraphNodes/Metasound")
```

<a id="sym-678036"></a>

## UMetasoundEditorGraphNode::GetNodeTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 542 · function

```
FText UMetasoundEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 542–545

```
544 Возвращает CachedTitle
```

<a id="sym-678037"></a>

## UMetasoundEditorGraphNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 547 · function

```
void UMetasoundEditorGraphNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

AST · строки 547–591

```
549 Объявляет — using namespace Metasound::Editor;
550 Объявляет — using namespace Metasound::Frontend;
552 Если (Pin.Direction == EGPD_Input)
555   Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(&Pin);
556   Если (Pin.bOrphanedPin && InputHandle->IsValid())
558     Записывает в OutHoverText значение FString::Format(*GraphNodePrivate::MissingConcreteOutputConnectionFormat, { InputHandle->GetDisplayName().ToString() })
560   Иначе
562     Записывает в OutHoverText значение InputHandle->GetTooltip().ToString()
565   Если (ShowNodeDebugData())
567     Записывает в OutHoverText значение FString::Format(TEXT("Description: {0}\nVertex Name: {1}\nDataType: {2}\nID: {3}"), { OutHoverText, InputHandle->GetName().ToString(), InputHandle->GetDataType().ToString(), InputHandle->GetID().ToString(), })
576 Иначе
578   Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::FindReroutedConstOutputHandleFromPin(&Pin);
579   Записывает в OutHoverText значение OutputHandle->GetTooltip().ToString()
580   Если (ShowNodeDebugData())
582     Записывает в OutHoverText значение FString::Format(TEXT("Description: {0}\nVertex Name: {1}\nDataType: {2}\nID: {3}"), { OutHoverText, OutputHandle->GetName().ToString(), OutputHandle->GetDataType().ToString(), OutputHandle->GetID().ToString(), })
```

<a id="sym-678038"></a>

## UMetasoundEditorGraphNode::PinDefaultValueChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 593 · function

```
void UMetasoundEditorGraphNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 593–620

```
595 Объявляет — using namespace Metasound::Editor;
596 Объявляет — using namespace Metasound::Frontend;
598 Если (Pin && Pin->Direction == EGPD_Input)
600   Объявляет — FMetasoundFrontendLiteral LiteralValue;
601   Если (FGraphBuilder::GetPinLiteral(*Pin, LiteralValue))
603     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetBuilderChecked().GetBuilder();
604     Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, Pin);
605     Если (!ensure(InputVertexHandle.IsSet()))
607       Завершает вызов без значения
610     Объявляет — const FMetasoundFrontendVertex* InputVertex = DocBuilder.FindNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID);
611     Если (!ensure(InputVertex))
613       Завершает вызов без значения
616     Вызывает GetMetasoundChecked().Modify()
617     Вызывает DocBuilder.SetNodeInputDefault(InputVertexHandle.NodeID, InputVertexHandle.VertexID, LiteralValue)
```

<a id="sym-678039"></a>

## UMetasoundEditorGraphNode::GetPinDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 622 · function

```
Metasound::Frontend::FDataTypeRegistryInfo UMetasoundEditorGraphNode::GetPinDataTypeInfo(const UEdGraphPin & InPin) const
```

AST · строки 622–652

```
624 Объявляет — using namespace Metasound::Editor;
625 Объявляет — using namespace Metasound::Frontend;
627 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
629 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetBuilderChecked().GetConstBuilder();
630 Объявляет — const FMetasoundFrontendVertexHandle Handle = FGraphBuilder::GetPinVertexHandle(Builder, &InPin);
631 Если (Handle.IsSet())
633   Если (InPin.Direction == EGPD_Input)
635     Объявляет — const FMetasoundFrontendVertex* Vertex = Builder.FindNodeInput(Handle.NodeID, Handle.VertexID);
636     Если (Vertex)
638       Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(Vertex->TypeName, DataTypeInfo)
641   Иначе
643     Объявляет — const FMetasoundFrontendVertex* Vertex = Builder.FindNodeOutput(Handle.NodeID, Handle.VertexID);
644     Если (Vertex)
646       Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(Vertex->TypeName, DataTypeInfo)
651 Возвращает DataTypeInfo
```

<a id="sym-678040"></a>

## UMetasoundEditorGraphNode::GetDisallowedPinClassNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 654 · function

```
TSet<FString> UMetasoundEditorGraphNode::GetDisallowedPinClassNames(const UEdGraphPin & InPin) const
```

AST с фрагментами · строки 654–707

```
656 Объявляет — using namespace Metasound::Editor;
657 Объявляет — using namespace Metasound::Frontend;
659 Объявляет — const IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
661 Объявляет — const FDataTypeRegistryInfo DataTypeInfo = GetPinDataTypeInfo(InPin);
662 Если (DataTypeInfo.PreferredLiteralType != Metasound::ELiteralType::UObjectProxy)
664   Возвращает { }
667 Объявляет — UClass* ProxyGenClass = DataTypeInfo.ProxyGeneratorClass;
668 Если (!ProxyGenClass)
670   Возвращает { }
673 Объявляет — TSet<FString> DisallowedClasses;
674 Объявляет — const FTopLevelAssetPath ClassName = ProxyGenClass->GetClassPathName();
675 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
677   Объявляет — UClass* Class = *ClassIt;
678   Если (!Class->IsNative())
680     Переходит к следующей итерации — continue;
683   Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
685     Переходит к следующей итерации — continue;
688   Если (ClassIt->GetClassPathName() == ClassName)
690     Переходит к следующей итерации — continue;
693   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (EditorModule.IsExplicitProxyClass(*ProxyGenClass) && Class->IsChildOf(ProxyGenClass))
696   Вызывает DisallowedClasses.Add(ClassIt->GetClassPathName().ToString())
698   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (DataTypeInfo.bIsExplicit && Class->IsChildOf(ProxyGenClass))
702   Вызывает DisallowedClasses.Add(ClassIt->GetClassPathName().ToString())
706 Возвращает DisallowedClasses
```

<a id="sym-678041"></a>

## UMetasoundEditorGraphNode::GetPinMetaData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 709 · function

```
FString UMetasoundEditorGraphNode::GetPinMetaData(FName InPinName,FName InKey)
```

AST · строки 709–723

```
711 Если (InKey == "DisallowedClasses")
713   Если (UEdGraphPin* Pin = FindPin(InPinName, EGPD_Input))
715     Объявляет — TSet<FString> DisallowedClasses = GetDisallowedPinClassNames(*Pin);
716     Возвращает FString::Join(DisallowedClasses.Array(), TEXT(","))
719   Возвращает FString()
722 Возвращает Super::GetPinMetaData(InPinName, InKey)
```

<a id="sym-678042"></a>

## UMetasoundEditorGraphNode::OnUpdateCommentText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 725 · function

```
void UMetasoundEditorGraphNode::OnUpdateCommentText(const FString & NewComment)
```

AST с фрагментами · строки 725–743

```
727 Объявляет — using namespace Metasound::Frontend;
729 Если (!NodeComment.Equals(NewComment))
731   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CommentCommitted", "Comment Changed"));
732   Вызывает Modify()
733   Записывает в NodeComment значение NewComment
735   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FNodeHandle NodeHandle = GetNodeHandle();
737   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FMetasoundFrontendNodeStyle Style = NodeHandle->GetNodeStyle();
740   Записывает в Style.Display.Comment значение NewComment
741   Вызывает NodeHandle->SetNodeStyle(Style)
```

<a id="sym-678043"></a>

## UMetasoundEditorGraphNode::PreSave

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 745 · function

```
void UMetasoundEditorGraphNode::PreSave(FObjectPreSaveContext InSaveContext)
```

AST · строки 745–764

```
747 Объявляет — using namespace Metasound::Editor;
749 Вызывает Super::PreSave(InSaveContext)
751 Ветка препроцессора — #if WITH_EDITOR
752   Если (!InSaveContext.IsCooking())
755     Если (TSharedPtr<FEditor> MetaSoundEditor = FGraphBuilder::GetEditorForMetasound(GetMetasoundChecked()))
757       Если (TSharedPtr<SGraphEditor> GraphEditor = MetaSoundEditor->GetGraphEditor())
759         Вызывает GraphEditor->RefreshNode(*this)
```

<a id="sym-678044"></a>

## UMetasoundEditorGraphNode::PostEditImport

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 766 · function

```
void UMetasoundEditorGraphNode::PostEditImport()
```

AST · строки 766–768

```
767 Пустое тело функции.
```

<a id="sym-678045"></a>

## UMetasoundEditorGraphNode::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 770 · function

```
void UMetasoundEditorGraphNode::PostEditChangeProperty(struct FPropertyChangedEvent & InEvent)
```

AST · строки 770–791

```
772 Вызывает Super::PostEditChangeProperty(InEvent)
774 Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UEdGraphNode, NodeComment))
776   Объявляет — UMetaSoundBuilderBase& Builder = GetBuilderChecked();
777   Если (const FMetasoundFrontendNode* Node = Builder.GetConstBuilder().FindNode(GetNodeID()))
779     Если (!Node->Style.Display.Comment.Equals(NodeComment))
781       Объявляет — UObject& MetaSound = GetMetasoundChecked();
782       Вызывает MetaSound.Modify()
783       Объявляет — EMetaSoundBuilderResult Result;
784       Вызывает Builder.SetNodeComment(Node->GetID(), NodeComment, Result)
785       Вызывает ensure(Result == EMetaSoundBuilderResult::Succeeded)
786       Вызывает Builder.SetNodeCommentVisible(Node->GetID(), bCommentBubbleMakeVisible, Result)
787       Вызывает ensure(Result == EMetaSoundBuilderResult::Succeeded)
```

<a id="sym-678046"></a>

## UMetasoundEditorGraphNode::PostEditUndo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 793 · function

```
void UMetasoundEditorGraphNode::PostEditUndo()
```

AST · строки 793–799

```
795 Объявляет — using namespace Metasound::Editor;
796 Объявляет — using namespace Metasound::Frontend;
798 Вызывает UEdGraphPin::ResolveAllPinReferences()
```

<a id="sym-678047"></a>

## UMetasoundEditorGraphNode::PostDuplicate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 801 · function

```
void UMetasoundEditorGraphNode::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 801–809

```
803 Вызывает Super::PostDuplicate(bDuplicateForPIE)
805 Если (!bDuplicateForPIE)
807   Вызывает CreateNewGuid()
```

<a id="sym-678048"></a>

## UMetasoundEditorGraphNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 811 · function

```
const FSlateBrush * UMetasoundEditorGraphNode::GetNodeTitleIconBrush() const
```

AST · строки 811–839

```
813 Объявляет — using namespace Metasound::Frontend;
815 Объявляет — const FSlateIcon DefaultIcon = FSlateIcon("MetaSoundStyle", "MetasoundEditor.Metasound.Node.Icon");
817 Объявляет — const FMetasoundFrontendClass* NodeFrontendClass = GetNodeFrontendClass();
818 Если (!NodeFrontendClass)
820   Возвращает DefaultIcon.GetIcon()
823 Объявляет — EMetasoundFrontendClassType ClassType = NodeFrontendClass->Metadata.GetType();
824 Если (ClassType == EMetasoundFrontendClassType::Graph || ClassType == EMetasoundFrontendClassType::External)
826   Объявляет — const FMetaSoundAssetKey AssetKey(NodeFrontendClass->Metadata);
827   Если (const TScriptInterface<IMetaSoundDocumentInterface> MetaSoundDoc = IMetaSoundAssetManager::GetChecked().FindAssetAsDocumentInterface(AssetKey))
829     Объявляет — const UClass& Class = MetaSoundDoc->GetBaseMetaSoundUClass();
830     Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(&Class))
832       Объявляет — const FAssetData AssetData(MetaSoundDoc.GetObject());
833       Возвращает AssetDefinition->GetIconBrush(AssetData, AssetData.AssetClassPath.GetAssetName())
838 Возвращает DefaultIcon.GetIcon()
```

<a id="sym-678049"></a>

## UMetasoundEditorGraphNode::GetNodeContextMenuActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 841 · function

```
void UMetasoundEditorGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 841–873

```
843 Объявляет — using namespace Metasound::Editor;
845 Если (Context->Node)
847   Если (GetBuilderChecked().GetConstBuilder().GetIsGraphEditable())
850     Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("MetasoundGraphNodeActionsOrganization", LOCTEXT("NodeActionsOrganizationMenuHeader", "Organization"));
851     Вызывает Section.AddSubMenu("Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* SubMenu) { { FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections); } { FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
```

<a id="sym-678050"></a>

## UMetasoundEditorGraphNode::GetNodeContextMenuActions::__anonb00259580102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 852 · function

```
UMetasoundEditorGraphNode::GetNodeContextMenuActions::__anonb00259580102(UToolMenu* SubMenu)
```

Лямбда AST · строки 852–869

```
851 Захват лямбды — []
854 Объявляет — FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"));
855 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
856 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
857 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
858 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
859 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
860 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
861 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections)
865 Объявляет — FToolMenuSection& SubMenuSection = SubMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution"));
866 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
867 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-678051"></a>

## UMetasoundEditorGraphNode::GetTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 875 · function

```
FText UMetasoundEditorGraphNode::GetTooltipText() const
```

AST · строки 875–892

```
877 Объявляет — using namespace Metasound::Editor;
878 Объявляет — using namespace Metasound::Frontend;
880 Объявляет — FConstNodeHandle Node = GetConstNodeHandle();
881 Объявляет — FText Description = Node->GetDescription();
883 Если (ShowNodeDebugData())
885   Записывает в Description значение FText::Format(LOCTEXT("Metasound_DebugNodeTooltipText", "Description: {0}\nClass Name: {1}\nNode ID: {2}"), Description, FText::FromString(Node->GetClassMetadata().GetClassName().ToString()), FText::FromString(Node->GetID().ToString()) )
891 Возвращает Description
```

<a id="sym-678052"></a>

## UMetasoundEditorGraphNode::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 894 · function

```
FText UMetasoundEditorGraphNode::GetDisplayName() const
```

AST · строки 894–898

```
896 Объявляет — constexpr bool bIncludeNamespace = true;
897 Возвращает Metasound::Editor::FGraphBuilder::GetDisplayName(*GetConstNodeHandle(), bIncludeNamespace)
```

<a id="sym-678053"></a>

## UMetasoundEditorGraphNode::GetDocumentationExcerptName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 900 · function

```
FString UMetasoundEditorGraphNode::GetDocumentationExcerptName() const
```

AST · строки 900–905

```
904 Возвращает FString::Printf(TEXT("%s%s"), UMetaSoundPatch::StaticClass()->GetPrefixCPP(), *UMetaSoundPatch::StaticClass()->GetName())
```

<a id="sym-678054"></a>

## UMetasoundEditorGraphNode::TryGetPinVisualizationValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 907 · function

```
bool UMetasoundEditorGraphNode::TryGetPinVisualizationValue(FName InPinName,bool & OutValue) const
```

Возвращает результат Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue с аргументами *this, InPinName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 907–910

```
909 Возвращает Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue(*this, InPinName, OutValue)
```

<a id="sym-678055"></a>

## UMetasoundEditorGraphNode::TryGetPinVisualizationValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 912 · function

```
bool UMetasoundEditorGraphNode::TryGetPinVisualizationValue(FName InPinName,int32 & OutValue) const
```

Возвращает результат Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue с аргументами *this, InPinName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue(*this, InPinName, OutValue)
```

<a id="sym-678056"></a>

## UMetasoundEditorGraphNode::TryGetPinVisualizationValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 917 · function

```
bool UMetasoundEditorGraphNode::TryGetPinVisualizationValue(FName InPinName,float & OutValue) const
```

Возвращает результат Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue с аргументами *this, InPinName, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–920

```
919 Возвращает Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue(*this, InPinName, OutValue)
```

<a id="sym-678057"></a>

## UMetasoundEditorGraphMemberNode::ClampFloatLiteral

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 922 · function

```
bool UMetasoundEditorGraphMemberNode::ClampFloatLiteral(const UMetasoundEditorGraphMemberDefaultFloat * DefaultFloatLiteral,FMetasoundFrontendLiteral & LiteralValue)
```

AST · строки 922–936

```
924 Объявляет — bool bClampedFloatLiteral = false;
925 Если (DefaultFloatLiteral->ClampDefault)
927   Объявляет — float LiteralFloatValue = 0.0f;
928   Объявляет — float ClampedFloatValue = 0.0f;
930   Вызывает LiteralValue.TryGet(LiteralFloatValue)
931   Записывает в ClampedFloatValue значение FMath::Clamp(LiteralFloatValue, DefaultFloatLiteral->Range.X, DefaultFloatLiteral->Range.Y)
932   Записывает в bClampedFloatLiteral значение !FMath::IsNearlyEqual(ClampedFloatValue, LiteralFloatValue)
933   Вызывает LiteralValue.Set(ClampedFloatValue)
935 Возвращает bClampedFloatLiteral
```

<a id="sym-678058"></a>

## UMetasoundEditorGraphMemberNode::GetFindReferenceSearchString_Impl

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 938 · function

```
FString UMetasoundEditorGraphMemberNode::GetFindReferenceSearchString_Impl(EGetFindReferenceSearchStringFlags InFlags) const
```

AST · строки 938–959

```
940 Объявляет — using namespace Metasound::Frontend;
942 Если (UMetasoundEditorGraphMember* GraphMember = GetMember())
944   Объявляет — FString NameToSearch;
946   Если (!GraphMember->GetDisplayName().IsEmpty())
948     Записывает в NameToSearch значение GraphMember->GetDisplayName().ToString()
950   Иначе
952     Записывает в NameToSearch значение GraphMember->GetMemberName().ToString()
955   Возвращает FString::Printf(TEXT("\"%s\" \"%s\""), *NameToSearch, *GraphMember->GetDataType().ToString())
958 Возвращает FString()
```

<a id="sym-678059"></a>

## UMetasoundEditorGraphMemberNode::GetNodeTitleColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 961 · function

```
FLinearColor UMetasoundEditorGraphMemberNode::GetNodeTitleColor() const
```

AST · строки 961–964

```
963 Возвращает FLinearColor::Transparent
```

<a id="sym-678060"></a>

## UMetasoundEditorGraphMemberNode::GetNodeTitleIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 966 · function

```
FLinearColor UMetasoundEditorGraphMemberNode::GetNodeTitleIconColor() const
```

Возвращает результат GetNodeTitleTextColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–969

```
968 Возвращает GetNodeTitleTextColor()
```

<a id="sym-678061"></a>

## UMetasoundEditorGraphOutputNode::PinDefaultValueChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 971 · function

```
void UMetasoundEditorGraphOutputNode::PinDefaultValueChanged(UEdGraphPin * InPin)
```

AST · строки 971–1018

```
973 Объявляет — using namespace Metasound::Editor;
974 Объявляет — using namespace Metasound::Frontend;
976 Если (InPin && InPin->Direction == EGPD_Input)
978   Объявляет — UObject& MetaSound = GetMetasoundChecked();
979   Вызывает MetaSound.Modify()
981   Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(InPin);
982   Если (InputHandle->IsValid())
984     Объявляет — FMetasoundFrontendLiteral LiteralValue;
985     Если (FGraphBuilder::GetPinLiteral(*InPin, LiteralValue))
987       Если (Output)
989         Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* Literal = Output->GetLiteral();
990         Если (ensure(Literal))
993           Объявляет — bool bClampedFloatLiteral = false;
994           Если (const UMetasoundEditorGraphMemberDefaultFloat* DefaultFloatLiteral = Cast<UMetasoundEditorGraphMemberDefaultFloat>(Literal))
996             Записывает в bClampedFloatLiteral значение ClampFloatLiteral(DefaultFloatLiteral, LiteralValue)
999           Вызывает Literal->SetFromLiteral(LiteralValue)
1001           Объявляет — constexpr bool bPostTransaction = false;
1002           Вызывает Output->UpdateFrontendDefaultLiteral(bPostTransaction)
1005           Если (bClampedFloatLiteral)
1007             Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
1008             Если (FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound))
1010               Вызывает MetaSoundAsset->GetModifyContext().AddMemberIDsModified({ Output->GetMemberID() })
```

<a id="sym-678062"></a>

## UMetasoundEditorGraphOutputNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1020 · function

```
void UMetasoundEditorGraphOutputNode::ReconstructNode()
```

AST · строки 1020–1045

```
1022 Объявляет — using namespace Metasound::Frontend;
1024 Если (!Output)
1026   Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(GetGraph());
1027   Если (ensure(Graph))
1029     Вызывает Graph->IterateOutputs([&Graph, this](UMetasoundEditorGraphOutput& TestOutput) { FConstNodeHandle OutputHandle = TestOutput.GetConstNodeHandle(); FConstInputHandle TestInput = OutputHandle->GetConstInputs().Last(); const bool bTypeMatches = TestInput->GetDataType() == Breadcrumb.DataType; const bool bAccessMatches = TestInput->GetVertexAccessType() == Breadcrumb.AccessType; const bool bNameMatches = OutputHandle->GetNodeName() == Breadcrumb.MemberName; if (bTypeMatches && bAccessMatches && bNameMatches) { Output = &TestOutput; } })
1044 Вызывает Super::ReconstructNode()
```

<a id="sym-678063"></a>

## UMetasoundEditorGraphOutputNode::ReconstructNode::__anonb00259580202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1030 · function

```
UMetasoundEditorGraphOutputNode::ReconstructNode::__anonb00259580202(UMetasoundEditorGraphOutput& TestOutput)
```

Лямбда AST · строки 1030–1040

```
1029 Захват лямбды — [&Graph, this]
1031 Объявляет — FConstNodeHandle OutputHandle = TestOutput.GetConstNodeHandle();
1032 Объявляет — FConstInputHandle TestInput = OutputHandle->GetConstInputs().Last();
1033 Объявляет — const bool bTypeMatches = TestInput->GetDataType() == Breadcrumb.DataType;
1034 Объявляет — const bool bAccessMatches = TestInput->GetVertexAccessType() == Breadcrumb.AccessType;
1035 Объявляет — const bool bNameMatches = OutputHandle->GetNodeName() == Breadcrumb.MemberName;
1036 Если (bTypeMatches && bAccessMatches && bNameMatches)
1038   Записывает в Output значение &TestOutput
```

<a id="sym-678064"></a>

## UMetasoundEditorGraphOutputNode::RemoveFromDocument

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1047 · function

```
bool UMetasoundEditorGraphOutputNode::RemoveFromDocument() const
```

AST · строки 1047–1070

```
1049 Если (Output)
1054   Объявляет — const FGuid& NodeID = GetNodeID();
1055   Объявляет — UMetaSoundBuilderBase& Builder = GetBuilderChecked();
1056   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetBuilder();
1058   Вызывает DocBuilder.RemoveEdges(NodeID)
1059   Объявляет — const int32 NumLocationsRemoved = DocBuilder.RemoveNodeLocation(NodeID);
1061   Если (FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&GetMetasoundChecked()))
1063     Вызывает MetaSoundAsset->GetModifyContext().AddNodeIDsModified({ NodeID })
1066   Возвращает NumLocationsRemoved > 0
1069 Возвращает false
```

<a id="sym-678065"></a>

## UMetasoundEditorGraphOutputNode::EnableInteractWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1072 · function

```
bool UMetasoundEditorGraphOutputNode::EnableInteractWidgets() const
```

AST · строки 1072–1085

```
1074 Объявляет — using namespace Metasound::Frontend;
1076 Объявляет — bool bEnabled = true;
1077 Вызывает GetConstNodeHandle()->IterateConstInputs([bIsEnabled = &bEnabled](FConstInputHandle InputHandle) { if (InputHandle->IsConnectionUserModifiable()) { *bIsEnabled &= !InputHandle->IsConnected(); } })
1084 Возвращает bEnabled
```

<a id="sym-678066"></a>

## UMetasoundEditorGraphOutputNode::EnableInteractWidgets::__anonb00259580302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1078 · function

```
UMetasoundEditorGraphOutputNode::EnableInteractWidgets::__anonb00259580302(FConstInputHandle InputHandle)
```

Лямбда AST · строки 1078–1083

```
1077 Захват лямбды — [bIsEnabled = &bEnabled]
1079 Если (InputHandle->IsConnectionUserModifiable())
1081   Обновляет *bIsEnabled операцией &= с !InputHandle->IsConnected()
```

<a id="sym-678067"></a>

## UMetasoundEditorGraphOutputNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1087 · function

```
void UMetasoundEditorGraphOutputNode::Validate(const FMetaSoundFrontendDocumentBuilder & InBuilder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

AST · строки 1087–1117

```
1089 Объявляет — using namespace Metasound::Editor;
1090 Объявляет — using namespace Metasound::Frontend;
1092 Вызывает Super::Validate(InBuilder, OutResult)
1094 Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GetMember()))
1096   Объявляет — FMetasoundFrontendInterface InterfaceToValidate;
1097   Если (Vertex->IsInterfaceMember(&InterfaceToValidate))
1099     Объявляет — FText RequiredText;
1100     Если (InterfaceToValidate.IsMemberOutputRequired(Vertex->GetMemberName(), RequiredText))
1102       Если (const FMetasoundFrontendNode* Node = InBuilder.FindNode(GetNodeID()))
1104         Объявляет — const TArray<FMetasoundFrontendVertex>& Inputs = Node->Interface.Inputs;
1105         Если (ensure(!Inputs.IsEmpty()))
1107           Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetBuilderChecked().GetConstBuilder();
1108           Если (!Builder.IsNodeInputConnected(Node->GetID(), Inputs.Last().VertexID))
1110             Вызывает OutResult.SetMessage(EMessageSeverity::Warning, *RequiredText.ToString())
```

<a id="sym-678068"></a>

## UMetasoundEditorGraphOutputNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1119 · function

```
const FMetasoundEditorGraphVertexNodeBreadcrumb & UMetasoundEditorGraphOutputNode::GetBreadcrumb() const
```

Границы Ctags · строки 1119–1122

```
1121 Возвращает Breadcrumb
```

<a id="sym-678069"></a>

## UMetasoundEditorGraphOutputNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1124 · function

```
void UMetasoundEditorGraphOutputNode::CacheBreadcrumb()
```

AST · строки 1124–1155

```
1126 Если (Output)
1128   Записывает в Breadcrumb.MemberName значение Output->GetMemberName()
1130   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Output->GetFrontendBuilderChecked();
1131   Если (const FMetasoundFrontendClassOutput* ClassOutput = Builder.FindGraphOutput(Breadcrumb.MemberName))
1133     Если (const FMetasoundFrontendNode* Node = Builder.FindGraphOutputNode(Breadcrumb.MemberName))
1135       Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
1137         Записывает в Breadcrumb.ClassName значение Class->Metadata.GetClassName()
1138         Записывает в Breadcrumb.AccessType значение ClassOutput->AccessType
1139         Записывает в Breadcrumb.DataType значение ClassOutput->TypeName
1140         Если (UMetaSoundFrontendMemberMetadata* MemberMetadata = Builder.FindMemberMetadata(Node->GetID()))
1142           Записывает в Breadcrumb.MemberMetadataPath значение FSoftObjectPath(MemberMetadata)
1148   Если (const UMetasoundEditorGraphMemberDefaultLiteral* Literal = Output->GetLiteral())
1150     Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1151     Вызывает Literal->TryFindDefault(DefaultLiteral)
1152     Вызывает Breadcrumb.DefaultLiterals.Add(Metasound::Frontend::DefaultPageID, DefaultLiteral)
```

<a id="sym-678070"></a>

## UMetasoundEditorGraphOutputNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1157 · function

```
FGuid UMetasoundEditorGraphOutputNode::GetNodeID() const
```

AST · строки 1157–1164

```
1159 Если (Output)
1161   Возвращает Output->NodeID
1163 Возвращает FGuid()
```

<a id="sym-678071"></a>

## UMetasoundEditorGraphOutputNode::CanUserDeleteNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1166 · function

```
bool UMetasoundEditorGraphOutputNode::CanUserDeleteNode() const
```

AST · строки 1166–1179

```
1168 Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GetMember()))
1170   Объявляет — FMetasoundFrontendInterface MemberInterface;
1171   Если (Vertex->IsInterfaceMember(&MemberInterface))
1173     Объявляет — FText RequiredText;
1174     Возвращает !MemberInterface.IsMemberOutputRequired(Vertex->GetMemberName(), RequiredText)
1178 Возвращает true
```

<a id="sym-678072"></a>

## UMetasoundEditorGraphOutputNode::SetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1181 · function

```
void UMetasoundEditorGraphOutputNode::SetNodeID(FGuid InNodeID)
```

AST · строки 1181–1187

```
1183 Если (ensure(Output))
1185   Записывает в Output->NodeID значение InNodeID
```

<a id="sym-678073"></a>

## UMetasoundEditorGraphOutputNode::GetNodeTitleTextColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1189 · function

```
FLinearColor UMetasoundEditorGraphOutputNode::GetNodeTitleTextColor() const
```

AST · строки 1189–1197

```
1191 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1193   Возвращает EditorSettings->OutputNodeTitleColor
1196 Возвращает Super::GetNodeTitleTextColor()
```

<a id="sym-678074"></a>

## UMetasoundEditorGraphOutputNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1199 · function

```
const FSlateBrush * UMetasoundEditorGraphOutputNode::GetNodeTitleIconBrush() const
```

AST · строки 1199–1203

```
1201 Объявляет — FSlateIcon OutputIcon = FSlateIcon("MetaSoundStyle", "MetasoundEditor.Graph.Node.Class.Output");
1202 Возвращает OutputIcon.GetIcon()
```

<a id="sym-678075"></a>

## UMetasoundEditorGraphOutputNode::GetMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1205 · function

```
UMetasoundEditorGraphMember * UMetasoundEditorGraphOutputNode::GetMember() const
```

AST · строки 1205–1208

```
1207 Возвращает Output
```

<a id="sym-678076"></a>

## UMetasoundEditorGraphExternalNode::ReconstructNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1210 · function

```
void UMetasoundEditorGraphExternalNode::ReconstructNode()
```

AST · строки 1210–1216

```
1212 Объявляет — using namespace Metasound::Editor;
1213 Объявляет — using namespace Metasound::Frontend;
1215 Вызывает Super::ReconstructNode()
```

<a id="sym-678077"></a>

## UMetasoundEditorGraphExternalNode::FindHighestVersionInRegistry

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1218 · function

```
FMetasoundFrontendVersionNumber UMetasoundEditorGraphExternalNode::FindHighestVersionInRegistry() const
```

AST · строки 1218–1233

```
1220 Объявляет — using namespace Metasound::Frontend;
1222 Объявляет — FMetasoundFrontendClass HighestVersionClass;
1223 Объявляет — FMetasoundFrontendVersionNumber HighestVersionNumber = FMetasoundFrontendVersionNumber::GetInvalid();
1225 Объявляет — Metasound::Frontend::FConstNodeHandle NodeHandle = GetConstNodeHandle();
1226 Объявляет — const FMetasoundFrontendClassMetadata& Metadata = NodeHandle->GetClassMetadata();
1227 Если (ISearchEngine::Get().FindClassWithHighestVersion(Metadata.GetClassName(), HighestVersionClass))
1229   Записывает в HighestVersionNumber значение HighestVersionClass.Metadata.GetVersion()
1232 Возвращает HighestVersionNumber
```

<a id="sym-678078"></a>

## UMetasoundEditorGraphExternalNode::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1235 · function

```
bool UMetasoundEditorGraphExternalNode::CanAutoUpdate() const
```

AST · строки 1235–1241

```
1237 Объявляет — using namespace Metasound::Frontend;
1239 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GetBuilderChecked().GetBuilder();
1240 Возвращает DocBuilder.CanAutoUpdate(GetNodeID())
```

<a id="sym-678079"></a>

## UMetasoundEditorGraphExternalNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1243 · function

```
void UMetasoundEditorGraphExternalNode::CacheBreadcrumb()
```

AST · строки 1243–1290

```
1245 Объявляет — using namespace Metasound::Frontend;
1246 Объявляет — using namespace Metasound::Editor;
1248 Если (const FMetasoundFrontendClass* FrontendClass = GetFrontendClass())
1250   Объявляет — const FMetasoundFrontendClassMetadata& Metadata = FrontendClass->Metadata;
1251   Объявляет — const bool bIsAssetClass = IMetaSoundAssetManager::GetChecked().IsAssetClass(Metadata);
1253   Записывает в Breadcrumb.bIsClassNative значение !bIsAssetClass
1254   Записывает в Breadcrumb.ClassName значение Metadata.GetClassName()
1255   Записывает в Breadcrumb.Version значение Metadata.GetVersion()
1257   Объявляет — const FMetasoundFrontendNode& Node = GetFrontendNodeChecked();
1258   Записывает в Breadcrumb.NodeConfiguration значение Node.Configuration
1262 Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(Breadcrumb.ClassName))
1264   Если (!Breadcrumb.TemplateParams.IsSet())
1266     Записывает в Breadcrumb.TemplateParams значение FNodeTemplateGenerateInterfaceParams()
1268   Вызывает Breadcrumb.TemplateParams->InputsToConnect.Reset()
1269   Вызывает Breadcrumb.TemplateParams->OutputsToConnect.Reset()
1271   Перебор — for (UEdGraphPin* Pin : Pins)
1273     Если (Pin)
1275       Объявляет — const FName DataType = FGraphBuilder::GetPinDataType(Pin);
1276       Если (!DataType.IsNone())
1278         Если (Pin->Direction == EGPD_Input)
1280           Вызывает Breadcrumb.TemplateParams->InputsToConnect.Add(DataType)
1282         Иначе
1284           Вызывает Breadcrumb.TemplateParams->OutputsToConnect.Add(DataType)
```

<a id="sym-678080"></a>

## UMetasoundEditorGraphExternalNode::CacheTitle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1292 · function

```
void UMetasoundEditorGraphExternalNode::CacheTitle()
```

AST · строки 1292–1300

```
1294 Объявляет — using namespace Metasound::Editor;
1295 Объявляет — using namespace Metasound::Frontend;
1297 Объявляет — constexpr bool bIncludeNamespace = false;
1298 Объявляет — FConstNodeHandle NodeHandle = GetConstNodeHandle();
1299 Записывает в CachedTitle значение FGraphBuilder::GetDisplayName(*NodeHandle, bIncludeNamespace)
```

<a id="sym-678081"></a>

## UMetasoundEditorGraphExternalNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1302 · function

```
void UMetasoundEditorGraphExternalNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

AST · строки 1302–1316

```
1304 Объявляет — using namespace Metasound::Frontend;
1306 Если (ClassName == FRerouteNodeTemplate::ClassName)
1308   Если (!ErrorMsg.IsEmpty())
1310     Записывает в OutHoverText значение ErrorMsg
1311     Завершает вызов без значения
1315 Вызывает Super::GetPinHoverText(Pin, OutHoverText)
```

<a id="sym-678082"></a>

## UMetasoundEditorGraphExternalNode::Validate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1318 · function

```
void UMetasoundEditorGraphExternalNode::Validate(const FMetaSoundFrontendDocumentBuilder & InBuilder,Metasound::Editor::FGraphNodeValidationResult & OutResult) const
```

AST · строки 1318–1600

```
1320 Объявляет — using namespace Metasound::Editor;
1321 Объявляет — using namespace Metasound::Engine;
1322 Объявляет — using namespace Metasound::Frontend;
1324 Ветка препроцессора — #if WITH_EDITOR
1325   Вызывает Super::Validate(InBuilder, OutResult)
1327   Объявляет — UObject* Outermost = GetOutermostObject();
1328   Вызывает check(Outermost)
1330   Объявляет — const FMetasoundFrontendNode* Node = InBuilder.FindNode(NodeID);
1332   Если (!Node)
1334     Вызывает OutResult.SetMessage(EMessageSeverity::Error, TEXT("Stale node not found in given MetaSound"))
1335     Завершает вызов без значения
1338   Объявляет — const FMetasoundFrontendClass* Class = InBuilder.FindDependency(Node->ClassID);
1339   Если (!Class)
1341     Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format(TEXT("Node with ID '{0}' class not found"), { *Node->ClassID.ToString() }))
1342     Завершает вызов без значения
1345   Объявляет — const FMetasoundFrontendClassMetadata& Metadata = Class->Metadata;
1348   Выбор ветви — switch(Metadata.GetType())
1350     Ветка EMetasoundFrontendClassType::External
1351     Ветка EMetasoundFrontendClassType::Graph
1353       Объявляет — const FMetaSoundAssetKey AssetKey(Metadata);
1354       Если (FMetasoundAssetBase* MetaSoundAsset = IMetaSoundAssetManager::GetChecked().TryLoadAssetFromKey(AssetKey))
1356         Если (const UMetasoundEditorGraph* NodeGraph = Cast<UMetasoundEditorGraph>(MetaSoundAsset->GetGraph()))
1358           Объявляет — const EMessageSeverity::Type MaxGraphMsg = static_cast<EMessageSeverity::Type>(NodeGraph->GetHighestMessageSeverity());
1359           Выбор ветви — switch (MaxGraphMsg)
1361             Ветка EMessageSeverity::Error
1363               Вызывает OutResult.SetMessage(MaxGraphMsg, TEXT("Referenced asset class contains error(s). Check implementation for details."))
1365               Выходит из ближайшего цикла или switch — break;
1367             Ветка EMessageSeverity::PerformanceWarning
1368             Ветка EMessageSeverity::Warning
1370               Вызывает OutResult.SetMessage(MaxGraphMsg, TEXT("Referenced asset class contains warning(s). Check implementation for details."))
1372               Выходит из ближайшего цикла или switch — break;
1374             Ветка EMessageSeverity::Info
1375             Ветка default
1378               Выходит из ближайшего цикла или switch — break;
1382       Выходит из ближайшего цикла или switch — break;
1385     Ветка EMetasoundFrontendClassType::Template
1387       Объявляет — const FNodeRegistryKey Key = FNodeRegistryKey(Metadata);
1388       Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(Key))
1390         Объявляет — const bool bIsValidInterface = Template->IsValidNodeInterface(Node->Interface);
1391         Если (!bIsValidInterface)
1393           Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format(TEXT("Cannot implement template interface for node class '{0}"), { *Metadata.GetClassName().ToString() }))
1395         Иначе
1397           Ветка препроцессора — #if WITH_EDITOR
1398             Объявляет — FString Message;
1399             Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = GetBuilderChecked().GetConstBuilder();
1400             Если (!Template->HasRequiredConnections(DocBuilder, DocBuilder.GetBuildPageID(), GetNodeID(), &Message))
1402               Вызывает OutResult.SetMessage(EMessageSeverity::Warning, Message)
1407       Иначе
1409         Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format(TEXT("Template node interface missing for node class '{0}'"), { *Metadata.GetClassName().ToString() }))
1411       Выходит из ближайшего цикла или switch — break;
1414     Ветка default
1416       Операция — static_assert(static_cast<int32>(EMetasoundFrontendClassType::Invalid) == 10, "Possible missing EMetasoundFrontendClassType case coverage");
1418       Выходит из ближайшего цикла или switch — break;
1422   Объявляет — FClassInterfaceUpdates InterfaceUpdates;
1423   Объявляет — const bool bUseHighestMinorVersion = false;
1424   Если (!InBuilder.DiffAgainstRegistryInterface(NodeID, InBuilder.GetBuildPageID(), bUseHighestMinorVersion, InterfaceUpdates))
1426     Если (Node)
1428       Объявляет — const FText* PromptIfMissing = nullptr;
1429       Объявляет — FString FormattedClassName;
1430       Если (bIsClassNative)
1432         Записывает в PromptIfMissing значение &Metadata.GetPromptIfMissing()
1433         Записывает в FormattedClassName значение FString::Format(TEXT("{0} {1} ({2})"), { *Metadata.GetDisplayName().ToString(), *Metadata.GetVersion().ToString(), *Metadata.GetClassName().ToString() })
1435       Иначе
1437         Объявляет — static const FText AssetPromptIfMissing = LOCTEXT("PromptIfAssetMissing", "Asset may have not been saved, deleted or is not loaded (ex. in an unloaded plugin).");
1438         Записывает в PromptIfMissing значение &AssetPromptIfMissing
1439         Записывает в FormattedClassName значение FString::Format(TEXT("{0} {1} ({2})"), { *Metadata.GetDisplayName().ToString(), *Metadata.GetVersion().ToString(), *Metadata.GetClassName().Name.ToString() })
1442       Объявляет — const FString NewErrorMsg = FString::Format(TEXT("Class definition '{0}' not found: {1}"), { *FormattedClassName, *PromptIfMissing->ToString() });
1448       Вызывает OutResult.SetMessage(EMessageSeverity::Error, NewErrorMsg)
1450     Иначе
1452       Если (bIsClassNative)
1454         Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format( TEXT("Class '{0}' definition missing for last known natively defined node."), { *ClassName.ToString() }))
1458       Иначе
1460         Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format(TEXT("Class definition missing for asset with guid '{0}': Asset is either missing or invalid"), { *ClassName.Name.ToString() }))
1468   Объявляет — const FMetasoundFrontendNodeStyle& Style = Node->Style;
1469   Если (Style.bMessageNodeUpdated)
1471     Вызывает OutResult.SetUpgradeMessage(FText::Format(LOCTEXT("MetaSoundNode_UpgradedMessage", "Node class '{0}' updated to version {1}"), Metadata.GetDisplayName(), FText::FromString(Metadata.GetVersion().ToString()) ))
1476   Иначе
1478     Вызывает OutResult.SetUpgradeMessage({ })
1482   Перебор — for (UEdGraphPin* Pin : Pins)
1484     Объявляет — bool bWasRemoved = false;
1485     Если (Pin->Direction == EGPD_Input)
1487       Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(InBuilder, Pin))
1489         Обновляет bWasRemoved операцией |= с InterfaceUpdates.RemovedInputs.ContainsByPredicate([&Vertex](const FMetasoundFrontendClassInput* ClassInput) { return Vertex->Name == ClassInput->Name && Vertex->TypeName == ClassInput->TypeName; })
1496     Если (Pin->Direction == EGPD_Output)
1498       Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(InBuilder, Pin))
1500         Обновляет bWasRemoved операцией |= с InterfaceUpdates.RemovedOutputs.ContainsByPredicate([&Vertex](const FMetasoundFrontendClassOutput* ClassOutput) { return Vertex->Name == ClassOutput->Name && Vertex->TypeName == ClassOutput->TypeName; })
1508     Вызывает OutResult.SetPinOrphaned(*Pin, bWasRemoved)
1512   Объявляет — FMetasoundFrontendClass RegisteredClass;
1513   Если (FMetasoundFrontendRegistryContainer::Get()->GetFrontendClassFromRegistered(FNodeRegistryKey(Metadata), RegisteredClass))
1515     Если (EnumHasAnyFlags(RegisteredClass.Metadata.GetAccessFlags(), EMetasoundFrontendClassAccessFlags::Deprecated))
1517       Объявляет — constexpr bool bIncludeNamespace = true;
1518       Вызывает OutResult.SetMessage(EMessageSeverity::Warning, FString::Format(TEXT("Class '{0} {1}' is deprecated."), { *FGraphBuilder::GetDisplayName(RegisteredClass.Metadata, { }, bIncludeNamespace).ToString(), *RegisteredClass.Metadata.GetVersion().ToString() }))
1528   Объявляет — const Metasound::FNodeClassName NodeClassName = Metadata.GetClassName().ToNodeClassName();
1529   Объявляет — const TArray<FMetasoundFrontendClass> SortedClasses = ISearchEngine::Get().FindClassesWithName(NodeClassName, true /* bSortByVersion */);
1530   Если (SortedClasses.IsEmpty())
1532     Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format(TEXT("Class '{0} {1}' not registered."), { *Metadata.GetClassName().ToString(), *Metadata.GetVersion().ToString() }))
1539   Иначе
1541     Объявляет — const FMetasoundFrontendVersionNumber& CurrentVersion = Metadata.GetVersion();
1542     Объявляет — const FMetasoundFrontendClass& HighestRegistryClass = SortedClasses[0];
1543     Если (HighestRegistryClass.Metadata.GetVersion() > CurrentVersion)
1545       Объявляет — FMetasoundFrontendClass HighestMinorVersionClass;
1546       Объявляет — FString NodeMsg;
1547       Объявляет — EMessageSeverity::Type Severity;
1549       Объявляет — const bool bClassVersionExists = SortedClasses.ContainsByPredicate([InCurrentVersion = &CurrentVersion](const FMetasoundFrontendClass& AvailableClass) { return AvailableClass.Metadata.GetVersion() == *InCurrentVersion; });
1553       Если (bClassVersionExists)
1555         Записывает в NodeMsg значение FString::Format(TEXT("Node class '{0} {1}' is prior version: Eligible for upgrade to {2}"), { *Metadata.GetClassName().ToString(), *Metadata.GetVersion().ToString(), *HighestRegistryClass.Metadata.GetVersion().ToString() })
1561         Записывает в Severity значение EMessageSeverity::Warning
1563       Иначе
1565         Записывает в NodeMsg значение FString::Format(TEXT("Node class '{0} {1}' is missing and ineligible for auto-update.  Highest version '{2}' found."), { *Metadata.GetClassName().ToString(), *Metadata.GetVersion().ToString(), *HighestRegistryClass.Metadata.GetVersion().ToString() })
1571         Записывает в Severity значение EMessageSeverity::Error
1574       Вызывает OutResult.SetMessage(Severity, NodeMsg)
1576     Иначе
1576       Если (HighestRegistryClass.Metadata.GetVersion() == CurrentVersion)
1578         Если (InterfaceUpdates.ContainsChanges())
1580           Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format(TEXT("Node & registered class interface mismatch: '{0} {1}'. Class either versioned improperly, class key collision exists, or AutoUpdate disabled in 'MetaSound' Developer Settings."), { *Metadata.GetClassName().ToString(), *Metadata.GetVersion().ToString() }))
1588       Иначе
1590         Вызывает OutResult.SetMessage(EMessageSeverity::Error, FString::Format(TEXT("Node with class '{0} {1}' interface version higher than that of highest minor revision ({2}) in class registry."), { *Metadata.GetClassName().ToString(), *Metadata.GetVersion().ToString(), *HighestRegistryClass.Metadata.GetVersion().ToString() }))
```

<a id="sym-678083"></a>

## UMetasoundEditorGraphExternalNode::Validate::__anonb00259580402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1490 · function

```
UMetasoundEditorGraphExternalNode::Validate::__anonb00259580402(const FMetasoundFrontendClassInput* ClassInput)
```

Лямбда AST · строки 1490–1492

```
1489 Захват лямбды — [&Vertex]
1491 Возвращает Vertex->Name == ClassInput->Name && Vertex->TypeName == ClassInput->TypeName
```

<a id="sym-678084"></a>

## UMetasoundEditorGraphExternalNode::Validate::__anonb00259580502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1501 · function

```
UMetasoundEditorGraphExternalNode::Validate::__anonb00259580502(const FMetasoundFrontendClassOutput* ClassOutput)
```

Лямбда AST · строки 1501–1503

```
1500 Захват лямбды — [&Vertex]
1502 Возвращает Vertex->Name == ClassOutput->Name && Vertex->TypeName == ClassOutput->TypeName
```

<a id="sym-678085"></a>

## UMetasoundEditorGraphExternalNode::Validate::__anonb00259580602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1550 · function

```
UMetasoundEditorGraphExternalNode::Validate::__anonb00259580602(const FMetasoundFrontendClass& AvailableClass)
```

Лямбда AST · строки 1550–1552

```
1549 Захват лямбды — [InCurrentVersion = &CurrentVersion]
1551 Возвращает AvailableClass.Metadata.GetVersion() == *InCurrentVersion
```

<a id="sym-678086"></a>

## UMetasoundEditorGraphExternalNode::HideUnconnectedPins

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1602 · function

```
void UMetasoundEditorGraphExternalNode::HideUnconnectedPins(const bool InHidePins)
```

AST · строки 1602–1644

```
1604 Объявляет — using namespace Metasound::Frontend;
1605 Объявляет — using namespace Metasound::Editor;
1607 Объявляет — UObject& MetaSound = GetMetasoundChecked();
1608 Вызывает MetaSound.Modify()
1610 Если (const FMetasoundFrontendNode* FrontendNode = GetFrontendNode())
1612   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&MetaSound);
1613   Вызывает Builder.SetNodeUnconnectedPinsHidden(GetNodeID(), InHidePins)
1616 Если (!InHidePins)
1618   Объявляет — bool bIsAdvancedView = false;
1619   Перебор — for (const UEdGraphPin* Pin : Pins)
1621     Если (Pin && Pin->bAdvancedView)
1623       Записывает в bIsAdvancedView значение true
1627   Если (!bIsAdvancedView)
1629     Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::NoPins
1632 Иначе
1634   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
1637 Если (TSharedPtr<FEditor> MetaSoundEditor = FGraphBuilder::GetEditorForMetasound(GetMetasoundChecked()))
1639   Если (TSharedPtr<SGraphEditor> GraphEditor = MetaSoundEditor->GetGraphEditor())
1641     Вызывает GraphEditor->RefreshNode(*this)
```

<a id="sym-678087"></a>

## UMetasoundEditorGraphExternalNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1646 · function

```
const FMetasoundEditorGraphNodeBreadcrumb & UMetasoundEditorGraphExternalNode::GetBreadcrumb() const
```

Границы Ctags · строки 1646–1649

```
1648 Возвращает Breadcrumb
```

<a id="sym-678088"></a>

## UMetasoundEditorGraphExternalNode::GetNodeTitleColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1651 · function

```
FLinearColor UMetasoundEditorGraphExternalNode::GetNodeTitleColor() const
```

AST · строки 1651–1687

```
1653 Объявляет — using namespace Metasound::Frontend;
1656 Если (const UClass* NodeAssetClass = GetNodeAssetClass())
1658   Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(NodeAssetClass))
1660     Возвращает AssetDefinition->GetAssetColor()
1665 Объявляет — UObject& MetaSound = GetMetasoundChecked();
1666 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&MetaSound);
1667 Если (const FMetasoundFrontendNode* Node = DocBuilder.FindNode(GetNodeID()))
1669   Объявляет — const FMetasoundFrontendClass* FrontendClass = DocBuilder.FindDependency(Node->ClassID);
1670   Объявляет — const FMetasoundFrontendClassStyleDisplay& StyleDisplay = FrontendClass->Style.Display;
1671   Если (!StyleDisplay.StyleSet.IsNone() && !StyleDisplay.Color.IsNone())
1673     Если (const ISlateStyle* Style = FSlateStyleRegistry::FindSlateStyle(StyleDisplay.StyleSet))
1675       Возвращает Style->GetSlateColor(StyleDisplay.Color, nullptr, FLinearColor::Transparent).GetSpecifiedColor()
1681 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1683   Возвращает EditorSettings->NativeNodeTitleColor
1686 Возвращает FLinearColor::Transparent
```

<a id="sym-678089"></a>

## UMetasoundEditorGraphExternalNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1689 · function

```
const FSlateBrush * UMetasoundEditorGraphExternalNode::GetNodeTitleIconBrush() const
```

AST · строки 1689–1701

```
1691 Если (const FMetasoundFrontendClass* FrontendClass = GetFrontendClass())
1693   Объявляет — const FMetasoundFrontendClassStyleDisplay StyleDisplay = FrontendClass->Style.Display;
1694   Если (!StyleDisplay.StyleSet.IsNone() && !StyleDisplay.Icon.IsNone())
1696     Возвращает FSlateIcon(StyleDisplay.StyleSet, StyleDisplay.Icon).GetIcon()
1700 Возвращает Super::GetNodeTitleIconBrush()
```

<a id="sym-678090"></a>

## UMetasoundEditorGraphExternalNode::GetNodeTitleIconTooltipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1703 · function

```
FText UMetasoundEditorGraphExternalNode::GetNodeTitleIconTooltipText() const
```

AST · строки 1703–1721

```
1705 Объявляет — FText TooltipText;
1706 Если (!bIsClassNative)
1708   Если (const FMetasoundFrontendClass* FrontendClass = GetFrontendClass())
1710     Объявляет — const FMetasoundFrontendClassMetadata& Metadata = FrontendClass->Metadata;
1711     Объявляет — const FString MetadataAuthor = Metadata.GetAuthor();
1713     Если (!MetadataAuthor.IsEmpty())
1715       Записывает в TooltipText значение FText::Format(LOCTEXT("MetaSoundNodeAuthorFormat", "Author: {0}"), FText::FromString(MetadataAuthor))
1720 Возвращает TooltipText
```

<a id="sym-678091"></a>

## UMetasoundEditorGraphExternalNode::ShouldDrawNodeAsControlPointOnly

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1723 · function

```
bool UMetasoundEditorGraphExternalNode::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 1723–1735

```
1725 Объявляет — using namespace Metasound::Frontend;
1727 Если (GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName)
1729   Записывает в OutInputPinIndex значение 0
1730   Записывает в OutOutputPinIndex значение 1
1731   Возвращает true
1734 Возвращает Super::ShouldDrawNodeAsControlPointOnly(OutInputPinIndex, OutOutputPinIndex)
```

<a id="sym-678092"></a>

## UMetasoundEditorGraphVariableNode::CacheBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1737 · function

```
void UMetasoundEditorGraphVariableNode::CacheBreadcrumb()
```

AST · строки 1737–1773

```
1739 Объявляет — using namespace Metasound::Frontend;
1741 Записывает в Breadcrumb значение { }
1743 Если (Variable)
1745   Если (const FMetasoundFrontendVariable* FrontendVariable = Variable->GetFrontendVariable())
1747     Записывает в Breadcrumb.MemberName значение FrontendVariable->Name
1748     Записывает в Breadcrumb.DataType значение FrontendVariable->TypeName
1751     Записывает в Breadcrumb.DefaultLiterals значение TMap<FGuid, FMetasoundFrontendLiteral> { { DefaultPageID, FrontendVariable->Literal } }
1756     Объявляет — FMetasoundFrontendVertexMetadata VertexMetadata;
1757     Вызывает VertexMetadata.SetDisplayName(FrontendVariable->DisplayName)
1758     Вызывает VertexMetadata.SetDescription(FrontendVariable->Description)
1760     Записывает в Breadcrumb.VertexMetadata значение VertexMetadata
1762     Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Variable->GetFrontendBuilderChecked();
1763     Если (const FMetasoundFrontendNode* Node = Builder.FindNode(GetNodeID()))
1765       Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
1767         Объявляет — const FMetasoundFrontendClassMetadata& Metadata = Class->Metadata;
1768         Записывает в Breadcrumb.ClassName значение Metadata.GetClassName()
```

<a id="sym-678093"></a>

## UMetasoundEditorGraphVariableNode::GetBreadcrumb

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1775 · function

```
const FMetasoundEditorGraphNodeBreadcrumb & UMetasoundEditorGraphVariableNode::GetBreadcrumb() const
```

Границы Ctags · строки 1775–1778

```
1777 Возвращает Breadcrumb
```

<a id="sym-678094"></a>

## UMetasoundEditorGraphVariableNode::GetMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1780 · function

```
UMetasoundEditorGraphMember * UMetasoundEditorGraphVariableNode::GetMember() const
```

AST · строки 1780–1783

```
1782 Возвращает Variable
```

<a id="sym-678095"></a>

## UMetasoundEditorGraphVariableNode::EnableInteractWidgets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1785 · function

```
bool UMetasoundEditorGraphVariableNode::EnableInteractWidgets() const
```

AST · строки 1785–1813

```
1787 Объявляет — using namespace Metasound::Frontend;
1789 Объявляет — bool bEnabled = false;
1791 Если (Variable)
1793   Объявляет — FConstVariableHandle VariableHandle = Variable->GetConstVariableHandle();
1794   Объявляет — FConstNodeHandle MutatorNode = VariableHandle->FindMutatorNode();
1795   Если (MutatorNode->IsValid())
1797     Если (MutatorNode->GetID() == NodeID)
1799       Записывает в bEnabled значение true
1800       Вызывает MutatorNode->IterateConstInputs([bIsEnabled = &bEnabled](FConstInputHandle InputHandle) { if (InputHandle->IsConnectionUserModifiable()) { // Don't enable if variable input is connected *bIsEnabled &= !InputHandle->IsConnected(); } })
1812 Возвращает bEnabled
```

<a id="sym-678096"></a>

## UMetasoundEditorGraphVariableNode::EnableInteractWidgets::__anonb00259580702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1801 · function

```
UMetasoundEditorGraphVariableNode::EnableInteractWidgets::__anonb00259580702(FConstInputHandle InputHandle)
```

Лямбда AST · строки 1801–1807

```
1800 Захват лямбды — [bIsEnabled = &bEnabled]
1802 Если (InputHandle->IsConnectionUserModifiable())
1805   Обновляет *bIsEnabled операцией &= с !InputHandle->IsConnected()
```

<a id="sym-678097"></a>

## UMetasoundEditorGraphVariableNode::GetClassType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1815 · function

```
EMetasoundFrontendClassType UMetasoundEditorGraphVariableNode::GetClassType() const
```

AST · строки 1815–1818

```
1817 Возвращает ClassType
```

<a id="sym-678098"></a>

## UMetasoundEditorGraphVariableNode::GetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1820 · function

```
FGuid UMetasoundEditorGraphVariableNode::GetNodeID() const
```

AST · строки 1820–1823

```
1822 Возвращает NodeID
```

<a id="sym-678099"></a>

## UMetasoundEditorGraphVariableNode::GetCornerIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1825 · function

```
FName UMetasoundEditorGraphVariableNode::GetCornerIcon() const
```

AST · строки 1825–1833

```
1827 Если (ClassType == EMetasoundFrontendClassType::VariableDeferredAccessor)
1829   Возвращает TEXT("Graph.Latent.LatentIcon")
1832 Возвращает Super::GetCornerIcon()
```

<a id="sym-678100"></a>

## UMetasoundEditorGraphVariableNode::GetPinHoverText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1835 · function

```
void UMetasoundEditorGraphVariableNode::GetPinHoverText(const UEdGraphPin & Pin,FString & OutHoverText) const
```

AST · строки 1835–1849

```
1837 Объявляет — using namespace Metasound::Editor;
1838 Объявляет — using namespace Metasound::Frontend;
1840 Если (Variable)
1842   Записывает в OutHoverText значение Variable->GetBreadcrumb().Description.ToString()
1845 Если (OutHoverText.IsEmpty())
1847   Вызывает Super::GetPinHoverText(Pin, OutHoverText)
```

<a id="sym-678101"></a>

## UMetasoundEditorGraphVariableNode::PinDefaultValueChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1851 · function

```
void UMetasoundEditorGraphVariableNode::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 1851–1902

```
1853 Объявляет — using namespace Metasound::Editor;
1854 Объявляет — using namespace Metasound::Frontend;
1856 Если (Pin && Pin->Direction == EGPD_Input)
1858   Объявляет — UObject& MetaSound = GetMetasoundChecked();
1859   Вызывает MetaSound.Modify()
1861   Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(Pin);
1862   Если (InputHandle->IsValid())
1864     Объявляет — FMetasoundFrontendLiteral LiteralValue;
1865     Если (FGraphBuilder::GetPinLiteral(*Pin, LiteralValue))
1868       Объявляет — FConstNodeHandle MutatorNode = Variable->GetConstVariableHandle()->FindMutatorNode();
1869       Если (MutatorNode->IsValid())
1871         Если (MutatorNode->GetID() == NodeID)
1873           Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* Literal = Variable->GetLiteral();
1874           Если (ensure(Literal))
1877             Объявляет — bool bClampedFloatLiteral = false;
1878             Если (const UMetasoundEditorGraphMemberDefaultFloat* DefaultFloatLiteral = Cast<UMetasoundEditorGraphMemberDefaultFloat>(Literal))
1880               Записывает в bClampedFloatLiteral значение ClampFloatLiteral(DefaultFloatLiteral, LiteralValue)
1882             Вызывает Literal->SetFromLiteral(LiteralValue)
1884             Объявляет — constexpr bool bPostTransaction = false;
1885             Вызывает Variable->UpdateFrontendDefaultLiteral(bPostTransaction)
1887             Если (bClampedFloatLiteral)
1890               Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
1891               Если (FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound))
1893                 Вызывает MetaSoundAsset->GetModifyContext().AddNodeIDsModified({ NodeID })
```

<a id="sym-678102"></a>

## UMetasoundEditorGraphVariableNode::GetNodeTitleColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1904 · function

```
FLinearColor UMetasoundEditorGraphVariableNode::GetNodeTitleColor() const
```

AST · строки 1904–1912

```
1906 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1908   Возвращает EditorSettings->VariableNodeTitleColor
1911 Возвращает Super::GetNodeTitleColor()
```

<a id="sym-678103"></a>

## UMetasoundEditorGraphVariableNode::GetNodeTitleIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1914 · function

```
const FSlateBrush * UMetasoundEditorGraphVariableNode::GetNodeTitleIconBrush() const
```

AST · строки 1914–1917

```
1916 Возвращает FSlateIcon().GetIcon()
```

<a id="sym-678104"></a>

## UMetasoundEditorGraphVariableNode::SetNodeID

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNode.cpp, строка 1919 · function

```
void UMetasoundEditorGraphVariableNode::SetNodeID(FGuid InNodeID)
```

Выполняет присваивание NodeID из InNodeID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1919–1922

```
1921 Записывает в NodeID значение InNodeID
```

<a id="sym-678105"></a>

## FMetasoundGraphNodeFactory::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeFactory.h, строка 22 · function

```
TSharedPtr<SGraphNode> FMetasoundGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

AST · строки 22–54

```
24 Объявляет — using namespace Metasound::Editor;
25 Объявляет — using namespace Metasound::Frontend;
27 Если (InNode->IsA<UMetasoundEditorGraphNode>())
29   Если (const UMetasoundEditorGraphExternalNode* Node = Cast<UMetasoundEditorGraphExternalNode>(InNode))
31     Объявляет — FConstNodeHandle NodeHandle = Node->GetConstNodeHandle();
32     Объявляет — const FMetasoundFrontendClassName ClassName = NodeHandle->GetClassMetadata().GetClassName();
33     Если (ClassName == FRerouteNodeTemplate::ClassName)
35       Возвращает SNew(SMetaSoundGraphNodeKnot, InNode)
37     Иначе
37       Если (ClassName == FAudioAnalyzerNodeTemplate::ClassName)
39         Возвращает SNew(SMetaSoundSpectrumAnalyzerGraphNode, InNode)
42   Возвращает SNew(SMetaSoundGraphNode, InNode)
44 Иначе
44   Если (UMetasoundEditorGraphCommentNode* CommentNode = Cast<UMetasoundEditorGraphCommentNode>(InNode))
46     Объявляет — const UEdGraphSchema* EdGraphSchema = CommentNode->GetSchema();
47     Если (EdGraphSchema && EdGraphSchema->IsA(UMetasoundEditorGraphSchema::StaticClass()))
49       Возвращает SNew(SMetasoundGraphNodeComment, CommentNode)
53 Возвращает nullptr
```

<a id="sym-678106"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.cpp, строка 9 · function

```
FGraphNodeVisualizationRegistry & Metasound::Editor::FGraphNodeVisualizationRegistry::Get()
```

Границы Ctags · строки 9–12

```
11 Возвращает TLazySingleton<FGraphNodeVisualizationRegistry>::Get()
```

<a id="sym-678107"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::TearDown

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.cpp, строка 14 · function

```
void Metasound::Editor::FGraphNodeVisualizationRegistry::TearDown()
```

AST · строки 14–17

```
16 Вызывает TLazySingleton<FGraphNodeVisualizationRegistry>::TearDown()
```

<a id="sym-678108"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::RegisterVisualization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.cpp, строка 19 · function

```
void Metasound::Editor::FGraphNodeVisualizationRegistry::RegisterVisualization(FName Key,FOnCreateGraphNodeVisualizationWidget OnCreateGraphNodeVisualizationWidget)
```

Передаёт управление RegisteredVisualizationDelegates.Add с аргументами Key, OnCreateGraphNodeVisualizationWidget. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает RegisteredVisualizationDelegates.Add(Key, OnCreateGraphNodeVisualizationWidget)
```

<a id="sym-678109"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::CreateVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.cpp, строка 24 · function

```
TSharedPtr<SWidget> Metasound::Editor::FGraphNodeVisualizationRegistry::CreateVisualizationWidget(FName Key,const FCreateGraphNodeVisualizationWidgetParams & Params)
```

AST · строки 24–32

```
26 Если (const FOnCreateGraphNodeVisualizationWidget* VisualizationDelegate = RegisteredVisualizationDelegates.Find(Key))
28   Возвращает VisualizationDelegate->Execute(Params)
31 Возвращает nullptr
```

<a id="sym-678110"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.h, строка 15 · prototype

```
FGraphNodeVisualizationRegistry & Metasound::Editor::FGraphNodeVisualizationRegistry::Get()
```

[Разбор связанной реализации](symbols-0679.md#sym-678106)

<a id="sym-678111"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::TearDown

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.h, строка 16 · prototype

```
void Metasound::Editor::FGraphNodeVisualizationRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0679.md#sym-678107)

<a id="sym-678112"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::RegisterVisualization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.h, строка 19 · prototype

```
void Metasound::Editor::FGraphNodeVisualizationRegistry::RegisterVisualization(FName Key,FOnCreateGraphNodeVisualizationWidget OnCreateGraphNodeVisualizationWidget)
```

[Разбор связанной реализации](symbols-0679.md#sym-678108)

Комментарий исходника

```
For the given key, register a delegate that can be used for creating node visualization widgets.
```

<a id="sym-678113"></a>

## Metasound::Editor::FGraphNodeVisualizationRegistry::CreateVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.h, строка 22 · prototype

```
TSharedPtr<SWidget> Metasound::Editor::FGraphNodeVisualizationRegistry::CreateVisualizationWidget(FName Key,const FCreateGraphNodeVisualizationWidgetParams & Params)
```

[Разбор связанной реализации](symbols-0679.md#sym-678109)

Комментарий исходника

```
Creates a visualization widget if a delegate has been registered with the given key.
```

<a id="sym-678114"></a>

## Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.h, строка 33 · function

```
bool Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue(const UMetasoundEditorGraphNode & MetaSoundNode,FName PinName,T & OutValue)
```

AST · строки 33–109

```
35 Объявляет — UEdGraphPin* const* FoundNamedInputPin = MetaSoundNode.Pins.FindByPredicate([&PinName](const UEdGraphPin* InPin) { return (InPin->Direction == EGPD_Input && InPin->PinType.PinCategory != FMetaSoundGraphPanelPinFactory::PinCategoryAudio && InPin->PinName == PinName); });
40 Если (!FoundNamedInputPin)
42   Возвращает false
45 Объявляет — const UEdGraphPin* Pin = *FoundNamedInputPin;
46 Если (Pin->LinkedTo.IsEmpty())
48   Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
49   Если (FGraphBuilder::GetPinLiteral(*Pin, DefaultLiteral))
51     Если (DefaultLiteral.TryGet(OutValue))
53       Возвращает true
57 Иначе
60   Объявляет — const UEdGraphPin* SourcePin = Pin->LinkedTo.Last();
61   Вызывает ensure(SourcePin->Direction == EGPD_Output)
63   Объявляет — const UEdGraphPin* ReroutedOutputPin = FGraphBuilder::FindReroutedOutputPin(SourcePin);
65   Если (const UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(ReroutedOutputPin->GetOwningNode()))
67     Объявляет — TSharedPtr<FEditor> Editor = FGraphBuilder::GetEditorForNode(MetaSoundNode);
68     Если (Editor.IsValid())
70       Объявляет — const FGuid NodeID = Node->GetNodeID();
71       Объявляет — const FName OutputName = ReroutedOutputPin->GetFName();
72       Если (Editor->GetConnectionManager().GetValue(NodeID, OutputName, OutValue))
74         Возвращает true
78     Если (const UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(Node))
80       Если (const UMetasoundEditorGraphMember* Member = MemberNode->GetMember())
82         Если (Editor.IsValid())
85           Объявляет — const FGuid MemberID = Member->GetMemberID();
86           Объявляет — const FName MemberName = Member->GetMemberName();
87           Если (Editor->GetConnectionManager().GetValue(MemberID, MemberName, OutValue))
89             Возвращает true
93         Если (const UMetasoundEditorGraphMemberDefaultLiteral* MemberDefaultLiteral = Member->GetLiteral())
95           Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Member->GetFrontendBuilderChecked();
96           Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
97           Вызывает MemberDefaultLiteral->TryFindDefault(DefaultLiteral, &Builder.GetBuildPageID())
98           Если (DefaultLiteral.TryGet(OutValue))
100             Возвращает true
108 Возвращает false
```

<a id="sym-678115"></a>

## Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue::__anon7f7b292f0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphNodeVisualization.h, строка 36 · function

```
Metasound::Editor::FGraphNodeVisualizationUtils::TryGetPinValue::__anon7f7b292f0102(const UEdGraphPin* InPin)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&PinName]
37 Возвращает (InPin->Direction == EGPD_Input && InPin->PinType.PinCategory != FMetaSoundGraphPanelPinFactory::PinCategoryAudio && InPin->PinName == PinName)
```

<a id="sym-678116"></a>

## Metasound::Editor::GetContextGroupDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 66 · function

```
const FText & Metasound::Editor::GetContextGroupDisplayName(EPrimaryContextGroup InContextGroup)
```

Границы Ctags · строки 66–100

```
68 Выбор ветви — switch (InContextGroup)
70   Ветка EPrimaryContextGroup::Inputs
71     Возвращает NodeCategories::Inputs
73   Ветка EPrimaryContextGroup::Outputs
74     Возвращает NodeCategories::Outputs
76   Ветка EPrimaryContextGroup::Graphs
77     Возвращает NodeCategories::Graphs
79   Ветка EPrimaryContextGroup::Functions
80     Возвращает NodeCategories::Functions
82   Ветка EPrimaryContextGroup::Conversions
83     Возвращает NodeCategories::Conversions
85   Ветка EPrimaryContextGroup::Variables
86     Возвращает NodeCategories::Variables
88   Ветка EPrimaryContextGroup::Favorites
89     Возвращает NodeCategories::Favorites
91   Ветка EPrimaryContextGroup::Recents
92     Возвращает NodeCategories::Recents
94   Ветка EPrimaryContextGroup::Common
95   Ветка default
97     Возвращает FText::GetEmpty()
```

<a id="sym-678117"></a>

## Metasound::Editor::MakeVariableAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 103 · function

```
TSharedPtr<TAction> Metasound::Editor::MakeVariableAction(const FText & InCategory,int32 Grouping,const FText & InDisplayName,FGuid InVariableID,const FText & InToolTip)
```

AST · строки 103–112

```
105 Объявляет — TSharedPtr<TAction> NewAction = MakeShared<TAction>( InCategory, InDisplayName, InVariableID, InToolTip);
110 Записывает в NewAction->Grouping значение Grouping
111 Возвращает NewAction
```

<a id="sym-678118"></a>

## Metasound::Editor::SchemaPrivate::DataTypeSupportsAssetTypes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 152 · function

```
bool Metasound::Editor::SchemaPrivate::DataTypeSupportsAssetTypes(const Metasound::Frontend::FDataTypeRegistryInfo & InRegistryInfo,const TArray<FAssetData> & InAssets)
```

AST · строки 152–199

```
154 Объявляет — using namespace Metasound::Frontend;
156 Если (!InRegistryInfo.IsDataTypeProxyParsable())
158   Возвращает false
160 Объявляет — const IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
161 Объявляет — FDataTypeRegistryInfo TestDataType;
162 Объявляет — FName DataTypeName = InRegistryInfo.DataTypeName;
163 Если (InRegistryInfo.bIsArrayType)
165   Объявляет — FString DataTypeString = DataTypeName.ToString();
166   Если (DataTypeString.EndsWith(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER))
168     Вызывает DataTypeString.RemoveFromEnd(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER)
169     Записывает в DataTypeName значение FName(DataTypeString)
170     Если (!DataTypeRegistry.GetDataTypeInfo(DataTypeName, TestDataType))
172       Возвращает false
175   Иначе
177     Возвращает false
181 Иначе
181   Если (InAssets.Num() > 1)
183     Возвращает false
186 Объявляет — const bool bSuccess = Algo::AllOf(InAssets, [&DataTypeRegistry, &TestDataType, &DataTypeName](const FAssetData& Asset) { if (UClass* Class = Asset.GetClass()) { if (DataTypeRegistry.GetDataTypeInfo(Class, TestDataType)) { return TestDataType.DataTypeName == DataTypeName; } } return false; });
198 Возвращает bSuccess
```

<a id="sym-678119"></a>

## Metasound::Editor::SchemaPrivate::DataTypeSupportsAssetTypes::__anon9c1161a30102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 188 · function

```
Metasound::Editor::SchemaPrivate::DataTypeSupportsAssetTypes::__anon9c1161a30102(const FAssetData& Asset)
```

Лямбда AST · строки 188–197

```
187 Захват лямбды — [&DataTypeRegistry, &TestDataType, &DataTypeName]
189 Если (UClass* Class = Asset.GetClass())
191   Если (DataTypeRegistry.GetDataTypeInfo(Class, TestDataType))
193     Возвращает TestDataType.DataTypeName == DataTypeName
196 Возвращает false
```

<a id="sym-678120"></a>

## Metasound::Editor::SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 202 · function

```
bool Metasound::Editor::SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(UEdGraphNode & NewGraphNode,UEdGraphPin * FromPin)
```

AST · строки 202–252

```
204 Объявляет — using namespace Metasound::Frontend;
206 Если (!FromPin)
208   Возвращает false
211 Если (FromPin->Direction == EGPD_Input)
213   Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(FromPin);
214   Перебор — for (UEdGraphPin* Pin : NewGraphNode.Pins)
216     Если (Pin->Direction == EGPD_Output)
218       Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(Pin);
219       Если (OutputHandle->IsValid() && InputHandle->CanConnectTo(*OutputHandle).Connectable == FConnectability::EConnectable::Yes)
222         Если (ensure(FGraphBuilder::ConnectNodes(*FromPin, *Pin, true /* bConnectEdPins */)))
224           Возвращает true
231 Если (FromPin->Direction == EGPD_Output)
233   Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(FromPin);
234   Перебор — for (UEdGraphPin* Pin : NewGraphNode.Pins)
236     Если (Pin->Direction == EGPD_Input)
238       Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(Pin);
239       Если (InputHandle->IsValid() && InputHandle->CanConnectTo(*OutputHandle).Connectable == FConnectability::EConnectable::Yes)
242         Если (ensure(FGraphBuilder::ConnectNodes(*Pin, *FromPin, true /* bConnectEdPins */)))
244           Возвращает true
251 Возвращает false
```

<a id="sym-678121"></a>

## Metasound::Editor::SchemaPrivate::GetDataTypeActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 266 · function

```
void Metasound::Editor::SchemaPrivate::GetDataTypeActions(const FDataTypeActionQuery & InQuery)
```

AST · строки 266–314

```
268 Объявляет — using namespace Editor;
269 Объявляет — using namespace Frontend;
271 Объявляет — const UMetasoundEditorSettings* Settings = GetDefault<UMetasoundEditorSettings>();
273 Перебор — for (const FConstNodeHandle& NodeHandle : InQuery.NodeHandles)
275   Если (!InQuery.Filter || InQuery.Filter(NodeHandle))
277     Объявляет — constexpr bool bIncludeNamespace = true;
279     Объявляет — const FText& GroupName = GetContextGroupDisplayName(InQuery.ContextGroup);
280     Объявляет — const FText NodeDisplayName = FGraphBuilder::GetDisplayName(*NodeHandle, bIncludeNamespace);
281     Объявляет — const FText Tooltip = FText::Format(InQuery.TooltipFormat, NodeDisplayName);
282     Объявляет — const FText DisplayName = FText::Format(InQuery.DisplayNameFormat, NodeDisplayName);
283     Объявляет — TSharedPtr<TAction> NewNodeAction = MakeShared<TAction>(GroupName, DisplayName, NodeHandle->GetID(), Tooltip, InQuery.ContextGroup);
284     Вызывает InQuery.ActionMenuBuilder.AddAction(NewNodeAction)
287     Объявляет — const FString Key = NewNodeAction->GetUniqueStableFavoriteKey();
288     Объявляет — const int32 RecentIndex = Settings->FindRecentlyUsedMetaSoundsGraphAction(Key);
289     Если (RecentIndex != INDEX_NONE)
291       Объявляет — TSharedPtr<TAction> NewRecentAction = MakeShared<TAction>( NodeCategories::Recents, DisplayName, NodeHandle->GetID(), Tooltip, EPrimaryContextGroup::Recents);
297       Записывает в NewRecentAction->Grouping значение static_cast<int32>(EPrimaryContextGroup::Recents) + RecentIndex
298       Вызывает InQuery.ActionMenuBuilder.AddAction(NewRecentAction)
301     Если (Settings->IsFavoriteMetaSoundsGraphAction(Key))
303       Объявляет — TSharedPtr<TAction> NewFavAction = MakeShared<TAction>( FText::FormatOrdered(INVTEXT("{0}|{1}"), NodeCategories::Favorites, GroupName), DisplayName, NodeHandle->GetID(), Tooltip, EPrimaryContextGroup::Favorites);
309       Вызывает InQuery.ActionMenuBuilder.AddAction(NewFavAction)
```

<a id="sym-678122"></a>

## Metasound::Editor::SchemaPrivate::SelectNodeInEditor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 316 · function

```
void Metasound::Editor::SchemaPrivate::SelectNodeInEditor(UMetasoundEditorGraph & InMetaSoundGraph,UMetasoundEditorGraphNode & InNode)
```

AST · строки 316–323

```
318 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(InMetaSoundGraph);
319 Если (MetasoundEditor.IsValid())
321   Вызывает MetasoundEditor->ClearSelectionAndSelectNode(&InNode)
```

<a id="sym-678123"></a>

## Metasound::Editor::SchemaPrivate::SelectNodeInEditorForRename

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 325 · function

```
void Metasound::Editor::SchemaPrivate::SelectNodeInEditorForRename(UMetasoundEditorGraph & InMetaSoundGraph,UMetasoundEditorGraphNode & InNode)
```

AST · строки 325–333

```
327 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(InMetaSoundGraph);
328 Если (MetasoundEditor.IsValid())
330   Вызывает MetasoundEditor->ClearSelectionAndSelectNode(&InNode)
331   Вызывает MetasoundEditor->SetDelayedRename()
```

<a id="sym-678124"></a>

## Metasound::Editor::SchemaPrivate::PostAddNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 335 · function

```
void Metasound::Editor::SchemaPrivate::PostAddNode(UMetasoundEditorGraphNode * NewGraphNode,UObject & ParentMetasound,UMetasoundEditorGraph & MetaSoundGraph,const FVector2f & InLocation,bool bSelectNewNode=true)
```

AST · строки 335–355

```
337 Объявляет — using namespace Metasound::Frontend;
339 Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(InLocation))
340 Вызывает NewGraphNode->SyncLocationFromFrontendNode()
343 Объявляет — FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
344 Записывает в RegOptions.bIgnoreIfLiveAuditioning значение true
345 Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetasound, MoveTemp(RegOptions))
347 Если (bSelectNewNode)
349   Вызывает SchemaPrivate::SelectNodeInEditorForRename(MetaSoundGraph, *NewGraphNode)
351 Иначе
353   Вызывает SchemaPrivate::SelectNodeInEditor(MetaSoundGraph, *NewGraphNode)
```

<a id="sym-678125"></a>

## Metasound::Editor::SchemaPrivate::PromoteToVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 357 · function

```
UEdGraphNode * Metasound::Editor::SchemaPrivate::PromoteToVariable(const FName BaseName,UEdGraphPin & FromPin,const FName DataType,const FMetasoundFrontendClass & InVariableClass,const FVector2f & InLocation,bool bSelectNode)
```

AST · строки 357–427

```
359 Объявляет — using namespace Frontend;
361 Объявляет — UEdGraphNode* ConnectedNode = Cast<UEdGraphNode>(FromPin.GetOwningNode());
362 Если (!ensure(ConnectedNode))
364   Возвращает nullptr
367 Объявляет — const FMetasoundFrontendClassName& ClassName = InVariableClass.Metadata.GetClassName();
369 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(ConnectedNode->GetGraph());
370 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = MetaSoundGraph->GetBuilderChecked().GetBuilder();
371 Объявляет — const FName NodeName = DocBuilder.GenerateUniqueVariableName(BaseName.ToString());
373 Объявляет — const FScopedTransaction Transaction(FText::Format( LOCTEXT("PromoteNodeVertexToGraphVariableFormat", "Promote MetaSound Node {0} to {1}"), FText::FromName(NodeName), FText::FromName(ClassName.Namespace)));
378 Объявляет — UObject& ParentMetaSound = MetaSoundGraph->GetMetasoundChecked();
379 Вызывает ParentMetaSound.Modify()
380 Вызывает MetaSoundGraph->Modify()
383 Объявляет — FMetasoundFrontendLiteral DefaultValue;
384 Если (FromPin.Direction == EGPD_Input)
386   Вызывает FGraphBuilder::GetPinLiteral(FromPin, DefaultValue)
389 Объявляет — const FMetasoundFrontendVariable* FrontendVariable = DocBuilder.AddGraphVariable(NodeName, DataType);
390 Если (ensure(FrontendVariable))
392   Объявляет — UMetasoundEditorGraphVariable* Variable = MetaSoundGraph->FindOrAddVariable(FrontendVariable->Name);
393   Если (ensure(Variable))
395     Объявляет — const FMetasoundFrontendNode* NewVariableNode = DocBuilder.AddGraphVariableNode(FrontendVariable->Name, InVariableClass.Metadata.GetType());
396     Если (ensure(NewVariableNode))
398       Объявляет — UMetasoundEditorGraphVariableNode* NewGraphNode = FGraphBuilder::AddVariableNode(ParentMetaSound, NewVariableNode->GetID());
399       Если (ensure(NewGraphNode))
402         Если (FromPin.Direction == EGPD_Input)
404           Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteral = Variable->GetLiteral();
405           Если (ensure(DefaultLiteral))
407             Вызывает DefaultLiteral->SetFromLiteral(DefaultValue)
411           Объявляет — constexpr bool bPostTransaction = false;
412           Вызывает Variable->UpdateFrontendDefaultLiteral(bPostTransaction)
415         Объявляет — UEdGraphNode* EdGraphNode = CastChecked<UEdGraphNode>(NewGraphNode);
416         Если (ensure(SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*EdGraphNode, &FromPin)))
418           Вызывает SchemaPrivate::PostAddNode(NewGraphNode, ParentMetaSound, *MetaSoundGraph, InLocation, bSelectNode)
419           Возвращает EdGraphNode
426 Возвращает nullptr
```

<a id="sym-678126"></a>

## Metasound::Editor::SchemaPrivate::WillAddingVariableAccessorCauseLoop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 429 · function

```
bool Metasound::Editor::SchemaPrivate::WillAddingVariableAccessorCauseLoop(const Frontend::IVariableController & InVariable,const Frontend::IInputController & InInput)
```

AST · строки 429–451

```
431 Объявляет — using namespace Metasound::Frontend;
448 Объявляет — FConstNodeHandle MutatorNode = InVariable.FindMutatorNode();
449 Объявляет — FConstNodeHandle DestinationNode = InInput.GetOwningNode();
450 Возвращает FGraphLinter::IsReachableUpstream(*MutatorNode, *DestinationNode)
```

<a id="sym-678127"></a>

## Metasound::Editor::SchemaPrivate::WillAddingVariableMutatorCauseLoop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 453 · function

```
bool Metasound::Editor::SchemaPrivate::WillAddingVariableMutatorCauseLoop(const Frontend::IVariableController & InVariable,const Frontend::IOutputController & InOutput)
```

AST · строки 453–481

```
455 Объявляет — using namespace Metasound::Frontend;
472 Объявляет — TArray<FConstNodeHandle> AccessorNodes = InVariable.FindAccessorNodes();
473 Объявляет — FConstNodeHandle SourceNode = InOutput.GetOwningNode();
475 Объявляет — auto IsSourceNodeReachableDownstream = [&SourceNode](const FConstNodeHandle& AccessorNode) { return FGraphLinter::IsReachableDownstream(*AccessorNode, *SourceNode); };
480 Возвращает Algo::AnyOf(AccessorNodes, IsSourceNodeReachableDownstream)
```

<a id="sym-678128"></a>

## Metasound::Editor::SchemaPrivate::WillAddingVariableMutatorCauseLoop::__anon9c1161a30202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 476 · function

```
Metasound::Editor::SchemaPrivate::WillAddingVariableMutatorCauseLoop::__anon9c1161a30202(const FConstNodeHandle& AccessorNode)
```

Лямбда AST · строки 476–478

```
475 Захват лямбды — [&SourceNode]
477 Возвращает FGraphLinter::IsReachableDownstream(*AccessorNode, *SourceNode)
```

<a id="sym-678129"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::FSchemaQueryResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 486 · function

```
Metasound::Editor::SchemaPrivate::FSchemaQueryResult::FSchemaQueryResult(const Engine::FMetaSoundAssetManager & AssetManager,Frontend::FMetaSoundClassInfo InClassInfo)
```

AST · строки 486–497

```
487 Инициализирует — : ClassInfo(MoveTemp(InClassInfo))
489 Если (FMetaSoundAssetKey::IsValidType(ClassInfo.ClassType))
491   Записывает в bIsNative значение !AssetManager.ContainsKey(FMetaSoundAssetKey(ClassInfo.ToRegistryKey()))
493 Иначе
495   Записывает в bIsNative значение false
```

<a id="sym-678130"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::~FSchemaQueryResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 499 · prototype

```
Metasound::Editor::SchemaPrivate::FSchemaQueryResult::~FSchemaQueryResult()
```

Явное объявление · строки 499–499

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678131"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GenerateClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 501 · function

```
FMetasoundFrontendClassMetadata Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GenerateClassMetadata() const
```

AST · строки 501–523

```
503 Объявляет — using namespace Frontend;
506 Если (!bIsNative)
508   Объявляет — const FMetaSoundAssetKey AssetKey = ClassInfo.ToRegistryKey();
509   Если (FMetasoundAssetBase* Asset = IMetaSoundAssetManager::GetChecked().TryLoadAssetFromKey(AssetKey))
511     Объявляет — FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
512     Записывает в RegOptions.bForceReregister значение false
513     Объявляет — UObject* MetaSoundObject = Asset->GetOwningAsset();
514     Вызывает check(MetaSoundObject)
515     Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSoundObject)
519 Объявляет — FMetasoundFrontendClass RegisteredClass;
520 Объявляет — const bool bFoundClass = Frontend::INodeClassRegistry::GetChecked().FindFrontendClassFromRegistered(ClassInfo.ToRegistryKey(), RegisteredClass);
521 Вызывает ensure(bFoundClass)
522 Возвращает RegisteredClass.Metadata
```

<a id="sym-678132"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectInputOfTypeAndAccess

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 525 · function

```
bool Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectInputOfTypeAndAccess(FName InputTypeName,EMetasoundFrontendVertexAccessType InputAccessType) const
```

AST · строки 525–532

```
527 Объявляет — const bool bCanConnect = Algo::AnyOf(ClassInfo.InterfaceInfo.Outputs, [&InputTypeName, &InputAccessType](const FMetaSoundClassVertexInfo& Output) { return IsCastable(InputTypeName,Output.TypeName) && FMetasoundFrontendClassVertex::CanConnectVertexAccessTypes(Output.AccessType, InputAccessType); });
531 Возвращает bCanConnect
```

<a id="sym-678133"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectInputOfTypeAndAccess::__anon9c1161a30302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 528 · function

```
Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectInputOfTypeAndAccess::__anon9c1161a30302(const FMetaSoundClassVertexInfo& Output)
```

Лямбда AST · строки 528–530

```
527 Захват лямбды — [&InputTypeName, &InputAccessType]
529 Возвращает IsCastable(InputTypeName,Output.TypeName) && FMetasoundFrontendClassVertex::CanConnectVertexAccessTypes(Output.AccessType, InputAccessType)
```

<a id="sym-678134"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectOutputOfTypeAndAccess

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 534 · function

```
bool Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectOutputOfTypeAndAccess(FName OutputTypeName,EMetasoundFrontendVertexAccessType OutputAccessType) const
```

AST · строки 534–541

```
536 Объявляет — const bool bCanConnect = Algo::AnyOf(ClassInfo.InterfaceInfo.Inputs, [&OutputTypeName, &OutputAccessType](const FMetaSoundClassVertexInfo& Input) { return IsCastable(OutputTypeName, Input.TypeName) && FMetasoundFrontendClassVertex::CanConnectVertexAccessTypes(OutputAccessType, Input.AccessType); });
540 Возвращает bCanConnect
```

<a id="sym-678135"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectOutputOfTypeAndAccess::__anon9c1161a30402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 537 · function

```
Metasound::Editor::SchemaPrivate::FSchemaQueryResult::CanConnectOutputOfTypeAndAccess::__anon9c1161a30402(const FMetaSoundClassVertexInfo& Input)
```

Лямбда AST · строки 537–539

```
536 Захват лямбды — [&OutputTypeName, &OutputAccessType]
538 Возвращает IsCastable(OutputTypeName, Input.TypeName) && FMetasoundFrontendClassVertex::CanConnectVertexAccessTypes(OutputAccessType, Input.AccessType)
```

<a id="sym-678136"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetAccessFlags

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 543 · function

```
EMetasoundFrontendClassAccessFlags Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetAccessFlags() const
```

AST · строки 543–546

```
545 Возвращает ClassInfo.AccessFlags
```

<a id="sym-678137"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetAssetKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 548 · function

```
FMetaSoundAssetKey Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetAssetKey() const
```

AST · строки 548–551

```
550 Возвращает FMetaSoundAssetKey(ClassInfo.ToRegistryKey())
```

<a id="sym-678138"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetCategoryHierarchy

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 553 · function

```
const TArray<FText> & Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetCategoryHierarchy() const
```

Границы Ctags · строки 553–556

```
555 Возвращает ClassInfo.InterfaceInfo.SearchInfo.Hierarchy
```

<a id="sym-678139"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 558 · function

```
FText Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetDisplayName() const
```

AST · строки 558–595

```
560 Объявляет — using namespace Frontend;
562 Объявляет — FText DisplayName;
563 Объявляет — auto GetAssetDisplayNameFromMetadata = [&DisplayName](const FMetaSoundClassInfo& ClassInfo) { DisplayName = ClassInfo.InterfaceInfo.SearchInfo.ClassDisplayName; if (DisplayName.IsEmptyOrWhitespace()) { if (FMetaSoundAssetKey::IsValidType(ClassInfo.ClassType)) { const FTopLevelAssetPath Path = IMetaSoundAssetManager::GetChecked().FindAssetPath(FMetaSoundAssetKey(ClassInfo.ToRegistryKey())); if (Path.IsValid()) { DisplayName = FText::FromName(Path.GetAssetName()); } } } };
580 Вызывает GetAssetDisplayNameFromMetadata(ClassInfo)
585 Если (DisplayName.IsEmptyOrWhitespace())
587   Объявляет — FMetaSoundClassInfo HighestVersionInfo;
588   Если (ISearchEngine::Get().FindClassWithHighestVersion(ClassInfo.ClassName, HighestVersionInfo))
590     Вызывает GetAssetDisplayNameFromMetadata(HighestVersionInfo)
594 Возвращает DisplayName
```

<a id="sym-678140"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetDisplayName::__anon9c1161a30502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 564 · function

```
Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetDisplayName::__anon9c1161a30502(const FMetaSoundClassInfo& ClassInfo)
```

Лямбда AST · строки 564–577

```
563 Захват лямбды — [&DisplayName]
565 Записывает в DisplayName значение ClassInfo.InterfaceInfo.SearchInfo.ClassDisplayName
566 Если (DisplayName.IsEmptyOrWhitespace())
568   Если (FMetaSoundAssetKey::IsValidType(ClassInfo.ClassType))
570     Объявляет — const FTopLevelAssetPath Path = IMetaSoundAssetManager::GetChecked().FindAssetPath(FMetaSoundAssetKey(ClassInfo.ToRegistryKey()));
571     Если (Path.IsValid())
573       Записывает в DisplayName значение FText::FromName(Path.GetAssetName())
```

<a id="sym-678141"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetKeywords

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 597 · function

```
const TArray<FText> & Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetKeywords() const
```

Границы Ctags · строки 597–600

```
599 Возвращает ClassInfo.InterfaceInfo.SearchInfo.Keywords
```

<a id="sym-678142"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 602 · function

```
FText Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetTooltip() const
```

AST · строки 602–614

```
604 Объявляет — const FText& ClassDescription = ClassInfo.InterfaceInfo.SearchInfo.ClassDescription;
605 Ветка препроцессора — #if 0
607   Объявляет — const FString& Author = ClassInfo.InterfaceInfo.SearchInfo.Author;
608   Возвращает !Author.IsEmpty() ? FText::Format(ClassDescriptionAndAuthorFormat, ClassDescription, FText::FromString(Author)) : ClassDescription
611   Ветка препроцессора — #else
612     Возвращает ClassDescription
```

<a id="sym-678143"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetRegistryClassType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 616 · function

```
EMetasoundFrontendClassType Metasound::Editor::SchemaPrivate::FSchemaQueryResult::GetRegistryClassType() const
```

AST · строки 616–619

```
618 Возвращает ClassInfo.ClassType
```

<a id="sym-678144"></a>

## Metasound::Editor::SchemaPrivate::FSchemaQueryResult::IsNative

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 621 · function

```
bool Metasound::Editor::SchemaPrivate::FSchemaQueryResult::IsNative() const
```

AST · строки 621–624

```
623 Возвращает bIsNative
```

<a id="sym-678145"></a>

## Metasound::Editor::SchemaUtils::PromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 634 · function

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToInput(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode,TOptional<FMetasoundFrontendLiteral> InLiteral)
```

AST · строки 634–742

```
636 Объявляет — using namespace Metasound::Editor;
637 Объявляет — using namespace Metasound::Frontend;
639 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
640 Объявляет — UObject& ParentMetasound = MetasoundGraph->GetMetasoundChecked();
641 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetasound);
642 Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(Builder, FromPin);
643 Если (!ensure(InputVertexHandle.IsSet()))
645   Возвращает nullptr
648 Объявляет — const FMetasoundFrontendVertex* InputVertex = Builder.FindNodeInput(InputVertexHandle.NodeID, InputVertexHandle.VertexID);
649 Если (!ensure(InputVertex))
651   Возвращает nullptr
654 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteNodeInputToGraphInput", "Promote MetaSound Node Input to Graph Input"));
655 Вызывает ParentMetasound.Modify()
656 Вызывает MetasoundGraph->Modify()
660 Объявляет — auto InitDefaultLiterals = [](FMetasoundFrontendLiteral NewLiteral) { TArray<FMetasoundFrontendClassInputDefault> InitValues; InitValues.Add_GetRef(Metasound::Frontend::DefaultPageID).Literal = NewLiteral; return InitValues; };
667 Объявляет — TArray<FMetasoundFrontendClassInputDefault> DefaultLiterals;
668 Если (InLiteral.IsSet())
670   Записывает в DefaultLiterals значение InitDefaultLiterals(*InLiteral)
672 Иначе
672   Если (const FMetasoundFrontendVertexLiteral* VertexLiteral = Builder.FindNodeInputDefault(InputVertexHandle.NodeID, InputVertexHandle.VertexID))
677     Записывает в DefaultLiterals значение InitDefaultLiterals(VertexLiteral->Value)
679   Иначе
679     Если (const TArray<FMetasoundFrontendClassInputDefault>* ClassDefaults = Builder.FindNodeClassInputDefaults(InputVertexHandle.NodeID, InputVertex->Name))
681       Если (!ensure(!ClassDefaults->IsEmpty()))
683         Возвращает nullptr
686       Записывает в DefaultLiterals значение *ClassDefaults
687       Объявляет — const FMetasoundFrontendClassInputDefault* DefaultPageValueLiteral = DefaultLiterals.FindByPredicate([](const FMetasoundFrontendClassInputDefault& InputDefault) { return InputDefault.PageID == Metasound::Frontend::DefaultPageID; });
693       Если (!ensure(DefaultPageValueLiteral))
695         Записывает в DefaultLiterals.Add_GetRef(Metasound::Frontend::DefaultPageID).Literal значение ClassDefaults->Last().Literal
698     Иначе
700       Объявляет — FMetasoundFrontendLiteral DefaultValue;
701       Вызывает DefaultValue.SetFromLiteral(IDataTypeRegistry::Get().CreateDefaultLiteral(InputVertex->TypeName))
702       Записывает в DefaultLiterals значение InitDefaultLiterals(MoveTemp(DefaultValue))
705 Объявляет — const FCreateNodeVertexParams VertexParams = { InputVertex->TypeName, Builder.GetNodeInputAccessType(InputVertexHandle.NodeID, InputVertex->VertexID) };
711 Объявляет — const FMetasoundFrontendNode* NewNode = nullptr;
714 Объявляет — FName NewName;
716 Объявляет — FMetasoundFrontendClassInput ClassInput = FGraphBuilder::CreateUniqueClassInput(ParentMetasound, VertexParams, DefaultLiterals, &InputVertex->Name);
717 Записывает в NewName значение ClassInput.Name
718 Записывает в NewNode значение Builder.AddGraphInput(MoveTemp(ClassInput))
721 Если (ensure(NewNode))
723   Объявляет — UMetasoundEditorGraphInput* Input = MetasoundGraph->FindOrAddInput(NewNode->GetID());
724   Если (ensure(Input))
726     Если (const FMetasoundFrontendNode* NewTemplateNode = FInputNodeTemplate::CreateNode(Builder, NewName))
728       Если (UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddInputNode(ParentMetasound, NewTemplateNode->GetID()))
730         Объявляет — UEdGraphNode* EdGraphNode = CastChecked<UEdGraphNode>(NewGraphNode);
731         Если (ensure(SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*EdGraphNode, FromPin)))
733           Вызывает SchemaPrivate::PostAddNode(NewGraphNode, ParentMetasound, *MetasoundGraph, InLocation, bSelectNewNode)
734           Возвращает EdGraphNode
741 Возвращает nullptr
```

<a id="sym-678146"></a>

## Metasound::Editor::SchemaUtils::PromoteToInput::__anon9c1161a30602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 661 · function

```
Metasound::Editor::SchemaUtils::PromoteToInput::__anon9c1161a30602(FMetasoundFrontendLiteral NewLiteral)
```

Лямбда AST · строки 661–665

```
660 Захват лямбды — []
662 Объявляет — TArray<FMetasoundFrontendClassInputDefault> InitValues;
663 Записывает в InitValues.Add_GetRef(Metasound::Frontend::DefaultPageID).Literal значение NewLiteral
664 Возвращает InitValues
```

<a id="sym-678147"></a>

## Metasound::Editor::SchemaUtils::PromoteToInput::__anon9c1161a30702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 688 · function

```
Metasound::Editor::SchemaUtils::PromoteToInput::__anon9c1161a30702(const FMetasoundFrontendClassInputDefault& InputDefault)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — []
689 Возвращает InputDefault.PageID == Metasound::Frontend::DefaultPageID
```

<a id="sym-678148"></a>

## Metasound::Editor::SchemaUtils::PromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 744 · function

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToOutput(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

AST · строки 744–795

```
746 Объявляет — using namespace Metasound::Editor;
747 Объявляет — using namespace Metasound::Frontend;
749 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
750 Объявляет — UObject& ParentMetasound = MetasoundGraph->GetMetasoundChecked();
751 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetasound);
752 Объявляет — FMetasoundFrontendVertexHandle OutputVertexHandle = FGraphBuilder::GetPinVertexHandle(Builder, FromPin);
753 Если (!ensure(OutputVertexHandle.IsSet()))
755   Возвращает nullptr
758 Объявляет — const FMetasoundFrontendVertex* OutputVertex = Builder.FindNodeOutput(OutputVertexHandle.NodeID, OutputVertexHandle.VertexID);
758 Операция — ;
759 Если (!ensure(OutputVertex))
761   Возвращает nullptr
764 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteNodeOutputToGraphOutput", "Promote MetaSound Node Output to Graph Output"));
765 Вызывает ParentMetasound.Modify()
766 Вызывает MetasoundGraph->Modify()
768 Объявляет — const FCreateNodeVertexParams VertexParams = { OutputVertex->TypeName, Builder.GetNodeOutputAccessType(OutputVertexHandle.NodeID, OutputVertex->VertexID) };
773 Объявляет — const FMetasoundFrontendClassOutput ClassOutput = FGraphBuilder::CreateUniqueClassOutput(ParentMetasound, VertexParams, &OutputVertex->Name);
774 Объявляет — const FMetasoundFrontendNode* OutputNode = Builder.AddGraphOutput(ClassOutput);
775 Если (ensure(OutputNode))
777   Объявляет — const FGuid OutputNodeID = OutputNode->GetID();
778   Объявляет — UMetasoundEditorGraphOutput* Output = MetasoundGraph->FindOrAddOutput(OutputNodeID);
779   Если (ensure(Output))
781     Если (UMetasoundEditorGraphOutputNode* NewGraphNode = FGraphBuilder::AddOutputNode(ParentMetasound, OutputNodeID))
783       Объявляет — UEdGraphNode* EdGraphNode = CastChecked<UEdGraphNode>(NewGraphNode);
784       Если (ensure(SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*EdGraphNode, FromPin)))
786         Вызывает SchemaPrivate::PostAddNode(NewGraphNode, ParentMetasound, *MetasoundGraph, InLocation, bSelectNewNode)
788         Возвращает EdGraphNode
794 Возвращает nullptr
```

<a id="sym-678149"></a>

## Metasound::Editor::SchemaUtils::PromoteToVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 797 · function

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToVariable(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

AST · строки 797–818

```
799 Объявляет — using namespace Metasound;
800 Объявляет — using namespace Metasound::Editor;
801 Объявляет — using namespace Metasound::Frontend;
803 Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(FromPin);
804 Если (!ensure(InputHandle->IsValid()))
806   Возвращает nullptr
809 Объявляет — const FName NodeName = InputHandle->GetName();
810 Объявляет — const FName DataType = InputHandle->GetDataType();
811 Объявляет — FMetasoundFrontendClass VariableClass;
812 Если (ensure(IDataTypeRegistry::Get().GetFrontendVariableAccessorClass(DataType, VariableClass)))
814   Возвращает SchemaPrivate::PromoteToVariable(NodeName, *FromPin, DataType, VariableClass, InLocation, bSelectNewNode)
817 Возвращает nullptr
```

<a id="sym-678150"></a>

## Metasound::Editor::SchemaUtils::PromoteToDeferredVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 820 · function

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToDeferredVariable(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

AST · строки 820–841

```
822 Объявляет — using namespace Metasound;
823 Объявляет — using namespace Metasound::Editor;
824 Объявляет — using namespace Metasound::Frontend;
826 Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(FromPin);
827 Если (!ensure(InputHandle->IsValid()))
829   Возвращает nullptr
832 Объявляет — const FName NodeName = InputHandle->GetName();
833 Объявляет — const FName DataType = InputHandle->GetDataType();
834 Объявляет — FMetasoundFrontendClass VariableClass;
835 Если (ensure(IDataTypeRegistry::Get().GetFrontendVariableDeferredAccessorClass(DataType, VariableClass)))
837   Возвращает SchemaPrivate::PromoteToVariable(NodeName, *FromPin, DataType, VariableClass, InLocation, bSelectNewNode)
840 Возвращает nullptr
```

<a id="sym-678151"></a>

## Metasound::Editor::SchemaUtils::PromoteToMutatorVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 843 · function

```
UEdGraphNode * Metasound::Editor::SchemaUtils::PromoteToMutatorVariable(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

AST · строки 843–864

```
845 Объявляет — using namespace Metasound;
846 Объявляет — using namespace Metasound::Editor;
847 Объявляет — using namespace Metasound::Frontend;
849 Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(FromPin);
850 Если (!ensure(OutputHandle->IsValid()))
852   Возвращает nullptr
855 Объявляет — const FName NodeName = OutputHandle->GetName();
856 Объявляет — const FName DataType = OutputHandle->GetDataType();
857 Объявляет — FMetasoundFrontendClass VariableClass;
858 Если (ensure(IDataTypeRegistry::Get().GetFrontendVariableMutatorClass(DataType, VariableClass)))
860   Возвращает SchemaPrivate::PromoteToVariable(NodeName, *FromPin, DataType, VariableClass, InLocation, bSelectNewNode)
863 Возвращает nullptr
```

<a id="sym-678152"></a>

## Metasound::Editor::SchemaUtils::AddNewGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 866 · function

```
UEdGraphNode * Metasound::Editor::SchemaUtils::AddNewGraphInput(FName DataType,FMetasoundFrontendLiteral DefaultLiteral,UEdGraph * ParentGraph,const UE::Slate::FDeprecateVector2DParameter & InLocation,bool bSelectNewNode)
```

AST · строки 866–926

```
868 Объявляет — using namespace Metasound::Editor;
869 Объявляет — using namespace Metasound::Frontend;
870 Объявляет — using namespace Metasound::Engine;
872 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
873 Объявляет — UObject& ParentMetasound = MetasoundGraph->GetMetasoundChecked();
875 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewGraphInputNode", "Add New MetaSound Graph Input"));
876 Вызывает ParentMetasound.Modify()
877 Вызывает ParentGraph->Modify()
879 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetasound);
881 Объявляет — const FCreateNodeVertexParams VertexParams = { DataType, EMetasoundFrontendVertexAccessType::Reference };
887 Объявляет — const FMetasoundFrontendNode* NewNode = nullptr;
889 Объявляет — TArray<FMetasoundFrontendClassInputDefault> DefaultLiterals;
890 Объявляет — const FGuid PageID = Builder.GetBuildPageID();
892 Если (PageID != DefaultPageID)
894   Объявляет — FMetasoundFrontendLiteral DefaultPageLiteral;
895   Вызывает DefaultPageLiteral.SetType(DefaultLiteral.GetType())
896   Вызывает DefaultLiterals.Emplace(DefaultPageID, MoveTemp(DefaultPageLiteral))
898 Вызывает DefaultLiterals.Emplace(PageID, DefaultLiteral)
902 Объявляет — FName NewName = TEXT("Input");
904 Объявляет — FMetasoundFrontendClassInput ClassInput = FGraphBuilder::CreateUniqueClassInput(ParentMetasound, VertexParams, DefaultLiterals, &NewName);
905 Записывает в NewName значение ClassInput.Name
906 Записывает в NewNode значение Builder.AddGraphInput(MoveTemp(ClassInput))
909 Если (ensure(NewNode))
911   Объявляет — UMetasoundEditorGraphInput* Input = MetasoundGraph->FindOrAddInput(NewNode->GetID());
912   Если (ensure(Input))
914     Если (const FMetasoundFrontendNode* NewTemplateNode = FInputNodeTemplate::CreateNode(Builder, NewName))
916       Если (UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddInputNode(ParentMetasound, NewTemplateNode->GetID()))
918         Объявляет — UEdGraphNode* EdGraphNode = CastChecked<UEdGraphNode>(NewGraphNode);
919         Вызывает SchemaPrivate::PostAddNode(NewGraphNode, ParentMetasound, *MetasoundGraph, InLocation, bSelectNewNode)
920         Возвращает EdGraphNode
925 Возвращает nullptr
```

<a id="sym-678153"></a>

## FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 930 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NodeWithMultipleOutputs::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 930–962

```
932 Объявляет — using namespace Metasound::Editor;
934 Объявляет — UEdGraphNode* ResultNode = nullptr;
936 Если (FromPins.Num() > 0)
938   Записывает в ResultNode значение PerformAction(ParentGraph, FromPins[0], Location, bSelectNewNode)
940   Если (ResultNode)
943     Цикл — for (int32 Index = 1; Index < FromPins.Num(); ++Index)
945       Вызывает ResultNode->AutowireNewNode(FromPins[Index])
949 Иначе
951   Записывает в ResultNode значение PerformAction(ParentGraph, nullptr, Location, bSelectNewNode)
954 Обновляет bSelectNewNode операцией &= с ResultNode != nullptr
955 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*ParentGraph);
956 Если (MetasoundEditor.IsValid() && bSelectNewNode)
958   Вызывает MetasoundEditor->ClearSelectionAndSelectNode(ResultNode)
961 Возвращает ResultNode
```

<a id="sym-678154"></a>

## FMetasoundGraphSchemaAction_NewNode::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 964 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewNode::GetIconBrush() const
```

AST · строки 964–1000

```
966 Объявляет — using namespace Metasound::Frontend;
968 Если (QueryResult.IsValid() && QueryResult->IsNative())
970   Объявляет — const FMetaSoundAssetKey AssetKey = QueryResult->GetAssetKey();
972   Объявляет — FMetasoundFrontendClass FrontendClass;
973   Вызывает INodeClassRegistry::GetChecked().FindFrontendClassFromRegistered(AssetKey, FrontendClass)
974   Объявляет — const FMetasoundFrontendClassStyleDisplay& StyleDisplay = FrontendClass.Style.Display;
976   Объявляет — FSlateIcon NativeIcon = FSlateIcon("MetaSoundStyle", "MetasoundEditor.Metasound.Node.Icon");
977   Если (!StyleDisplay.StyleSet.IsNone() && !StyleDisplay.Icon.IsNone())
979     Записывает в NativeIcon значение FSlateIcon(StyleDisplay.StyleSet, StyleDisplay.Icon)
982   Возвращает NativeIcon.GetIcon()
985 Если (QueryResult.IsValid() && QueryResult.Get())
987   Объявляет — const FMetaSoundAssetKey AssetKey = QueryResult.Get()->GetAssetKey();
988   Если (const TScriptInterface<IMetaSoundDocumentInterface> MetaSoundDoc = IMetaSoundAssetManager::GetChecked().FindAssetAsDocumentInterface(AssetKey))
990     Объявляет — const UClass& Class = MetaSoundDoc->GetBaseMetaSoundUClass();
991     Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(&Class))
993       Объявляет — const FAssetData AssetData(MetaSoundDoc.GetObject());
994       Возвращает AssetDefinition->GetIconBrush(AssetData, AssetData.AssetClassPath.GetAssetName())
999 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Graph")
```

<a id="sym-678155"></a>

## FMetasoundGraphSchemaAction_NewNode::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1002 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewNode::GetIconColor() const
```

Границы Ctags · строки 1002–1048

```
1004 Объявляет — using namespace Metasound::Frontend;
1006 Если (QueryResult.IsValid() && QueryResult->IsNative())
1008   Объявляет — const FMetaSoundAssetKey AssetKey = QueryResult->GetAssetKey();
1010   Объявляет — FMetasoundFrontendClass FrontendClass;
1011   Вызывает INodeClassRegistry::GetChecked().FindFrontendClassFromRegistered(AssetKey, FrontendClass)
1012   Объявляет — const FMetasoundFrontendClassStyleDisplay& StyleDisplay = FrontendClass.Style.Display;
1013   Если (!StyleDisplay.StyleSet.IsNone() && !StyleDisplay.Color.IsNone())
1015     Если (const ISlateStyle* Style = FSlateStyleRegistry::FindSlateStyle(StyleDisplay.StyleSet))
1017       Объявляет — static FLinearColor IconColor;
1018       Записывает в IconColor значение Style->GetSlateColor(StyleDisplay.Color, nullptr, FLinearColor::Transparent).GetSpecifiedColor()
1019       Возвращает IconColor
1024 Если (QueryResult.IsValid() && QueryResult.Get())
1026   Объявляет — const FMetaSoundAssetKey AssetKey = QueryResult.Get()->GetAssetKey();
1027   Если (const TScriptInterface<IMetaSoundDocumentInterface> MetaSoundDoc = IMetaSoundAssetManager::GetChecked().FindAssetAsDocumentInterface(AssetKey))
1029     Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
1031       Объявляет — const FAssetData AssetData(MetaSoundDoc.GetObject());
1032       Объявляет — FName AssetClassName = AssetData.AssetClassPath.GetAssetName();
1033       Объявляет — FName ColorName(*(AssetClassName.ToString() + TEXT(".Color")));
1034       Возвращает MetasoundStyle->GetColor(ColorName)
1039 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1041   Если (QueryResult.IsValid())
1043     Возвращает EditorSettings->NativeNodeTitleColor
1047 Возвращает Super::GetIconColor()
```

<a id="sym-678156"></a>

## FMetasoundGraphSchemaAction_NewNode::GetUniqueStableFavoriteKey

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1050 · function

```
FString FMetasoundGraphSchemaAction_NewNode::GetUniqueStableFavoriteKey() const
```

AST · строки 1050–1053

```
1052 Возвращает QueryResult->GetAssetKey().ClassName.ToString()
```

<a id="sym-678157"></a>

## FMetasoundGraphSchemaAction_NewNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1055 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1055–1186

```
1057 Объявляет — using namespace Metasound::Editor;
1058 Объявляет — using namespace Metasound::Engine;
1059 Объявляет — using namespace Metasound::Frontend;
1061 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewNode", "Add New MetaSound Node"));
1062 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1063 Объявляет — UObject& ParentMetasound = MetaSoundGraph->GetMetasoundChecked();
1064 Вызывает ParentMetasound.Modify()
1065 Вызывает ParentGraph->Modify()
1067 Объявляет — FMetasoundFrontendClassMetadata Metadata = QueryResult->GenerateClassMetadata();
1068 Если (UMetasoundEditorGraphExternalNode* NewGraphNode = FGraphBuilder::AddExternalNode(ParentMetasound, Metadata, bSelectNewNode))
1070   Вызывает NewGraphNode->Modify()
1071   Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(Location))
1072   Вызывает NewGraphNode->SyncLocationFromFrontendNode()
1073   Вызывает SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*NewGraphNode, FromPin)
1074   Вызывает SchemaPrivate::SelectNodeInEditorForRename(*MetaSoundGraph, *NewGraphNode)
1076   Если (DroppedObjectsInfo.IsSet())
1078     Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(ParentMetasound);
1079     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetBuilder();
1083     Объявляет — auto FindFirstVertexMatchingType = [&DocBuilder](FGuid NodeID, FName TypeName, bool bFindInput /*If false, find output*/) { const TArray<const FMetasoundFrontendVertex*> Vertices = bFindInput ? DocBuilder.FindUserModifiableNodeInputs(NodeID) : DocBuilder.FindUserModifiableNodeOutputs(NodeID); const FMetasoundFrontendVertex* const* Vertex = Vertices.FindByPredicate([&TypeName](const FMetasoundFrontendVertex* Vertex) { return Vertex->TypeName == TypeName; }); return (Vertex && *Vertex) ? *Vertex : nullptr; };
1094     Объявляет — const FMetasoundFrontendVertex* FirstMatchingVertex = FindFirstVertexMatchingType(NewGraphNode->GetNodeID(), DroppedObjectsInfo->TypeName, /*bFindInput*/true);
1095     Если (!ensure(FirstMatchingVertex))
1097       Вызывает UE_LOGF(LogMetasoundEditor, Warning, "Failed to find matching vertex on node %ls with type %ls when setting dropped objects.", *NewGraphNode->GetDisplayName().ToString(), *DroppedObjectsInfo->TypeName.ToString())
1098       Возвращает NewGraphNode
1102     Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1103     Если (DroppedObjectsInfo->DroppedObjects.Num() == 1)
1106       Вызывает DefaultLiteral.Set(DroppedObjectsInfo->DroppedObjects[0])
1108     Иначе
1111       Вызывает DefaultLiteral.Set(DroppedObjectsInfo->DroppedObjects)
1117     Если (DroppedObjectsInfo->DroppedObjects.Num() == 1 && DroppedObjectsInfo->ModifierKeys.IsShiftDown())
1119       Если (FirstMatchingVertex)
1121         Вызывает DocBuilder.SetNodeInputDefault(NewGraphNode->GetNodeID(), FirstMatchingVertex->VertexID, DefaultLiteral)
1125     Иначе
1128       Объявляет — TArray<FMetasoundFrontendClassInputDefault> DefaultLiterals;
1129       Объявляет — const FGuid PageID = DocBuilder.GetBuildPageID();
1131       Если (PageID != DefaultPageID)
1133         Объявляет — FMetasoundFrontendLiteral DefaultPageLiteral;
1134         Вызывает DefaultPageLiteral.SetType(DefaultLiteral.GetType())
1135         Вызывает DefaultLiterals.Emplace(DefaultPageID, MoveTemp(DefaultPageLiteral))
1137       Вызывает DefaultLiterals.Emplace(PageID, DefaultLiteral)
1139       Объявляет — const FCreateNodeVertexParams VertexParams = { FirstMatchingVertex->TypeName, DocBuilder.GetNodeInputAccessType(NewGraphNode->GetNodeID(), FirstMatchingVertex->VertexID) };
1145       Объявляет — const FMetasoundFrontendNode* InputNode;
1146       Объявляет — FName NewName;
1148       Объявляет — FMetasoundFrontendClassInput ClassInput = FGraphBuilder::CreateUniqueClassInput(ParentMetasound, VertexParams, DefaultLiterals, &FirstMatchingVertex->Name);
1149       Записывает в NewName значение ClassInput.Name
1150       Записывает в InputNode значение DocBuilder.AddGraphInput(MoveTemp(ClassInput))
1153       Если (ensure(InputNode))
1155         Объявляет — UMetasoundEditorGraphInput* Input = MetaSoundGraph->FindOrAddInput(InputNode->GetID());
1156         Если (ensure(Input))
1159           Если (const FMetasoundFrontendNode* NewTemplateNode = FInputNodeTemplate::CreateNode(DocBuilder, NewName))
1162             Если (UMetasoundEditorGraphNode* NewInputNode = FGraphBuilder::AddInputNode(ParentMetasound, NewTemplateNode->GetID()))
1165               Вызывает NewInputNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(Location))
1166               Вызывает NewInputNode->SyncLocationFromFrontendNode()
1169               Объявляет — UEdGraphNode* EdGraphNode = CastChecked<UEdGraphNode>(NewInputNode);
1170               Объявляет — UEdGraphPin* ExternalNodeInputPin = NewGraphNode->FindPin(FirstMatchingVertex->Name.ToString());
1171               Если (ensure(SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*EdGraphNode, ExternalNodeInputPin)))
1173                 Вызывает SchemaPrivate::PostAddNode(NewGraphNode, ParentMetasound, *MetaSoundGraph, FDeprecateSlateVector2D(Location) + DisplayStyle::NodeLayout::DefaultOffsetX, bSelectNewNode)
1174                 Возвращает EdGraphNode
1182   Возвращает NewGraphNode
1185 Возвращает nullptr
```

<a id="sym-678158"></a>

## FMetasoundGraphSchemaAction_NewNode::PerformAction::__anon9c1161a30802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1084 · function

```
FMetasoundGraphSchemaAction_NewNode::PerformAction::__anon9c1161a30802(FGuid NodeID, FName TypeName, bool bFindInput )
```

Лямбда AST · строки 1084–1092

```
1083 Захват лямбды — [&DocBuilder]
1085 Объявляет — const TArray<const FMetasoundFrontendVertex*> Vertices = bFindInput ? DocBuilder.FindUserModifiableNodeInputs(NodeID) : DocBuilder.FindUserModifiableNodeOutputs(NodeID);
1087 Объявляет — const FMetasoundFrontendVertex* const* Vertex = Vertices.FindByPredicate([&TypeName](const FMetasoundFrontendVertex* Vertex) { return Vertex->TypeName == TypeName; });
1091 Возвращает (Vertex && *Vertex) ? *Vertex : nullptr
```

<a id="sym-678159"></a>

## FMetasoundGraphSchemaAction_NewNode::PerformAction::__anon9c1161a30802::__anon9c1161a30902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1088 · function

```
FMetasoundGraphSchemaAction_NewNode::PerformAction::__anon9c1161a30802::__anon9c1161a30902(const FMetasoundFrontendVertex* Vertex)
```

Лямбда AST · строки 1088–1090

```
1087 Захват лямбды — [&TypeName]
1089 Возвращает Vertex->TypeName == TypeName
```

<a id="sym-678160"></a>

## FMetasoundGraphSchemaAction_NewInput::FMetasoundGraphSchemaAction_NewInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1188 · function

```
FMetasoundGraphSchemaAction_NewInput::FMetasoundGraphSchemaAction_NewInput(FText InNodeCategory,FText InDisplayName,FGuid InNodeID,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

AST · строки 1188–1192

```
1189 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InToolTip), InGroup) , NodeID(InNodeID)
1191 Пустое тело функции.
```

<a id="sym-678161"></a>

## FMetasoundGraphSchemaAction_NewInput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1194 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewInput::GetIconBrush() const
```

AST · строки 1194–1197

```
1196 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Input")
```

<a id="sym-678162"></a>

## FMetasoundGraphSchemaAction_NewInput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1199 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewInput::GetIconColor() const
```

Границы Ctags · строки 1199–1207

```
1201 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1203   Возвращает EditorSettings->InputNodeTitleColor
1206 Возвращает Super::GetIconColor()
```

<a id="sym-678163"></a>

## FMetasoundGraphSchemaAction_NewInput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1209 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewInput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST с фрагментами · строки 1209–1251

```
1211 Объявляет — using namespace Metasound::Editor;
1212 Объявляет — using namespace Metasound::Engine;
1213 Объявляет — using namespace Metasound::Frontend;
1215 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1216 Объявляет — UObject& ParentMetasound = MetasoundGraph->GetMetasoundChecked();
1218 Объявляет — UMetasoundEditorGraphInput* Input = MetasoundGraph->FindInput(NodeID);
1219 Если (!ensure(Input))
1221   Возвращает nullptr
1224 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FNodeHandle InputNodeHandle = Input->GetNodeHandle();
1226 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!ensure(InputNodeHandle->IsValid()))
1230 Возвращает nullptr
1233 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewInputNode", "Add New MetaSound Input Node"));
1234 Вызывает ParentMetasound.Modify()
1235 Вызывает MetasoundGraph->Modify()
1236 Вызывает Input->Modify()
1238 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetasound);
1239 Объявляет — const FMetasoundFrontendNode* TemplateNode = FInputNodeTemplate::CreateNode(Builder, Input->GetMemberName());
1240 Если (UMetasoundEditorGraphNode* NewGraphNode = FGraphBuilder::AddInputNode(ParentMetasound, TemplateNode->GetID()))
1242   Вызывает NewGraphNode->Modify()
1243   Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(InLocation))
1244   Вызывает NewGraphNode->SyncLocationFromFrontendNode()
1245   Вызывает SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*NewGraphNode, FromPin)
1246   Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetasound)
1247   Возвращает NewGraphNode
1250 Возвращает nullptr
```

<a id="sym-678164"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::FMetasoundGraphSchemaAction_NewGraphInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1253 · function

```
FMetasoundGraphSchemaAction_NewGraphInput::FMetasoundGraphSchemaAction_NewGraphInput(FName InDataType,FMetasoundFrontendLiteral InLiteral)
```

AST · строки 1253–1262

```
1254 Инициализирует — : FMetasoundGraphSchemaAction_NewGraphMember( InDataType, InLiteral, FText(), LOCTEXT("AddNewGraphInputName", "Add Graph Input"), LOCTEXT("AddNewGraphInputTooltip", "Adds new graph input with given input default value"), Metasound::Editor::EPrimaryContextGroup::Common)
1261 Пустое тело функции.
```

<a id="sym-678165"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1264 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewGraphInput::GetIconBrush() const
```

AST · строки 1264–1267

```
1266 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Input")
```

<a id="sym-678166"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1269 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewGraphInput::GetIconColor() const
```

Границы Ctags · строки 1269–1277

```
1271 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1273   Возвращает EditorSettings->InputNodeTitleColor
1276 Возвращает Super::GetIconColor()
```

<a id="sym-678167"></a>

## FMetasoundGraphSchemaAction_NewGraphInput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1279 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewGraphInput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1279–1283

```
1281 Объявляет — using namespace Metasound::Editor;
1282 Возвращает SchemaUtils::AddNewGraphInput(DataType, DefaultLiteral, ParentGraph, InLocation, bSelectNewNode)
```

<a id="sym-678168"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::FMetasoundGraphSchemaAction_NewGraphOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1285 · function

```
FMetasoundGraphSchemaAction_NewGraphOutput::FMetasoundGraphSchemaAction_NewGraphOutput(FName InDataType,FMetasoundFrontendLiteral InLiteral)
```

AST · строки 1285–1294

```
1286 Инициализирует — : FMetasoundGraphSchemaAction_NewGraphMember( InDataType, InLiteral, FText(), LOCTEXT("AddNewGraphOutputName", "Add Graph Output"), LOCTEXT("AddNewGraphOutputTooltip", "Adds new graph output with given default value"), Metasound::Editor::EPrimaryContextGroup::Common)
1293 Пустое тело функции.
```

<a id="sym-678169"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1296 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewGraphOutput::GetIconBrush() const
```

AST · строки 1296–1299

```
1298 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Output")
```

<a id="sym-678170"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1301 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewGraphOutput::GetIconColor() const
```

Границы Ctags · строки 1301–1309

```
1303 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1305   Возвращает EditorSettings->OutputNodeTitleColor
1308 Возвращает Super::GetIconColor()
```

<a id="sym-678171"></a>

## FMetasoundGraphSchemaAction_NewGraphOutput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1311 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewGraphOutput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1311–1363

```
1313 Объявляет — using namespace Metasound::Editor;
1314 Объявляет — using namespace Metasound::Frontend;
1315 Объявляет — using namespace Metasound::Engine;
1317 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1318 Объявляет — UObject& ParentMetaSound = MetasoundGraph->GetMetasoundChecked();
1320 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewGraphOutputNode", "Add New MetaSound Graph Output"));
1321 Вызывает ParentMetaSound.Modify()
1322 Вызывает ParentGraph->Modify()
1324 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetaSound);
1326 Объявляет — const FCreateNodeVertexParams VertexParams = { DataType, EMetasoundFrontendVertexAccessType::Reference };
1332 Объявляет — const FMetasoundFrontendNode* NewNode = nullptr;
1336 Объявляет — FName NewName = TEXT("Output");
1337 Объявляет — const FMetasoundFrontendClassOutput ClassOutput = FGraphBuilder::CreateUniqueClassOutput(ParentMetaSound, VertexParams, &NewName);
1338 Записывает в NewName значение ClassOutput.Name
1340 Объявляет — const FMetasoundFrontendNode* OutputNode = Builder.AddGraphOutput(ClassOutput);
1341 Если (ensure(OutputNode))
1343   Объявляет — const FGuid OutputNodeID = OutputNode->GetID();
1344   Объявляет — UMetasoundEditorGraphOutput* Output = MetasoundGraph->FindOrAddOutput(OutputNodeID);
1345   Если (ensure(Output))
1347     Если (UMetasoundEditorGraphOutputNode* NewGraphNode = FGraphBuilder::AddOutputNode(ParentMetaSound, OutputNodeID))
1349       Объявляет — const FMetasoundFrontendVertex* Vertex = Builder.FindNodeInput(OutputNodeID, NewName);
1350       Если (ensure(Vertex))
1352         Вызывает Builder.SetNodeInputDefault(OutputNodeID, Vertex->VertexID, DefaultLiteral)
1355       Вызывает SchemaPrivate::PostAddNode(NewGraphNode, ParentMetaSound, *MetasoundGraph, InLocation, bSelectNewNode)
1357       Возвращает NewGraphNode
1362 Возвращает nullptr
```

<a id="sym-678172"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::FMetasoundGraphSchemaAction_NewGraphVariable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1365 · function

```
FMetasoundGraphSchemaAction_NewGraphVariable::FMetasoundGraphSchemaAction_NewGraphVariable(FName InDataType,FMetasoundFrontendLiteral InLiteral)
```

AST · строки 1365–1374

```
1366 Инициализирует — : FMetasoundGraphSchemaAction_NewGraphMember( InDataType, InLiteral, FText(), LOCTEXT("AddNewGraphVariableName", "Add Graph Variable"), LOCTEXT("AddNewGraphVariableTooltip", "Adds new graph variable with given default value"), Metasound::Editor::EPrimaryContextGroup::Common)
1373 Пустое тело функции.
```

<a id="sym-678173"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1376 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewGraphVariable::GetIconBrush() const
```

AST · строки 1376–1379

```
1378 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Variable")
```

<a id="sym-678174"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1381 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewGraphVariable::GetIconColor() const
```

Границы Ctags · строки 1381–1389

```
1383 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1385   Возвращает EditorSettings->VariableNodeTitleColor
1388 Возвращает Super::GetIconColor()
```

<a id="sym-678175"></a>

## FMetasoundGraphSchemaAction_NewGraphVariable::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1391 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewGraphVariable::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1391–1434

```
1393 Объявляет — using namespace Metasound::Editor;
1394 Объявляет — using namespace Metasound::Frontend;
1395 Объявляет — using namespace Metasound::Engine;
1397 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1398 Объявляет — UObject& ParentMetaSound = MetasoundGraph->GetMetasoundChecked();
1400 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewGraphVariableNode", "Add New MetaSound Graph Variable"));
1401 Вызывает ParentMetaSound.Modify()
1402 Вызывает ParentGraph->Modify()
1404 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetaSound);
1406 Объявляет — const FMetasoundFrontendNode* NewNode = nullptr;
1408 Объявляет — const FName NodeName = Builder.GenerateUniqueVariableName(TEXT("Variable"));
1409 Объявляет — FMetasoundFrontendClass VariableClass;
1410 Если (ensure(IDataTypeRegistry::Get().GetFrontendVariableAccessorClass(DataType, VariableClass)))
1412   Объявляет — const FMetasoundFrontendVariable* FrontendVariable = Builder.AddGraphVariable(NodeName, DataType);
1413   Если (ensure(FrontendVariable))
1415     Объявляет — UMetasoundEditorGraphVariable* Variable = MetasoundGraph->FindOrAddVariable(FrontendVariable->Name);
1416     Если (ensure(Variable))
1418       Объявляет — const FMetasoundFrontendNode* NewVariableNode = Builder.AddGraphVariableNode(FrontendVariable->Name, VariableClass.Metadata.GetType());
1419       Если (ensure(NewVariableNode))
1421         Объявляет — UMetasoundEditorGraphVariableNode* NewGraphNode = FGraphBuilder::AddVariableNode(ParentMetaSound, NewVariableNode->GetID());
1422         Если (ensure(NewGraphNode))
1424           Вызывает Builder.SetGraphVariableDefault(NodeName, DefaultLiteral)
1425           Вызывает SchemaPrivate::PostAddNode(NewGraphNode, ParentMetaSound, *MetasoundGraph, InLocation, bSelectNewNode)
1427           Возвращает NewGraphNode
1433 Возвращает nullptr
```

<a id="sym-678176"></a>

## FMetasoundGraphSchemaAction_PromoteToInput::FMetasoundGraphSchemaAction_PromoteToInput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1436 · function

```
FMetasoundGraphSchemaAction_PromoteToInput::FMetasoundGraphSchemaAction_PromoteToInput()
```

AST · строки 1436–1443

```
1437 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs( FText(), LOCTEXT("PromoteToInputName", "Promote To Graph Input"), LOCTEXT("PromoteToInputTooltip2", "Promotes node input to graph input"), Metasound::Editor::EPrimaryContextGroup::Common)
1442 Пустое тело функции.
```

<a id="sym-678177"></a>

## FMetasoundGraphSchemaAction_PromoteToInput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1445 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToInput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1445–1449

```
1447 Объявляет — using namespace Metasound::Editor;
1448 Возвращает SchemaUtils::PromoteToInput(ParentGraph, FromPin, InLocation, bSelectNewNode)
```

<a id="sym-678178"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1451 · function

```
FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode()
```

AST · строки 1451–1458

```
1452 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs( FText(), LOCTEXT("PromoteToVariableGetterName", "Promote To Graph Variable"), LOCTEXT("PromoteToInputTooltip3", "Promotes node input to graph variable and creates a getter node"), Metasound::Editor::EPrimaryContextGroup::Common)
1457 Пустое тело функции.
```

<a id="sym-678179"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1460 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1460–1464

```
1462 Объявляет — using namespace Metasound::Editor;
1463 Возвращает SchemaUtils::PromoteToVariable(ParentGraph, FromPin, InLocation, bSelectNewNode)
```

<a id="sym-678180"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1466 · function

```
FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode()
```

AST · строки 1466–1473

```
1467 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs( FText(), LOCTEXT("PromoteToVariableDeferredGetterName", "Promote To Graph Variable (Deferred)"), LOCTEXT("PromoteToInputTooltip1", "Promotes node input to graph variable and creates a deferred getter node"), Metasound::Editor::EPrimaryContextGroup::Common)
1472 Пустое тело функции.
```

<a id="sym-678181"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1475 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1475–1479

```
1477 Объявляет — using namespace Metasound::Editor;
1478 Возвращает SchemaUtils::PromoteToDeferredVariable(ParentGraph, FromPin, InLocation, bSelectNewNode)
```

<a id="sym-678182"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1481 · function

```
FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode()
```

AST · строки 1481–1488

```
1482 Инициализирует — : FMetasoundGraphSchemaAction( FText(), LOCTEXT("PromoteToVariableSetterName", "Promote To Graph Variable"), LOCTEXT("PromoteToVariableSetterTooltip2", "Promotes node input to graph variable and creates a setter node"), Metasound::Editor::EPrimaryContextGroup::Common)
1487 Пустое тело функции.
```

<a id="sym-678183"></a>

## FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1490 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1490–1494

```
1492 Объявляет — using namespace Metasound::Editor;
1493 Возвращает SchemaUtils::PromoteToMutatorVariable(ParentGraph, FromPin, InLocation, bSelectNewNode)
```

<a id="sym-678184"></a>

## FMetasoundGraphSchemaAction_NewOutput::FMetasoundGraphSchemaAction_NewOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1496 · function

```
FMetasoundGraphSchemaAction_NewOutput::FMetasoundGraphSchemaAction_NewOutput(FText InNodeCategory,FText InDisplayName,FGuid InOutputNodeID,FText InToolTip,Metasound::Editor::EPrimaryContextGroup InGroup)
```

AST · строки 1496–1500

```
1497 Инициализирует — : FMetasoundGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InToolTip), InGroup) , NodeID(InOutputNodeID)
1499 Пустое тело функции.
```

<a id="sym-678185"></a>

## FMetasoundGraphSchemaAction_NewOutput::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1502 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewOutput::GetIconBrush() const
```

AST · строки 1502–1505

```
1504 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Output")
```

<a id="sym-678186"></a>

## FMetasoundGraphSchemaAction_NewOutput::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1507 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewOutput::GetIconColor() const
```

Границы Ctags · строки 1507–1515

```
1509 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1511   Возвращает EditorSettings->OutputNodeTitleColor
1514 Возвращает Super::GetIconColor()
```

<a id="sym-678187"></a>

## FMetasoundGraphSchemaAction_NewOutput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1517 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewOutput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1517–1545

```
1519 Объявляет — using namespace Metasound::Editor;
1520 Объявляет — using namespace Metasound::Frontend;
1522 Объявляет — UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1523 Объявляет — UObject& ParentMetasound = MetasoundGraph->GetMetasoundChecked();
1525 Объявляет — const UMetasoundEditorGraphOutput* Output = MetasoundGraph->FindOutput(NodeID);
1526 Если (!ensure(Output))
1528   Возвращает nullptr
1531 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewOutputNode2", "Add New MetaSound Output Node"));
1532 Вызывает ParentMetasound.Modify()
1533 Вызывает ParentGraph->Modify()
1535 Если (UMetasoundEditorGraphOutputNode* NewGraphNode = FGraphBuilder::AddOutputNode(ParentMetasound, Output->NodeID, bSelectNewNode))
1537   Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(Location))
1538   Вызывает NewGraphNode->SyncLocationFromFrontendNode()
1539   Вызывает SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*NewGraphNode, FromPin)
1540   Вызывает FGraphBuilder::RegisterGraphWithFrontend(ParentMetasound)
1541   Возвращает NewGraphNode
1544 Возвращает nullptr
```

<a id="sym-678188"></a>

## FMetasoundGraphSchemaAction_PromoteToOutput::FMetasoundGraphSchemaAction_PromoteToOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1547 · function

```
FMetasoundGraphSchemaAction_PromoteToOutput::FMetasoundGraphSchemaAction_PromoteToOutput()
```

AST · строки 1547–1554

```
1548 Инициализирует — : FMetasoundGraphSchemaAction( FText(), LOCTEXT("PromoteToOutputName", "Promote To Graph Output"), LOCTEXT("PromoteToOutputTooltip", "Promotes node output to graph output"), Metasound::Editor::EPrimaryContextGroup::Common)
1553 Пустое тело функции.
```

<a id="sym-678189"></a>

## FMetasoundGraphSchemaAction_PromoteToOutput::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1556 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_PromoteToOutput::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & InLocation,bool bSelectNewNode)
```

AST · строки 1556–1560

```
1558 Объявляет — using namespace Metasound::Editor;
1559 Возвращает SchemaUtils::PromoteToOutput(ParentGraph, FromPin, InLocation, bSelectNewNode)
```

<a id="sym-678190"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::FMetasoundGraphSchemaAction_NewVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1562 · function

```
FMetasoundGraphSchemaAction_NewVariableNode::FMetasoundGraphSchemaAction_NewVariableNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

AST · строки 1562–1566

```
1563 Инициализирует — : FMetasoundGraphSchemaAction_NodeWithMultipleOutputs(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InToolTip), Metasound::Editor::EPrimaryContextGroup::Variables) , VariableID(InVariableID)
1565 Пустое тело функции.
```

<a id="sym-678191"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1568 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewVariableNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1568–1601

```
1570 Объявляет — using namespace Metasound::Editor;
1571 Объявляет — using namespace Metasound::Frontend;
1573 Если (UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph))
1575   Если (UObject* ParentMetasound = MetasoundGraph->GetMetasound())
1577     Если (UMetasoundEditorGraphVariable* Variable = MetasoundGraph->FindVariable(VariableID))
1579       Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewVariableAccessorNode", "Add New MetaSound Variable Accessor Node"));
1580       Вызывает ParentMetasound->Modify()
1581       Вызывает MetasoundGraph->Modify()
1582       Вызывает Variable->Modify()
1584       Объявляет — const FMetasoundFrontendNode* FrontendNode = CreateFrontendVariableNode(MetasoundGraph->GetBuilderChecked().GetBuilder());
1585       Если (ensure(FrontendNode))
1587         Если (UMetasoundEditorGraphVariableNode* NewGraphNode = FGraphBuilder::AddVariableNode(*ParentMetasound, FrontendNode->GetID(), bSelectNewNode))
1589           Вызывает NewGraphNode->Modify()
1590           Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(Location))
1591           Вызывает NewGraphNode->SyncLocationFromFrontendNode()
1592           Вызывает SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*NewGraphNode, FromPin)
1593           Возвращает NewGraphNode
1600 Возвращает nullptr
```

<a id="sym-678192"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1603 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewVariableNode::GetIconBrush() const
```

AST · строки 1603–1606

```
1605 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Variable")
```

<a id="sym-678193"></a>

## FMetasoundGraphSchemaAction_NewVariableNode::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1608 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewVariableNode::GetIconColor() const
```

Границы Ctags · строки 1608–1616

```
1610 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
1612   Возвращает EditorSettings->VariableNodeTitleColor
1615 Возвращает Super::GetIconColor()
```

<a id="sym-678194"></a>

## FMetasoundGraphSchemaAction_NewVariableAccessorNode::FMetasoundGraphSchemaAction_NewVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1618 · function

```
FMetasoundGraphSchemaAction_NewVariableAccessorNode::FMetasoundGraphSchemaAction_NewVariableAccessorNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

AST · строки 1618–1621

```
1619 Инициализирует — : FMetasoundGraphSchemaAction_NewVariableNode(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InVariableID), MoveTemp(InToolTip))
1620 Пустое тело функции.
```

<a id="sym-678195"></a>

## FMetasoundGraphSchemaAction_NewVariableAccessorNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1623 · function

```
const FMetasoundFrontendNode * FMetasoundGraphSchemaAction_NewVariableAccessorNode::CreateFrontendVariableNode(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

AST · строки 1623–1631

```
1625 Если (const FMetasoundFrontendVariable* Variable = DocBuilder.FindGraphVariable(VariableID))
1627   Возвращает DocBuilder.AddGraphVariableAccessorNode(Variable->Name)
1630 Возвращает nullptr
```

<a id="sym-678196"></a>

## FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1633 · function

```
FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

AST · строки 1633–1636

```
1634 Инициализирует — : FMetasoundGraphSchemaAction_NewVariableNode(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InVariableID), MoveTemp(InToolTip))
1635 Пустое тело функции.
```

<a id="sym-678197"></a>

## FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1638 · function

```
const FMetasoundFrontendNode * FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode::CreateFrontendVariableNode(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

AST · строки 1638–1646

```
1640 Если (const FMetasoundFrontendVariable* Variable = DocBuilder.FindGraphVariable(VariableID))
1642   Возвращает DocBuilder.AddGraphVariableDeferredAccessorNode(Variable->Name)
1645 Возвращает nullptr
```

<a id="sym-678198"></a>

## FMetasoundGraphSchemaAction_NewVariableMutatorNode::FMetasoundGraphSchemaAction_NewVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1648 · function

```
FMetasoundGraphSchemaAction_NewVariableMutatorNode::FMetasoundGraphSchemaAction_NewVariableMutatorNode(FText InNodeCategory,FText InDisplayName,FGuid InVariableID,FText InToolTip)
```

AST · строки 1648–1651

```
1649 Инициализирует — : FMetasoundGraphSchemaAction_NewVariableNode(MoveTemp(InNodeCategory), MoveTemp(InDisplayName), MoveTemp(InVariableID), MoveTemp(InToolTip))
1650 Пустое тело функции.
```

<a id="sym-678199"></a>

## FMetasoundGraphSchemaAction_NewVariableMutatorNode::CreateFrontendVariableNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1653 · function

```
const FMetasoundFrontendNode * FMetasoundGraphSchemaAction_NewVariableMutatorNode::CreateFrontendVariableNode(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

AST · строки 1653–1661

```
1655 Если (const FMetasoundFrontendVariable* Variable = DocBuilder.FindGraphVariable(VariableID))
1657   Возвращает DocBuilder.AddGraphVariableMutatorNode(Variable->Name)
1660 Возвращает nullptr
```

<a id="sym-678200"></a>

## FMetasoundGraphSchemaAction_NewFromSelected::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1663 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewFromSelected::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1663–1667

```
1666 Возвращает nullptr
```

<a id="sym-678201"></a>

## FMetasoundGraphSchemaAction_NewAudioAnalyzer::FMetasoundGraphSchemaAction_NewAudioAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1669 · function

```
FMetasoundGraphSchemaAction_NewAudioAnalyzer::FMetasoundGraphSchemaAction_NewAudioAnalyzer()
```

AST · строки 1669–1677

```
1670 Инициализирует — : FMetasoundGraphSchemaAction( FText(), LOCTEXT("AddAudioAnalyzerName", "Add Audio Analyzer Node..."), LOCTEXT("AddAudioAnalyzerTooltip", "Analyze an audio signal (editor only)"), Metasound::Editor::EPrimaryContextGroup::Common)
1675 Пустое тело функции.
```

<a id="sym-678202"></a>

## FMetasoundGraphSchemaAction_NewAudioAnalyzer::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1679 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewAudioAnalyzer::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1679–1740

```
1681 Объявляет — using namespace Metasound::Editor;
1682 Объявляет — using namespace Metasound::Frontend;
1684 Вызывает check(ParentGraph)
1685 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1686 Объявляет — UObject& ParentMetasound = MetaSoundGraph->GetMetasoundChecked();
1688 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewAudioAnalyzerNode", "Add Audio Analyzer Node"));
1689 Вызывает ParentMetasound.Modify()
1690 Вызывает ParentGraph->Modify()
1692 Объявляет — FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&ParentMetasound);
1693 Вызывает check(MetaSoundAsset)
1695 Объявляет — const INodeTemplate* AudioAnalyzerTemplate = INodeTemplateRegistry::Get().FindTemplate(FAudioAnalyzerNodeTemplate::ClassName);
1696 Если (!AudioAnalyzerTemplate)
1698   Вызывает UE_LOGF(LogMetasoundEditor, Error, "Failed to find template for class \"%ls\"", *FAudioAnalyzerNodeTemplate::ClassName.ToString())
1699   Возвращает nullptr
1702 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetasound);
1704 Объявляет — const FName FromVertexDataType = FGraphBuilder::GetPinDataType(FromPin);
1705 Объявляет — FNodeTemplateGenerateInterfaceParams Params;
1706 Вызывает Params.InputsToConnect.Add(FromVertexDataType)
1708 Объявляет — const FMetasoundFrontendNode* TemplateNode = DocBuilder.AddNodeByTemplate(*AudioAnalyzerTemplate, MoveTemp(Params));
1709 Вызывает DocBuilder.SetNodeLocation(TemplateNode->GetID(), FDeprecateSlateVector2D(Location))
1711 Объявляет — const FMetasoundFrontendVertexHandle FromVertexHandle = FGraphBuilder::GetPinVertexHandle(DocBuilder, FromPin);
1712 Объявляет — const auto VertexIsMatchingDataType = [FromVertexDataType](const FMetasoundFrontendVertex& Vertex) { return Vertex.TypeName == FromVertexDataType; };
1713 Объявляет — const FMetasoundFrontendVertex* ToVertex = TemplateNode->Interface.Inputs.FindByPredicate(VertexIsMatchingDataType);
1714 Если (FromVertexHandle.IsSet() && ToVertex)
1716   Вызывает DocBuilder.AddEdge(FMetasoundFrontendEdge { FromVertexHandle.NodeID, FromVertexHandle.VertexID, TemplateNode->GetID(), ToVertex->VertexID, })
1725 Объявляет — const FMetasoundFrontendClass& FrontendClass = AudioAnalyzerTemplate->GetFrontendClass();
1728 Если (UMetasoundEditorGraphExternalNode* NewGraphNode = FGraphBuilder::AddTemplateNode(ParentMetasound, TemplateNode->GetID(), FrontendClass.Metadata, bSelectNewNode))
1730   Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(ParentMetasound);
1731   Если (ParentEditor.IsValid() && bSelectNewNode)
1733     Вызывает ParentEditor->ClearSelectionAndSelectNode(NewGraphNode)
1736   Возвращает NewGraphNode
1739 Возвращает nullptr
```

<a id="sym-678203"></a>

## FMetasoundGraphSchemaAction_NewAudioAnalyzer::PerformAction::__anon9c1161a30a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1712 · function

```
FMetasoundGraphSchemaAction_NewAudioAnalyzer::PerformAction::__anon9c1161a30a02(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 1712–1712

```
1712 Захват лямбды — [FromVertexDataType]
1712 Возвращает Vertex.TypeName == FromVertexDataType
```

<a id="sym-678204"></a>

## FMetasoundGraphSchemaAction_NewAudioAnalyzer::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1742 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewAudioAnalyzer::GetIconColor() const
```

Границы Ctags · строки 1742–1745

```
1744 Возвращает GetDefault<UMetasoundEditorSettings>()->AudioPinTypeColor
```

<a id="sym-678205"></a>

## FMetasoundGraphSchemaAction_NewReroute::FMetasoundGraphSchemaAction_NewReroute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1747 · function

```
FMetasoundGraphSchemaAction_NewReroute::FMetasoundGraphSchemaAction_NewReroute(const FLinearColor * InIconColor,bool bInShouldTransact)
```

AST · строки 1747–1756

```
1748 Инициализирует — : FMetasoundGraphSchemaAction( FText(), LOCTEXT("RerouteName", "Add Reroute Node..."), LOCTEXT("RerouteTooltip", "Reroute Node (reroutes wires)"), Metasound::Editor::EPrimaryContextGroup::Common) , IconColor(InIconColor ? *InIconColor : FLinearColor::White) , bShouldTransact(bInShouldTransact)
1755 Пустое тело функции.
```

<a id="sym-678206"></a>

## FMetasoundGraphSchemaAction_NewReroute::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1758 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewReroute::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1758–1815

```
1760 Объявляет — using namespace Metasound;
1761 Объявляет — using namespace Metasound::Editor;
1762 Объявляет — using namespace Metasound::Frontend;
1764 Вызывает check(ParentGraph)
1765 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1766 Объявляет — UObject& ParentMetasound = MetaSoundGraph->GetMetasoundChecked();
1768 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewRerouteNode", "Add Reroute Node"));
1769 Вызывает ParentMetasound.Modify()
1770 Вызывает ParentGraph->Modify()
1774 Объявляет — const FName FromVertexDataType = FGraphBuilder::GetPinDataType(FromPin);
1775 Объявляет — FNodeTemplateGenerateInterfaceParams Params;
1776 Если (FromPin->Direction == EGPD_Input)
1778   Вызывает Params.OutputsToConnect.Add(FromVertexDataType)
1780 Иначе
1782   Вызывает Params.InputsToConnect.Add(FromVertexDataType)
1785 Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = MetaSoundGraph->GetBuilderChecked().GetBuilder();
1786 Объявляет — const INodeTemplate* RerouteTemplate = INodeTemplateRegistry::Get().FindTemplate(FRerouteNodeTemplate::ClassName);
1787 Вызывает check(RerouteTemplate)
1789 Если (const FMetasoundFrontendNode* TemplateNode = DocBuilder.AddNodeByTemplate(*RerouteTemplate, MoveTemp(Params)))
1791   Если (UMetasoundEditorGraphExternalNode* NewGraphNode = FGraphBuilder::AddTemplateNode( ParentMetasound, TemplateNode->GetID(), RerouteTemplate->GetFrontendClass().Metadata, bSelectNewNode))
1797     Вызывает NewGraphNode->Modify()
1798     Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(Location))
1799     Вызывает NewGraphNode->SyncLocationFromFrontendNode()
1801     Вызывает SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*NewGraphNode, FromPin)
1802     Вызывает DocBuilder.GetConstDocumentChecked().Metadata.ModifyContext.AddNodeIDsModified({ NewGraphNode->GetNodeID() })
1804     Объявляет — TSharedPtr<FEditor> ParentEditor = FGraphBuilder::GetEditorForMetasound(ParentMetasound);
1805     Если (ParentEditor.IsValid() && bSelectNewNode)
1807       Вызывает ParentEditor->ClearSelectionAndSelectNode(NewGraphNode)
1810     Возвращает NewGraphNode
1814 Возвращает nullptr
```

<a id="sym-678207"></a>

## FMetasoundGraphSchemaAction_NewReroute::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1817 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewReroute::GetIconBrush() const
```

AST · строки 1817–1820

```
1819 Возвращает &Metasound::Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.Node.Class.Reroute")
```

<a id="sym-678208"></a>

## FMetasoundGraphSchemaAction_NewReroute::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1822 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewReroute::GetIconColor() const
```

Границы Ctags · строки 1822–1825

```
1824 Возвращает IconColor
```

<a id="sym-678209"></a>

## FMetasoundGraphSchemaAction_NewComment::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1827 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1827–1864

```
1829 Объявляет — using namespace Metasound::Editor;
1831 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
1832 Объявляет — UObject& MetaSound = MetaSoundGraph->GetMetasoundChecked();
1834 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNewOutputNode1", "Add Comment to MetaSound Graph"));
1835 Вызывает MetaSoundGraph->Modify()
1836 Вызывает MetaSound.Modify()
1839 Объявляет — FSlateRect Bounds;
1840 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*ParentGraph);
1841 Объявляет — const bool bUseBounds = MetasoundEditor.IsValid() && MetasoundEditor->GetBoundsForSelectedNodes(Bounds, 50.0f);
1843 Если (UMetasoundEditorGraphCommentNode* NewComment = FGraphBuilder::CreateCommentNode(MetaSound, bSelectNewNode))
1845   Если (bUseBounds)
1847     Вызывает NewComment->SetBounds(Bounds)
1849   Иначе
1851     Записывает в NewComment->NodePosX значение Location.X
1852     Записывает в NewComment->NodePosY значение Location.Y
1853     Вызывает NewComment->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
1857   Объявляет — FMetaSoundFrontendGraphComment& FrontendComment = MetaSoundGraph->GetBuilderChecked().FindOrAddGraphComment(NewComment->GetCommentID());
1858   Вызывает UMetasoundEditorGraphCommentNode::ConvertToFrontendComment(*NewComment, FrontendComment)
1860   Возвращает NewComment
1863 Возвращает nullptr
```

<a id="sym-678210"></a>

## FMetasoundGraphSchemaAction_NewComment::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1866 · function

```
const FSlateBrush * FMetasoundGraphSchemaAction_NewComment::GetIconBrush() const
```

Возвращает результат Super::GetIconBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1866–1870

```
1869 Возвращает Super::GetIconBrush()
```

<a id="sym-678211"></a>

## FMetasoundGraphSchemaAction_NewComment::GetIconColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1872 · function

```
const FLinearColor & FMetasoundGraphSchemaAction_NewComment::GetIconColor() const
```

Возвращает результат Super::GetIconColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1872–1876

```
1875 Возвращает Super::GetIconColor()
```

<a id="sym-678212"></a>

## FMetasoundGraphSchemaAction_Paste::PerformAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1878 · function

```
UEdGraphNode * FMetasoundGraphSchemaAction_Paste::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 1878–1890

```
1880 Объявляет — using namespace Metasound::Editor;
1882 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*ParentGraph);
1883 Если (MetasoundEditor.IsValid())
1885   Объявляет — FDeprecateSlateVector2D LocationToPaste(Location);
1886   Вызывает MetasoundEditor->PasteNodes(&LocationToPaste)
1889 Возвращает nullptr
```

<a id="sym-678213"></a>

## UMetasoundEditorGraphSchema::UMetasoundEditorGraphSchema

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1892 · function

```
UMetasoundEditorGraphSchema::UMetasoundEditorGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1892–1895

```
1893 Инициализирует — : Super(ObjectInitializer)
1894 Пустое тело функции.
```

<a id="sym-678214"></a>

## UMetasoundEditorGraphSchema::ConnectionCausesLoop

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1897 · function

```
bool UMetasoundEditorGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

AST · строки 1897–1940

```
1899 Объявляет — using namespace Metasound::Editor;
1901 Объявляет — bool bCausesLoop = false;
1903 Если ((nullptr != InputPin) && (nullptr != OutputPin))
1905   Объявляет — UEdGraphNode* InputNode = InputPin->GetOwningNode();
1906   Объявляет — UEdGraphNode* OutputNode = OutputPin->GetOwningNode();
1910   Вызывает FGraphBuilder::DepthFirstTraversal(InputNode, [&](UEdGraphNode* Node) -> TSet<UEdGraphNode*> { TSet<UEdGraphNode*> Children; if (OutputNode == Node) { // If the input node can already reach the output node, then this // connection will cause a loop. bCausesLoop = true; } if (!bCausesLoop) { // Only produce children if no loop exists to avoid wasting unnecessary CPU if (nullptr != Node) { Node->ForEachNodeDirectlyConnectedToOutputs([&](UEdGraphNode* ChildNode) { Children.Add(ChildNode); } ); } } return Children; } )
1939 Возвращает bCausesLoop
```

<a id="sym-678215"></a>

## UMetasoundEditorGraphSchema::ConnectionCausesLoop::__anon9c1161a30b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1911 · function

```
TSet<UEdGraphNode * > UMetasoundEditorGraphSchema::ConnectionCausesLoop::__anon9c1161a30b02(UEdGraphNode* Node)
```

Лямбда AST · строки 1911–1935

```
1910 Захват лямбды — [&]
1912 Объявляет — TSet<UEdGraphNode*> Children;
1914 Если (OutputNode == Node)
1918   Записывает в bCausesLoop значение true
1921 Если (!bCausesLoop)
1924   Если (nullptr != Node)
1926     Вызывает Node->ForEachNodeDirectlyConnectedToOutputs([&](UEdGraphNode* ChildNode) { Children.Add(ChildNode); } )
1934 Возвращает Children
```

<a id="sym-678216"></a>

## UMetasoundEditorGraphSchema::ConnectionCausesLoop::__anon9c1161a30b02::__anon9c1161a30c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1927 · function

```
UMetasoundEditorGraphSchema::ConnectionCausesLoop::__anon9c1161a30b02::__anon9c1161a30c02(UEdGraphNode* ChildNode)
```

Лямбда AST · строки 1927–1929

```
1926 Захват лямбды — [&]
1928 Вызывает Children.Add(ChildNode)
```

<a id="sym-678217"></a>

## UMetasoundEditorGraphSchema::GetPaletteActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1942 · function

```
void UMetasoundEditorGraphSchema::GetPaletteActions(FGraphActionMenuBuilder & ActionMenuBuilder) const
```

AST · строки 1942–1946

```
1944 Вызывает GetCommentAction(ActionMenuBuilder)
1945 Вызывает GetFunctionActions(ActionMenuBuilder)
```

<a id="sym-678218"></a>

## UMetasoundEditorGraphSchema::GetGraphContextActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 1948 · function

```
void UMetasoundEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 1948–2093

```
1950 Объявляет — using namespace Metasound;
1951 Объявляет — using namespace Metasound::Editor;
1952 Объявляет — using namespace Metasound::Frontend;
1954 Объявляет — FActionVertexFilters VertexFilters;
1955 Объявляет — FConstGraphHandle GraphHandle = IGraphController::GetInvalidHandle();
1956 Объявляет — EMetasoundFrontendVertexAccessType OutputAccessType = EMetasoundFrontendVertexAccessType::Unset;
1958 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*ContextMenuBuilder.CurrentGraph);
1959 Вызывает check(MetasoundEditor.IsValid())
1960 Объявляет — TOptional<FDroppedObjectsInfo> DroppedObjectsInfo = MetasoundEditor->GetDroppedObjectsInfo();
1962 Если (DroppedObjectsInfo.IsSet() && !DroppedObjectsInfo->DroppedObjects.IsEmpty())
1965   Записывает в VertexFilters.InputTypeName значение DroppedObjectsInfo->TypeName
1967   Записывает в VertexFilters.InputAccessType значение EMetasoundFrontendVertexAccessType::Value
1970   Если (DroppedObjectsInfo->ModifierKeys.IsShiftDown())
1973     Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
1974     Если (DroppedObjectsInfo->DroppedObjects.Num() == 1)
1977       Вызывает DefaultLiteral.Set(DroppedObjectsInfo->DroppedObjects[0])
1979     Иначе
1982       Вызывает DefaultLiteral.Set(DroppedObjectsInfo->DroppedObjects)
1984     Объявляет — FGraphActionMenuBuilder& ActionMenuBuilder = static_cast<FGraphActionMenuBuilder&>(ContextMenuBuilder);
1985     Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_NewGraphInput>(DroppedObjectsInfo->TypeName, DefaultLiteral))
1986     Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_NewGraphVariable>(DroppedObjectsInfo->TypeName, DefaultLiteral))
1987     Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_NewGraphOutput>(DroppedObjectsInfo->TypeName, DefaultLiteral))
1988     Если (DroppedObjectsInfo->DroppedObjects.Num() > 1)
1992       Завершает вызов без значения
1996 Иначе
1996   Если (const UEdGraphPin* FromPin = ContextMenuBuilder.FromPin)
1998     Если (FromPin->Direction == EGPD_Input)
2000       Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(ContextMenuBuilder.FromPin);
2001       Записывает в OutputAccessType значение InputHandle->GetVertexAccessType()
2003       Записывает в VertexFilters.OutputTypeName значение InputHandle->GetDataType()
2004       Записывает в VertexFilters.OutputAccessType значение InputHandle->GetVertexAccessType()
2007       Записывает в GraphHandle значение InputHandle->GetOwningNode()->GetOwningGraph()
2008       Вызывает GetDataTypeInputNodeActions(ContextMenuBuilder, GraphHandle, [&InputHandle](FConstNodeHandle NodeHandle) { bool bHasConnectableOutput = false; NodeHandle->IterateConstOutputs([&](FConstOutputHandle PotentialOutputHandle) { bHasConnectableOutput |= (InputHandle->CanConnectTo(*PotentialOutputHandle).Connectable == FConnectability::EConnectable::Yes); }); return bHasConnectableOutput; })
2018       Объявляет — FGraphActionMenuBuilder& ActionMenuBuilder = static_cast<FGraphActionMenuBuilder&>(ContextMenuBuilder);
2019       Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_PromoteToInput>())
2022       Если (OutputAccessType != EMetasoundFrontendVertexAccessType::Value)
2024         Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_PromoteToVariable_AccessorNode>())
2025         Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_PromoteToVariable_DeferredAccessorNode>())
2028       Объявляет — const FLinearColor IconColor = GetPinTypeColor(FromPin->PinType);
2029       Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_NewReroute>(&IconColor))
2032     Если (FromPin->Direction == EGPD_Output)
2034       Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(FromPin);
2035       Записывает в VertexFilters.InputTypeName значение OutputHandle->GetDataType()
2036       Записывает в VertexFilters.InputAccessType значение OutputHandle->GetVertexAccessType()
2039       Записывает в GraphHandle значение OutputHandle->GetOwningNode()->GetOwningGraph()
2040       Вызывает GetDataTypeOutputNodeActions(ContextMenuBuilder, GraphHandle, [OutputHandle](FConstNodeHandle NodeHandle) { bool bHasConnectableInput = false; NodeHandle->IterateConstInputs([&](FConstInputHandle PotentialInputHandle) { bHasConnectableInput |= (PotentialInputHandle->CanConnectTo(*OutputHandle).Connectable == FConnectability::EConnectable::Yes); }); return bHasConnectableInput; })
2050       Объявляет — FGraphActionMenuBuilder& ActionMenuBuilder = static_cast<FGraphActionMenuBuilder&>(ContextMenuBuilder);
2052       Если (OutputHandle->GetDataType() == GetMetasoundDataTypeName<FAudioBuffer>())
2054         Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_NewAudioAnalyzer>())
2057       Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_PromoteToOutput>())
2058       Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_PromoteToVariable_MutatorNode>())
2060       Объявляет — const FLinearColor IconColor = GetPinTypeColor(FromPin->PinType);
2061       Вызывает ActionMenuBuilder.AddAction(MakeShared<FMetasoundGraphSchemaAction_NewReroute>(&IconColor))
2064   Иначе
2066     Если (MetasoundEditor.IsValid() && MetasoundEditor->CanPasteNodes())
2068       Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_Paste> NewAction = MakeShared<FMetasoundGraphSchemaAction_Paste>(FText::GetEmpty(), LOCTEXT("PasteHereAction", "Paste here"), FText::GetEmpty(), EPrimaryContextGroup::Common);
2069       Вызывает ContextMenuBuilder.AddAction(NewAction)
2072     Вызывает GetCommentAction(ContextMenuBuilder, ContextMenuBuilder.CurrentGraph)
2073     Если (UObject* Metasound = MetasoundEditor->GetMetasoundObject())
2075       Объявляет — const FMetasoundAssetBase* MetasoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(Metasound);
2076       Вызывает check(MetasoundAsset)
2077       Записывает в GraphHandle значение MetasoundAsset->GetRootGraphHandle()
2079       Вызывает GetDataTypeInputNodeActions(ContextMenuBuilder, GraphHandle)
2080       Вызывает GetDataTypeOutputNodeActions(ContextMenuBuilder, GraphHandle)
2085 Вызывает GetFunctionActions(ContextMenuBuilder, VertexFilters, true /* bShowSelectedActions */, GraphHandle, ContextMenuBuilder.CurrentGraph)
2088 Если (OutputAccessType != EMetasoundFrontendVertexAccessType::Value)
2090   Вызывает GetVariableActions(ContextMenuBuilder, VertexFilters, true /* bShowSelectedActions */, GraphHandle)
2091   Вызывает GetConversionActions(ContextMenuBuilder, VertexFilters)
```

<a id="sym-678219"></a>

## UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2009 · function

```
UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30d02(FConstNodeHandle NodeHandle)
```

Лямбда AST · строки 2009–2016

```
2008 Захват лямбды — [&InputHandle]
2010 Объявляет — bool bHasConnectableOutput = false;
2011 Вызывает NodeHandle->IterateConstOutputs([&](FConstOutputHandle PotentialOutputHandle) { bHasConnectableOutput |= (InputHandle->CanConnectTo(*PotentialOutputHandle).Connectable == FConnectability::EConnectable::Yes); })
2015 Возвращает bHasConnectableOutput
```

<a id="sym-678220"></a>

## UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30d02::__anon9c1161a30e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2012 · function

```
UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30d02::__anon9c1161a30e02(FConstOutputHandle PotentialOutputHandle)
```

Лямбда AST · строки 2012–2014

```
2011 Захват лямбды — [&]
2013 Обновляет bHasConnectableOutput операцией |= с (InputHandle->CanConnectTo(*PotentialOutputHandle).Connectable == FConnectability::EConnectable::Yes)
```

<a id="sym-678221"></a>

## UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2041 · function

```
UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30f02(FConstNodeHandle NodeHandle)
```

Лямбда AST · строки 2041–2048

```
2040 Захват лямбды — [OutputHandle]
2042 Объявляет — bool bHasConnectableInput = false;
2043 Вызывает NodeHandle->IterateConstInputs([&](FConstInputHandle PotentialInputHandle) { bHasConnectableInput |= (PotentialInputHandle->CanConnectTo(*OutputHandle).Connectable == FConnectability::EConnectable::Yes); })
2047 Возвращает bHasConnectableInput
```

<a id="sym-678222"></a>

## UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30f02::__anon9c1161a31002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2044 · function

```
UMetasoundEditorGraphSchema::GetGraphContextActions::__anon9c1161a30f02::__anon9c1161a31002(FConstInputHandle PotentialInputHandle)
```

Лямбда AST · строки 2044–2046

```
2043 Захват лямбды — [&]
2045 Обновляет bHasConnectableInput операцией |= с (PotentialInputHandle->CanConnectTo(*OutputHandle).Connectable == FConnectability::EConnectable::Yes)
```

<a id="sym-678223"></a>

## UMetasoundEditorGraphSchema::GetContextMenuActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2095 · function

```
void UMetasoundEditorGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 2095–2175

```
2097 Объявляет — using namespace Metasound::Editor;
2098 Объявляет — using namespace Metasound::Frontend;
2100 Если (!Context->Pin && Context->Node && Context->Node->IsA<UMetasoundEditorGraphNode>())
2102   Объявляет — FToolMenuSection& Section = Menu->AddSection("MetasoundGraphSchemaNodeActions", LOCTEXT("NodeActionsMenuHeader", "Node Actions"));
2103   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
2104   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
2105   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
2106   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
2107   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Rename)
2108   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
2109   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().FindReferences, LOCTEXT("FindReferencesInGraph", "Find References In Graph"), LOCTEXT("FindReferencesInGraph_Tooltip", "Find References to the selected Node in the current Graph"), FSlateIcon())
2112   Вызывает Section.AddMenuEntry(FEditorCommands::Get().PromoteAllToInput)
2113   Вызывает Section.AddMenuEntry(FEditorCommands::Get().PromoteAllToCommonInputs)
2115   Объявляет — FToolMenuSection& OrganizationSection = Menu->FindOrAddSection("MetasoundGraphNodeActionsOrganization", LOCTEXT("NodeActionsOrganizationMenuHeader", "Organization"));
2119   Если (const UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Context->Node))
2121     Объявляет — FMetasoundFrontendVersionNumber HighestVersion = ExternalNode->FindHighestVersionInRegistry();
2122     Объявляет — Metasound::Frontend::FConstNodeHandle NodeHandle = ExternalNode->GetConstNodeHandle();
2123     Объявляет — const FMetasoundFrontendClassMetadata& Metadata = NodeHandle->GetClassMetadata();
2124     Объявляет — const bool bHasNewVersion = HighestVersion.IsValid() && HighestVersion > Metadata.GetVersion();
2126     Объявляет — const bool bIsAssetClass = IMetaSoundAssetManager::GetChecked().IsAssetClass(Metadata);
2127     Если (bHasNewVersion || bIsAssetClass)
2129       Вызывает Section.AddMenuEntry(FEditorCommands::Get().UpdateNodeClass)
2132     Объявляет — FMetasoundFrontendNodeStyle Style = NodeHandle->GetNodeStyle();
2133     Если (Style.bUnconnectedPinsHidden)
2135       Вызывает OrganizationSection.AddMenuEntry(FGraphEditorCommands::Get().ShowAllPins, LOCTEXT("ShowUnconnectedPins", "Show Unconnected Pins"), LOCTEXT("ShowUnconnectedPins_Tooltip", "Shows all pins with no connection"), FSlateIcon())
2139     Иначе
2141       Вызывает OrganizationSection.AddMenuEntry(FGraphEditorCommands::Get().HideNoConnectionPins)
2145 Иначе
2145   Если (Context->Pin && Context->Node && Context->Node->IsA<UMetasoundEditorGraphNode>())
2147     Объявляет — const UMetasoundEditorGraph* EdGraph = CastChecked<UMetasoundEditorGraph>(Context->Graph);
2148     Объявляет — UMetaSoundBuilderBase& Builder = Metasound::Engine::FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(EdGraph->GetMetasoundChecked());
2150     Если (Builder.GetConstBuilder().GetIsGraphEditable())
2152       Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Pin Actions");
2154       Если (Context->Pin->Direction == EGPD_Input)
2156         Вызывает Section.AddMenuEntry(FEditorCommands::Get().PromoteToInput)
2157         Вызывает Section.AddMenuEntry(FEditorCommands::Get().PromoteToVariable)
2158         Вызывает Section.AddMenuEntry(FEditorCommands::Get().PromoteToDeferredVariable)
2160       Иначе
2162         Вызывает Section.AddMenuEntry(FEditorCommands::Get().PromoteToOutput)
2163         Вызывает Section.AddMenuEntry(FEditorCommands::Get().PromoteToVariable)
2168 Вызывает Super::GetContextMenuActions(Menu, Context)
2170 Если (Context->Graph)
2172   Объявляет — FToolMenuSection& Section = Menu->AddSection("MetasoundGraphSchemaGraphActions", LOCTEXT("DevActionsMenuHeader", "Dev Actions"));
2173   Вызывает Section.AddMenuEntry(FEditorCommands::Get().CopySelectionAsConfiguratorCodeToClipboard)
```

<a id="sym-678224"></a>

## UMetasoundEditorGraphSchema::CreateDefaultNodesForGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2177 · function

```
void UMetasoundEditorGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 2177–2187

```
2179 Объявляет — const int32 RootNodeHeightOffset = -58;
2182 Объявляет — FGraphNodeCreator<UMetasoundEditorGraphNode> NodeCreator(Graph);
2183 Объявляет — UMetasoundEditorGraphNode* ResultRootNode = NodeCreator.CreateNode();
2184 Записывает в ResultRootNode->NodePosY значение RootNodeHeightOffset
2185 Вызывает NodeCreator.Finalize()
2186 Вызывает SetNodeMetaData(ResultRootNode, FNodeMetadata::DefaultGraphNode)
```

<a id="sym-678225"></a>

## UMetasoundEditorGraphSchema::CanCreateConnection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2189 · function

```
const FPinConnectionResponse UMetasoundEditorGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 2189–2313

```
2191 Объявляет — using namespace Metasound;
2194 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
2196   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both are on the same node"))
2200 Объявляет — const UEdGraphPin* InputPin = nullptr;
2201 Объявляет — const UEdGraphPin* OutputPin = nullptr;
2203 Если (!CategorizePinsByDirection(PinA, PinB, InputPin, OutputPin))
2205   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionIncompatible", "Directions are not compatible"))
2208 Если (ConnectionCausesLoop(InputPin, OutputPin))
2210   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop2", "Connection causes loop"))
2213 Объявляет — bool bConnectingNodesWithErrors = false;
2214 Объявляет — UEdGraphNode* InputNode = InputPin->GetOwningNode();
2215 Если (ensure(InputNode))
2217   Если (InputNode->ErrorType == EMessageSeverity::Error)
2219     Записывает в bConnectingNodesWithErrors значение true
2222 Объявляет — UEdGraphNode* OutputNode = InputPin->GetOwningNode();
2223 Если (ensure(OutputNode))
2225   Если (OutputNode->ErrorType == EMessageSeverity::Error)
2227     Записывает в bConnectingNodesWithErrors значение true
2231 Объявляет — Frontend::FConstInputHandle InputHandle = Editor::FGraphBuilder::GetConstInputHandleFromPin(InputPin);
2232 Объявляет — Frontend::FConstOutputHandle OutputHandle = Editor::FGraphBuilder::GetConstOutputHandleFromPin(OutputPin);
2234 Объявляет — const bool bInputValid = InputHandle->IsValid();
2235 Объявляет — const bool bOutputValid = OutputHandle->IsValid();
2236 Если (bInputValid && bOutputValid)
2238   Объявляет — Frontend::FConnectability Connectability = InputHandle->CanConnectTo(*OutputHandle);
2239   Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::No)
2241     Если (Frontend::FConnectability::EReason::IncompatibleDataTypes == Connectability.Reason)
2243       Объявляет — const FName InputType = InputHandle->GetDataType();
2244       Объявляет — const FName OutputType = OutputHandle->GetDataType();
2245       Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, FText::Format( LOCTEXT("ConnectionTypeIncompatibleFormat", "Output pin of type '{0}' cannot be connected to input pin of type '{1}'"), FText::FromName(OutputType), FText::FromName(InputType) ))
2251     Иначе
2251       Если (Frontend::FConnectability::EReason::CausesLoop == Connectability.Reason)
2253         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop1", "Connection causes loop"))
2255       Иначе
2255         Если (Frontend::FConnectability::EReason::IncompatibleAccessTypes == Connectability.Reason)
2257           Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionIncompatibleAccessTypes0", "Cannot create connection between incompatible access types. Constructor input pins can only be connected to constructor output pins."))
2259         Иначе
2261           Объявляет — const FName InputType = InputHandle->GetDataType();
2262           Объявляет — const FName OutputType = OutputHandle->GetDataType();
2263           Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, FText::Format( LOCTEXT("ConnectionNotAllowed", "'{0}' is not compatible with '{1}'"), FText::FromName(OutputType), FText::FromName(InputType) ))
2270   Иначе
2270     Если (Connectability.Connectable == Frontend::FConnectability::EConnectable::YesWithConverterNode)
2272       Если (Connectability.PossibleConverterNodeClasses.Num() == 0)
2274         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionIncompatibleAccessTypes1", "Conversion not supported between these types."))
2276       Иначе
2278         Объявляет — const FName InputType = InputHandle->GetDataType();
2279         Объявляет — const FName OutputType = OutputHandle->GetDataType();
2280         Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE_WITH_CONVERSION_NODE, FText::Format(LOCTEXT("ConversionSuccess", "Convert {0} to {1}."), FText::FromName(OutputType), FText::FromName(InputType) ))
2289   Если (!InputPin->LinkedTo.IsEmpty())
2291     Объявляет — ECanCreateConnectionResponse ReplyBreakOutputs;
2292     Если (InputPin == PinA)
2294       Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
2296     Иначе
2298       Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
2300     Возвращает FPinConnectionResponse(ReplyBreakOutputs, LOCTEXT("ConnectionReplace", "Replace existing connections"))
2303   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
2305 Иначе
2305   Если (bConnectingNodesWithErrors)
2307     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionCannotContainErrorNode", "Cannot create new connections with node containing errors."))
2309   Иначе
2311     Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionInternalError", "Internal error. Metasound node vertex handle mismatch."))
```

<a id="sym-678226"></a>

## UMetasoundEditorGraphSchema::OnPinConnectionDoubleCicked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2315 · function

```
void UMetasoundEditorGraphSchema::OnPinConnectionDoubleCicked(UEdGraphPin * PinA,UEdGraphPin * PinB,const FVector2f & GraphPosition) const
```

AST · строки 2315–2370

```
2317 Объявляет — using namespace Metasound;
2318 Объявляет — using namespace Metasound::Editor;
2319 Объявляет — using namespace Metasound::Frontend;
2321 Если (!PinA || !PinB)
2323   Завершает вызов без значения
2327 Объявляет — const FVector2f NodeSpacerSize(42.0f, 24.0f);
2328 Объявляет — const FVector2f KnotTopLeft = GraphPosition - (NodeSpacerSize * 0.5f);
2330 Объявляет — UMetasoundEditorGraph* ParentGraph = Cast<UMetasoundEditorGraph>(PinA->GetOwningNode()->GetGraph());
2331 Если (ParentGraph->IsEditable())
2333   Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(ParentGraph);
2334   Объявляет — UObject& ParentMetasound = MetaSoundGraph->GetMetasoundChecked();
2335   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&ParentMetasound);
2337   Объявляет — FName VertexDataType;
2338   Объявляет — const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(DocBuilder, PinA);
2339   Если (ensure(Vertex))
2341     Записывает в VertexDataType значение Vertex->TypeName
2343   Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("AddConnectNewRerouteNode", "Add & Connect {0} Reroute Node"), FText::FromName(VertexDataType)));
2345   Вызывает ParentMetasound.Modify()
2346   Вызывает ParentGraph->Modify()
2348   Объявляет — UEdGraphPin* OutputPin = PinA->Direction == EGPD_Output ? PinA : PinB;
2350   Объявляет — const FLinearColor* IconColor = nullptr;
2351   Объявляет — constexpr bool bShouldTransact = false;
2352   Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewReroute> RerouteAction = MakeShared<FMetasoundGraphSchemaAction_NewReroute>(IconColor, bShouldTransact);
2354   Объявляет — UEdGraphNode* NewNode = RerouteAction->PerformAction(ParentGraph, OutputPin, GraphPosition, true);
2356   Если (ensure(NewNode))
2358     Объявляет — UEdGraphPin** RerouteOutputPtr = NewNode->Pins.FindByPredicate([](const UEdGraphPin* Candidate) { return Candidate->Direction == EGPD_Output; });
2360     Если (ensure(*RerouteOutputPtr))
2362       Объявляет — constexpr bool bShouldBreakSingleTransact = false;
2363       Вызывает BreakSinglePinLink(PinA, PinB, bShouldBreakSingleTransact)
2365       Объявляет — UEdGraphPin* InputPin = PinA->Direction == EGPD_Input ? PinA : PinB;
2366       Вызывает ensure(TryCreateConnection(InputPin, *RerouteOutputPtr))
```

<a id="sym-678227"></a>

## UMetasoundEditorGraphSchema::OnPinConnectionDoubleCicked::__anon9c1161a31102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2358 · function

```
UMetasoundEditorGraphSchema::OnPinConnectionDoubleCicked::__anon9c1161a31102(const UEdGraphPin* Candidate)
```

Лямбда AST · строки 2358–2358

```
2358 Захват лямбды — []
2358 Возвращает Candidate->Direction == EGPD_Output
```

<a id="sym-678228"></a>

## UMetasoundEditorGraphSchema::TryCreateConnection

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2372 · function

```
bool UMetasoundEditorGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 2372–2463

```
2374 Объявляет — using namespace Metasound::Editor;
2375 Объявляет — using namespace Metasound::Frontend;
2377 Если (!ensure(PinA && PinB))
2379   Возвращает false
2382 Объявляет — UEdGraphPin* InputPin = nullptr;
2383 Объявляет — UEdGraphPin* OutputPin = nullptr;
2384 Если (!CategorizePinsByDirection(PinA, PinB, InputPin, OutputPin))
2386   Возвращает false
2389 Если (!ensure(InputPin && OutputPin))
2391   Возвращает false
2394 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MetasoundConnect", "Connect Pins"));
2396 Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(InputPin);
2397 Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(OutputPin);
2398 Объявляет — FConnectability Connectability = InputHandle->CanConnectTo(*OutputHandle);
2399 Если (Connectability.Connectable == FConnectability::EConnectable::YesWithConverterNode)
2401   Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(InputPin->GetOwningNode()->GetGraph());
2402   Объявляет — UObject& ParentMetaSound = MetaSoundGraph->GetMetasoundChecked();
2404   Вызывает MetaSoundGraph->Modify()
2405   Вызывает ParentMetaSound.Modify()
2407   Если (Connectability.PossibleConverterNodeClasses.Num() == 0)
2409     Возвращает false
2411   Объявляет — FNodeRegistryKey NodeKey = Connectability.PossibleConverterNodeClasses.Last().NodeKey;
2413   Объявляет — FMetasoundFrontendClassMetadata Metadata;
2414   Вызывает Metadata.SetClassName(NodeKey.ClassName)
2415   Вызывает Metadata.SetType(NodeKey.Type)
2417   Если (UMetasoundEditorGraphExternalNode* NewGraphNode = FGraphBuilder::AddExternalNode(ParentMetaSound, Metadata, false))
2419     Объявляет — UEdGraphNode* InputNode = InputPin->GetOwningNode();
2420     Объявляет — UEdGraphNode* OutputNode = OutputPin->GetOwningNode();
2422     Вызывает OutputPin->Modify()
2424     Объявляет — FVector2f Location = FVector2f::ZeroVector;
2425     Обновляет Location операцией += с FVector2f(InputNode->NodePosX, InputNode->NodePosY)
2426     Обновляет Location операцией += с FVector2f(OutputNode->NodePosX, OutputNode->NodePosY)
2427     Обновляет Location операцией *= с 0.5f
2429     Вызывает NewGraphNode->Modify()
2430     Вызывает NewGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(Location))
2431     Вызывает NewGraphNode->SyncLocationFromFrontendNode()
2433     Вызывает SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*NewGraphNode, InputPin)
2434     Вызывает SchemaPrivate::TryConnectNewNodeToMatchingDataTypePin(*NewGraphNode, OutputPin)
2436     Возвращает true
2439   Возвращает false
2445 Объявляет — UEdGraphNode* PinANode = PinA->GetOwningNode();
2446 Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(PinANode->GetGraph());
2447 Вызывает Graph->GetMetasoundChecked().Modify()
2450 Если (!UEdGraphSchema::TryCreateConnection(PinA, PinB))
2452   Возвращает false
2455 Если (!FGraphBuilder::ConnectNodes(*InputPin, *OutputPin, false /* bConnectEdPins */))
2457   Возвращает false
2460 Вызывает FGraphBuilder::GetOutermostMetaSoundChecked(*Graph).GetModifyContext().SetDocumentModified()
2462 Возвращает true
```

<a id="sym-678229"></a>

## UMetasoundEditorGraphSchema::TrySetDefaultObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2465 · function

```
void UMetasoundEditorGraphSchema::TrySetDefaultObject(UEdGraphPin & Pin,UObject * NewDefaultObject,bool bInMarkAsModified) const
```

AST · строки 2465–2479

```
2467 Объявляет — using namespace Metasound::Editor;
2469 Если (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Pin.GetOwningNode()))
2471   Если (Node->GetPinDataTypeInfo(Pin).PreferredLiteralType == Metasound::ELiteralType::UObjectProxy)
2473     Вызывает TrySetDefaultValue(Pin, NewDefaultObject ? NewDefaultObject->GetPathName() : FString(), bInMarkAsModified)
2474     Завершает вызов без значения
2478 Вызывает Super::TrySetDefaultObject(Pin, NewDefaultObject, bInMarkAsModified)
```

<a id="sym-678230"></a>

## UMetasoundEditorGraphSchema::TrySetDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2481 · function

```
void UMetasoundEditorGraphSchema::TrySetDefaultValue(UEdGraphPin & Pin,const FString & InNewDefaultValue,bool bInMarkAsModified) const
```

AST · строки 2481–2503

```
2483 Если (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Pin.GetOwningNode()))
2485   Если (Node->GetPinDataTypeInfo(Pin).PreferredLiteralType == Metasound::ELiteralType::UObjectProxy)
2487     Объявляет — FSoftObjectPath Path = InNewDefaultValue;
2488     Объявляет — const TSet<FString> DisallowedClassNames = Node->GetDisallowedPinClassNames(Pin);
2489     Если (UObject* Object = Path.TryLoad())
2491       Если (UClass* Class = Object->GetClass())
2493         Если (DisallowedClassNames.Contains(Class->GetClassPathName().ToString()))
2495           Завершает вызов без значения
2502 Возвращает Super::TrySetDefaultValue(Pin, InNewDefaultValue, bInMarkAsModified)
```

<a id="sym-678231"></a>

## UMetasoundEditorGraphSchema::SafeDeleteNodeFromGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2505 · function

```
bool UMetasoundEditorGraphSchema::SafeDeleteNodeFromGraph(UEdGraph * Graph,UEdGraphNode * InNodeToDelete) const
```

AST · строки 2505–2520

```
2507 Объявляет — using namespace Metasound::Editor;
2509 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = Cast<UMetasoundEditorGraph>(Graph);
2510 Если (!InNodeToDelete || !MetaSoundGraph || InNodeToDelete->GetGraph() != Graph)
2512   Возвращает false
2515 Объявляет — UObject& MetaSound = MetaSoundGraph->GetMetasoundChecked();
2516 Вызывает MetaSound.Modify()
2517 Вызывает Graph->Modify()
2519 Возвращает FGraphBuilder::DeleteNode(*InNodeToDelete)
```

<a id="sym-678232"></a>

## UMetasoundEditorGraphSchema::ShouldHidePinDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2522 · function

```
bool UMetasoundEditorGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

AST · строки 2522–2546

```
2524 Объявляет — using namespace Metasound::Editor;
2525 Объявляет — using namespace Metasound::Frontend;
2527 Если (!Pin)
2529   Возвращает true
2532 Объявляет — UMetasoundEditorGraphNode* EdNode = CastChecked<UMetasoundEditorGraphNode>(Pin->GetOwningNode());
2533 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = EdNode->GetBuilderChecked().GetBuilder();
2534 Объявляет — FMetasoundFrontendVertexHandle InputVertexHandle = FGraphBuilder::GetPinVertexHandle(Builder, Pin);
2536 Если (const FMetasoundFrontendNode* Node = Builder.FindNode(InputVertexHandle.NodeID))
2538   Если (const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID))
2540     Возвращает !Class->Style.Display.bShowLiterals
2545 Возвращает false
```

<a id="sym-678233"></a>

## UMetasoundEditorGraphSchema::GetPinDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2548 · function

```
FText UMetasoundEditorGraphSchema::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 2548–2663

```
2550 Объявляет — using namespace Metasound::Frontend;
2551 Объявляет — using namespace Metasound::Editor;
2553 Вызывает check(Pin)
2555 Объявляет — UMetasoundEditorGraphNode* EdNode = CastChecked<UMetasoundEditorGraphNode>(Pin->GetOwningNode());
2556 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = EdNode->GetBuilderChecked().GetBuilder();
2558 Объявляет — const FMetasoundFrontendNode* Node = Builder.FindNode(EdNode->GetNodeID());
2559 Если (!Node)
2561   Возвращает Super::GetPinDisplayName(Pin)
2564 Объявляет — const FMetasoundFrontendClass* Class = Builder.FindDependency(Node->ClassID);
2565 Если (!Class)
2567   Возвращает Super::GetPinDisplayName(Pin)
2570 Объявляет — const EMetasoundFrontendClassType ClassType = Class->Metadata.GetType();
2571 Выбор ветви — switch (ClassType)
2573   Ветка EMetasoundFrontendClassType::Input
2574   Ветка EMetasoundFrontendClassType::Output
2575   Ветка EMetasoundFrontendClassType::Variable
2576   Ветка EMetasoundFrontendClassType::VariableAccessor
2577   Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
2578   Ветка EMetasoundFrontendClassType::VariableMutator
2580     Объявляет — UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(EdNode);
2581     Если (ensure(MemberNode))
2583       Объявляет — UMetasoundEditorGraphMember* Member = MemberNode->GetMember();
2584       Если (ensure(Member))
2586         Возвращает Member->GetDisplayName()
2590     Выходит из ближайшего цикла или switch — break;
2592   Ветка EMetasoundFrontendClassType::Literal
2593   Ветка EMetasoundFrontendClassType::External
2595     Объявляет — auto PinMatchesClassVertex = [&Pin](const FMetasoundFrontendClassVertex& OtherVertex) { return OtherVertex.Name == Pin->GetFName(); };
2596     Объявляет — const FMetasoundFrontendVertex* Vertex = nullptr;
2597     Объявляет — const FMetasoundFrontendClassVertex* ClassVertex = nullptr;
2598     Объявляет — const FMetasoundFrontendClassInterface& ClassInterface = Class->GetInterfaceForNode(*Node);
2599     Если (Pin->Direction == EGPD_Input)
2601       Записывает в Vertex значение Builder.FindNodeInput(EdNode->GetNodeID(), Pin->GetFName())
2602       Записывает в ClassVertex значение ClassInterface.Inputs.FindByPredicate(PinMatchesClassVertex)
2604     Иначе
2606       Записывает в Vertex значение Builder.FindNodeOutput(EdNode->GetNodeID(), Pin->GetFName())
2607       Записывает в ClassVertex значение ClassInterface.Outputs.FindByPredicate(PinMatchesClassVertex)
2610     Если (Vertex && ClassVertex)
2612       Объявляет — FName Namespace, ParamName;
2613       Вызывает ClassVertex->SplitName(Namespace, ParamName)
2614       Объявляет — const FText DisplayName = ClassVertex->Metadata.GetDisplayName();
2615       Если (DisplayName.IsEmptyOrWhitespace())
2617         Если (Namespace.IsNone())
2619           Возвращает FText::FromName(ParamName)
2621         Иначе
2623           Возвращает FText::Format( LOCTEXT("ClassMetadataDisplayNameWithNamespaceFormat", "{0} ({1})"), FText::FromName(ParamName), FText::FromName(Namespace) )
2631       Возвращает DisplayName
2634     Выходит из ближайшего цикла или switch — break;
2636   Ветка EMetasoundFrontendClassType::Template
2638     Объявляет — const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(Class->Metadata.GetClassName());
2639     Если (ensure(Template))
2641       Если (Pin->Direction == EGPD_Input)
2643         Возвращает Template->GetInputVertexDisplayName(Builder, Builder.GetBuildPageID(), Node->GetID(), Pin->GetFName())
2645       Иначе
2647         Возвращает Template->GetOutputVertexDisplayName(Builder, Builder.GetBuildPageID(), Node->GetID(), Pin->GetFName())
2651     Выходит из ближайшего цикла или switch — break;
2653   Ветка EMetasoundFrontendClassType::Graph
2654   Ветка EMetasoundFrontendClassType::Invalid
2655   Ветка default
2657     Операция — static_assert(static_cast<int32>(EMetasoundFrontendClassType::Invalid) == 10, "Possible missing EMetasoundFrontendClassType case coverage");
2659     Выходит из ближайшего цикла или switch — break;
2662 Возвращает Super::GetPinDisplayName(Pin)
```

<a id="sym-678234"></a>

## UMetasoundEditorGraphSchema::GetPinDisplayName::__anon9c1161a31202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2595 · function

```
UMetasoundEditorGraphSchema::GetPinDisplayName::__anon9c1161a31202(const FMetasoundFrontendClassVertex& OtherVertex)
```

Лямбда AST · строки 2595–2595

```
2595 Захват лямбды — [&Pin]
2595 Возвращает OtherVertex.Name == Pin->GetFName()
```

<a id="sym-678235"></a>

## UMetasoundEditorGraphSchema::GetActionFilteredWeight

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2665 · function

```
float UMetasoundEditorGraphSchema::GetActionFilteredWeight(const FEdGraphSchemaAction & InCurrentAction,const TArray<FString> & InFilterTerms,const TArray<FString> & InSanitizedFilterTerms,const TArray<UEdGraphPin * > & DraggedFromPins) const
```

AST · строки 2665–2684

```
2668 Объявляет — using namespace Metasound::Editor;
2674 Объявляет — const float BaseWeight = Super::GetActionFilteredWeight(InCurrentAction, InFilterTerms, InSanitizedFilterTerms, DraggedFromPins);
2675 Если (static_cast<int32>(EPrimaryContextGroup::Recents) <= InCurrentAction.GetGrouping() && InCurrentAction.GetGrouping() < static_cast<int32>(EPrimaryContextGroup::Common))
2678   Объявляет — constexpr int32 RecentsOffset = static_cast<int32>(EPrimaryContextGroup::Recents);
2679   Возвращает BaseWeight + RecentsOffset * 100000.0f + (InCurrentAction.GetGrouping() - RecentsOffset) * 10000.0f
2683 Возвращает BaseWeight + InCurrentAction.GetGrouping() * 100000.0f
```

<a id="sym-678236"></a>

## UMetasoundEditorGraphSchema::GetPinTypeColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2686 · function

```
FLinearColor UMetasoundEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 2686–2689

```
2688 Возвращает Metasound::Editor::FMetaSoundGraphPanelPinFactory::GetChecked()->GetPinColor(PinType)
```

<a id="sym-678237"></a>

## UMetasoundEditorGraphSchema::BreakNodeLinks

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2691 · function

```
void UMetasoundEditorGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

Передаёт управление BreakNodeLinks с аргументами TargetNode, true /* bShouldActuallyTransact */. Сам вызов записан как отдельная инструкция.

AST · строки 2691–2694

```
2693 Вызывает BreakNodeLinks(TargetNode, true /* bShouldActuallyTransact */)
```

<a id="sym-678238"></a>

## UMetasoundEditorGraphSchema::BreakNodeLinks

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2696 · function

```
void UMetasoundEditorGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode,bool bShouldActuallyTransact) const
```

AST · строки 2696–2712

```
2698 Объявляет — using namespace Metasound::Editor;
2700 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakNodeLinks", "Break Node Links"), bShouldActuallyTransact);
2701 Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(TargetNode.GetGraph());
2702 Вызывает Graph->GetMetasoundChecked().Modify()
2703 Вызывает TargetNode.Modify()
2705 Объявляет — TArray<UEdGraphPin*> Pins = TargetNode.GetAllPins();
2706 Перебор — for (UEdGraphPin* Pin : Pins)
2708   Вызывает FGraphBuilder::DisconnectPinVertex(*Pin)
2709   Вызывает Super::BreakPinLinks(*Pin, false /* bSendsNodeNotifcation */)
2711 Вызывает Super::BreakNodeLinks(TargetNode)
```

<a id="sym-678239"></a>

## UMetasoundEditorGraphSchema::BreakPinLinks

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2714 · function

```
void UMetasoundEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 2714–2726

```
2716 Объявляет — using namespace Metasound::Editor;
2717 Объявляет — using namespace Metasound::Frontend;
2719 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakPinLinks", "Break Pin Links"));
2720 Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(TargetPin.GetOwningNode()->GetGraph());
2721 Вызывает Graph->GetMetasoundChecked().Modify()
2722 Вызывает TargetPin.Modify()
2724 Вызывает FGraphBuilder::DisconnectPinVertex(TargetPin)
2725 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotifcation)
```

<a id="sym-678240"></a>

## UMetasoundEditorGraphSchema::BreakSinglePinLink

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2728 · function

```
void UMetasoundEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

Передаёт управление BreakSinglePinLink с аргументами SourcePin, TargetPin, true. Сам вызов записан как отдельная инструкция.

AST · строки 2728–2731

```
2730 Вызывает BreakSinglePinLink(SourcePin, TargetPin, true)
```

<a id="sym-678241"></a>

## UMetasoundEditorGraphSchema::BreakSinglePinLink

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2733 · function

```
void UMetasoundEditorGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin,bool bShouldTransact) const
```

AST · строки 2733–2771

```
2735 Объявляет — using namespace Metasound::Editor;
2737 Объявляет — UEdGraphPin* InputPin = nullptr;
2738 Объявляет — UEdGraphPin* OutputPin = nullptr;
2739 Если (!SourcePin || !TargetPin || !SourcePin->LinkedTo.Contains(TargetPin) || !TargetPin->LinkedTo.Contains(SourcePin))
2741   Завершает вызов без значения
2744 Если (SourcePin->Direction == EGPD_Input)
2746   Записывает в InputPin значение SourcePin
2748 Иначе
2748   Если (TargetPin->Direction == EGPD_Input)
2750     Записывает в InputPin значение TargetPin
2752   Иначе
2754     Завершает вызов без значения
2757 Объявляет — UEdGraphNode* OwningNode = InputPin->GetOwningNode();
2758 Если (!OwningNode)
2760   Завершает вызов без значения
2763 Объявляет — const FScopedTransaction Transaction(LOCTEXT("BreakSinglePinLink", "Break Single Pin Link"), bShouldTransact);
2764 Объявляет — UMetasoundEditorGraph* Graph = CastChecked<UMetasoundEditorGraph>(OwningNode->GetGraph());
2765 Вызывает Graph->GetMetasoundChecked().Modify()
2766 Вызывает SourcePin->Modify()
2767 Вызывает TargetPin->Modify()
2769 Вызывает FGraphBuilder::DisconnectPinVertex(*InputPin)
2770 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
```

<a id="sym-678242"></a>

## UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2773 · function

```
bool UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString * OutTooltipText) const
```

AST · строки 2773–2890

```
2775 Объявляет — using namespace Metasound;
2776 Объявляет — using namespace Metasound::Editor;
2777 Объявляет — using namespace Metasound::Frontend;
2779 Объявляет — bool bIsValid = true;
2780 Объявляет — FString OutReasonText;
2782 Если (!HoverGraph)
2784   Возвращает false
2787 Записывает в OutReasonText значение LOCTEXT("AddNonMetaSoundToGraph", "Add asset reference(s) to graph. \n Drop for node with new connected input \n Shift + Drop for node with asset(s) set on node \n Alt + Drop for new input").ToString()
2789 Объявляет — const UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(HoverGraph);
2790 Объявляет — const UObject& MetaSound = MetaSoundGraph->GetMetasoundChecked();
2792 Объявляет — const FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound);
2793 Вызывает check(MetaSoundAsset)
2795 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(MetaSoundGraph);
2797 Объявляет — UClass* CurrentNonMetaSoundClass = nullptr;
2798 Перебор — for (const FAssetData& Data : Assets)
2800   Объявляет — UClass* AssetClass = Data.GetClass();
2801   Вызывает check(AssetClass)
2802   Объявляет — static const FString MixedTypeErrorText = LOCTEXT("NotAllSameType", "Asset(s) must all be MetaSound types or a single type.").ToString();
2805   Объявляет — const bool bIsRegisteredMetaSoundClass = IMetasoundUObjectRegistry::Get().IsRegisteredClass(*AssetClass);
2806   Если (bIsRegisteredMetaSoundClass)
2809     Если (CurrentNonMetaSoundClass)
2811       Записывает в bIsValid значение false
2812       Записывает в OutReasonText значение MixedTypeErrorText
2813       Выходит из ближайшего цикла или switch — break;
2815     Если (UObject* DroppedObject = Data.GetAsset())
2817       Объявляет — FMetasoundAssetBase* DroppedMetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(DroppedObject);
2818       Если (!DroppedMetaSoundAsset)
2820         Записывает в bIsValid значение false
2821         Записывает в OutReasonText значение LOCTEXT("NotAllReferenceableMetaSounds", "Asset(s) not (all) MetaSound(s) that can be referenced.").ToString()
2822         Выходит из ближайшего цикла или switch — break;
2825       Если (MetaSoundAsset->AddingReferenceCausesLoop(*DroppedMetaSoundAsset))
2827         Записывает в bIsValid значение false
2828         Записывает в OutReasonText значение LOCTEXT("AddingMetaSoundWouldCauseLoop", "Cannot add asset(s) that would create a reference loop/loops.").ToString()
2829         Выходит из ближайшего цикла или switch — break;
2832       Объявляет — const EMetasoundFrontendClassAccessFlags DroppedAccessFlags = DroppedMetaSoundAsset->GetConstDocumentChecked().RootGraph.Metadata.GetAccessFlags();
2833       Если (!EnumHasAnyFlags(DroppedAccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
2835         Записывает в bIsValid значение false
2836         Записывает в OutReasonText значение LOCTEXT("NotAllAccessibleMetaSounds", "Asset(s) do not contain access flag 'Reference' (see 'Access Flags'). Cannot reference provided MetaSound Asset.").ToString()
2837         Выходит из ближайшего цикла или switch — break;
2840       Объявляет — FText FailureReason;
2841       Если (AssetReferenceFilter.IsValid() && !AssetReferenceFilter->PassesFilter(Data, &FailureReason))
2843         Записывает в bIsValid значение false
2844         Записывает в OutReasonText значение FailureReason.ToString()
2845         Выходит из ближайшего цикла или switch — break;
2847       Записывает в OutReasonText значение LOCTEXT("AddMetaSoundToGraph", "Add MetaSound reference(s) to graph.").ToString()
2849     Иначе
2851       Записывает в bIsValid значение false
2852       Записывает в OutReasonText значение LOCTEXT("AssetNotFound", "Asset(s) not found.").ToString()
2853       Выходит из ближайшего цикла или switch — break;
2858   Иначе
2860     Объявляет — FDataTypeRegistryInfo Info;
2861     Объявляет — const bool bFoundType = IDataTypeRegistry::Get().GetDataTypeInfo(AssetClass, Info);
2862     Если (bFoundType && Info.IsDataTypeProxyParsable())
2864       Если (!CurrentNonMetaSoundClass)
2866         Записывает в CurrentNonMetaSoundClass значение AssetClass
2867         Переходит к следующей итерации — continue;
2869       Иначе
2869         Если (CurrentNonMetaSoundClass != AssetClass)
2871           Записывает в bIsValid значение false
2872           Записывает в OutReasonText значение MixedTypeErrorText
2873           Выходит из ближайшего цикла или switch — break;
2877     Иначе
2879       Записывает в bIsValid значение false
2880       Записывает в OutReasonText значение LOCTEXT("NotRegisteredType", "Asset type(s) not registered for use in MetaSounds.").ToString()
2885 Если (OutTooltipText)
2887   Записывает в *OutTooltipText значение OutReasonText
2889 Возвращает bIsValid
```

<a id="sym-678243"></a>

## UMetasoundEditorGraphSchema::GetAssetsGraphHoverMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2892 · function

```
void UMetasoundEditorGraphSchema::GetAssetsGraphHoverMessage(const TArray<FAssetData> & Assets,const UEdGraph * HoverGraph,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 2892–2900

```
2894 Объявляет — using namespace Metasound;
2895 Объявляет — using namespace Metasound::Editor;
2896 Объявляет — using namespace Metasound::Frontend;
2898 Записывает в OutOkIcon значение ValidateDroppedAssetsOnGraph(Assets, HoverGraph, &OutTooltipText)
2899 Завершает вызов без значения
```

<a id="sym-678244"></a>

## UMetasoundEditorGraphSchema::GetAssetsPinHoverMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2902 · function

```
void UMetasoundEditorGraphSchema::GetAssetsPinHoverMessage(const TArray<FAssetData> & Assets,const UEdGraphPin * HoverPin,FString & OutTooltipText,bool & OutOkIcon) const
```

AST · строки 2902–2905

```
2904 Записывает в OutOkIcon значение ValidateDroppedAssetsOnPin(Assets, HoverPin, &OutTooltipText)
```

<a id="sym-678245"></a>

## UMetasoundEditorGraphSchema::DroppedAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2907 · function

```
void UMetasoundEditorGraphSchema::DroppedAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraph * Graph) const
```

AST · строки 2907–2945

```
2909 Объявляет — using namespace Metasound;
2910 Объявляет — using namespace Metasound::Engine;
2911 Объявляет — using namespace Metasound::Editor;
2913 Объявляет — const bool bIsValid = ValidateDroppedAssetsOnGraph(Assets, Graph);
2914 Если (!bIsValid)
2916   Завершает вызов без значения
2920 Объявляет — UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(Graph);
2921 Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(MetaSoundGraph);
2922 Объявляет — TArray<FMetasoundAssetBase*> MetaSoundAssets;
2923 Вызывает Algo::Transform(Assets, MetaSoundAssets, [&AssetReferenceFilter](const FAssetData& DroppedAsset) { if (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(DroppedAsset)) { if (UObject* DroppedObject = DroppedAsset.GetAsset()) { return IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(DroppedObject); } } return static_cast<FMetasoundAssetBase*>(nullptr); })
2936 Если (MetaSoundAssets.ContainsByPredicate([](FMetasoundAssetBase* Asset) { return Asset != nullptr; }))
2938   Вызывает DroppedMetaSoundAssetsOnGraph(MetaSoundAssets, GraphPosition, MetaSoundGraph)
2941 Иначе
2943   Вызывает DroppedNonMetaSoundAssetsOnGraph(Assets, GraphPosition, MetaSoundGraph)
```

<a id="sym-678246"></a>

## UMetasoundEditorGraphSchema::DroppedAssetsOnGraph::__anon9c1161a31302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2924 · function

```
UMetasoundEditorGraphSchema::DroppedAssetsOnGraph::__anon9c1161a31302(const FAssetData& DroppedAsset)
```

Лямбда AST · строки 2924–2933

```
2923 Захват лямбды — [&AssetReferenceFilter]
2925 Если (!AssetReferenceFilter.IsValid() || AssetReferenceFilter->PassesFilter(DroppedAsset))
2927   Если (UObject* DroppedObject = DroppedAsset.GetAsset())
2929     Возвращает IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(DroppedObject)
2932 Возвращает static_cast<FMetasoundAssetBase*>(nullptr)
```

<a id="sym-678247"></a>

## UMetasoundEditorGraphSchema::DroppedAssetsOnGraph::__anon9c1161a31402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2936 · function

```
UMetasoundEditorGraphSchema::DroppedAssetsOnGraph::__anon9c1161a31402(FMetasoundAssetBase* Asset)
```

Лямбда AST · строки 2936–2936

```
2936 Захват лямбды — []
2936 Возвращает Asset != nullptr
```

<a id="sym-678248"></a>

## UMetasoundEditorGraphSchema::DroppedMetaSoundAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 2947 · function

```
void UMetasoundEditorGraphSchema::DroppedMetaSoundAssetsOnGraph(const TArray<FMetasoundAssetBase * > & MetaSoundAssets,const FVector2f & GraphPosition,UMetasoundEditorGraph * MetaSoundGraph) const
```

AST · строки 2947–3001

```
2949 Объявляет — using namespace Metasound;
2950 Объявляет — using namespace Metasound::Engine;
2951 Объявляет — using namespace Metasound::Frontend;
2952 Объявляет — using namespace Metasound::Editor;
2954 Объявляет — bool bTransactionSucceeded = false;
2955 Объявляет — bool bModifiedObjects = false;
2956 Вызывает check(MetaSoundGraph)
2957 Объявляет — UObject& MetaSound = MetaSoundGraph->GetMetasoundChecked();
2959 Объявляет — FMetasoundAssetBase* MetaSoundAsset = IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(&MetaSound);
2960 Вызывает check(MetaSoundAsset)
2961 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
2962 Объявляет — EMetaSoundBuilderResult Result = EMetaSoundBuilderResult::Failed;
2964 Объявляет — FScopedTransaction Transaction(LOCTEXT("DropMetaSoundOnGraph", "Drop MetaSound On Graph"));
2965 Перебор — for (FMetasoundAssetBase* DroppedMetaSoundAsset : MetaSoundAssets)
2967   Если (DroppedMetaSoundAsset)
2969     Объявляет — const EMetasoundFrontendClassAccessFlags DroppedAccessFlags = DroppedMetaSoundAsset->GetConstDocumentChecked().RootGraph.Metadata.GetAccessFlags();
2970     Если (!EnumHasAnyFlags(DroppedAccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
2972       Переходит к следующей итерации — continue;
2975     Если (MetaSoundAsset->AddingReferenceCausesLoop(*DroppedMetaSoundAsset))
2977       Переходит к следующей итерации — continue;
2980     Если (!bModifiedObjects)
2982       Вызывает MetaSound.Modify()
2983       Вызывает MetaSoundGraph->Modify()
2984       Записывает в bModifiedObjects значение true
2987     Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DroppedDocInterface(DroppedMetaSoundAsset->GetOwningAsset());
2988     Объявляет — FMetaSoundNodeHandle NodeHandle = Builder.AddNode(DroppedDocInterface, Result);
2989     Если (ensure(Result == EMetaSoundBuilderResult::Succeeded))
2991       Вызывает Builder.SetNodeLocation(NodeHandle.NodeID, FDeprecateSlateVector2D(GraphPosition), Result)
2992       Записывает в bTransactionSucceeded значение ensure(Result == EMetaSoundBuilderResult::Succeeded)
2997 Если (!bTransactionSucceeded)
2999   Вызывает Transaction.Cancel()
```

<a id="sym-678249"></a>

## UMetasoundEditorGraphSchema::DroppedNonMetaSoundAssetsOnGraph

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3003 · function

```
void UMetasoundEditorGraphSchema::DroppedNonMetaSoundAssetsOnGraph(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UMetasoundEditorGraph * MetaSoundGraph) const
```

AST · строки 3003–3100

```
3005 Объявляет — using namespace Metasound;
3006 Объявляет — using namespace Metasound::Engine;
3007 Объявляет — using namespace Metasound::Frontend;
3008 Объявляет — using namespace Metasound::Editor;
3010 Объявляет — bool bModifiedObjects = false;
3011 Вызывает check(MetaSoundGraph)
3012 Объявляет — UObject& MetaSound = MetaSoundGraph->GetMetasoundChecked();
3013 Объявляет — FScopedTransaction Transaction(LOCTEXT("DropAssetOnGraph", "Drop Asset On Graph"));
3016 Объявляет — FName DataType;
3017 Объявляет — TArray<UObject*> DroppedObjects;
3018 Перебор — for (const FAssetData& DroppedAsset : Assets)
3020   Если (UObject* DroppedObject = DroppedAsset.GetAsset())
3022     Если (!bModifiedObjects)
3024       Вызывает MetaSound.Modify()
3025       Вызывает MetaSoundGraph->Modify()
3026       Записывает в bModifiedObjects значение true
3028     Объявляет — FDataTypeRegistryInfo Info;
3029     Если (IDataTypeRegistry::Get().GetDataTypeInfo(DroppedObject, Info))
3031       Если (Info.IsDataTypeProxyParsable())
3033         Если (DataType.IsNone())
3035           Записывает в DataType значение Info.DataTypeName
3038         Если (ensure(DataType == Info.DataTypeName))
3040           Вызывает DroppedObjects.Add(DroppedObject)
3048 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*MetaSoundGraph);
3049 Если (MetasoundEditor.IsValid() && DroppedObjects.Num() > 0)
3051   Объявляет — TSharedPtr<SGraphEditor> GraphEditor = MetasoundEditor->GetGraphEditor();
3052   Если (GraphEditor.IsValid())
3054     Если (DroppedObjects.Num() > 1)
3056       Записывает в DataType значение CreateArrayTypeNameFromElementTypeName(DataType)
3058     Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
3060     Если (ModifierKeys.IsAltDown())
3062       Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
3063       Если (DroppedObjects.Num() == 1)
3065         Вызывает DefaultLiteral.Set(DroppedObjects[0])
3067       Иначе
3069         Вызывает DefaultLiteral.Set(DroppedObjects)
3071       Вызывает SchemaUtils::AddNewGraphInput(DataType, DefaultLiteral, MetaSoundGraph, GraphPosition, /*bSelectNewNode*/true)
3074     Иначе
3076       Если (SGraphPanel* GraphPanel = GraphEditor->GetGraphPanel())
3079         Объявляет — FDroppedObjectsInfo DroppedObjectsInfo = { .DroppedObjects = DroppedObjects, .ModifierKeys = ModifierKeys, .TypeName = DataType };
3085         Вызывает MetasoundEditor->SetDroppedObjectsInfo(MoveTemp(DroppedObjectsInfo))
3089         Объявляет — const FVector2f PanelPosition = (GraphPosition - GraphPanel->GetViewOffset()) * GraphPanel->GetZoomAmount();
3091         Объявляет — const FVector2f ScreenPosition = GraphPanel->GetTickSpaceGeometry().LocalToAbsolute(PanelPosition);
3092         Объявляет — const TSharedPtr<SWidget> MenuWidget = GraphPanel->SummonContextMenu(ScreenPosition, GraphPosition, {}, {}, {});
3093         Вызывает FSlateApplication::Get().SetKeyboardFocus(MenuWidget, EFocusCause::SetDirectly)
3095         Вызывает MetasoundEditor->ClearDroppedObjectsInfo()
```

<a id="sym-678250"></a>

## UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3102 · function

```
bool UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnPin(const TArray<FAssetData> & Assets,const UEdGraphPin * Pin,FString * OutTooltipText) const
```

AST · строки 3102–3172

```
3104 Объявляет — using namespace Metasound::Editor;
3105 Объявляет — using namespace Metasound::Frontend;
3107 Объявляет — const auto SetTooltipText = [&](FString InString) { if (OutTooltipText) { *OutTooltipText = InString; } };
3115 Если (Assets.Num() > 0)
3117   Если (Pin && Pin->Direction == EGPD_Input)
3119     Если (const UEdGraphNode* Node = Pin->GetOwningNode())
3121       Если (const UMetasoundEditorGraphNode* MetaSoundNode = Cast<UMetasoundEditorGraphNode>(Pin->GetOwningNode()))
3123         Объявляет — const FDataTypeRegistryInfo RegistryInfo = MetaSoundNode->GetPinDataTypeInfo(*Pin);
3124         Объявляет — const bool bAssetTypesMatch = SchemaPrivate::DataTypeSupportsAssetTypes(RegistryInfo, Assets);
3125         Если (bAssetTypesMatch)
3127           Объявляет — const TSharedPtr<IAssetReferenceFilter> AssetReferenceFilter = MakeAssetReferenceFilter(MetaSoundNode->GetGraph());
3128           Объявляет — FText FailureReason;
3129           Если (AssetReferenceFilter.IsValid())
3131             Перебор — for (const FAssetData& Asset : Assets)
3133               Если (!AssetReferenceFilter->PassesFilter(Asset, &FailureReason))
3135                 Вызывает SetTooltipText(FailureReason.ToString())
3136                 Возвращает false
3140           Если (Assets.Num() == 1)
3142             Если (Pin->HasAnyConnections())
3144               Вызывает SetTooltipText(LOCTEXT("PinAlreadyConnected", "Pin already has a connection").ToString())
3145               Возвращает false
3147             Вызывает SetTooltipText(FText::FormatOrdered(LOCTEXT("DropAsset", "Set to '{0}'"), FText::FromName(Assets[0].AssetName)).ToString())
3148             Возвращает true
3150           Иначе
3150             Если (Assets.Num() > 1)
3153               Вызывает SetTooltipText(LOCTEXT("DropMultipleAssetsAsInput", "Add assets as connected input").ToString())
3154               Возвращает true
3157         Иначе
3159           Вызывает SetTooltipText(FText::FormatOrdered(LOCTEXT("InvalidType", "'{0}': Type mismatch"), FText::FromName(Assets[0].AssetName)).ToString())
3161         Возвращает false
3164       Вызывает SetTooltipText(FText::FormatOrdered(LOCTEXT("DragDropNotSupported", "Node '{0}' does not support drag/drop"), FText::FromString(Node->GetName())).ToString())
3165       Возвращает false
3170 Вызывает SetTooltipText(LOCTEXT("InvalidAssetsOrPin", "Invalid asset(s) or input pin").ToString())
3171 Возвращает false
```

<a id="sym-678251"></a>

## UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnPin::__anon9c1161a31502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3108 · function

```
UMetasoundEditorGraphSchema::ValidateDroppedAssetsOnPin::__anon9c1161a31502(FString InString)
```

Лямбда AST · строки 3108–3113

```
3107 Захват лямбды — [&]
3109 Если (OutTooltipText)
3111   Записывает в *OutTooltipText значение InString
```

<a id="sym-678252"></a>

## UMetasoundEditorGraphSchema::DroppedAssetsOnPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3174 · function

```
void UMetasoundEditorGraphSchema::DroppedAssetsOnPin(const TArray<FAssetData> & Assets,const FVector2f & GraphPosition,UEdGraphPin * Pin) const
```

AST · строки 3174–3219

```
3176 Объявляет — using namespace Metasound::Editor;
3177 Объявляет — using namespace Metasound::Frontend;
3179 Если (!ValidateDroppedAssetsOnPin(Assets, Pin))
3181   Завершает вызов без значения
3184 Если (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Pin->GetOwningNode()))
3186   Объявляет — const FDataTypeRegistryInfo RegistryInfo = Node->GetPinDataTypeInfo(*Pin);
3187   Объявляет — const bool bAssetTypesMatch = SchemaPrivate::DataTypeSupportsAssetTypes(RegistryInfo, Assets);
3188   Если (bAssetTypesMatch)
3190     Если (Assets.Num() == 1 && !RegistryInfo.bIsArrayType)
3192       Объявляет — UObject* Object = Assets.Last().GetAsset();
3193       Если (Object)
3195         Объявляет — const FText TransactionText = FText::Format(LOCTEXT("ChangeDefaultObjectTransaction", "Set {0} to '{1}'"), Pin->GetDisplayName(), FText::FromName(Object->GetFName()));
3198         Объявляет — const FScopedTransaction Transaction(TransactionText);
3199         Вызывает Node->Modify()
3201         Объявляет — constexpr bool bMarkAsModified = true;
3202         Вызывает TrySetDefaultObject(*Pin, Object, bMarkAsModified)
3206     Иначе
3208       Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
3209       Объявляет — TArray<UObject*> Objects;
3210       Вызывает Algo::Transform(Assets, Objects, [](const FAssetData& AssetData) { return AssetData.GetAsset(); })
3214       Вызывает DefaultLiteral.Set(Objects)
3215       Вызывает SchemaUtils::PromoteToInput(Node->GetGraph(), Pin, FDeprecateSlateVector2D(GraphPosition) - DisplayStyle::NodeLayout::DefaultOffsetX, /*bSelectNewNode*/true, TOptional<FMetasoundFrontendLiteral>(MoveTemp(DefaultLiteral)))
```

<a id="sym-678253"></a>

## UMetasoundEditorGraphSchema::DroppedAssetsOnPin::__anon9c1161a31602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3211 · function

```
UMetasoundEditorGraphSchema::DroppedAssetsOnPin::__anon9c1161a31602(const FAssetData& AssetData)
```

Лямбда AST · строки 3211–3213

```
3211 Захват лямбды — []
3212 Возвращает AssetData.GetAsset()
```

<a id="sym-678254"></a>

## UMetasoundEditorGraphSchema::GetConversionActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3221 · function

```
void UMetasoundEditorGraphSchema::GetConversionActions(FGraphActionMenuBuilder & ActionMenuBuilder,Metasound::Editor::FActionVertexFilters AccessFilters,bool bShowSelectedActions) const
```

AST · строки 3221–3266

```
3223 Объявляет — using namespace Metasound;
3224 Объявляет — using namespace Metasound::Editor;
3226 Вызывает QueryNodeClasses([&](TUniquePtr<ISchemaQueryResult>&& Result) { if (Result->GetRegistryClassType() != EMetasoundFrontendClassType::External) { return; } if (AccessFilters.HasInputFilters()) { if (!Result->CanConnectOutputOfTypeAndAccess(AccessFilters.InputTypeName, AccessFilters.InputAccessType)) { return; } } if (AccessFilters.HasOutputFilters()) { if (!Result->CanConnectInputOfTypeAndAccess(AccessFilters.OutputTypeName, AccessFilters.OutputAccessType)) { return; } } const TArray<FText>& CategoryHierarchy = Result->GetCategoryHierarchy(); if (!CategoryHierarchy.IsEmpty() && !CategoryHierarchy[0].CompareTo(NodeCategories::Conversions)) { const FText Tooltip = Result->GetTooltip(); TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewNodeAction = MakeShared<FMetasoundGraphSchemaAction_NewNode> ( FText::Join(SchemaPrivate::CategoryDelim, CategoryHierarchy), Result->GetDisplayName(), Tooltip, EPrimaryContextGroup::Conversions, FText::Join(SchemaPrivate::KeywordDelim, Result->GetKeywords()) ); NewNodeAction->QueryResult = TSharedPtr<ISchemaQueryResult>(Result.Release()); ActionMenuBuilder.AddAction(NewNodeAction); } })
```

<a id="sym-678255"></a>

## UMetasoundEditorGraphSchema::GetConversionActions::__anon9c1161a31702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3227 · function

```
UMetasoundEditorGraphSchema::GetConversionActions::__anon9c1161a31702(TUniquePtr<ISchemaQueryResult>&& Result)
```

Лямбда AST · строки 3227–3265

```
3226 Захват лямбды — [&]
3228 Если (Result->GetRegistryClassType() != EMetasoundFrontendClassType::External)
3230   Завершает вызов без значения
3233 Если (AccessFilters.HasInputFilters())
3235   Если (!Result->CanConnectOutputOfTypeAndAccess(AccessFilters.InputTypeName, AccessFilters.InputAccessType))
3237     Завершает вызов без значения
3241 Если (AccessFilters.HasOutputFilters())
3243   Если (!Result->CanConnectInputOfTypeAndAccess(AccessFilters.OutputTypeName, AccessFilters.OutputAccessType))
3245     Завершает вызов без значения
3249 Объявляет — const TArray<FText>& CategoryHierarchy = Result->GetCategoryHierarchy();
3250 Если (!CategoryHierarchy.IsEmpty() && !CategoryHierarchy[0].CompareTo(NodeCategories::Conversions))
3252   Объявляет — const FText Tooltip = Result->GetTooltip();
3253   Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewNodeAction = MakeShared<FMetasoundGraphSchemaAction_NewNode> ( FText::Join(SchemaPrivate::CategoryDelim, CategoryHierarchy), Result->GetDisplayName(), Tooltip, EPrimaryContextGroup::Conversions, FText::Join(SchemaPrivate::KeywordDelim, Result->GetKeywords()) );
3262   Записывает в NewNodeAction->QueryResult значение TSharedPtr<ISchemaQueryResult>(Result.Release())
3263   Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
```

<a id="sym-678256"></a>

## UMetasoundEditorGraphSchema::GetDataTypeInputNodeActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3268 · function

```
void UMetasoundEditorGraphSchema::GetDataTypeInputNodeActions(FGraphContextMenuBuilder & ActionMenuBuilder,Metasound::Frontend::FConstGraphHandle InGraphHandle,Metasound::Editor::FInterfaceNodeFilterFunction InFilter,bool bShowSelectedActions) const
```

AST · строки 3268–3285

```
3270 Объявляет — using namespace Metasound::Editor;
3271 Объявляет — using namespace Metasound::Frontend;
3273 Объявляет — TArray<FConstNodeHandle> Inputs = InGraphHandle->GetConstInputNodes();
3274 Объявляет — const SchemaPrivate::FDataTypeActionQuery ActionQuery { ActionMenuBuilder, Inputs, InFilter, EPrimaryContextGroup::Inputs, SchemaPrivate::InputDisplayNameFormat, SchemaPrivate::InputTooltipFormat, bShowSelectedActions };
3284 Вызывает SchemaPrivate::GetDataTypeActions<FMetasoundGraphSchemaAction_NewInput>(ActionQuery)
```

<a id="sym-678257"></a>

## UMetasoundEditorGraphSchema::GetDataTypeOutputNodeActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3287 · function

```
void UMetasoundEditorGraphSchema::GetDataTypeOutputNodeActions(FGraphContextMenuBuilder & ActionMenuBuilder,Metasound::Frontend::FConstGraphHandle InGraphHandle,Metasound::Editor::FInterfaceNodeFilterFunction InFilter,bool bShowSelectedActions) const
```

AST · строки 3287–3322

```
3289 Объявляет — using namespace Metasound::Editor;
3290 Объявляет — using namespace Metasound::Frontend;
3292 Объявляет — TArray<FConstNodeHandle> Outputs = InGraphHandle->GetConstOutputNodes();
3297 Если (const UMetasoundEditorGraph* Graph = Cast<UMetasoundEditorGraph>(ActionMenuBuilder.CurrentGraph))
3299   Цикл — for (int32 i = Outputs.Num() - 1; i >= 0; --i)
3301     Если (UMetasoundEditorGraphOutput* Output = Graph->FindOutput(Outputs[i]->GetID()))
3303       Если (!Output->GetNodes().IsEmpty())
3305         Вызывает Outputs.RemoveAtSwap(i, EAllowShrinking::No)
3311 Объявляет — const SchemaPrivate::FDataTypeActionQuery ActionQuery { ActionMenuBuilder, Outputs, InFilter, EPrimaryContextGroup::Outputs, SchemaPrivate::OutputDisplayNameFormat, SchemaPrivate::OutputTooltipFormat, bShowSelectedActions };
3321 Вызывает SchemaPrivate::GetDataTypeActions<FMetasoundGraphSchemaAction_NewOutput>(ActionQuery)
```

<a id="sym-678258"></a>

## UMetasoundEditorGraphSchema::GetFunctionActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3324 · function

```
void UMetasoundEditorGraphSchema::GetFunctionActions(FGraphActionMenuBuilder & ActionMenuBuilder,Metasound::Editor::FActionVertexFilters AccessFilters,bool bShowSelectedActions,Metasound::Frontend::FConstGraphHandle InGraphHandle,const UEdGraph * CurrentGraph) const
```

AST · строки 3324–3439

```
3326 Объявляет — using namespace Metasound::Editor;
3327 Объявляет — using namespace Metasound::Engine;
3328 Объявляет — using namespace Metasound::Frontend;
3330 Объявляет — const UMetasoundEditorSettings* Settings = GetDefault<UMetasoundEditorSettings>();
3332 Объявляет — const FMetaSoundAssetManager& AssetManager = FMetaSoundAssetManager::GetChecked();
3333 Объявляет — const FMetaSoundAssetKey ParentAssetKey(InGraphHandle->GetGraphMetadata());
3334 Вызывает QueryNodeClasses([&](TUniquePtr<ISchemaQueryResult>&& Result) { if (Result->GetRegistryClassType() != EMetasoundFrontendClassType::External) { return; } if (AccessFilters.HasInputFilters()) { if (!Result->CanConnectOutputOfTypeAndAccess(AccessFilters.InputTypeName, AccessFilters.InputAccessType)) { return; } } if (AccessFilters.HasOutputFilters()) { if (!Result->CanConnectInputOfTypeAndAccess(AccessFilters.OutputTypeName, AccessFilters.OutputAccessType)) { return; } } const EMetasoundFrontendClassAccessFlags AccessFlags = Result->GetAccessFlags(); if (!EnumHasAnyFlags(AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable)) { return; } bool bCausesLoop = false; auto IsMatchingKey = [&ParentAssetKey, &bCausesLoop](const FMetaSoundAssetKey& AssetKey) { bCausesLoop = ParentAssetKey == AssetKey; }; AssetManager.IterateReferences(Result->GetAssetKey(), IsMatchingKey); if (bCausesLoop) { return; } const TArray<FText>& CategoryHierarchy = Result->GetCategoryHierarchy(); if (!CategoryHierarchy.IsEmpty() && !CategoryHierarchy[0].CompareTo(Metasound::NodeCategories::Conversions)) { return; } TOptional<FDroppedObjectsInfo> OptionalDroppedObjectsInfo = TOptional<FDroppedObjectsInfo>(); if (CurrentGraph) { const TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*CurrentGraph); if (MetasoundEditor.IsValid()) { OptionalDroppedObjectsInfo = MetasoundEditor->GetDroppedObjectsInfo(); } } const FText Tooltip = Result->GetTooltip(); const EPrimaryContextGroup ContextGroup = Result->IsNative() ? EPrimaryContextGroup::Functions : EPrimaryContextGroup::Graphs; TArray<FText> TextHierarchy { GetContextGroupDisplayName(ContextGroup) }; TextHierarchy.Append(CategoryHierarchy); TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewNodeAction = MakeShared<FMetasoundGraphSchemaAction_NewNode> ( FText::Join(SchemaPrivate::CategoryDelim, TextHierarchy), Result->GetDisplayName(), Tooltip, ContextGroup, FText::Join(SchemaPrivate::KeywordDelim, Result->GetKeywords()), OptionalDroppedObjectsInfo ); NewNodeAction->QueryResult = TSharedPtr<ISchemaQueryResult>(Result.Release()); ActionMenuBuilder.AddAction(NewNodeAction); { const FString Key = NewNodeAction->GetUniqueStableFavoriteKey(); const int32 RecentIndex = Settings->FindRecentlyUsedMetaSoundsGraphAction(Key); if (RecentIndex != INDEX_NONE) { TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewRecentAction = MakeShared<FMetasoundGraphSchemaAction_NewNode>( Metasound::NodeCategories::Recents, NewNodeAction->GetMenuDescription(), NewNodeAction->GetTooltipDescription(), EPrimaryContextGroup::Recents, NewNodeAction->GetKeywords(), OptionalDroppedObjectsInfo); NewRecentAction->Grouping = static_cast<int32>(EPrimaryContextGroup::Recents) + RecentIndex; NewRecentAction->QueryResult = NewNodeAction->QueryResult; ActionMenuBuilder.AddAction(NewRecentAction); } if (Settings->IsFavoriteMetaSoundsGraphAction(Key)) { TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewFavAction = MakeShared<FMetasoundGraphSchemaAction_NewNode>( FText::FormatOrdered(INVTEXT("{0}|{1}"), Metasound::NodeCategories::Favorites, NewNodeAction->GetCategory()), NewNodeAction->GetMenuDescription(), NewNodeAction->GetTooltipDescription(), EPrimaryContextGroup::Favorites, NewNodeAction->GetKeywords(), OptionalDroppedObjectsInfo); NewFavAction->QueryResult = NewNodeAction->QueryResult; ActionMenuBuilder.AddAction(NewFavAction); } } })
```

<a id="sym-678259"></a>

## UMetasoundEditorGraphSchema::GetFunctionActions::__anon9c1161a31802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3335 · function

```
UMetasoundEditorGraphSchema::GetFunctionActions::__anon9c1161a31802(TUniquePtr<ISchemaQueryResult>&& Result)
```

Лямбда AST · строки 3335–3438

```
3334 Захват лямбды — [&]
3336 Если (Result->GetRegistryClassType() != EMetasoundFrontendClassType::External)
3338   Завершает вызов без значения
3341 Если (AccessFilters.HasInputFilters())
3343   Если (!Result->CanConnectOutputOfTypeAndAccess(AccessFilters.InputTypeName, AccessFilters.InputAccessType))
3345     Завершает вызов без значения
3349 Если (AccessFilters.HasOutputFilters())
3351   Если (!Result->CanConnectInputOfTypeAndAccess(AccessFilters.OutputTypeName, AccessFilters.OutputAccessType))
3353     Завершает вызов без значения
3357 Объявляет — const EMetasoundFrontendClassAccessFlags AccessFlags = Result->GetAccessFlags();
3358 Если (!EnumHasAnyFlags(AccessFlags, EMetasoundFrontendClassAccessFlags::Referenceable))
3360   Завершает вызов без значения
3363 Объявляет — bool bCausesLoop = false;
3364 Объявляет — auto IsMatchingKey = [&ParentAssetKey, &bCausesLoop](const FMetaSoundAssetKey& AssetKey) { bCausesLoop = ParentAssetKey == AssetKey; };
3368 Вызывает AssetManager.IterateReferences(Result->GetAssetKey(), IsMatchingKey)
3369 Если (bCausesLoop)
3371   Завершает вызов без значения
3374 Объявляет — const TArray<FText>& CategoryHierarchy = Result->GetCategoryHierarchy();
3375 Если (!CategoryHierarchy.IsEmpty() && !CategoryHierarchy[0].CompareTo(Metasound::NodeCategories::Conversions))
3377   Завершает вызов без значения
3380 Объявляет — TOptional<FDroppedObjectsInfo> OptionalDroppedObjectsInfo = TOptional<FDroppedObjectsInfo>();
3381 Если (CurrentGraph)
3383   Объявляет — const TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*CurrentGraph);
3384   Если (MetasoundEditor.IsValid())
3386     Записывает в OptionalDroppedObjectsInfo значение MetasoundEditor->GetDroppedObjectsInfo()
3390 Объявляет — const FText Tooltip = Result->GetTooltip();
3391 Объявляет — const EPrimaryContextGroup ContextGroup = Result->IsNative() ? EPrimaryContextGroup::Functions : EPrimaryContextGroup::Graphs;
3392 Объявляет — TArray<FText> TextHierarchy { GetContextGroupDisplayName(ContextGroup) };
3393 Вызывает TextHierarchy.Append(CategoryHierarchy)
3395 Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewNodeAction = MakeShared<FMetasoundGraphSchemaAction_NewNode> ( FText::Join(SchemaPrivate::CategoryDelim, TextHierarchy), Result->GetDisplayName(), Tooltip, ContextGroup, FText::Join(SchemaPrivate::KeywordDelim, Result->GetKeywords()), OptionalDroppedObjectsInfo );
3405 Записывает в NewNodeAction->QueryResult значение TSharedPtr<ISchemaQueryResult>(Result.Release())
3406 Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
3409 Объявляет — const FString Key = NewNodeAction->GetUniqueStableFavoriteKey();
3410 Объявляет — const int32 RecentIndex = Settings->FindRecentlyUsedMetaSoundsGraphAction(Key);
3411 Если (RecentIndex != INDEX_NONE)
3413   Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewRecentAction = MakeShared<FMetasoundGraphSchemaAction_NewNode>( Metasound::NodeCategories::Recents, NewNodeAction->GetMenuDescription(), NewNodeAction->GetTooltipDescription(), EPrimaryContextGroup::Recents, NewNodeAction->GetKeywords(), OptionalDroppedObjectsInfo);
3420   Записывает в NewRecentAction->Grouping значение static_cast<int32>(EPrimaryContextGroup::Recents) + RecentIndex
3421   Записывает в NewRecentAction->QueryResult значение NewNodeAction->QueryResult
3422   Вызывает ActionMenuBuilder.AddAction(NewRecentAction)
3425 Если (Settings->IsFavoriteMetaSoundsGraphAction(Key))
3427   Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewNode> NewFavAction = MakeShared<FMetasoundGraphSchemaAction_NewNode>( FText::FormatOrdered(INVTEXT("{0}|{1}"), Metasound::NodeCategories::Favorites, NewNodeAction->GetCategory()), NewNodeAction->GetMenuDescription(), NewNodeAction->GetTooltipDescription(), EPrimaryContextGroup::Favorites, NewNodeAction->GetKeywords(), OptionalDroppedObjectsInfo);
3434   Записывает в NewFavAction->QueryResult значение NewNodeAction->QueryResult
3435   Вызывает ActionMenuBuilder.AddAction(NewFavAction)
```

<a id="sym-678260"></a>

## UMetasoundEditorGraphSchema::GetFunctionActions::__anon9c1161a31802::__anon9c1161a31902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3365 · function

```
UMetasoundEditorGraphSchema::GetFunctionActions::__anon9c1161a31802::__anon9c1161a31902(const FMetaSoundAssetKey& AssetKey)
```

Лямбда AST · строки 3365–3367

```
3364 Захват лямбды — [&ParentAssetKey, &bCausesLoop]
3366 Записывает в bCausesLoop значение ParentAssetKey == AssetKey
```

<a id="sym-678261"></a>

## UMetasoundEditorGraphSchema::GetVariableActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3441 · function

```
void UMetasoundEditorGraphSchema::GetVariableActions(FGraphActionMenuBuilder & ActionMenuBuilder,Metasound::Editor::FActionVertexFilters,bool bShowSelectedActions,Metasound::Frontend::FConstGraphHandle InGraphHandle) const
```

AST · строки 3441–3581

```
3443 Объявляет — using namespace Metasound::Frontend;
3444 Объявляет — using namespace Metasound::Editor;
3445 Объявляет — using namespace Metasound::Editor::SchemaPrivate;
3447 Объявляет — TArray<FConstVariableHandle> Variables = InGraphHandle->GetVariables();
3449 Объявляет — bool bGetAccessor = true;
3450 Объявляет — bool bGetDeferredAccessor = true;
3451 Объявляет — bool bGetMutator = true;
3452 Объявляет — bool bFilterByDataType = false;
3453 Объявляет — bool bCheckForLoops = false;
3454 Объявляет — FName DataType;
3455 Объявляет — FConstInputHandle ConnectingInputHandle = IInputController::GetInvalidHandle();
3456 Объявляет — FConstOutputHandle ConnectingOutputHandle = IOutputController::GetInvalidHandle();
3459 Если (const UEdGraphPin* FromPin = ActionMenuBuilder.FromPin)
3461   Записывает в bFilterByDataType значение true
3462   Записывает в bCheckForLoops значение true
3464   Если (FromPin->Direction == EGPD_Input)
3466     Записывает в bGetMutator значение false
3467     Записывает в ConnectingInputHandle значение FGraphBuilder::GetConstInputHandleFromPin(FromPin)
3468     Записывает в DataType значение ConnectingInputHandle->GetDataType()
3470   Иначе
3470     Если (FromPin->Direction == EGPD_Output)
3472       Записывает в bGetAccessor значение false
3473       Записывает в bGetDeferredAccessor значение false
3474       Записывает в ConnectingOutputHandle значение FGraphBuilder::GetConstOutputHandleFromPin(FromPin)
3475       Записывает в DataType значение ConnectingOutputHandle->GetDataType()
3480 Если (bFilterByDataType && DataType.IsValid() && !DataType.IsNone())
3482   Вызывает Variables.RemoveAllSwap([&DataType](const FConstVariableHandle& Var) { return Var->GetDataType() != DataType; })
3486 Объявляет — static const FText& BaseGroupName = GetContextGroupDisplayName(EPrimaryContextGroup::Variables);
3487 Объявляет — static const FText& RecentGroupName = GetContextGroupDisplayName(EPrimaryContextGroup::Recents);
3488 Объявляет — static const FText& FavoriteGroupName = FText::FormatOrdered(INVTEXT("{0}|{1}"), GetContextGroupDisplayName(EPrimaryContextGroup::Favorites), BaseGroupName);
3489 Объявляет — const UMetasoundEditorSettings* Settings = GetDefault<UMetasoundEditorSettings>();
3490 Перебор — for (FConstVariableHandle& Variable : Variables)
3492   Объявляет — const FText VariableDisplayName = FGraphBuilder::GetDisplayName(*Variable);
3493   Объявляет — const FGuid VariableID = Variable->GetID();
3495   Объявляет — const int32 VariableRecentIndex = Settings->FindRecentlyUsedMetaSoundsGraphAction(VariableID.ToString());
3496   Объявляет — const bool bIsVariableFavorited = Settings->IsFavoriteMetaSoundsGraphAction(VariableID.ToString());
3498   Если (bGetAccessor)
3501     Если (!(bCheckForLoops && WillAddingVariableAccessorCauseLoop(*Variable, *ConnectingInputHandle)))
3503       Объявляет — FText ActionDisplayName = FText::Format(SchemaPrivate::VariableAccessorDisplayNameFormat, VariableDisplayName);
3504       Объявляет — FText ActionTooltip = FText::Format(SchemaPrivate::VariableAccessorTooltipFormat, VariableDisplayName);
3505       Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableAccessorNode> NewNodeAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableAccessorNode>( BaseGroupName, static_cast<int32>(EPrimaryContextGroup::Variables), ActionDisplayName, VariableID, ActionTooltip);
3507       Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
3509       Если (VariableRecentIndex != INDEX_NONE)
3511         Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableAccessorNode> NewRecentAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableAccessorNode>( RecentGroupName, static_cast<int32>(EPrimaryContextGroup::Recents) + VariableRecentIndex, ActionDisplayName, VariableID, ActionTooltip);
3513         Вызывает ActionMenuBuilder.AddAction(NewRecentAction)
3516       Если (bIsVariableFavorited)
3518         Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableAccessorNode> NewFavAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableAccessorNode>( FavoriteGroupName, static_cast<int32>(EPrimaryContextGroup::Favorites), ActionDisplayName, VariableID, ActionTooltip);
3520         Вызывает ActionMenuBuilder.AddAction(NewFavAction)
3525   Если (bGetDeferredAccessor)
3527     Объявляет — FText ActionDisplayName = FText::Format(SchemaPrivate::VariableDeferredAccessorDisplayNameFormat, VariableDisplayName);
3528     Объявляет — FText ActionTooltip = FText::Format(SchemaPrivate::VariableDeferredAccessorTooltipFormat, VariableDisplayName);
3529     Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode> NewNodeAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode>( BaseGroupName, static_cast<int32>(EPrimaryContextGroup::Variables), ActionDisplayName, VariableID, ActionTooltip);
3531     Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
3533     Если (VariableRecentIndex != INDEX_NONE)
3535       Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode> NewRecentAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode>( RecentGroupName, static_cast<int32>(EPrimaryContextGroup::Recents) + VariableRecentIndex, ActionDisplayName, VariableID, ActionTooltip);
3537       Вызывает ActionMenuBuilder.AddAction(NewRecentAction)
3540     Если (bIsVariableFavorited)
3542       Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode> NewFavAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableDeferredAccessorNode>( FavoriteGroupName, static_cast<int32>(EPrimaryContextGroup::Favorites), ActionDisplayName, VariableID, ActionTooltip);
3544       Вызывает ActionMenuBuilder.AddAction(NewFavAction)
3548   Если (bGetMutator)
3552     Объявляет — bool bMutatorNodeAlreadyExists = Variable->FindMutatorNode()->IsValid();
3553     Если (!bMutatorNodeAlreadyExists)
3556       Если (!(bCheckForLoops && WillAddingVariableMutatorCauseLoop(*Variable, *ConnectingOutputHandle)))
3558         Объявляет — FText ActionDisplayName = FText::Format(SchemaPrivate::VariableMutatorDisplayNameFormat, VariableDisplayName);
3559         Объявляет — FText ActionTooltip = FText::Format(SchemaPrivate::VariableMutatorTooltipFormat, VariableDisplayName);
3560         Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableMutatorNode> NewNodeAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableMutatorNode>( BaseGroupName, static_cast<int32>(EPrimaryContextGroup::Variables), ActionDisplayName, VariableID, ActionTooltip);
3562         Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
3564         Если (VariableRecentIndex != INDEX_NONE)
3566           Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableMutatorNode> NewRecentAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableMutatorNode>( RecentGroupName, static_cast<int32>(EPrimaryContextGroup::Recents) + VariableRecentIndex, ActionDisplayName, VariableID, ActionTooltip);
3568           Вызывает ActionMenuBuilder.AddAction(NewRecentAction)
3571         Если (bIsVariableFavorited)
3573           Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewVariableMutatorNode> NewFavAction = MakeVariableAction<FMetasoundGraphSchemaAction_NewVariableMutatorNode>( FavoriteGroupName, static_cast<int32>(EPrimaryContextGroup::Favorites), ActionDisplayName, VariableID, ActionTooltip);
3575           Вызывает ActionMenuBuilder.AddAction(NewFavAction)
```

<a id="sym-678262"></a>

## UMetasoundEditorGraphSchema::GetVariableActions::__anon9c1161a31a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3482 · function

```
UMetasoundEditorGraphSchema::GetVariableActions::__anon9c1161a31a02(const FConstVariableHandle& Var)
```

Лямбда AST · строки 3482–3482

```
3482 Захват лямбды — [&DataType]
3482 Возвращает Var->GetDataType() != DataType
```

<a id="sym-678263"></a>

## UMetasoundEditorGraphSchema::GetCommentAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3583 · function

```
void UMetasoundEditorGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph) const
```

AST · строки 3583–3600

```
3585 Объявляет — using namespace Metasound::Editor;
3587 Если (!ActionMenuBuilder.FromPin && CurrentGraph)
3589   Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*CurrentGraph);
3590   Если (MetasoundEditor.IsValid())
3592     Объявляет — const int32 NumSelected = MetasoundEditor->GetNumNodesSelected();
3593     Объявляет — const FText MenuDescription = NumSelected > 0 ? LOCTEXT("CreateCommentAction", "Create Comment from Selection") : LOCTEXT("AddCommentAction", "Add Comment...");
3594     Объявляет — const FText ToolTip = LOCTEXT("CreateCommentToolTip", "Creates a comment.");
3596     Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewComment> NewAction = MakeShared<FMetasoundGraphSchemaAction_NewComment>(FText::GetEmpty(), MenuDescription, ToolTip, EPrimaryContextGroup::Common);
3597     Вызывает ActionMenuBuilder.AddAction(NewAction)
```

<a id="sym-678264"></a>

## UMetasoundEditorGraphSchema::GetNodeSelectionCount

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3602 · function

```
int32 UMetasoundEditorGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

AST · строки 3602–3613

```
3604 Объявляет — using namespace Metasound::Editor;
3606 Объявляет — TSharedPtr<FEditor> MetasoundEditor = FGraphBuilder::GetEditorForGraph(*Graph);
3607 Если (MetasoundEditor.IsValid())
3609   Возвращает MetasoundEditor->GetNumNodesSelected()
3612 Возвращает 0
```

<a id="sym-678265"></a>

## UMetasoundEditorGraphSchema::GetCreateCommentAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3615 · function

```
TSharedPtr<FEdGraphSchemaAction> UMetasoundEditorGraphSchema::GetCreateCommentAction() const
```

AST · строки 3615–3619

```
3617 Объявляет — TSharedPtr<FMetasoundGraphSchemaAction_NewComment> Comment = MakeShared<FMetasoundGraphSchemaAction_NewComment>();
3618 Возвращает StaticCastSharedPtr<FEdGraphSchemaAction, FMetasoundGraphSchemaAction_NewComment>(Comment)
```

<a id="sym-678266"></a>

## UMetasoundEditorGraphSchema::SetNodePosition

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3621 · function

```
void UMetasoundEditorGraphSchema::SetNodePosition(UEdGraphNode * Node,const FVector2f & Position) const
```

AST · строки 3621–3633

```
3623 Если (UMetasoundEditorGraphNode* MetasoundGraphNode = Cast<UMetasoundEditorGraphNode>(Node))
3625   Вызывает MetasoundGraphNode->GetMetasoundChecked().Modify()
3626   Вызывает UEdGraphSchema::SetNodePosition(Node, Position)
3627   Вызывает MetasoundGraphNode->UpdateFrontendNodeLocation(FDeprecateSlateVector2D(Position))
3629 Иначе
3631   Вызывает UEdGraphSchema::SetNodePosition(Node, Position)
```

<a id="sym-678267"></a>

## UMetasoundEditorGraphSchema::QueryNodeClasses

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3635 · function

```
void UMetasoundEditorGraphSchema::QueryNodeClasses(TFunctionRef<void (TUniquePtr<Metasound::Editor::ISchemaQueryResult> &&)> OnClassFound) const
```

AST · строки 3635–3655

```
3637 Объявляет — using namespace Metasound::Editor;
3638 Объявляет — using namespace Metasound::Engine;
3639 Объявляет — using namespace Metasound::Frontend;
3641 Объявляет — const FMetaSoundAssetManager& AssetManager = FMetaSoundAssetManager::GetChecked();
3645 Объявляет — constexpr bool bIncludeUnloadedAssets = true;
3646 Объявляет — const ISearchEngine::EResultVersion Options = SchemaPrivate::EnableAllVersionsMetaSoundNodeClassCreationCVar == 0 ? ISearchEngine::EResultVersion::Highest : ISearchEngine::EResultVersion::All;
3649 Объявляет — TArray<FMetaSoundClassInfo> ClassInfos = ISearchEngine::Get().FindAllClasses(Options, bIncludeUnloadedAssets);
3650 Перебор — for (const FMetaSoundClassInfo& ClassInfo: ClassInfos)
3652   Вызывает OnClassFound(MakeUnique<SchemaPrivate::FSchemaQueryResult>(AssetManager, ClassInfo))
```

<a id="sym-678268"></a>

## UMetasoundEditorGraphSchema::MakeAssetReferenceFilter

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphSchema.cpp, строка 3657 · function

```
TSharedPtr<IAssetReferenceFilter> UMetasoundEditorGraphSchema::MakeAssetReferenceFilter(const UEdGraph * Graph)
```

AST · строки 3657–3673

```
3659 Если (const UMetasoundEditorGraph* MetasoundGraph = Cast<const UMetasoundEditorGraph>(Graph))
3661   Если (const UObject* Metasound = MetasoundGraph->GetMetasound())
3663     Если (GEditor)
3665       Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
3666       Вызывает AssetReferenceFilterContext.AddReferencingAsset(Metasound)
3667       Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
3672 Возвращает {}
```

<a id="sym-678269"></a>

## Metasound::Editor::FGraphNodeValidationResult::FGraphNodeValidationResult

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 17 · function

```
Metasound::Editor::FGraphNodeValidationResult::FGraphNodeValidationResult(UMetasoundEditorGraphNode & InNode)
```

AST · строки 17–38

```
18 Инициализирует — : Node(&InNode)
21 Если (InNode.ErrorType != EMessageSeverity::Info)
23   Записывает в InNode.ErrorType значение EMessageSeverity::Info
24   Записывает в bHasDirtiedNode значение true
27 Если (InNode.bHasCompilerMessage)
29   Записывает в InNode.bHasCompilerMessage значение false
30   Записывает в bHasDirtiedNode значение true
33 Если (!InNode.ErrorMsg.IsEmpty())
35   Вызывает InNode.ErrorMsg.Reset()
36   Записывает в bHasDirtiedNode значение true
```

<a id="sym-678270"></a>

## Metasound::Editor::FGraphNodeValidationResult::GetHasDirtiedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 40 · function

```
bool Metasound::Editor::FGraphNodeValidationResult::GetHasDirtiedNode() const
```

AST · строки 40–43

```
42 Возвращает bHasDirtiedNode
```

<a id="sym-678271"></a>

## Metasound::Editor::FGraphNodeValidationResult::GetIsInvalid

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 45 · function

```
bool Metasound::Editor::FGraphNodeValidationResult::GetIsInvalid() const
```

Результат определяет оператор == для левого операнда Node->ErrorType и правого операнда EMessageSeverity::Error.

AST · строки 45–48

```
47 Возвращает Node->ErrorType == EMessageSeverity::Error
```

<a id="sym-678272"></a>

## Metasound::Editor::FGraphNodeValidationResult::GetNodeChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 50 · function

```
UMetasoundEditorGraphNode & Metasound::Editor::FGraphNodeValidationResult::GetNodeChecked() const
```

Границы Ctags · строки 50–54

```
52 Вызывает check(Node)
53 Возвращает *Node
```

<a id="sym-678273"></a>

## Metasound::Editor::FGraphNodeValidationResult::SetMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 56 · function

```
void Metasound::Editor::FGraphNodeValidationResult::SetMessage(EMessageSeverity::Type InSeverity,const FString & InMessage)
```

AST · строки 56–82

```
58 Вызывает check(Node)
60 Если (!Node->bHasCompilerMessage)
62   Записывает в bHasDirtiedNode значение true
63   Записывает в Node->bHasCompilerMessage значение true
66 Если (Node->ErrorMsg != InMessage)
68   Записывает в bHasDirtiedNode значение true
69   Записывает в Node->ErrorMsg значение InMessage
72 Если (Node->ErrorType != InSeverity)
74   Записывает в bHasDirtiedNode значение true
75   Записывает в Node->ErrorType значение InSeverity
78 Если (InSeverity == EMessageSeverity::Error)
80   Вызывает UE_LOGF(LogMetaSound, Error, "%ls", *InMessage)
```

<a id="sym-678274"></a>

## Metasound::Editor::FGraphNodeValidationResult::SetPinOrphaned

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 84 · function

```
void Metasound::Editor::FGraphNodeValidationResult::SetPinOrphaned(UEdGraphPin & Pin,bool bIsOrphaned)
```

AST · строки 84–91

```
86 Если (Pin.bOrphanedPin != bIsOrphaned)
88   Записывает в Pin.bOrphanedPin значение bIsOrphaned
89   Записывает в bHasDirtiedNode значение true
```

<a id="sym-678275"></a>

## Metasound::Editor::FGraphNodeValidationResult::SetUpgradeMessage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 93 · function

```
void Metasound::Editor::FGraphNodeValidationResult::SetUpgradeMessage(const FText & InMessage)
```

AST · строки 93–99

```
95 Если (Node)
97   Записывает в Node->NodeUpgradeMessage значение InMessage
```

<a id="sym-678276"></a>

## Metasound::Editor::FGraphValidationResults::GetHighestMessageSeverity

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 101 · function

```
EMessageSeverity::Type Metasound::Editor::FGraphValidationResults::GetHighestMessageSeverity() const
```

AST · строки 101–112

```
103 Объявляет — int32 HighestMessageSeverity = static_cast<int32>(EMessageSeverity::Info);
105 Перебор — for (const FGraphNodeValidationResult& Result : NodeResults)
107   Объявляет — UMetasoundEditorGraphNode& Node = Result.GetNodeChecked();
108   Записывает в HighestMessageSeverity значение FMath::Min(Node.ErrorType, HighestMessageSeverity)
111 Возвращает static_cast<EMessageSeverity::Type>(HighestMessageSeverity)
```

<a id="sym-678277"></a>

## Metasound::Editor::FGraphValidationResults::GetResults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorGraphValidation.cpp, строка 114 · function

```
const TArray<FGraphNodeValidationResult> & Metasound::Editor::FGraphValidationResults::GetResults() const
```

Границы Ctags · строки 114–117

```
116 Возвращает NodeResults
```

<a id="sym-678278"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 89 · prototype

```
DEFINE_LOG_CATEGORY(LogMetasoundEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-678279"></a>

## Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryPrimeStatus

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 95 · function

```
EAssetPrimeStatus Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryPrimeStatus() const
```

AST · строки 95–98

```
97 Возвращает EAssetPrimeStatus::NotRequested
```

<a id="sym-678280"></a>

## Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryScanStatus

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 100 · function

```
EAssetScanStatus Metasound::Editor::IMetasoundEditorModule::GetAssetRegistryScanStatus() const
```

AST · строки 100–111

```
102 Объявляет — const bool bIsScanComplete = Engine::FMetaSoundAssetManager::GetChecked().IsInitialAssetScanComplete();
103 Если (bIsScanComplete)
105   Возвращает EAssetScanStatus::Complete
110 Возвращает EAssetScanStatus::InProgress
```

<a id="sym-678281"></a>

## Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 117 · function

```
TOptional<EMetasoundFrontendClassAccessFlags> Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog()
```

AST · строки 117–217

```
119 Объявляет — TOptional<EMetasoundFrontendClassAccessFlags> TargetFlags = EMetasoundFrontendClassAccessFlags::None;
120 Если (!GEditor)
122   Возвращает TargetFlags
125 Объявляет — TSharedRef<SWindow> DialogWindow = SNew(SWindow) .Title(LOCTEXT("MetaSoundSetAccessFlagTitle", "Set MetaSound(s) Access Flags...")) .SupportsMinimize(false) .SupportsMaximize(false) .SizingRule(ESizingRule::Autosized) .AutoCenter(EAutoCenter::PreferredWorkArea);
133 Объявляет — TSharedPtr<SVerticalBox> AccessFlagVerticalBox;
134 Объявляет — TSharedRef<SBox> DialogContent = SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(AccessFlagVerticalBox, SVerticalBox) ];
141 Объявляет — const UEnum* FlagsEnum = StaticEnum<EMetasoundFrontendClassAccessFlags>();
142 Вызывает check(FlagsEnum)
143 Перебор — for (EMetasoundFrontendClassAccessFlags Flag : TEnumRange<EMetasoundFrontendClassAccessFlags>())
145   Объявляет — FText FlagDisplayName;
146   Вызывает FlagsEnum->FindDisplayNameTextByValue(FlagDisplayName, (int64)(Flag))
147   Операция — AccessFlagVerticalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked_Lambda([&TargetFlags, Flag]() { if (EnumHasAllFlags(*TargetFlags, Flag)) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([&TargetFlags, Flag](ECheckBoxState InNewState) { if (InNewState == ECheckBoxState::Checked) { EnumAddFlags(*TargetFlags, Flag); } else { EnumRemoveFlags(*TargetFlags, Flag); } }) [ SNew(STextBlock) .Text(FlagDisplayName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
179 Операция — AccessFlagVerticalBox->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("MetaSoundSetAccessFlagAction_Accept", "Accept")) .OnClicked_Lambda([&DialogWindow]() { DialogWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) [ SNew(SButton) .Text(LOCTEXT("MetaSoundSetAccessFlagAction_Cancel", "Cancel")) .OnClicked_Lambda([&TargetFlags, &DialogWindow]() { TargetFlags.Reset(); DialogWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ]
213 Вызывает DialogWindow->SetContent(DialogContent)
214 Вызывает GEditor->EditorAddModalWindow(DialogWindow)
216 Возвращает TargetFlags
```

<a id="sym-678282"></a>

## Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 153 · function

```
Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860102()
```

Лямбда AST · строки 153–159

```
152 Захват лямбды — [&TargetFlags, Flag]
154 Если (EnumHasAllFlags(*TargetFlags, Flag))
156   Возвращает ECheckBoxState::Checked
158 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-678283"></a>

## Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 161 · function

```
Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860202(ECheckBoxState InNewState)
```

Лямбда AST · строки 161–170

```
160 Захват лямбды — [&TargetFlags, Flag]
162 Если (InNewState == ECheckBoxState::Checked)
164   Вызывает EnumAddFlags(*TargetFlags, Flag)
166 Иначе
168   Вызывает EnumRemoveFlags(*TargetFlags, Flag)
```

<a id="sym-678284"></a>

## Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 192 · function

```
Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860302()
```

Лямбда AST · строки 192–195

```
191 Захват лямбды — [&DialogWindow]
193 Вызывает DialogWindow->RequestDestroyWindow()
194 Возвращает FReply::Handled()
```

<a id="sym-678285"></a>

## Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 205 · function

```
Metasound::Editor::ModulePrivate::ShowAccessFlagSelectDialog::__anon9d8d8e860402()
```

Лямбда AST · строки 205–209

```
204 Захват лямбды — [&TargetFlags, &DialogWindow]
206 Вызывает TargetFlags.Reset()
207 Вызывает DialogWindow->RequestDestroyWindow()
208 Возвращает FReply::Handled()
```

<a id="sym-678286"></a>

## Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 219 · function

```
void Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry(UToolMenu * Menu)
```

AST · строки 219–393

```
221 Если (!Menu)
223   Завершает вызов без значения
226 Объявляет — const UContentBrowserFolderContext* Context = Menu->FindContext<UContentBrowserFolderContext>();
227 Если (!Context)
229   Завершает вызов без значения
232 Объявляет — bool bRecursePaths = false;
233 Объявляет — auto CreateVersioningExecutionLambda = [Context](bool bRecursePaths) -> FExecuteAction { return FExecuteAction::CreateLambda([FolderPaths = Context->GetSelectedPackagePaths(), bRecursePaths]() { using namespace Frontend; FNotificationInfo Info(LOCTEXT("VersioningMetaSoundsNotifyTitle", "Versioning MetaSounds...")); Info.bFireAndForget = false; Info.ExpireDuration = 0.0f; Info.bUseThrobber = true; TSharedPtr<SNotificationItem> Notify = FSlateNotificationManager::Get().AddNotification(Info); if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Pending); } const IMetaSoundAssetManager::FVersionAssetResults Results = IMetaSoundAssetManager::GetChecked().VersionAssetsInFolders(FolderPaths, bRecursePaths); if (!Results.DocumentsFoundInPackages()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s)."); } else if (Results.PackagesToReserialize.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s) requiring versioning."); } else if (!Results.FailedPackages.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Fail); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Reserialized but '%i' failed: See output log for details.", Results.PackagesToReserialize.Num(), Results.FailedPackages.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } else { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Success); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Successfully Reserialized.", Results.PackagesToReserialize.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } if (Notify.IsValid()) { Notify->ExpireAndFadeout(); } }); };
292 Объявляет — const FText ResaveEntryWarning = LOCTEXT("ResaveMetaSoundAssetsMenuEntry_Warning", "Does not resave if replace deprecated node classes are found with newer major versions.");
293 Объявляет — const FText ResaveContext = LOCTEXT("ResaveMetaSoundAssetMenuEntry_Context", "Load, version MetaSound asset document and update asset tags if either are necessary.");
295 Объявляет — const FText ResaveContextFlat = LOCTEXT("ResaveMetaSoundAssetsMenuEntry_ContextFlat", "Resaves all MetaSounds in the given folder.");
296 Вызывает Menu->AddMenuEntry("MetaSounds", FToolMenuEntry::InitMenuEntry( "VersionMetaSoundsFlat", LOCTEXT("ResaveMetaSoundAssetsMenuEntry", "Version MetaSounds"), FText::Format(LOCTEXT("ResaveMetaSoundAssetsMenuEntryTooltip", "{0} {1} {2}"), ResaveContext, ResaveContextFlat, ResaveEntryWarning), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FToolUIActionChoice(CreateVersioningExecutionLambda(false /* bRecursePaths */)) ))
304 Объявляет — const FText ResaveContextRecursive = LOCTEXT("ResaveMetaSoundAssetsMenuEntry_RecurseContext", "Resaves all MetaSounds in the given folder and all sub-folders.");
305 Вызывает Menu->AddMenuEntry("MetaSounds", FToolMenuEntry::InitMenuEntry( "VersionMetaSoundsRecursively", LOCTEXT("ResaveMetaSoundAssetsMenuEntry_Recursive", "Version MetaSounds (Recursive)"), FText::Format(LOCTEXT("ResaveMetaSoundAssetsMenuEntryTooltip", "{0} {1} {2}"), ResaveContextRecursive, ResaveContextFlat, ResaveEntryWarning), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FToolUIActionChoice(CreateVersioningExecutionLambda(true /* bRecursePaths */)) ))
313 Объявляет — auto CreateSetAccessFlagsExecutionLambda = [Context](bool bRecursePaths) -> FExecuteAction { return FExecuteAction::CreateLambda([bRecursePaths, FolderPaths = Context->GetSelectedPackagePaths()]() { using namespace Frontend; const TOptional<EMetasoundFrontendClassAccessFlags> TargetAccessFlags = ModulePrivate::ShowAccessFlagSelectDialog(); if (!TargetAccessFlags.IsSet()) { return; } FNotificationInfo Info(LOCTEXT("SetMetaSoundsAccessFlagsNotifyTitle", "Setting MetaSound(s) AccessFlags...")); Info.bFireAndForget = false; Info.ExpireDuration = 0.0f; Info.bUseThrobber = true; TSharedPtr<SNotificationItem> Notify = FSlateNotificationManager::Get().AddNotification(Info); if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Pending); } const IMetaSoundAssetManager::FVersionAssetResults Results = IMetaSoundAssetManager::GetChecked().SetAccessFlagsOnAssetsInFolders(FolderPaths, *TargetAccessFlags, bRecursePaths); if (!Results.DocumentsFoundInPackages()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s)."); } else if (Results.PackagesToReserialize.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s) requiring versioning."); } else if (!Results.FailedPackages.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Fail); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Reserialized but '%i' failed: See output log for details.", Results.PackagesToReserialize.Num(), Results.FailedPackages.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } else { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Success); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Successfully Reserialized.", Results.PackagesToReserialize.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } if (Notify.IsValid()) { Notify->ExpireAndFadeout(); } }); };
378 Вызывает Menu->AddMenuEntry("MetaSounds", FToolMenuEntry::InitMenuEntry( "SetMetaSoundAccessFlags", LOCTEXT("SetAccessFlagsMetaSoundAssetsMenuEntry", "Set MetaSound Access Flags"), LOCTEXT("SetMetaSoundFlags", "Sets given AccessFlag values on all MetaSounds in the given folder."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FToolUIActionChoice(CreateSetAccessFlagsExecutionLambda(false /* bRecursePaths */)) ))
386 Вызывает Menu->AddMenuEntry("MetaSounds", FToolMenuEntry::InitMenuEntry( "SetMetaSoundAccessFlagsRecursively", LOCTEXT("SetAccessFlagsMetaSoundAssetsMenuEntry_Recursive", "Set MetaSound Access Flags (Recursive)"), LOCTEXT("SetMetaSoundFlags_RecurseContext", "Sets given AccessFlag values on all MetaSounds in the given folder (and all sub-folders)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FToolUIActionChoice(CreateSetAccessFlagsExecutionLambda(true /* bRecursePaths */)) ))
```

<a id="sym-678287"></a>

## Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 234 · function

```
FExecuteAction Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860502(bool bRecursePaths)
```

Лямбда AST · строки 234–290

```
233 Захват лямбды — [Context]
235 Возвращает FExecuteAction::CreateLambda([FolderPaths = Context->GetSelectedPackagePaths(), bRecursePaths]() { using namespace Frontend; FNotificationInfo Info(LOCTEXT("VersioningMetaSoundsNotifyTitle", "Versioning MetaSounds...")); Info.bFireAndForget = false; Info.ExpireDuration = 0.0f; Info.bUseThrobber = true; TSharedPtr<SNotificationItem> Notify = FSlateNotificationManager::Get().AddNotification(Info); if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Pending); } const IMetaSoundAssetManager::FVersionAssetResults Results = IMetaSoundAssetManager::GetChecked().VersionAssetsInFolders(FolderPaths, bRecursePaths); if (!Results.DocumentsFoundInPackages()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s)."); } else if (Results.PackagesToReserialize.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s) requiring versioning."); } else if (!Results.FailedPackages.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Fail); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Reserialized but '%i' failed: See output log for details.", Results.PackagesToReserialize.Num(), Results.FailedPackages.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } else { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Success); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Successfully Reserialized.", Results.PackagesToReserialize.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } if (Notify.IsValid()) { Notify->ExpireAndFadeout(); } })
```

<a id="sym-678288"></a>

## Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860502::__anon9d8d8e860602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 236 · function

```
Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860502::__anon9d8d8e860602()
```

Лямбда AST · строки 236–289

```
235 Захват лямбды — [FolderPaths = Context->GetSelectedPackagePaths(), bRecursePaths]
237 Объявляет — using namespace Frontend;
239 Объявляет — FNotificationInfo Info(LOCTEXT("VersioningMetaSoundsNotifyTitle", "Versioning MetaSounds..."));
240 Записывает в Info.bFireAndForget значение false
241 Записывает в Info.ExpireDuration значение 0.0f
242 Записывает в Info.bUseThrobber значение true
243 Объявляет — TSharedPtr<SNotificationItem> Notify = FSlateNotificationManager::Get().AddNotification(Info);
244 Если (Notify.IsValid())
246   Вызывает Notify->SetCompletionState(SNotificationItem::CS_Pending)
249 Объявляет — const IMetaSoundAssetManager::FVersionAssetResults Results = IMetaSoundAssetManager::GetChecked().VersionAssetsInFolders(FolderPaths, bRecursePaths);
250 Если (!Results.DocumentsFoundInPackages())
252   Если (Notify.IsValid())
254     Вызывает Notify->SetCompletionState(SNotificationItem::CS_None)
256   Вызывает UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s).")
258 Иначе
258   Если (Results.PackagesToReserialize.IsEmpty())
260     Если (Notify.IsValid())
262       Вызывает Notify->SetCompletionState(SNotificationItem::CS_None)
264     Вызывает UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s) requiring versioning.")
266   Иначе
266     Если (!Results.FailedPackages.IsEmpty())
268       Если (Notify.IsValid())
270         Вызывает Notify->SetCompletionState(SNotificationItem::CS_Fail)
272       Вызывает UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Reserialized but '%i' failed: See output log for details.", Results.PackagesToReserialize.Num(), Results.FailedPackages.Num())
273       Вызывает FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize)
275     Иначе
277       Если (Notify.IsValid())
279         Вызывает Notify->SetCompletionState(SNotificationItem::CS_Success)
281       Вызывает UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Successfully Reserialized.", Results.PackagesToReserialize.Num())
282       Вызывает FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize)
285 Если (Notify.IsValid())
287   Вызывает Notify->ExpireAndFadeout()
```

<a id="sym-678289"></a>

## Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 314 · function

```
FExecuteAction Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860702(bool bRecursePaths)
```

Лямбда AST · строки 314–376

```
313 Захват лямбды — [Context]
315 Возвращает FExecuteAction::CreateLambda([bRecursePaths, FolderPaths = Context->GetSelectedPackagePaths()]() { using namespace Frontend; const TOptional<EMetasoundFrontendClassAccessFlags> TargetAccessFlags = ModulePrivate::ShowAccessFlagSelectDialog(); if (!TargetAccessFlags.IsSet()) { return; } FNotificationInfo Info(LOCTEXT("SetMetaSoundsAccessFlagsNotifyTitle", "Setting MetaSound(s) AccessFlags...")); Info.bFireAndForget = false; Info.ExpireDuration = 0.0f; Info.bUseThrobber = true; TSharedPtr<SNotificationItem> Notify = FSlateNotificationManager::Get().AddNotification(Info); if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Pending); } const IMetaSoundAssetManager::FVersionAssetResults Results = IMetaSoundAssetManager::GetChecked().SetAccessFlagsOnAssetsInFolders(FolderPaths, *TargetAccessFlags, bRecursePaths); if (!Results.DocumentsFoundInPackages()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s)."); } else if (Results.PackagesToReserialize.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_None); } UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s) requiring versioning."); } else if (!Results.FailedPackages.IsEmpty()) { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Fail); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Reserialized but '%i' failed: See output log for details.", Results.PackagesToReserialize.Num(), Results.FailedPackages.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } else { if (Notify.IsValid()) { Notify->SetCompletionState(SNotificationItem::CS_Success); } UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Successfully Reserialized.", Results.PackagesToReserialize.Num()); FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize); } if (Notify.IsValid()) { Notify->ExpireAndFadeout(); } })
```

<a id="sym-678290"></a>

## Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860702::__anon9d8d8e860802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 316 · function

```
Metasound::Editor::ModulePrivate::AddVersionDocumentFolderMenuEntry::__anon9d8d8e860702::__anon9d8d8e860802()
```

Лямбда AST · строки 316–375

```
315 Захват лямбды — [bRecursePaths, FolderPaths = Context->GetSelectedPackagePaths()]
317 Объявляет — using namespace Frontend;
319 Объявляет — const TOptional<EMetasoundFrontendClassAccessFlags> TargetAccessFlags = ModulePrivate::ShowAccessFlagSelectDialog();
320 Если (!TargetAccessFlags.IsSet())
322   Завершает вызов без значения
325 Объявляет — FNotificationInfo Info(LOCTEXT("SetMetaSoundsAccessFlagsNotifyTitle", "Setting MetaSound(s) AccessFlags..."));
326 Записывает в Info.bFireAndForget значение false
327 Записывает в Info.ExpireDuration значение 0.0f
328 Записывает в Info.bUseThrobber значение true
329 Объявляет — TSharedPtr<SNotificationItem> Notify = FSlateNotificationManager::Get().AddNotification(Info);
330 Если (Notify.IsValid())
332   Вызывает Notify->SetCompletionState(SNotificationItem::CS_Pending)
335 Объявляет — const IMetaSoundAssetManager::FVersionAssetResults Results = IMetaSoundAssetManager::GetChecked().SetAccessFlagsOnAssetsInFolders(FolderPaths, *TargetAccessFlags, bRecursePaths);
336 Если (!Results.DocumentsFoundInPackages())
338   Если (Notify.IsValid())
340     Вызывает Notify->SetCompletionState(SNotificationItem::CS_None)
342   Вызывает UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s).")
344 Иначе
344   Если (Results.PackagesToReserialize.IsEmpty())
346     Если (Notify.IsValid())
348       Вызывает Notify->SetCompletionState(SNotificationItem::CS_None)
350     Вызывает UE_LOGF(LogMetasoundEditor, Display, "No MetaSound(s) Versioned: Folder/child folder(s) contain(s) no MetaSound asset(s) requiring versioning.")
352   Иначе
352     Если (!Results.FailedPackages.IsEmpty())
354       Если (Notify.IsValid())
356         Вызывает Notify->SetCompletionState(SNotificationItem::CS_Fail)
358       Вызывает UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Reserialized but '%i' failed: See output log for details.", Results.PackagesToReserialize.Num(), Results.FailedPackages.Num())
359       Вызывает FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize)
361     Иначе
363       Если (Notify.IsValid())
365         Вызывает Notify->SetCompletionState(SNotificationItem::CS_Success)
367       Вызывает UE_LOGF(LogMetasoundEditor, Display, "%i MetaSound(s) Successfully Reserialized.", Results.PackagesToReserialize.Num())
368       Вызывает FEditorFileUtils::PromptToCheckoutPackages(false, Results.PackagesToReserialize)
371 Если (Notify.IsValid())
373   Вызывает Notify->ExpireAndFadeout()
```

<a id="sym-678291"></a>

## Metasound::Editor::FSlateStyle::FSlateStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 399 · function

```
Metasound::Editor::FSlateStyle::FSlateStyle()
```

AST · строки 399–548

```
400 Инициализирует — : FSlateStyleSet("MetaSoundStyle")
402 Вызывает SetParentStyleName(FAudioWidgetsStyle::Get().GetStyleSetName())
404 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Runtime/Metasound/Content/Editor/Slate"))
405 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
407 Объявляет — static const FVector2D Icon20x20(20.0f, 20.0f);
408 Объявляет — static const FVector2D Icon40x40(40.0f, 40.0f);
410 Объявляет — static const FVector2D Icon16 = FVector2D(16.0f, 16.0f);
411 Объявляет — static const FVector2D Icon64 = FVector2D(64.0f, 64.0f);
413 Объявляет — const FVector2D Icon15x11(15.0f, 11.0f);
417 Вызывает Set("MetaSoundPatch.Color", FColor(31, 133, 31))
418 Вызывает Set("MetaSoundSource.Color", FColor(103, 214, 66))
421 Вызывает Set("MetasoundEditor.Play", new IMAGE_BRUSH_SVG(TEXT("Icons/play"), Icon40x40))
422 Вызывает Set("MetasoundEditor.Play.Small", new IMAGE_BRUSH_SVG(TEXT("Icons/play"), Icon20x20))
423 Вызывает Set("MetasoundEditor.Play.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/play_thumbnail"), Icon64))
424 Вызывает Set("MetasoundEditor.Play.Thumbnail.Hovered", new IMAGE_BRUSH_SVG(TEXT("Icons/play_thumbnail_hover"), Icon64))
426 Вызывает Set("MetasoundEditor.Play.Active.Valid", new IMAGE_BRUSH_SVG(TEXT("Icons/play_active_valid"), Icon40x40))
427 Вызывает Set("MetasoundEditor.Play.Active.Warning", new IMAGE_BRUSH_SVG(TEXT("Icons/play_active_warning"), Icon40x40))
428 Вызывает Set("MetasoundEditor.Play.Inactive.Valid", new IMAGE_BRUSH_SVG(TEXT("Icons/play_inactive_valid"), Icon40x40))
429 Вызывает Set("MetasoundEditor.Play.Inactive.Warning", new IMAGE_BRUSH_SVG(TEXT("Icons/play_inactive_warning"), Icon40x40))
430 Вызывает Set("MetasoundEditor.Play.Error", new IMAGE_BRUSH_SVG(TEXT("Icons/play_error"), Icon40x40))
432 Вызывает Set("MetasoundEditor.Stop", new IMAGE_BRUSH_SVG(TEXT("Icons/stop"), Icon40x40))
434 Вызывает Set("MetasoundEditor.Stop.Disabled", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_disabled"), Icon40x40))
435 Вызывает Set("MetasoundEditor.Stop.Active", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_active"), Icon40x40))
436 Вызывает Set("MetasoundEditor.Stop.Inactive", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_inactive"), Icon40x40))
437 Вызывает Set("MetasoundEditor.Stop.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_thumbnail"), Icon64))
438 Вызывает Set("MetasoundEditor.Stop.Thumbnail.Hovered", new IMAGE_BRUSH_SVG(TEXT("Icons/stop_thumbnail_hover"), Icon64))
440 Вызывает Set("MetasoundEditor.Import", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/build_40x.png")), Icon40x40))
441 Вызывает Set("MetasoundEditor.Import.Small", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/build_40x.png")), Icon20x20))
442 Вызывает Set("MetasoundEditor.Export", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/build_40x.png")), Icon40x40))
443 Вызывает Set("MetasoundEditor.Export.Small", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/build_40x.png")), Icon20x20))
444 Вызывает Set("MetasoundEditor.ExportError", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/build_error_40x.png")), Icon40x40))
445 Вызывает Set("MetasoundEditor.ExportError.Small", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/build_error_40x.png")), Icon20x20))
446 Вызывает Set("MetasoundEditor.Settings", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/settings_40x.png")), Icon20x20))
449 Вызывает Set("MetasoundEditor.Graph.Node.Body.Input", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_input_body_64x.png")), FVector2D(114.0f, 64.0f)))
450 Вызывает Set("MetasoundEditor.Graph.Node.Body.Default", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_default_body_64x.png")), FVector2D(64.0f, 64.0f)))
452 Вызывает Set("MetasoundEditor.Graph.TriggerPin.Connected", new IMAGE_BRUSH(TEXT("Graph/pin_trigger_connected"), Icon15x11))
453 Вызывает Set("MetasoundEditor.Graph.TriggerPin.Disconnected", new IMAGE_BRUSH(TEXT("Graph/pin_trigger_disconnected"), Icon15x11))
455 Вызывает Set("MetasoundEditor.Graph.Node.Class.Native", new IMAGE_BRUSH_SVG(TEXT("Icons/native_node"), FVector2D(8.0f, 16.0f)))
456 Вызывает Set("MetasoundEditor.Graph.Node.Class.Graph", new IMAGE_BRUSH_SVG(TEXT("Icons/graph_node"), Icon16))
457 Вызывает Set("MetasoundEditor.Graph.Node.Class.Input", new IMAGE_BRUSH_SVG(TEXT("Icons/input_node"), FVector2D(16.0f, 13.0f)))
458 Вызывает Set("MetasoundEditor.Graph.Node.Class.Output", new IMAGE_BRUSH_SVG(TEXT("Icons/output_node"), FVector2D(16.0f, 13.0f)))
459 Вызывает Set("MetasoundEditor.Graph.Node.Class.Reroute", new IMAGE_BRUSH_SVG(TEXT("Icons/reroute_node"), Icon16))
460 Вызывает Set("MetasoundEditor.Graph.Node.Class.Variable", new IMAGE_BRUSH_SVG(TEXT("Icons/variable_node"), FVector2D(16.0f, 13.0f)))
462 Вызывает Set("MetasoundEditor.Graph.Node.Math.Add", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_math_add_40x.png")), Icon40x40))
463 Вызывает Set("MetasoundEditor.Graph.Node.Math.Divide", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_math_divide_40x.png")), Icon40x40))
464 Вызывает Set("MetasoundEditor.Graph.Node.Math.Modulo", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_math_modulo_40x.png")), Icon40x40))
465 Вызывает Set("MetasoundEditor.Graph.Node.Math.Multiply", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_math_multiply_40x.png")), Icon40x40))
466 Вызывает Set("MetasoundEditor.Graph.Node.Math.Subtract", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_math_subtract_40x.png")), Icon40x40))
467 Вызывает Set("MetasoundEditor.Graph.Node.Math.Power", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_math_power_40x.png")), Icon40x40))
468 Вызывает Set("MetasoundEditor.Graph.Node.Math.Logarithm", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_math_logarithm_40x.png")), Icon40x40))
469 Вызывает Set("MetasoundEditor.Graph.Node.Conversion", new FSlateImageBrush(RootToContentDir(TEXT("/Graph/node_conversion_40x.png")), Icon40x40))
471 Вызывает Set("MetasoundEditor.Graph.InvalidReroute", new IMAGE_BRUSH_SVG(TEXT("Icons/invalid_reroute"), Icon16))
472 Вызывает Set("MetasoundEditor.Graph.ConstructorPinArray", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/array_pin_rotated.png")), Icon16))
473 Вызывает Set("MetasoundEditor.Graph.ConstructorPinArrayDisconnected", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/array_pin_rotated_disconnected.png")), Icon16))
474 Вызывает Set("MetasoundEditor.Graph.ArrayPin", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/array_pin.png")), Icon16))
475 Вызывает Set("MetasoundEditor.Graph.ConstructorPin", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/square_pin_rotated.png")), Icon16))
476 Вызывает Set("MetasoundEditor.Graph.ConstructorPinDisconnected", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/square_pin_rotated_disconnected.png")), Icon16))
479 Вызывает Set("MetasoundEditor.Analyzers.BackgroundColor", FLinearColor(0.0075f, 0.0075f, 0.0075f, 1.0f))
480 Вызывает Set("MetasoundEditor.Analyzers.ForegroundColor", FLinearColor(0.025719f, 0.208333f, 0.069907f, 1.0f))
483 Вызывает Set("MetasoundEditor.Audition", new IMAGE_BRUSH_SVG(TEXT("Icons/metasound_page"), Icon16))
484 Вызывает Set("MetasoundEditor.Metasound.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/metasound_icon"), Icon16))
485 Вызывает Set("MetasoundEditor.Speaker", new FSlateImageBrush(RootToContentDir(TEXT("/Icons/speaker_144x.png")), FVector2D(144.0f, 144.0f)))
486 Вызывает Set("MetasoundEditor.InterfacesInOut.Background", new FSlateBoxBrush(FAppStyle::Get().GetContentRootDir() / TEXT("Common/RoundedSelection_16x.png"), 4.0f / 16.0f, FLinearColor(1.f, 1.f, 1.f, 0.1f)))
489 Вызывает Set("MetasoundEditor.Page.Executing.ForegroundColor", FStyleColors::AccentGreen.GetSpecifiedColor())
490 Вызывает Set("MetasoundEditor.Page.Executing", new IMAGE_BRUSH_SVG(TEXT("Icons/metasound_page_exec"), Icon16))
493 Объявляет — auto SetClassIcon = [this, InIcon16 = Icon16, InIcon64 = Icon64](const FString& ClassName) { const FString IconFileName = FString::Printf(TEXT("Icons/%s"), *ClassName.ToLower()); const FSlateColor DefaultForeground(FStyleColors::Foreground); Set(*FString::Printf(TEXT("ClassIcon.%s"), *ClassName), new IMAGE_BRUSH_SVG(IconFileName, InIcon16)); Set(*FString::Printf(TEXT("ClassThumbnail.%s"), *ClassName), new IMAGE_BRUSH_SVG(IconFileName, InIcon64)); };
502 Вызывает SetClassIcon(TEXT("MetasoundPatch"))
503 Вызывает SetClassIcon(TEXT("MetasoundSource"))
505 Вызывает Set("MetasoundEditor.Metasound.Node.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/metasound"), Icon20x20))
506 Вызывает Set("MetasoundEditor.MetasoundPatch.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundpatch_icon"), Icon20x20))
507 Вызывает Set("MetasoundEditor.MetasoundPatch.Preset.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundpatchpreset_icon"), Icon20x20))
508 Вызывает Set("MetasoundEditor.MetasoundSource.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundsource_icon"), Icon20x20))
509 Вызывает Set("MetasoundEditor.MetasoundSource.Preset.Icon", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundsourcepreset_icon"), Icon20x20))
510 Вызывает Set("MetasoundEditor.MetasoundPatch.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundpatch_thumbnail"), Icon20x20))
511 Вызывает Set("MetasoundEditor.MetasoundPatch.Preset.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundpatchpreset_thumbnail"), Icon20x20))
512 Вызывает Set("MetasoundEditor.MetasoundSource.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundsource_thumbnail"), Icon20x20))
513 Вызывает Set("MetasoundEditor.MetasoundSource.Preset.Thumbnail", new IMAGE_BRUSH_SVG(TEXT("Icons/metasoundsourcepreset_thumbnail"), Icon20x20))
518 Объявляет — const FLinearColor& AnalyzerBackgroundColor = GetColor("MetasoundEditor.Analyzers.BackgroundColor");
519 Объявляет — const FLinearColor& AnalyzerForegroundColor = GetColor("MetasoundEditor.Analyzers.ForegroundColor");
522 Объявляет — FAudioMeterDefaultColorStyle MeterStyle;
523 Записывает в MeterStyle.MeterValueColor значение AnalyzerForegroundColor
524 Вызывает Set("AudioMeter.DefaultColorStyle", MeterStyle)
526 Вызывает Set("AudioOscilloscope.PanelStyle", FAudioOscilloscopePanelStyle() .SetWaveViewerStyle(FSampledSequenceViewerStyle() .SetSequenceColor(AnalyzerForegroundColor)))
530 Вызывает Set("AudioSpectrumPlot.Style", FAudioSpectrumPlotStyle() .SetCrosshairColor(FSlateColor(AnalyzerForegroundColor).UseSubduedForeground()) .SetSpectrumColor(AnalyzerForegroundColor))
534 Вызывает Set("AudioVectorscope.PanelStyle", FAudioVectorscopePanelStyle() .SetVectorViewerStyle(FSampledSequenceVectorViewerStyle() .SetLineColor(AnalyzerForegroundColor)))
538 Вызывает Set("AudioAnalyzerRack.BackgroundColor", AnalyzerBackgroundColor)
541 Вызывает AddDynamicLoadedWidgetStyle<FAudioMaterialKnobStyle>([]() { return GetDefault<UMetasoundEditorSettings>()->KnobStyleOverride; })
542 Вызывает AddDynamicLoadedWidgetStyle<FAudioMaterialSliderStyle>([]() { return GetDefault<UMetasoundEditorSettings>()->SliderStyleOverride; })
543 Вызывает AddDynamicLoadedWidgetStyle<FAudioMaterialButtonStyle>([]() { return GetDefault<UMetasoundEditorSettings>()->ButtonStyleOverride; })
544 Вызывает AddDynamicLoadedWidgetStyle<FAudioMaterialMeterStyle>([]() { return GetDefault<UMetasoundEditorSettings>()->MeterStyleOverride; })
547 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-678292"></a>

## Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 494 · function

```
Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860902(const FString& ClassName)
```

Лямбда AST · строки 494–500

```
493 Захват лямбды — [this, InIcon16 = Icon16, InIcon64 = Icon64]
495 Объявляет — const FString IconFileName = FString::Printf(TEXT("Icons/%s"), *ClassName.ToLower());
496 Объявляет — const FSlateColor DefaultForeground(FStyleColors::Foreground);
498 Вызывает Set(*FString::Printf(TEXT("ClassIcon.%s"), *ClassName), new IMAGE_BRUSH_SVG(IconFileName, InIcon16))
499 Вызывает Set(*FString::Printf(TEXT("ClassThumbnail.%s"), *ClassName), new IMAGE_BRUSH_SVG(IconFileName, InIcon64))
```

<a id="sym-678293"></a>

## Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 541 · function

```
Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860a02()
```

Лямбда AST · строки 541–541

```
541 Захват лямбды — []
541 Возвращает GetDefault<UMetasoundEditorSettings>()->KnobStyleOverride
```

<a id="sym-678294"></a>

## Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 542 · function

```
Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860b02()
```

Лямбда AST · строки 542–542

```
542 Захват лямбды — []
542 Возвращает GetDefault<UMetasoundEditorSettings>()->SliderStyleOverride
```

<a id="sym-678295"></a>

## Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 543 · function

```
Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860c02()
```

Лямбда AST · строки 543–543

```
543 Захват лямбды — []
543 Возвращает GetDefault<UMetasoundEditorSettings>()->ButtonStyleOverride
```

<a id="sym-678296"></a>

## Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 544 · function

```
Metasound::Editor::FSlateStyle::FSlateStyle::__anon9d8d8e860d02()
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — []
544 Возвращает GetDefault<UMetasoundEditorSettings>()->MeterStyleOverride
```

<a id="sym-678297"></a>

## Metasound::Editor::FSlateStyle::GetWidgetStyleInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 551 · function

```
const FSlateWidgetStyle * Metasound::Editor::FSlateStyle::GetWidgetStyleInternal(const FName DesiredTypeName,const FName StyleName,const FSlateWidgetStyle * DefaultStyle,bool bWarnIfNotFound) const
```

AST · строки 551–573

```
553 Если (const auto* WidgetStyleLoader = AudioMaterialWidgetStyleLoaders.Find(DesiredTypeName))
555   Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
556   Если (EditorSettings == nullptr || !EditorSettings->bUseAudioMaterialWidgets)
558     Вызывает ensure(!bWarnIfNotFound)
561     Возвращает nullptr
564   Если (const FSlateWidgetStyle* CustomWidgetStyle = (*WidgetStyleLoader)->LoadWidgetStyle())
566     Возвращает CustomWidgetStyle
570 Объявляет — const FSlateWidgetStyle* WidgetStyle = FSlateStyleSet::GetWidgetStyleInternal(DesiredTypeName, StyleName, DefaultStyle, bWarnIfNotFound);
571 Вызывает ensure(!bWarnIfNotFound || WidgetStyle != nullptr)
572 Возвращает WidgetStyle
```

<a id="sym-678298"></a>

## Metasound::Editor::FSlateStyle::AddDynamicLoadedWidgetStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 578 · function

```
void Metasound::Editor::FSlateStyle::AddDynamicLoadedWidgetStyle(FGetAssetPathFunc GetAssetPath)
```

AST · строки 578–582

```
580 Операция — static_assert(std::is_base_of_v<FAudioMaterialWidgetStyle, WidgetStyleType>);
581 Вызывает AudioMaterialWidgetStyleLoaders.Add(WidgetStyleType::TypeName, MakeShared<TWidgetStyleLoader<WidgetStyleType>>(GetAssetPath))
```

<a id="sym-678299"></a>

## Metasound::Editor::FSlateStyle::IWidgetStyleLoader::~IWidgetStyleLoader

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 587 · function

```
Metasound::Editor::FSlateStyle::IWidgetStyleLoader::~IWidgetStyleLoader()
```

AST · строки 587–587

```
587 Пустое тело функции.
```

<a id="sym-678300"></a>

## Metasound::Editor::FSlateStyle::IWidgetStyleLoader::LoadWidgetStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 588 · prototype

```
const FSlateWidgetStyle * Metasound::Editor::FSlateStyle::IWidgetStyleLoader::LoadWidgetStyle()
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-678301"></a>

## Metasound::Editor::FSlateStyle::TWidgetStyleLoader::TWidgetStyleLoader

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 595 · function

```
Metasound::Editor::FSlateStyle::TWidgetStyleLoader::TWidgetStyleLoader(FGetAssetPathFunc InGetAssetPath)
```

AST · строки 595–599

```
596 Инициализирует — : GetAssetPath(InGetAssetPath)
597 Пустое тело функции.
```

<a id="sym-678302"></a>

## Metasound::Editor::FSlateStyle::TWidgetStyleLoader::LoadWidgetStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 601 · function

```
const FSlateWidgetStyle * Metasound::Editor::FSlateStyle::TWidgetStyleLoader::LoadWidgetStyle()
```

AST · строки 601–617

```
603 Объявляет — TSoftObjectPtr<USlateWidgetStyleAsset> SoftObjectPtr(GetAssetPath());
604 Если (const USlateWidgetStyleAsset* WidgetStyleAsset = SoftObjectPtr.LoadSynchronous())
606   Если (const WidgetStyleType* WidgetStyle = WidgetStyleAsset->GetStyle<WidgetStyleType>())
609     Записывает в CachedStyle значение *WidgetStyle
612     Возвращает &CachedStyle
616 Возвращает nullptr
```

<a id="sym-678303"></a>

## Metasound::Editor::Style::CreateSlateIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 629 · function

```
FSlateIcon Metasound::Editor::Style::CreateSlateIcon(FName InName)
```

AST · строки 629–632

```
631 Возвращает { "MetaSoundStyle", InName}
```

<a id="sym-678304"></a>

## Metasound::Editor::Style::GetSlateBrushSafe

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 634 · function

```
const FSlateBrush & Metasound::Editor::Style::GetSlateBrushSafe(FName InName)
```

Границы Ctags · строки 634–653

```
636 Объявляет — const ISlateStyle* MetaSoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle");
637 Если (ensureMsgf(MetaSoundStyle, TEXT("Missing slate style 'MetaSoundStyle'")))
639   Объявляет — const FSlateBrush* Brush = MetaSoundStyle->GetBrush(InName);
640   Если (ensureMsgf(Brush, TEXT("Missing brush '%s'"), *InName.ToString()))
642     Возвращает *Brush
646 Если (const FSlateBrush* NoBrush = FAppStyle::GetBrush("NoBrush"))
648   Возвращает *NoBrush
651 Объявляет — static const FSlateBrush NullBrush;
652 Возвращает NullBrush
```

<a id="sym-678305"></a>

## Metasound::Editor::Style::GetPageExecutingColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 655 · function

```
const FSlateColor & Metasound::Editor::Style::GetPageExecutingColor()
```

Границы Ctags · строки 655–668

```
657 Объявляет — auto MakeColor = []() -> FSlateColor { if (const ISlateStyle* MetaSoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle")) { return MetaSoundStyle->GetColor("MetasoundEditor.Page.Executing.ForegroundColor"); } return FStyleColors::AccentWhite; };
666 Объявляет — static const FSlateColor AnalyzerColor = MakeColor();
667 Возвращает AnalyzerColor
```

<a id="sym-678306"></a>

## Metasound::Editor::Style::GetPageExecutingColor::__anon9d8d8e860e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 658 · function

```
FSlateColor Metasound::Editor::Style::GetPageExecutingColor::__anon9d8d8e860e02()
```

Лямбда AST · строки 658–665

```
657 Захват лямбды — []
659 Если (const ISlateStyle* MetaSoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
661   Возвращает MetaSoundStyle->GetColor("MetasoundEditor.Page.Executing.ForegroundColor")
664 Возвращает FStyleColors::AccentWhite
```

<a id="sym-678307"></a>

## Metasound::Editor::FModule::RegisterInputDefaultClasses

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 673 · function

```
void Metasound::Editor::FModule::RegisterInputDefaultClasses()
```

AST · строки 673–699

```
675 Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> NodeClass;
676 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
678   Объявляет — UClass* Class = *ClassIt;
679   Если (!Class->IsNative())
681     Переходит к следующей итерации — continue;
684   Если (Class->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists))
686     Переходит к следующей итерации — continue;
689   Если (!ClassIt->IsChildOf(UMetasoundEditorGraphMemberDefaultLiteral::StaticClass()))
691     Переходит к следующей итерации — continue;
694   Если (const UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteralCDO = Class->GetDefaultObject<UMetasoundEditorGraphMemberDefaultLiteral>())
696     Вызывает InputDefaultLiteralClassRegistry.Add(DefaultLiteralCDO->GetLiteralType(), DefaultLiteralCDO->GetClass())
```

<a id="sym-678308"></a>

## Metasound::Editor::FModule::RegisterFolderBulkOperations

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 701 · function

```
void Metasound::Editor::FModule::RegisterFolderBulkOperations()
```

AST · строки 701–716

```
703 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu"))
705   Объявляет — FToolMenuSection& BulkOpsSection = Menu->FindOrAddSection("PathContextBulkOperations");
706   Объявляет — constexpr bool bOpenSubMenuOnClick = false;
707   Вызывает BulkOpsSection.AddSubMenu( "MetaSounds", LOCTEXT("MetaSoundBulkOpsLabel", "MetaSounds"), LOCTEXT("MetaSoundBulkOps_ToolTip", "Bulk operations pertaining to MetaSound UObject types"), FNewToolMenuDelegate::CreateStatic(&ModulePrivate::AddVersionDocumentFolderMenuEntry), bOpenSubMenuOnClick, Style::CreateSlateIcon("ClassIcon.MetasoundPatch") )
```

<a id="sym-678309"></a>

## Metasound::Editor::FModule::RegisterPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 718 · function

```
void Metasound::Editor::FModule::RegisterPinType(FName InDataTypeName,FName InPinCategory,FName InPinSubCategory,const FSlateBrush * InPinConnectedIcon=nullptr,const FSlateBrush * InPinDisconnectedIcon=nullptr)
```

AST · строки 718–726

```
720 Объявляет — FGraphPinParams Params;
721 Записывает в Params.PinCategory значение InPinCategory
722 Записывает в Params.PinSubCategory значение InPinSubCategory
723 Записывает в Params.PinConnectedIcon значение InPinConnectedIcon
724 Записывает в Params.PinDisconnectedIcon значение InPinDisconnectedIcon
725 Вызывает GraphPanelPinFactory->RegisterPin(InDataTypeName, Params)
```

<a id="sym-678310"></a>

## Metasound::Editor::FModule::RegisterCustomPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 728 · function

```
void Metasound::Editor::FModule::RegisterCustomPinType(FName InDataTypeName,const FGraphPinParams & Params)
```

Передаёт управление GraphPanelPinFactory->RegisterPin с аргументами InDataTypeName, Params. Сам вызов записан как отдельная инструкция.

AST · строки 728–731

```
730 Вызывает GraphPanelPinFactory->RegisterPin(InDataTypeName, Params)
```

<a id="sym-678311"></a>

## Metasound::Editor::FModule::RegisterCustomNodeConfigurationDetailsCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 733 · function

```
void Metasound::Editor::FModule::RegisterCustomNodeConfigurationDetailsCustomization(FName InNodeConfigurationStructType,FCreateNodeConfigurationDetails InCreateDetailsFunc)
```

Передаёт управление CustomNodeConfigurationDetails.FindOrAdd с аргументами InNodeConfigurationStructType, InCreateDetailsFunc. Сам вызов записан как отдельная инструкция.

AST · строки 733–736

```
735 Вызывает CustomNodeConfigurationDetails.FindOrAdd(InNodeConfigurationStructType, InCreateDetailsFunc)
```

<a id="sym-678312"></a>

## Metasound::Editor::FModule::UnregisterCustomNodeConfigurationDetailsCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 738 · function

```
void Metasound::Editor::FModule::UnregisterCustomNodeConfigurationDetailsCustomization(FName InNodeConfigurationStructType)
```

Передаёт управление CustomNodeConfigurationDetails.Remove с аргументами InNodeConfigurationStructType. Сам вызов записан как отдельная инструкция.

AST · строки 738–741

```
740 Вызывает CustomNodeConfigurationDetails.Remove(InNodeConfigurationStructType)
```

<a id="sym-678313"></a>

## Metasound::Editor::FModule::RegisterGraphNodeVisualization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 743 · function

```
void Metasound::Editor::FModule::RegisterGraphNodeVisualization(FName InNodeClassName,FOnCreateGraphNodeVisualizationWidget OnCreateGraphNodeVisualizationWidget)
```

AST · строки 743–746

```
745 Вызывает FGraphNodeVisualizationRegistry::Get().RegisterVisualization(InNodeClassName, OnCreateGraphNodeVisualizationWidget)
```

<a id="sym-678314"></a>

## Metasound::Editor::FModule::IsRestrictedMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 748 · function

```
bool Metasound::Editor::FModule::IsRestrictedMode() const
```

AST · строки 748–751

```
750 Возвращает bIsRestrictedMode
```

<a id="sym-678315"></a>

## Metasound::Editor::FModule::SetRestrictedMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 753 · function

```
void Metasound::Editor::FModule::SetRestrictedMode(bool bInRestrictedMode)
```

AST · строки 753–758

```
755 Записывает в bIsRestrictedMode значение bInRestrictedMode
756 Объявляет — const bool bEnableLogging = !bIsRestrictedMode;
757 Вызывает Frontend::DocumentTransform::SetVersioningLoggingEnabled(bEnableLogging)
```

<a id="sym-678316"></a>

## Metasound::Editor::FModule::RegisterSettingsDelegates

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 760 · function

```
void Metasound::Editor::FModule::RegisterSettingsDelegates()
```

AST · строки 760–815

```
762 Объявляет — using namespace Engine;
766 Если (IsRunningCookCommandlet())
768   Завершает вызов без значения
771 Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
773 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
775   Вызывает Settings->GetOnDefaultRenamedDelegate().AddLambda([]() { FNotificationInfo Info(LOCTEXT("MetaSoundSettings_CannotNameDefaultPage", "Cannot name 'Default': reserved MetaSound page name")); Info.bFireAndForget = true; Info.ExpireDuration = 2.0f; Info.bUseThrobber = true; FSlateNotificationManager::Get().AddNotification(Info); })
785 Вызывает FEditorDelegates::PreBeginPIE.AddWeakLambda(EditorSettings, [this](const bool /* bSimulating */) { using namespace Metasound::Frontend; if (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>()) { if (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>()) { if (!EdSettings->bApplyAuditionSettingsInPIE) { Settings->OverrideTargetPageSettings({}); // Clear out page override if we want it disabled in PIE } } IMetaSoundAssetManager::GetChecked().ReregisterLoadedAssets(); } })
803 Вызывает FEditorDelegates::EndPIE.AddWeakLambda(EditorSettings, [](const bool /* bSimulating */) { if (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>()) { if (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>()) { Settings->OverrideTargetPageSettings(EdSettings->GetPageForAudition()); } } })
```

<a id="sym-678317"></a>

## Metasound::Editor::FModule::RegisterSettingsDelegates::__anon9d8d8e860f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 776 · function

```
Metasound::Editor::FModule::RegisterSettingsDelegates::__anon9d8d8e860f02()
```

Лямбда AST · строки 776–782

```
775 Захват лямбды — []
777 Объявляет — FNotificationInfo Info(LOCTEXT("MetaSoundSettings_CannotNameDefaultPage", "Cannot name 'Default': reserved MetaSound page name"));
778 Записывает в Info.bFireAndForget значение true
779 Записывает в Info.ExpireDuration значение 2.0f
780 Записывает в Info.bUseThrobber значение true
781 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-678318"></a>

## Metasound::Editor::FModule::RegisterSettingsDelegates::__anon9d8d8e861002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 786 · function

```
Metasound::Editor::FModule::RegisterSettingsDelegates::__anon9d8d8e861002(const bool )
```

Лямбда AST · строки 786–802

```
785 Захват лямбды — [this]
787 Объявляет — using namespace Metasound::Frontend;
789 Если (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>())
791   Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
793     Если (!EdSettings->bApplyAuditionSettingsInPIE)
796       Вызывает Settings->OverrideTargetPageSettings({})
800   Вызывает IMetaSoundAssetManager::GetChecked().ReregisterLoadedAssets()
```

<a id="sym-678319"></a>

## Metasound::Editor::FModule::RegisterSettingsDelegates::__anon9d8d8e861102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 804 · function

```
Metasound::Editor::FModule::RegisterSettingsDelegates::__anon9d8d8e861102(const bool )
```

Лямбда AST · строки 804–813

```
803 Захват лямбды — []
806 Если (const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>())
808   Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
810     Вызывает Settings->OverrideTargetPageSettings(EdSettings->GetPageForAudition())
```

<a id="sym-678320"></a>

## Metasound::Editor::FModule::RegisterExplicitProxyClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 817 · function

```
void Metasound::Editor::FModule::RegisterExplicitProxyClass(const UClass & InClass)
```

AST · строки 817–826

```
819 Объявляет — using namespace Metasound::Frontend;
821 Объявляет — const IDataTypeRegistry& DataTypeRegistry = IDataTypeRegistry::Get();
822 Объявляет — FDataTypeRegistryInfo RegistryInfo;
823 Вызывает ensureAlways(DataTypeRegistry.IsUObjectProxyFactory(InClass.GetDefaultObject()))
825 Вызывает ExplicitProxyClasses.Add(&InClass)
```

<a id="sym-678321"></a>

## Metasound::Editor::FModule::IsExplicitProxyClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 828 · function

```
bool Metasound::Editor::FModule::IsExplicitProxyClass(const UClass & InClass) const
```

Возвращает результат ExplicitProxyClasses.Contains с аргументами &InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 828–831

```
830 Возвращает ExplicitProxyClasses.Contains(&InClass)
```

<a id="sym-678322"></a>

## Metasound::Editor::FModule::CreateMemberDefaultLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 833 · function

```
TUniquePtr<FMetasoundDefaultLiteralCustomizationBase> Metasound::Editor::FModule::CreateMemberDefaultLiteralCustomization(UClass & InClass,IDetailCategoryBuilder & InDefaultCategoryBuilder) const
```

AST · строки 833–842

```
835 Объявляет — const TUniquePtr<IMemberDefaultLiteralCustomizationFactory>* CustomizationFactory = LiteralCustomizationFactories.Find(&InClass);
836 Если (CustomizationFactory && CustomizationFactory->IsValid())
838   Возвращает (*CustomizationFactory)->CreateLiteralCustomization(InDefaultCategoryBuilder)
841 Возвращает nullptr
```

<a id="sym-678323"></a>

## Metasound::Editor::FModule::FindCreateCustomNodeConfigurationDetailsCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 844 · function

```
const FCreateNodeConfigurationDetails * Metasound::Editor::FModule::FindCreateCustomNodeConfigurationDetailsCustomization(FName InNodeConfigurationStructType) const
```

Возвращает результат CustomNodeConfigurationDetails.Find с аргументами InNodeConfigurationStructType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает CustomNodeConfigurationDetails.Find(InNodeConfigurationStructType)
```

<a id="sym-678324"></a>

## Metasound::Editor::FModule::FindDefaultLiteralClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 849 · function

```
const TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> Metasound::Editor::FModule::FindDefaultLiteralClass(EMetasoundFrontendLiteralType InLiteralType) const
```

Возвращает результат InputDefaultLiteralClassRegistry.FindRef с аргументами InLiteralType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–852

```
851 Возвращает InputDefaultLiteralClassRegistry.FindRef(InLiteralType)
```

<a id="sym-678325"></a>

## Metasound::Editor::FModule::GetIconBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 854 · function

```
const FSlateBrush * Metasound::Editor::FModule::GetIconBrush(FName InDataType,const bool bIsConstructorType) const
```

AST · строки 854–867

```
856 Объявляет — Frontend::FDataTypeRegistryInfo Info;
857 Вызывает Frontend::IDataTypeRegistry::Get().GetDataTypeInfo(InDataType, Info)
859 Если (Info.bIsArrayType)
861   Возвращает bIsConstructorType ? &Style::GetSlateBrushSafe("MetasoundEditor.Graph.ConstructorPinArray") : &Style::GetSlateBrushSafe("MetasoundEditor.Graph.ArrayPin")
863 Иначе
865   Возвращает bIsConstructorType ? &Style::GetSlateBrushSafe("MetasoundEditor.Graph.ConstructorPin") : FAppStyle::GetBrush("Icons.BulletPoint")
```

<a id="sym-678326"></a>

## Metasound::Editor::FModule::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 869 · function

```
bool Metasound::Editor::FModule::GetCustomPinIcons(UEdGraphPin * InPin,const FSlateBrush * & PinConnectedIcon,const FSlateBrush * & PinDisconnectedIcon) const
```

Возвращает результат GraphPanelPinFactory->GetCustomPinIcons с аргументами InPin, PinConnectedIcon, PinDisconnectedIcon. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает GraphPanelPinFactory->GetCustomPinIcons(InPin, PinConnectedIcon, PinDisconnectedIcon)
```

<a id="sym-678327"></a>

## Metasound::Editor::FModule::GetCustomPinIcons

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 874 · function

```
bool Metasound::Editor::FModule::GetCustomPinIcons(FName InDataType,const FSlateBrush * & PinConnectedIcon,const FSlateBrush * & PinDisconnectedIcon) const
```

Возвращает результат GraphPanelPinFactory->GetCustomPinIcons с аргументами InDataType, PinConnectedIcon, PinDisconnectedIcon. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–877

```
876 Возвращает GraphPanelPinFactory->GetCustomPinIcons(InDataType, PinConnectedIcon, PinDisconnectedIcon)
```

<a id="sym-678328"></a>

## Metasound::Editor::FModule::FindPinType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 879 · function

```
const FEdGraphPinType * Metasound::Editor::FModule::FindPinType(FName InDataTypeName) const
```

Возвращает результат GraphPanelPinFactory->FindPinType с аргументами InDataTypeName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает GraphPanelPinFactory->FindPinType(InDataTypeName)
```

<a id="sym-678329"></a>

## Metasound::Editor::FModule::GetGraphPanelPinFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 884 · function

```
TSharedRef<IMetaSoundGraphPanelPinFactory> Metasound::Editor::FModule::GetGraphPanelPinFactory() const
```

AST · строки 884–887

```
886 Возвращает StaticCastSharedRef<IMetaSoundGraphPanelPinFactory>(GraphPanelPinFactory.ToSharedRef())
```

<a id="sym-678330"></a>

## Metasound::Editor::FModule::IsMetaSoundAssetClass

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 889 · function

```
bool Metasound::Editor::FModule::IsMetaSoundAssetClass(const FTopLevelAssetPath & InClassName) const
```

AST · строки 889–897

```
891 Если (const UClass* ClassObject = FindObject<const UClass>(InClassName))
893   Возвращает IMetasoundUObjectRegistry::Get().IsRegisteredClass(*ClassObject)
896 Возвращает false
```

<a id="sym-678331"></a>

## Metasound::Editor::FModule::StartupModule

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 899 · function

```
void Metasound::Editor::FModule::StartupModule()
```

AST · строки 899–1107

```
901 Объявляет — using namespace Engine;
902 Объявляет — using namespace ModulePrivate;
904 Операция — METASOUND_LLM_SCOPE
906 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
908 Вызывает PropertyModule.RegisterCustomClassLayout( UMetaSoundPatch::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundDetailCustomization>(UMetaSoundPatch::GetDocumentPropertyName()); }))
912 Вызывает PropertyModule.RegisterCustomClassLayout( UMetaSoundSource::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundDetailCustomization>(UMetaSoundSource::GetDocumentPropertyName()); }))
916 Вызывает PropertyModule.RegisterCustomClassLayout( UMetasoundInterfacesView::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundInterfacesDetailCustomization>(); }))
920 Вызывает PropertyModule.RegisterCustomClassLayout( UMetasoundPagesView::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundPagesDetailCustomization>(); }))
924 Вызывает PropertyModule.RegisterCustomClassLayout( UMetasoundEditorGraphNode::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetaSoundNodeDetailCustomization>(); }))
928 Вызывает PropertyModule.RegisterCustomClassLayout( UMetasoundEditorGraphInput::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundInputDetailCustomization>(); }))
932 Вызывает PropertyModule.RegisterCustomClassLayout( UMetasoundEditorGraphOutput::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundOutputDetailCustomization>(); }))
936 Вызывает PropertyModule.RegisterCustomClassLayout( UMetasoundEditorGraphVariable::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundVariableDetailCustomization>(); }))
940 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "MetasoundEditorGraphMemberDefaultBoolRef", FOnGetPropertyTypeCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundMemberDefaultBoolDetailCustomization>(); }))
944 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "MetasoundEditorGraphMemberDefaultIntRef", FOnGetPropertyTypeCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundMemberDefaultIntDetailCustomization>(); }))
948 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "MetasoundEditorGraphMemberDefaultObjectRef", FOnGetPropertyTypeCustomizationInstance::CreateLambda([]() { return MakeShared<FMetasoundMemberDefaultObjectDetailCustomization>(); }))
952 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultLiteral::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
953 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultBool::StaticClass(), MakeUnique<FMetasoundBoolLiteralCustomizationFactory>())
954 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultBoolArray::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
955 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultFloat::StaticClass(), MakeUnique<FMetasoundFloatLiteralCustomizationFactory>())
956 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultFloatArray::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
957 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultInt::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
958 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultIntArray::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
959 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultObject::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
960 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultObjectArray::StaticClass(), MakeUnique<FMetasoundObjectArrayLiteralCustomizationFactory>())
961 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultString::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
962 Вызывает LiteralCustomizationFactories.Add(UMetasoundEditorGraphMemberDefaultStringArray::StaticClass(), MakeUnique<FMetasoundDefaultLiteralCustomizationFactory>())
964 Записывает в StyleSet значение MakeShared<FSlateStyle>()
966 Вызывает RegisterCustomNodeConfigurationDetailsCustomization( FMetaSoundDynamicInterfaceNodeConfiguration::StaticStruct()->GetFName(), [](TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode) { return MakeShareable(new FDynamicInterfaceNodeConfigurationCustomization(InStructProperty, InNode)); })
972 Вызывает RegisteredCustomNodeConfigurationDetails.Add(FMetaSoundDynamicInterfaceNodeConfiguration::StaticStruct()->GetFName())
974 Вызывает RegisterInputDefaultClasses()
976 Записывает в GraphConnectionFactory значение MakeShared<FGraphConnectionDrawingPolicyFactory>()
977 Вызывает FEdGraphUtilities::RegisterVisualPinConnectionFactory(GraphConnectionFactory)
979 Записывает в GraphNodeFactory значение MakeShared<FMetasoundGraphNodeFactory>()
980 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(GraphNodeFactory)
982 Записывает в GraphPanelPinFactory значение MakeShared<FMetaSoundGraphPanelPinFactory>()
983 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPanelPinFactory)
985 Вызывает RegisterGraphNodeVisualization( "UE.Biquad Filter.Audio", FOnCreateGraphNodeVisualizationWidget::CreateStatic(&CreateMetaSoundBiquadFilterGraphNodeVisualizationWidget))
989 Вызывает RegisterGraphNodeVisualization( "UE.Ladder Filter.Audio", FOnCreateGraphNodeVisualizationWidget::CreateStatic(&CreateMetaSoundLadderFilterGraphNodeVisualizationWidget))
993 Вызывает RegisterGraphNodeVisualization( "UE.One-Pole High Pass Filter.Audio", FOnCreateGraphNodeVisualizationWidget::CreateStatic(&CreateMetaSoundOnePoleHighPassFilterGraphNodeVisualizationWidget))
997 Вызывает RegisterGraphNodeVisualization( "UE.One-Pole Low Pass Filter.Audio", FOnCreateGraphNodeVisualizationWidget::CreateStatic(&CreateMetaSoundOnePoleLowPassFilterGraphNodeVisualizationWidget))
1001 Вызывает RegisterGraphNodeVisualization( "UE.State Variable Filter.Audio", FOnCreateGraphNodeVisualizationWidget::CreateStatic(&CreateMetaSoundStateVariableFilterGraphNodeVisualizationWidget))
1005 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
1007 Вызывает SettingsModule.RegisterSettings("Editor", "ContentEditors", "MetaSound Editor", LOCTEXT("MetaSoundEditorSettingsName", "MetaSound Editor"), LOCTEXT("MetaSoundEditorSettingsDescription", "Customize MetaSound Editor."), GetMutableDefault<UMetasoundEditorSettings>() )
1016 Объявляет — IMetasoundEngineModule& MetaSoundEngineModule = FModuleManager::LoadModuleChecked<IMetasoundEngineModule>("MetasoundEngine");
1019 Вызывает MetaSoundEngineModule.GetOnGraphRegisteredDelegate().BindLambda([](UObject& InMetaSound, Engine::ERegistrationAssetContext AssetContext) { using namespace Engine; { Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions(); RegOptions.bForceViewSynchronization = AssetContext == ERegistrationAssetContext::Renaming; FGraphBuilder::RegisterGraphWithFrontend(InMetaSound, MoveTemp(RegOptions)); } })
1029 Вызывает MetaSoundEngineModule.GetOnGraphUnregisteredDelegate().BindLambda([](UObject& InMetaSound, Engine::ERegistrationAssetContext AssetContext) { using namespace Engine; switch(AssetContext) { case ERegistrationAssetContext::Reloading: case ERegistrationAssetContext::Removing: case ERegistrationAssetContext::Renaming: { if (GIsEditor) { UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>(); if (AssetEditorSubsystem) { // Close the editors so the internal reference to the builder doesn't suddenly // upon GC enter an invalid state (pointing to a null MetaSound asset) AssetEditorSubsystem->CloseAllEditorsForAsset(&InMetaSound); } } break; } case ERegistrationAssetContext::None: default: { break; } } Metasound::IMetasoundUObjectRegistry& UObjectRegistry = Metasound::IMetasoundUObjectRegistry::Get(); if (FMetasoundAssetBase* AssetBase = UObjectRegistry.GetObjectAsAssetBase(&InMetaSound)) { AssetBase->UnregisterGraphWithFrontend(); } })
1068 Вызывает Frontend::DocumentTransform::RegisterNodeDisplayNameProjection([](const Frontend::FNodeHandle& NodeHandle) { constexpr bool bIncludeNamespace = false; return FGraphBuilder::GetDisplayName(*NodeHandle, bIncludeNamespace); })
1074 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(AssetToolName).Get();
1075 Вызывает AssetTools.GetOnPackageMigration().AddRaw(this, &FModule::OnPackageMigration)
1077 Вызывает RegisterSettingsDelegates()
1078 Вызывает RegisterFolderBulkOperations()
1081 Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
1082 Объявляет — UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>();
1083 Если (Settings && EditorSettings)
1085   Вызывает Settings->OverrideTargetPageSettings(EditorSettings->GetPageForAudition())
1089 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( SMetasoundInputBrowser::TabId, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs&) -> TSharedRef<SDockTab> { TSharedRef<SMetasoundInputBrowser> Browser = SNew(SMetasoundInputBrowser); return SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(LOCTEXT("MetaSoundInputBrowserTabTitle", "MetaSound Input Browser")) [ Browser ]; })) .SetDisplayName(LOCTEXT("MetaSoundInputBrowserDisplayName", "MetaSound Input Browser")) .SetTooltipText(LOCTEXT("MetaSoundInputBrowserTooltip", "Bulk view and edit MetaSound input values across multiple assets")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon("MetaSoundStyle", "MetasoundEditor.Metasound.Icon"))
1106 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-678332"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 910 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861202()
```

Лямбда AST · строки 910–910

```
910 Захват лямбды — []
910 Возвращает MakeShared<FMetasoundDetailCustomization>(UMetaSoundPatch::GetDocumentPropertyName())
```

<a id="sym-678333"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 914 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861302()
```

Лямбда AST · строки 914–914

```
914 Захват лямбды — []
914 Возвращает MakeShared<FMetasoundDetailCustomization>(UMetaSoundSource::GetDocumentPropertyName())
```

<a id="sym-678334"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 918 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861402()
```

Лямбда AST · строки 918–918

```
918 Захват лямбды — []
918 Возвращает MakeShared<FMetasoundInterfacesDetailCustomization>()
```

<a id="sym-678335"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 922 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861502()
```

Лямбда AST · строки 922–922

```
922 Захват лямбды — []
922 Возвращает MakeShared<FMetasoundPagesDetailCustomization>()
```

<a id="sym-678336"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 926 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861602()
```

Лямбда AST · строки 926–926

```
926 Захват лямбды — []
926 Возвращает MakeShared<FMetaSoundNodeDetailCustomization>()
```

<a id="sym-678337"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 930 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861702()
```

Лямбда AST · строки 930–930

```
930 Захват лямбды — []
930 Возвращает MakeShared<FMetasoundInputDetailCustomization>()
```

<a id="sym-678338"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 934 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861802()
```

Лямбда AST · строки 934–934

```
934 Захват лямбды — []
934 Возвращает MakeShared<FMetasoundOutputDetailCustomization>()
```

<a id="sym-678339"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 938 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861902()
```

Лямбда AST · строки 938–938

```
938 Захват лямбды — []
938 Возвращает MakeShared<FMetasoundVariableDetailCustomization>()
```

<a id="sym-678340"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 942 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861a02()
```

Лямбда AST · строки 942–942

```
942 Захват лямбды — []
942 Возвращает MakeShared<FMetasoundMemberDefaultBoolDetailCustomization>()
```

<a id="sym-678341"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 946 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861b02()
```

Лямбда AST · строки 946–946

```
946 Захват лямбды — []
946 Возвращает MakeShared<FMetasoundMemberDefaultIntDetailCustomization>()
```

<a id="sym-678342"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 950 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861c02()
```

Лямбда AST · строки 950–950

```
950 Захват лямбды — []
950 Возвращает MakeShared<FMetasoundMemberDefaultObjectDetailCustomization>()
```

<a id="sym-678343"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 969 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861d02(TSharedPtr<IPropertyHandle> InStructProperty, TWeakObjectPtr<UMetasoundEditorGraphNode> InNode)
```

Лямбда AST · строки 969–971

```
968 Захват лямбды — []
970 Возвращает MakeShareable(new FDynamicInterfaceNodeConfigurationCustomization(InStructProperty, InNode))
```

<a id="sym-678344"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 1020 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861e02(UObject& InMetaSound, Engine::ERegistrationAssetContext AssetContext)
```

Лямбда AST · строки 1020–1028

```
1019 Захват лямбды — []
1021 Объявляет — using namespace Engine;
1024 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
1025 Записывает в RegOptions.bForceViewSynchronization значение AssetContext == ERegistrationAssetContext::Renaming
1026 Вызывает FGraphBuilder::RegisterGraphWithFrontend(InMetaSound, MoveTemp(RegOptions))
```

<a id="sym-678345"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e861f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 1030 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e861f02(UObject& InMetaSound, Engine::ERegistrationAssetContext AssetContext)
```

Лямбда AST · строки 1030–1064

```
1029 Захват лямбды — []
1031 Объявляет — using namespace Engine;
1033 Выбор ветви — switch(AssetContext)
1035   Ветка ERegistrationAssetContext::Reloading
1036   Ветка ERegistrationAssetContext::Removing
1037   Ветка ERegistrationAssetContext::Renaming
1039     Если (GIsEditor)
1041       Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
1042       Если (AssetEditorSubsystem)
1046         Вызывает AssetEditorSubsystem->CloseAllEditorsForAsset(&InMetaSound)
1049     Выходит из ближайшего цикла или switch — break;
1052   Ветка ERegistrationAssetContext::None
1053   Ветка default
1055     Выходит из ближайшего цикла или switch — break;
1059 Объявляет — Metasound::IMetasoundUObjectRegistry& UObjectRegistry = Metasound::IMetasoundUObjectRegistry::Get();
1060 Если (FMetasoundAssetBase* AssetBase = UObjectRegistry.GetObjectAsAssetBase(&InMetaSound))
1062   Вызывает AssetBase->UnregisterGraphWithFrontend()
```

<a id="sym-678346"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e862002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 1069 · function

```
Metasound::Editor::FModule::StartupModule::__anon9d8d8e862002(const Frontend::FNodeHandle& NodeHandle)
```

Лямбда AST · строки 1069–1072

```
1068 Захват лямбды — []
1070 Объявляет — constexpr bool bIncludeNamespace = false;
1071 Возвращает FGraphBuilder::GetDisplayName(*NodeHandle, bIncludeNamespace)
```

<a id="sym-678347"></a>

## Metasound::Editor::FModule::StartupModule::__anon9d8d8e862102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 1092 · function

```
TSharedRef<SDockTab> Metasound::Editor::FModule::StartupModule::__anon9d8d8e862102(const FSpawnTabArgs&)
```

Лямбда AST · строки 1092–1100

```
1091 Захват лямбды — []
1093 Объявляет — TSharedRef<SMetasoundInputBrowser> Browser = SNew(SMetasoundInputBrowser);
1094 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) .Label(LOCTEXT("MetaSoundInputBrowserTabTitle", "MetaSound Input Browser")) [ Browser ]
```

<a id="sym-678348"></a>

## Metasound::Editor::FModule::ShutdownModule

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 1109 · function

```
void Metasound::Editor::FModule::ShutdownModule()
```

AST · строки 1109–1153

```
1111 Объявляет — using namespace ModulePrivate;
1113 Операция — METASOUND_LLM_SCOPE
1115 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(SMetasoundInputBrowser::TabId)
1117 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
1119   Вызывает SettingsModule->UnregisterSettings("Editor", "Audio", "MetaSound Editor")
1122 Если (FModuleManager::Get().IsModuleLoaded(AssetToolName))
1124   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(AssetToolName).Get();
1125   Вызывает AssetTools.GetOnPackageMigration().RemoveAll(this)
1128 Если (GraphConnectionFactory.IsValid())
1130   Вызывает FEdGraphUtilities::UnregisterVisualPinConnectionFactory(GraphConnectionFactory)
1133 Если (GraphNodeFactory.IsValid())
1135   Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(GraphNodeFactory)
1136   Вызывает GraphNodeFactory.Reset()
1139 Если (GraphPanelPinFactory.IsValid())
1141   Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPanelPinFactory)
1142   Вызывает GraphPanelPinFactory.Reset()
1145 Перебор — for (const FName& NodeConfigStructName : RegisteredCustomNodeConfigurationDetails)
1147   Вызывает UnregisterCustomNodeConfigurationDetailsCustomization(NodeConfigStructName)
1150 Вызывает LiteralCustomizationFactories.Reset()
1152 Вызывает FGraphNodeVisualizationRegistry::TearDown()
```

<a id="sym-678349"></a>

## Metasound::Editor::FModule::OnPackageMigration

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 1155 · function

```
void Metasound::Editor::FModule::OnPackageMigration(UE::AssetTools::FPackageMigrationContext & MigrationContext)
```

AST · строки 1155–1199

```
1157 Объявляет — using namespace Metasound::Frontend;
1162 Если (MigrationContext.GetCurrentStep() == UE::AssetTools::FPackageMigrationContext::EPackageMigrationStep::InstancedPackagesLoaded)
1165   Объявляет — TArray<FMetaSoundFrontendDocumentBuilder> NewMetaSoundAssetBuilders;
1166   Перебор — for (const UE::AssetTools::FPackageMigrationContext::FMigrationPackageData& MigrationPackageData : MigrationContext.GetMigrationPackagesData())
1168     Объявляет — UPackage* Package = MigrationPackageData.GetInstancedPackage();
1169     Если (Package)
1171       Объявляет — UObject* MainAsset = Package->FindAssetInPackage();
1173       Если (IMetasoundUObjectRegistry::Get().IsRegisteredClass(MainAsset))
1175         Вызывает NewMetaSoundAssetBuilders.Add(FMetaSoundFrontendDocumentBuilder(MainAsset))
1181   Объявляет — IMetaSoundAssetManager& AssetManager = IMetaSoundAssetManager::GetChecked();
1182   Объявляет — TMap<FNodeRegistryKey, FNodeRegistryKey> OldToNewReferenceKeys;
1183   Перебор — for (FMetaSoundFrontendDocumentBuilder& MetaSoundBuilder : NewMetaSoundAssetBuilders)
1185     Объявляет — FNodeRegistryKey OldRegistryKey(MetaSoundBuilder.GetConstDocumentChecked().RootGraph);
1186     Объявляет — FNodeRegistryKey NewRegistryKey(EMetasoundFrontendClassType::External, MetaSoundBuilder.GenerateNewClassName(), OldRegistryKey.Version);
1187     Записывает в OldToNewReferenceKeys.FindOrAdd(MoveTemp(OldRegistryKey)) значение MoveTemp(NewRegistryKey)
1189     Объявляет — UObject& MetaSoundObject = MetaSoundBuilder.CastDocumentObjectChecked<UObject>();
1190     Вызывает AssetManager.AddOrUpdateFromObject(MetaSoundObject)
1194   Перебор — for (FMetaSoundFrontendDocumentBuilder& MetaSoundBuilder : NewMetaSoundAssetBuilders)
1196     Вызывает MetaSoundBuilder.UpdateDependencyRegistryData(OldToNewReferenceKeys)
```

<a id="sym-678350"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorModule.cpp, строка 1222 · prototype

```
IMPLEMENT_MODULE(Metasound::Editor::FModule,MetasoundEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-678351"></a>

## UMetasoundEditorSettings::UMetasoundEditorSettings

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 21 · function

```
UMetasoundEditorSettings::UMetasoundEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–41

```
22 Инициализирует — : Super(ObjectInitializer)
25 Записывает в DefaultPinTypeColor значение FLinearColor(0.750000f, 0.6f, 0.4f, 1.0f)
27 Записывает в AudioPinTypeColor значение FLinearColor(1.0f, 0.3f, 1.0f, 1.0f)
28 Записывает в BooleanPinTypeColor значение FLinearColor(0.300000f, 0.0f, 0.0f, 1.0f)
29 Записывает в FloatPinTypeColor значение FLinearColor(0.357667f, 1.0f, 0.060000f, 1.0f)
30 Записывает в IntPinTypeColor значение FLinearColor(0.013575f, 0.770000f, 0.429609f, 1.0f)
31 Записывает в ObjectPinTypeColor значение FLinearColor(0.0f, 0.4f, 0.910000f, 1.0f)
32 Записывает в StringPinTypeColor значение FLinearColor(1.0f, 0.0f, 0.660537f, 1.0f)
33 Записывает в TimePinTypeColor значение FLinearColor(0.3f, 1.0f, 1.0f, 1.0f)
34 Записывает в TriggerPinTypeColor значение FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
35 Записывает в WaveTablePinTypeColor значение FLinearColor(0.580392f, 0.0f, 0.827450f, 1.0f)
37 Записывает в NativeNodeTitleColor значение FLinearColor(0.4f, 0.85f, 0.35f, 1.0f)
38 Записывает в InputNodeTitleColor значение FLinearColor(0.168f, 1.0f, 0.7294f)
39 Записывает в OutputNodeTitleColor значение FLinearColor(1.0f, 0.878f, 0.1686f)
40 Записывает в VariableNodeTitleColor значение FLinearColor(0.211f, 0.513f, 0.035f)
```

<a id="sym-678352"></a>

## UMetasoundEditorSettings::AddRecentlyUsedMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 43 · function

```
void UMetasoundEditorSettings::AddRecentlyUsedMetaSoundsGraphAction(FString && ActionKey)
```

AST · строки 43–57

```
45 Объявляет — const int32 ExistingIndex = RecentMetaSoundsGraphActions.Find(ActionKey);
46 Если (ExistingIndex != INDEX_NONE)
48   Вызывает RecentMetaSoundsGraphActions.RemoveAt(ExistingIndex, EAllowShrinking::No)
50 Иначе
50   Если (RecentMetaSoundsGraphActions.Num() >= MaxRecentEntries)
52     Вызывает RecentMetaSoundsGraphActions.RemoveAt(0, RecentMetaSoundsGraphActions.Num() - MaxRecentEntries + 1, EAllowShrinking::No)
54 Вызывает RecentMetaSoundsGraphActions.Emplace(ActionKey)
56 Вызывает SaveConfig()
```

<a id="sym-678353"></a>

## UMetasoundEditorSettings::FindRecentlyUsedMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 59 · function

```
int32 UMetasoundEditorSettings::FindRecentlyUsedMetaSoundsGraphAction(const FString & ActionKey) const
```

Возвращает результат RecentMetaSoundsGraphActions.Find с аргументами ActionKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает RecentMetaSoundsGraphActions.Find(ActionKey)
```

<a id="sym-678354"></a>

## UMetasoundEditorSettings::AddFavoriteMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 64 · function

```
void UMetasoundEditorSettings::AddFavoriteMetaSoundsGraphAction(FString && ActionKey)
```

AST · строки 64–72

```
66 Объявляет — bool bAlreadyFavorite = false;
67 Вызывает FavoriteMetaSoundsGraphActions.Emplace(ActionKey, &bAlreadyFavorite)
68 Если (!bAlreadyFavorite)
70   Вызывает SaveConfig()
```

<a id="sym-678355"></a>

## UMetasoundEditorSettings::RemoveFavoriteMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 74 · function

```
void UMetasoundEditorSettings::RemoveFavoriteMetaSoundsGraphAction(const FString & ActionKey)
```

AST · строки 74–80

```
76 Если (FavoriteMetaSoundsGraphActions.Remove(ActionKey) > 0)
78   Вызывает SaveConfig()
```

<a id="sym-678356"></a>

## UMetasoundEditorSettings::IsFavoriteMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 82 · function

```
bool UMetasoundEditorSettings::IsFavoriteMetaSoundsGraphAction(const FString & ActionKey) const
```

Возвращает результат FavoriteMetaSoundsGraphActions.Contains с аргументами ActionKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FavoriteMetaSoundsGraphActions.Contains(ActionKey)
```

<a id="sym-678357"></a>

## UMetasoundEditorSettings::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 88 · function

```
void UMetasoundEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 88–104

```
91 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
92 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetasoundEditorSettings, AuditionPlatform) || PropertyName == GET_MEMBER_NAME_CHECKED(UMetasoundEditorSettings, AuditionPage))
95   Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
97     Вызывает Settings->OverrideTargetPageSettings(GetPageForAudition())
100 Иначе
100   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetasoundEditorSettings, MaxRecentEntries))
102     Записывает в MaxRecentEntries значение FMath::Min(MaxRecentEntries, MaxRecentEntriesEver)
```

<a id="sym-678358"></a>

## UMetasoundEditorSettings::SetAuditionPageMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 106 · function

```
void UMetasoundEditorSettings::SetAuditionPageMode(EAuditionPageMode InMode)
```

AST · строки 106–113

```
108 Записывает в AuditionPageMode значение InMode
109 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
111   Вызывает Settings->OverrideTargetPageSettings(GetPageForAudition())
```

<a id="sym-678359"></a>

## UMetasoundEditorSettings::GetAuditionPageMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 115 · function

```
EAuditionPageMode UMetasoundEditorSettings::GetAuditionPageMode() const
```

AST · строки 115–118

```
117 Возвращает AuditionPageMode
```

<a id="sym-678360"></a>

## UMetasoundEditorSettings::SetAuditionPlatform

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 120 · function

```
void UMetasoundEditorSettings::SetAuditionPlatform(FName InPlatform)
```

AST · строки 120–127

```
122 Записывает в AuditionPlatform значение InPlatform
123 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
125   Вызывает Settings->OverrideTargetPageSettings(GetPageForAudition())
```

<a id="sym-678361"></a>

## UMetasoundEditorSettings::GetAuditionPlatform

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 129 · function

```
FName UMetasoundEditorSettings::GetAuditionPlatform() const
```

AST · строки 129–132

```
131 Возвращает AuditionPlatform
```

<a id="sym-678362"></a>

## UMetasoundEditorSettings::SetAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 134 · function

```
void UMetasoundEditorSettings::SetAuditionPage(FName InPage)
```

AST · строки 134–141

```
136 Записывает в AuditionPage значение InPage
137 Если (UMetaSoundSettings* Settings = GetMutableDefault<UMetaSoundSettings>())
139   Вызывает Settings->OverrideTargetPageSettings(GetPageForAudition())
```

<a id="sym-678363"></a>

## UMetasoundEditorSettings::GetAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 143 · function

```
FName UMetasoundEditorSettings::GetAuditionPage() const
```

AST · строки 143–146

```
145 Возвращает AuditionPage
```

<a id="sym-678364"></a>

## UMetasoundEditorSettings::GetPageForAudition

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 150 · function

```
Metasound::Engine::FTargetPageOverride UMetasoundEditorSettings::GetPageForAudition() const
```

AST · строки 150–166

```
152 Объявляет — using namespace Metasound;
153 Объявляет — using namespace Metasound::Engine;
155 Объявляет — FTargetPageOverride AuditionOverride{ .PlatformName = AuditionPlatform, .PageID = Frontend::DefaultPageID };
157 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
159   Если (const FMetaSoundPageSettings* AuditionPageSettings = Settings->FindPageSettings(AuditionPage))
161     Записывает в AuditionOverride.PageID значение AuditionPageSettings->UniqueId
165 Возвращает AuditionOverride
```

<a id="sym-678365"></a>

## UMetasoundEditorSettings::ResolveAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 168 · function

```
Metasound::Engine::FTargetPageOverride UMetasoundEditorSettings::ResolveAuditionPage(const TArray<FGuid> & InPageIDs) const
```

AST · строки 168–192

```
170 Объявляет — using namespace Metasound;
171 Объявляет — using namespace Metasound::Engine;
173 Объявляет — FTargetPageOverride PreviewInfo { .PlatformName = AuditionPlatform };
175 Если (AuditionPage == Frontend::DefaultPageName)
177   Вызывает check(InPageIDs.Contains(Frontend::DefaultPageID))
178   Записывает в PreviewInfo.PageID значение Frontend::DefaultPageID
179   Возвращает PreviewInfo
182 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
184   Если (const FMetaSoundPageSettings* AuditionPageSettings = Settings->FindPageSettings(AuditionPage))
186     Объявляет — const FGuid& AuditionPageID = AuditionPageSettings->UniqueId;
187     Записывает в PreviewInfo.PageID значение ResolveAuditionPage(InPageIDs, AuditionPageID)
190 Возвращает PreviewInfo
```

<a id="sym-678366"></a>

## UMetasoundEditorSettings::ResolveAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 194 · function

```
FGuid UMetasoundEditorSettings::ResolveAuditionPage(const FMetasoundFrontendClassInput & InClassInput,const FGuid & InAuditionPageID) const
```

AST · строки 194–202

```
196 Объявляет — TArray<FGuid> PageIDs;
197 Вызывает InClassInput.IterateDefaults([&PageIDs](const FGuid& PageID, const FMetasoundFrontendLiteral&) { PageIDs.Add(PageID); })
201 Возвращает ResolveAuditionPage(PageIDs, InAuditionPageID)
```

<a id="sym-678367"></a>

## UMetasoundEditorSettings::ResolveAuditionPage::__anon6966e3710102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 198 · function

```
UMetasoundEditorSettings::ResolveAuditionPage::__anon6966e3710102(const FGuid& PageID, const FMetasoundFrontendLiteral&)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — [&PageIDs]
199 Вызывает PageIDs.Add(PageID)
```

<a id="sym-678368"></a>

## UMetasoundEditorSettings::ResolveAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 204 · function

```
FGuid UMetasoundEditorSettings::ResolveAuditionPage(const TArray<FGuid> & InPageIDs,const FGuid & InAuditionPageID) const
```

AST · строки 204–232

```
206 Объявляет — FGuid ResolvedPageID = Metasound::Frontend::DefaultPageID;
207 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
209   Объявляет — constexpr bool bReverse = true;
210   Объявляет — bool bFoundMatch = false;
211   Объявляет — bool bPageSelected = false;
212   Вызывает Settings->IteratePageSettings([&](const FMetaSoundPageSettings& PageSettings) { if (!bPageSelected) { bFoundMatch |= PageSettings.UniqueId == InAuditionPageID; if (bFoundMatch) { if (InPageIDs.Contains(PageSettings.UniqueId)) { if (AuditionPlatform == EditorAuditionPlatform || !PageSettings.GetExcludeFromCook(AuditionPlatform)) { bPageSelected = true; ResolvedPageID = PageSettings.UniqueId; } } } } }, bReverse)
231 Возвращает ResolvedPageID
```

<a id="sym-678369"></a>

## UMetasoundEditorSettings::ResolveAuditionPage::__anon6966e3710202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 213 · function

```
UMetasoundEditorSettings::ResolveAuditionPage::__anon6966e3710202(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 213–229

```
212 Захват лямбды — [&]
214 Если (!bPageSelected)
216   Обновляет bFoundMatch операцией |= с PageSettings.UniqueId == InAuditionPageID
217   Если (bFoundMatch)
219     Если (InPageIDs.Contains(PageSettings.UniqueId))
221       Если (AuditionPlatform == EditorAuditionPlatform || !PageSettings.GetExcludeFromCook(AuditionPlatform))
223         Записывает в bPageSelected значение true
224         Записывает в ResolvedPageID значение PageSettings.UniqueId
```

<a id="sym-678370"></a>

## UMetasoundEditorSettings::GetAuditionPlatformNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 234 · function

```
TArray<FName> UMetasoundEditorSettings::GetAuditionPlatformNames()
```

AST · строки 234–242

```
236 Объявляет — TArray<FName> PlatformNames { EditorAuditionPlatform, DefaultAuditionPlatform };
237 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
239   Вызывает PlatformNames.Append(Settings->GetAllPlatformNamesImplementingTargets())
241 Возвращает PlatformNames
```

<a id="sym-678371"></a>

## UMetasoundEditorSettings::GetAuditionPageNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 244 · function

```
TArray<FName> UMetasoundEditorSettings::GetAuditionPageNames()
```

AST · строки 244–276

```
246 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
247 Объявляет — const UMetasoundEditorSettings* EdSettings = GetDefault<UMetasoundEditorSettings>();
249 Если (Settings && EdSettings)
251   Объявляет — TSet<FName> AuditionPageNames;
252   Если (EdSettings->AuditionPlatform == EditorAuditionPlatform)
254     Вызывает Algo::Transform(Settings->GetProjectPageSettings(), AuditionPageNames, [](const FMetaSoundPageSettings& PageSettings) { return PageSettings.Name; })
255     Вызывает AuditionPageNames.Add(Settings->GetDefaultPageSettings().Name)
257   Иначе
259     Объявляет — const TArray<FGuid> AuditionPageIDs = Settings->GetCookedTargetPageIDs(EdSettings->AuditionPlatform);
260     Вызывает Algo::Transform(AuditionPageIDs, AuditionPageNames, [&Settings](const FGuid& PageID) { const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageID); if (ensure(PageSettings)) { return PageSettings->Name; } return FName { }; })
272   Возвращает AuditionPageNames.Array()
275 Возвращает { }
```

<a id="sym-678372"></a>

## UMetasoundEditorSettings::GetAuditionPageNames::__anon6966e3710302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 254 · function

```
UMetasoundEditorSettings::GetAuditionPageNames::__anon6966e3710302(const FMetaSoundPageSettings& PageSettings)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — []
254 Возвращает PageSettings.Name
```

<a id="sym-678373"></a>

## UMetasoundEditorSettings::GetAuditionPageNames::__anon6966e3710402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.cpp, строка 261 · function

```
UMetasoundEditorSettings::GetAuditionPageNames::__anon6966e3710402(const FGuid& PageID)
```

Лямбда AST · строки 261–269

```
260 Захват лямбды — [&Settings]
262 Объявляет — const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageID);
263 Если (ensure(PageSettings))
265   Возвращает PageSettings->Name
268 Возвращает FName { }
```

<a id="sym-678374"></a>

## UMetasoundEditorSettings::SetAuditionPageMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 169 · prototype

```
UE_API void UMetasoundEditorSettings::SetAuditionPageMode(EAuditionPageMode InMode)
```

[Разбор связанной реализации](symbols-0679.md#sym-678358)

Комментарий исходника

```
Currently set page audition mode.
```

<a id="sym-678375"></a>

## UMetasoundEditorSettings::GetAuditionPageMode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 170 · prototype

```
UE_API EAuditionPageMode UMetasoundEditorSettings::GetAuditionPageMode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678359)

<a id="sym-678376"></a>

## UMetasoundEditorSettings::SetAuditionPlatform

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 177 · prototype

```
UE_API void UMetasoundEditorSettings::SetAuditionPlatform(FName InPlatform)
```

[Разбор связанной реализации](symbols-0679.md#sym-678360)

Комментарий исходника

```
Name of platform to mock when previewing playback. This will limit playback
to fallback only to paged data that are cooked for the given platform.
(see project 'MetaSound' Settings --> 'Page Settings' array for order)
If set to 'Editor', ignores cook settings and allows fallback to all page.
```

<a id="sym-678377"></a>

## UMetasoundEditorSettings::GetAuditionPlatform

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 184 · prototype

```
UE_API FName UMetasoundEditorSettings::GetAuditionPlatform() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678361)

Комментарий исходника

```
Name of platform to mock when previewing playback. This will limit playback
to fallback only to paged data that are cooked for the given platform.
(see project 'MetaSound' Settings --> 'Page Settings' array for order)
If set to 'Editor', ignores cook settings and allows fallback to all page.
```

<a id="sym-678378"></a>

## UMetasoundEditorSettings::SetAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 190 · prototype

```
UE_API void UMetasoundEditorSettings::SetAuditionPage(FName InPage)
```

[Разбор связанной реализации](symbols-0679.md#sym-678362)

Комментарий исходника

```
Name of the page to audition in editor. If unimplemented on the auditioned MetaSound, uses order of cooked pages
(see project 'MetaSound' Settings --> 'Page Settings' array for order) falling back to lower index-ordered page implemented
in MetaSound asset.
```

<a id="sym-678379"></a>

## UMetasoundEditorSettings::GetAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 196 · prototype

```
UE_API FName UMetasoundEditorSettings::GetAuditionPage() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678363)

Комментарий исходника

```
Name of the page to audition in editor. If unimplemented on the auditioned MetaSound, uses order of cooked pages
(see project 'MetaSound' Settings --> 'Page Settings' array for order) falling back to lower index-ordered page implemented
in MetaSound asset.
```

<a id="sym-678380"></a>

## UMetasoundEditorSettings::AddRecentlyUsedMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 325 · prototype

```
void UMetasoundEditorSettings::AddRecentlyUsedMetaSoundsGraphAction(FString && ActionKey)
```

[Разбор связанной реализации](symbols-0679.md#sym-678352)

<a id="sym-678381"></a>

## UMetasoundEditorSettings::FindRecentlyUsedMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 326 · prototype

```
int32 UMetasoundEditorSettings::FindRecentlyUsedMetaSoundsGraphAction(const FString & ActionKey) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678353)

<a id="sym-678382"></a>

## UMetasoundEditorSettings::AddFavoriteMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 327 · prototype

```
void UMetasoundEditorSettings::AddFavoriteMetaSoundsGraphAction(FString && ActionKey)
```

[Разбор связанной реализации](symbols-0679.md#sym-678354)

<a id="sym-678383"></a>

## UMetasoundEditorSettings::RemoveFavoriteMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 328 · prototype

```
void UMetasoundEditorSettings::RemoveFavoriteMetaSoundsGraphAction(const FString & ActionKey)
```

[Разбор связанной реализации](symbols-0679.md#sym-678355)

<a id="sym-678384"></a>

## UMetasoundEditorSettings::IsFavoriteMetaSoundsGraphAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 329 · prototype

```
bool UMetasoundEditorSettings::IsFavoriteMetaSoundsGraphAction(const FString & ActionKey) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678356)

<a id="sym-678385"></a>

## UMetasoundEditorSettings::PostEditChangeProperty

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 333 · prototype

```
UE_API void UMetasoundEditorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0679.md#sym-678357)

<a id="sym-678386"></a>

## UMetasoundEditorSettings::GetPageForAudition

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 338 · prototype

```
UE_API Metasound::Engine::FTargetPageOverride UMetasoundEditorSettings::GetPageForAudition() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678364)

Комментарий исходника

```
Returns the page override data derived from the AuditionPlatform and AuditionPage
```

<a id="sym-678387"></a>

## UMetasoundEditorSettings::ResolveAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 340 · prototype

```
UE_API Metasound::Engine::FTargetPageOverride UMetasoundEditorSettings::ResolveAuditionPage(const TArray<FGuid> & InPageIDs) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678365)

<a id="sym-678388"></a>

## UMetasoundEditorSettings::ResolveAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 343 · prototype

```
UE_API FGuid UMetasoundEditorSettings::ResolveAuditionPage(const TArray<FGuid> & InPageIDs,const FGuid & InAuditionPageID) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678368)

Комментарий исходника

```
Given the provided AuditionPageID, returns the resolved PageID from the provided array of values based on fallback logic.
```

<a id="sym-678389"></a>

## UMetasoundEditorSettings::ResolveAuditionPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 346 · prototype

```
UE_API FGuid UMetasoundEditorSettings::ResolveAuditionPage(const FMetasoundFrontendClassInput & InClassInput,const FGuid & InAuditionPageID) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678366)

Комментарий исходника

```
Given the provided class input and AuditionPageID, returns the resolved PageID from the provided array of values based on fallback logic.
```

<a id="sym-678390"></a>

## UMetasoundEditorSettings::GetAuditionPageNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 349 · prototype

```
UE_API TArray<FName> UMetasoundEditorSettings::GetAuditionPageNames()
```

[Разбор связанной реализации](symbols-0679.md#sym-678371)

<a id="sym-678391"></a>

## UMetasoundEditorSettings::GetAuditionPlatformNames

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSettings.h, строка 352 · prototype

```
UE_API TArray<FName> UMetasoundEditorSettings::GetAuditionPlatformNames()
```

[Разбор связанной реализации](symbols-0679.md#sym-678370)

<a id="sym-678392"></a>

## UMetaSoundEditorSubsystem::BuildToAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 34 · function

```
TScriptInterface<IMetaSoundDocumentInterface> UMetaSoundEditorSubsystem::BuildToAsset(UMetaSoundBuilderBase * InBuilder,const FString & Author,const FString & AssetName,const FString & PackagePath,EMetaSoundBuilderResult & OutResult,const USoundWave * TemplateSoundWave)
```

AST · строки 34–134

```
43 Объявляет — using namespace Metasound;
44 Объявляет — using namespace Metasound::Engine;
45 Объявляет — using namespace Metasound::Frontend;
47 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
49 Если (InBuilder)
53   Объявляет — const bool bWasRooted = InBuilder->IsRooted();
54   Если (!bWasRooted)
56     Вызывает InBuilder->AddToRoot()
60   Объявляет — UClass& MetaSoundUClass = const_cast<UClass&>(InBuilder->GetBaseMetaSoundUClass());
63   Объявляет — UObject* NewMetaSound = nullptr;
64   Если (const FPresetTemplate* PresetTemplate = InBuilder->GetConstBuilder().GetConstTemplateAs<FPresetTemplate>())
66     Записывает в NewMetaSound значение IAssetTools::Get().DuplicateAsset(AssetName, PackagePath, PresetTemplate->Parent.GetObject())
68   Иначе
70     Объявляет — constexpr UFactory* Factory = nullptr;
71     Записывает в NewMetaSound значение IAssetTools::Get().CreateAsset(AssetName, PackagePath, &MetaSoundUClass, Factory)
74   Если (NewMetaSound)
76     Вызывает InBuilder->InitNodeLocations()
77     Вызывает InBuilder->SetAuthor(Author)
81     Объявляет — constexpr bool bForceUniqueClassName = true;
82     Объявляет — constexpr bool bAddToRegistry = true;
83     Объявляет — const FMetaSoundBuilderOptions BuilderOptions { FName(*AssetName), bForceUniqueClassName, bAddToRegistry, NewMetaSound };
84     Вызывает InBuilder->Build(BuilderOptions)
87     Объявляет — UMetaSoundBuilderBase& NewDocBuilder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(*NewMetaSound);
89     Объявляет — EMetaSoundBuilderResult InjectResult = EMetaSoundBuilderResult::Failed;
90     Объявляет — constexpr bool bForceNodeCreation = true;
91     Вызывает NewDocBuilder.InjectInputTemplateNodes(bForceNodeCreation, InjectResult)
93     Объявляет — FMetasoundAssetBase& Asset = NewDocBuilder.GetBuilder().GetMetasoundAsset();
94     Вызывает Asset.RebuildReferencedAssetClasses()
100     Объявляет — const bool bIsSound = MetaSoundUClass.IsChildOf(USoundWave::StaticClass());
101     Если (TemplateSoundWave && bIsSound)
103       Вызывает SetSoundWaveSettingsFromTemplate(*CastChecked<USoundWave>(NewMetaSound), *TemplateSoundWave)
109     Если (ISourceControlModule::Get().IsEnabled())
111       Объявляет — constexpr bool bCheckDirty = false;
112       Объявляет — constexpr bool bPromptToSave = false;
113       Объявляет — TArray<UPackage*> OutermostPackagesToSave;
114       Вызывает OutermostPackagesToSave.Add(NewMetaSound->GetOutermost())
115       Вызывает FEditorFileUtils::PromptForCheckoutAndSave(OutermostPackagesToSave, bCheckDirty, bPromptToSave)
118     Если (!bWasRooted)
120       Вызывает InBuilder->RemoveFromRoot()
123     Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
124     Возвращает NewMetaSound
127   Если (!bWasRooted)
129     Вызывает InBuilder->RemoveFromRoot()
133 Возвращает nullptr
```

<a id="sym-678393"></a>

## UMetaSoundEditorSubsystem::CreateMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 136 · function

```
UMetasoundEditorGraphMemberDefaultLiteral * UMetaSoundEditorSubsystem::CreateMemberMetadata(FMetaSoundFrontendDocumentBuilder & Builder,FName InMemberName,TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass) const
```

Возвращает результат CreateMemberMetadata с аргументами Builder, LiteralClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–142

```
141 Возвращает CreateMemberMetadata(Builder, LiteralClass)
```

<a id="sym-678394"></a>

## UMetaSoundEditorSubsystem::CreateMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 144 · function

```
UMetasoundEditorGraphMemberDefaultLiteral * UMetaSoundEditorSubsystem::CreateMemberMetadata(FMetaSoundFrontendDocumentBuilder & Builder,TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass) const
```

AST · строки 144–149

```
148 Возвращает NewObject<UMetasoundEditorGraphMemberDefaultLiteral>(&Builder.CastDocumentObjectChecked<UObject>(), LiteralClass, FName(), RF_Transactional, nullptr)
```

<a id="sym-678395"></a>

## UMetaSoundEditorSubsystem::BindMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 151 · function

```
bool UMetaSoundEditorSubsystem::BindMemberMetadata(FMetaSoundFrontendDocumentBuilder & Builder,UMetasoundEditorGraphMember & InMember,TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass,UMetasoundEditorGraphMemberDefaultLiteral * TemplateObject)
```

AST · строки 151–192

```
157 Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* NewLiteral = nullptr;
158 Объявляет — const FGuid& MemberID = InMember.GetMemberID();
160 Если (TemplateObject)
162   Вызывает Builder.ClearMemberMetadata(MemberID)
163   Записывает в NewLiteral значение NewObject<UMetasoundEditorGraphMemberDefaultLiteral>(&Builder.CastDocumentObjectChecked<UObject>(), LiteralClass, FName(), RF_Transactional, TemplateObject)
165 Иначе
167   Если (UMetaSoundFrontendMemberMetadata* Literal = Builder.FindMemberMetadata(MemberID))
169     Объявляет — const UClass* ExistingClass = Literal->GetClass();
170     Вызывает check(ExistingClass)
171     Если (ExistingClass->IsChildOf(LiteralClass))
173       Записывает в InMember.Literal значение CastChecked<UMetasoundEditorGraphMemberDefaultLiteral>(Literal)
174       Возвращает false
178   Записывает в NewLiteral значение CreateMemberMetadata(Builder, LiteralClass)
181 Если (NewLiteral)
183   Записывает в NewLiteral->MemberID значение MemberID
185   Вызывает Builder.SetMemberMetadata(*NewLiteral)
186   Записывает в InMember.Literal значение NewLiteral
187   Возвращает true
190 Вызывает checkNoEntry()
191 Возвращает false
```

<a id="sym-678396"></a>

## UMetaSoundEditorSubsystem::FindOrBeginBuilding

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 194 · function

```
UMetaSoundBuilderBase * UMetaSoundEditorSubsystem::FindOrBeginBuilding(TScriptInterface<IMetaSoundDocumentInterface> MetaSound,EMetaSoundBuilderResult & OutResult) const
```

AST · строки 194–206

```
196 Объявляет — using namespace Metasound::Engine;
198 Если (UObject* Object = MetaSound.GetObject(); Object && Object->IsAsset())
200   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
201   Возвращает &FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(*Object)
204 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
205 Возвращает nullptr
```

<a id="sym-678397"></a>

## UMetaSoundEditorSubsystem::FindOrCreateGraphInputMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 208 · function

```
UMetaSoundFrontendMemberMetadata * UMetaSoundEditorSubsystem::FindOrCreateGraphInputMetadata(UMetaSoundBuilderBase * InBuilder,FName InputName,EMetaSoundBuilderResult & OutResult)
```

AST · строки 208–253

```
210 Объявляет — using namespace Metasound::Editor;
211 Объявляет — using namespace Metasound::Frontend;
213 Если (InBuilder)
215   Объявляет — FMetaSoundNodeHandle GraphInputNodeHandle = InBuilder->FindGraphInputNode(InputName, OutResult);
216   Если (OutResult == EMetaSoundBuilderResult::Succeeded)
218     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = InBuilder->GetBuilder();
220     Если (UMetaSoundFrontendMemberMetadata* MemberMetadata = DocBuilder.FindMemberMetadata(GraphInputNodeHandle.NodeID))
222       Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
223       Возвращает MemberMetadata
226     Иначе
229       Объявляет — const FName TypeName = DocBuilder.FindGraphInput(InputName)->TypeName;
230       Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass = GetLiteralClassForType(TypeName);
233       Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* NewLiteral = CreateMemberMetadata(DocBuilder, LiteralClass);
234       Если (NewLiteral)
236         Записывает в NewLiteral->MemberID значение GraphInputNodeHandle.NodeID
237         Вызывает NewLiteral->Initialize()
238         Вызывает DocBuilder.SetMemberMetadata(*NewLiteral)
240         Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
241         Возвращает NewLiteral
245   Иначе
247     Вызывает UE_LOGF(LogMetaSound, Display, "Failed to find graph input node for input '%ls' with builder '%ls'.", *InputName.ToString(), *InBuilder->GetName())
251 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
252 Возвращает nullptr
```

<a id="sym-678398"></a>

## UMetaSoundEditorSubsystem::GetBuildPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 255 · function

```
FName UMetaSoundEditorSubsystem::GetBuildPage(UMetaSoundBuilderBase * Builder) const
```

AST · строки 255–264

```
257 Если (Builder)
259   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
260   Объявляет — const FGuid& BuildPageID = DocBuilder.GetBuildPageID();
261   Возвращает UMetaSoundSettings::GetPageName(BuildPageID)
263 Возвращает FName()
```

<a id="sym-678399"></a>

## UMetaSoundEditorSubsystem::GetLiteralClassForType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 266 · function

```
TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> UMetaSoundEditorSubsystem::GetLiteralClassForType(FName TypeName) const
```

AST · строки 266–283

```
268 Объявляет — using namespace Metasound::Editor;
269 Объявляет — using namespace Metasound::Frontend;
272 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
273 Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
274 Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(TypeName, DataTypeInfo)
275 Объявляет — const EMetasoundFrontendLiteralType LiteralType = static_cast<EMetasoundFrontendLiteralType>(DataTypeInfo.PreferredLiteralType);
277 Объявляет — TSubclassOf<UMetasoundEditorGraphMemberDefaultLiteral> LiteralClass = EditorModule.FindDefaultLiteralClass(LiteralType);
278 Если (!LiteralClass)
280   Записывает в LiteralClass значение UMetasoundEditorGraphMemberDefaultLiteral::StaticClass()
282 Возвращает LiteralClass
```

<a id="sym-678400"></a>

## UMetaSoundEditorSubsystem::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 285 · function

```
UMetaSoundEditorSubsystem & UMetaSoundEditorSubsystem::GetChecked()
```

Границы Ctags · строки 285–291

```
287 Вызывает checkf(GEditor, TEXT("Cannot access UMetaSoundEditorSubsystem without editor loaded"))
288 Объявляет — UMetaSoundEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMetaSoundEditorSubsystem>();
289 Вызывает checkf(EditorSubsystem, TEXT("Failed to find initialized 'UMetaSoundEditorSubsystem"))
290 Возвращает *EditorSubsystem
```

<a id="sym-678401"></a>

## UMetaSoundEditorSubsystem::GetConstChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 293 · function

```
const UMetaSoundEditorSubsystem & UMetaSoundEditorSubsystem::GetConstChecked()
```

Границы Ctags · строки 293–299

```
295 Вызывает checkf(GEditor, TEXT("Cannot access UMetaSoundEditorSubsystem without editor loaded"))
296 Объявляет — UMetaSoundEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMetaSoundEditorSubsystem>();
297 Вызывает checkf(EditorSubsystem, TEXT("Failed to find initialized 'UMetaSoundEditorSubsystem"))
298 Возвращает *EditorSubsystem
```

<a id="sym-678402"></a>

## UMetaSoundEditorSubsystem::GetDefaultAuthor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 301 · function

```
const FString UMetaSoundEditorSubsystem::GetDefaultAuthor()
```

AST · строки 301–312

```
303 Объявляет — FString Author = UKismetSystemLibrary::GetPlatformUserName();
304 Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
306   Если (!EditorSettings->DefaultAuthor.IsEmpty())
308     Записывает в Author значение EditorSettings->DefaultAuthor
311 Возвращает Author
```

<a id="sym-678403"></a>

## UMetaSoundEditorSubsystem::GetToolbarExtenders

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 314 · function

```
const TArray<TSharedRef<FExtender>> & UMetaSoundEditorSubsystem::GetToolbarExtenders() const
```

Границы Ctags · строки 314–317

```
316 Возвращает EditorToolbarExtenders
```

<a id="sym-678404"></a>

## UMetaSoundEditorSubsystem::InitAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 319 · function

```
void UMetaSoundEditorSubsystem::InitAsset(UObject & InNewMetaSound,UObject * InParentMetaSound,const bool bClearDocument)
```

AST · строки 319–343

```
321 Объявляет — using namespace Metasound::Editor;
323 Объявляет — TInstancedStruct<FMetaSoundFrontendDocumentTemplate> PresetTemplate = TInstancedStruct<FMetaSoundFrontendDocumentTemplate>::Make<FMetaSoundFrontendPresetTemplate>();
324 Записывает в PresetTemplate.GetMutable<FMetaSoundFrontendPresetTemplate>().Parent значение InParentMetaSound
325 Вызывает InitAsset(InNewMetaSound, FInitAssetArgs { .Template = MoveTemp(PresetTemplate), .SelectedObjects = { InParentMetaSound } })
331 Объявляет — Metasound::Editor::IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<Metasound::Editor::IMetasoundEditorModule>(Metasound::Editor::IMetasoundEditorModule::ModuleName);
332 Если (MetaSoundEditorModule.IsRestrictedMode())
334   Если (USoundWave* MetaSoundWave = Cast<USoundWave>(&InNewMetaSound))
336     Если (USoundWave* ParentWave = Cast<USoundWave>(InParentMetaSound))
338       Вызывает FGraphBuilder::RegisterGraphWithFrontend(InNewMetaSound)
339       Вызывает SetSoundWaveSettingsFromTemplate(*MetaSoundWave, *ParentWave)
```

<a id="sym-678405"></a>

## UMetaSoundEditorSubsystem::InitAsset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 345 · function

```
void UMetaSoundEditorSubsystem::InitAsset(UObject & InNewMetaSound,UMetaSoundEditorSubsystem::FInitAssetArgs InitAssetArgs)
```

AST · строки 345–383

```
347 Объявляет — using namespace Metasound;
348 Объявляет — using namespace Metasound::Editor;
349 Объявляет — using namespace Metasound::Frontend;
352 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface = &InNewMetaSound;
356 Объявляет — const FMetasoundFrontendClassName InitClassName = DocInterface->GetConstDocument().RootGraph.Metadata.GetClassName();
357 Объявляет — const FTopLevelAssetPath AssetPath = DocInterface->GetAssetPathChecked();
358 Вызывает IDocumentBuilderRegistry::GetChecked().FinishBuilding(InitClassName, AssetPath)
360 Объявляет — FMetaSoundFrontendDocumentBuilder DocBuilder(DocInterface);
362 Объявляет — TSharedRef<FDocumentModifyDelegates> ModifyDelegates = MakeShared<FDocumentModifyDelegates>(DocBuilder.GetConstDocumentChecked());
363 Вызывает DocBuilder.ClearDocument(ModifyDelegates)
365 Вызывает DocBuilder.InitDocument()
366 Вызывает DocBuilder.InitNodeLocations()
368 Объявляет — constexpr bool bForceNodeCreation = true;
369 Вызывает FInputNodeTemplate::GetChecked().Inject(DocBuilder, bForceNodeCreation)
371 Объявляет — const FString& Author = GetDefaultAuthor();
372 Вызывает DocBuilder.SetAuthor(Author)
376 Если (FMetaSoundFrontendDocumentTemplate* DocTemplate = InitAssetArgs.Template.GetMutablePtr())
378   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Frontend::IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(&InNewMetaSound);
379   Вызывает DocBuilder.SetTemplate(MoveTemp(InitAssetArgs.Template))
380   Вызывает DocTemplate->OnAssetInitialized(MoveTemp(InitAssetArgs.SelectedObjects), DocBuilder)
381   Вызывает DocBuilder.ConfigureDocument()
```

<a id="sym-678406"></a>

## UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 385 · function

```
bool UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget(FName InPageName) const
```

AST · строки 385–396

```
387 Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
389   Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(InPageName))
391     Возвращает IsPageAuditionPlatformCookTarget(PageSettings->UniqueId)
395 Возвращает false
```

<a id="sym-678407"></a>

## UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 398 · function

```
bool UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget(const FGuid & InPageID) const
```

AST · строки 398–417

```
400 Ветка препроцессора — #if WITH_EDITORONLY_DATA
401   Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
403     Если (const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>())
405       Объявляет — bool bIsAuditionable = false;
406       Объявляет — auto PageIsTargetable = [&InPageID, &bIsAuditionable](const FGuid& PlatformTargetPageID) { bIsAuditionable |= PlatformTargetPageID == InPageID; };
410       Вызывает Settings->IterateCookedTargetPageIDs(EditorSettings->GetAuditionPlatform(), PageIsTargetable)
411       Возвращает bIsAuditionable
416 Возвращает false
```

<a id="sym-678408"></a>

## UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget::__anonf25dae2f0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 407 · function

```
UMetaSoundEditorSubsystem::IsPageAuditionPlatformCookTarget::__anonf25dae2f0102(const FGuid& PlatformTargetPageID)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [&InPageID, &bIsAuditionable]
408 Обновляет bIsAuditionable операцией |= с PlatformTargetPageID == InPageID
```

<a id="sym-678409"></a>

## UMetaSoundEditorSubsystem::RegisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 419 · function

```
void UMetaSoundEditorSubsystem::RegisterGraphWithFrontend(UObject & InMetaSound,bool bInForceViewSynchronization) const
```

AST · строки 419–427

```
421 Объявляет — using namespace Metasound::Editor;
422 Объявляет — using namespace Metasound::Frontend;
424 Объявляет — FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
425 Записывает в RegOptions.bForceViewSynchronization значение bInForceViewSynchronization
426 Вызывает FGraphBuilder::RegisterGraphWithFrontend(InMetaSound, MoveTemp(RegOptions))
```

<a id="sym-678410"></a>

## UMetaSoundEditorSubsystem::RegisterToolbarExtender

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 429 · function

```
void UMetaSoundEditorSubsystem::RegisterToolbarExtender(TSharedRef<FExtender> InExtender)
```

Передаёт управление EditorToolbarExtenders.AddUnique с аргументами InExtender. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает EditorToolbarExtenders.AddUnique(InExtender)
```

<a id="sym-678411"></a>

## UMetaSoundEditorSubsystem::AddBuilderDelegateListener

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 434 · function

```
UMetaSoundEditorBuilderListener * UMetaSoundEditorSubsystem::AddBuilderDelegateListener(UMetaSoundBuilderBase * InBuilder,EMetaSoundBuilderResult & OutResult)
```

AST · строки 434–447

```
436 Если (InBuilder)
438   Объявляет — UMetaSoundEditorBuilderListener* Listener = NewObject<UMetaSoundEditorBuilderListener>(GetTransientPackage(), FName(), RF_Public | RF_Transient);
439   Вызывает Listener->Init(InBuilder)
440   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
441   Возвращает Listener
444 Вызывает UE_LOGF(LogMetaSound, Warning, "Add Builder Delegate Listener called with invalid builder, listener will not be created.")
445 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
446 Возвращает nullptr
```

<a id="sym-678412"></a>

## UMetaSoundEditorSubsystem::SetBuildPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 449 · function

```
void UMetaSoundEditorSubsystem::SetBuildPage(UMetaSoundBuilderBase * Builder,FName PageName,EMetaSoundBuilderResult & OutResult) const
```

AST · строки 449–477

```
451 Если (!Builder)
453   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
454   Завершает вызов без значения
460 Объявляет — const FGuid* PageID = UMetaSoundSettings::GetPageID(PageName);
461 Если (!PageID)
463   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
464   Завершает вызов без значения
467 Объявляет — constexpr bool bOpenEditor = false;
468 Объявляет — constexpr bool bPostTransaction = true;
469 Объявляет — constexpr bool bSetAuditionPage = false;
470 Если (SetFocusedPageInternal(PageName, *PageID, *Builder, bOpenEditor, bPostTransaction, bSetAuditionPage))
472   Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
473   Завершает вызов без значения
476 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-678413"></a>

## UMetaSoundEditorSubsystem::SetFocusedPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 479 · function

```
void UMetaSoundEditorSubsystem::SetFocusedPage(UMetaSoundBuilderBase * Builder,FName PageName,bool bOpenEditor,EMetaSoundBuilderResult & OutResult) const
```

AST · строки 479–503

```
481 Объявляет — using namespace Metasound::Frontend;
482 Если (!Builder)
484   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
485   Завершает вызов без значения
488 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
489 Вызывает check(Settings)
490 Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(PageName))
492   Объявляет — constexpr bool bPostTransaction = true;
493   Объявляет — constexpr bool bSetAuditionPage = true;
494   Объявляет — const bool bFocusedPage = SetFocusedPageInternal(PageSettings->Name, PageSettings->UniqueId, *Builder, bOpenEditor, bPostTransaction, bSetAuditionPage);
495   Если (bFocusedPage)
497     Записывает в OutResult значение EMetaSoundBuilderResult::Succeeded
498     Завершает вызов без значения
502 Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-678414"></a>

## UMetaSoundEditorSubsystem::SetFocusedPage

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 505 · function

```
bool UMetaSoundEditorSubsystem::SetFocusedPage(UMetaSoundBuilderBase & Builder,const FGuid & InPageID,bool bOpenEditor,bool bPostTransaction) const
```

AST · строки 505–519

```
507 Объявляет — using namespace Metasound::Frontend;
509 Объявляет — const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>();
510 Вызывает check(Settings)
512 Объявляет — FName PageName;
513 Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(InPageID))
515   Записывает в PageName значение PageSettings->Name
518 Возвращает SetFocusedPageInternal(PageName, InPageID, Builder, bOpenEditor, bPostTransaction)
```

<a id="sym-678415"></a>

## UMetaSoundEditorSubsystem::SetFocusedPageInternal

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 521 · function

```
bool UMetaSoundEditorSubsystem::SetFocusedPageInternal(FName PageName,const FGuid & InPageID,UMetaSoundBuilderBase & Builder,bool bOpenEditor,bool bPostTransaction,bool bSetAuditionPage) const
```

AST · строки 521–572

```
523 Объявляет — using namespace Metasound::Frontend;
525 Объявляет — const FScopedTransaction Transaction(FText::Format(LOCTEXT("SetFocusedPageTransactionFormat", "Set Focused Page '{0}'"), FText::FromName(PageName)), bPostTransaction);
526 Объявляет — bool bSuccess = false;
530 Если (bSetAuditionPage)
532   Объявляет — UMetasoundEditorSettings* EditorSettings = GetMutableDefault<UMetasoundEditorSettings>();
533   Вызывает check(EditorSettings)
534   Если (EditorSettings->GetAuditionPageMode() == EAuditionPageMode::Focused)
536     Если (EditorSettings->GetAuditionPage() != PageName)
538       Вызывает EditorSettings->Modify()
539       Вызывает EditorSettings->SetAuditionPage(PageName)
544 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder.GetConstBuilder();
545 Если (DocBuilder.GetBuildPageID() != InPageID)
547   Вызывает Builder.Modify()
548   Объявляет — UObject& MetaSound = DocBuilder.CastDocumentObjectChecked<UObject>();
549   Вызывает MetaSound.Modify()
551   Если (UEdGraph* EdGraph = DocBuilder.GetMetasoundAsset().GetGraph())
553     Вызывает EdGraph->Modify()
555   Если (Builder.GetBuilder().SetBuildPageID(InPageID))
558     Вызывает RegisterGraphWithFrontend(MetaSound)
559     Записывает в bSuccess значение true
562   Если (GEditor && bOpenEditor)
564     Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
566       Вызывает AssetEditorSubsystem->OpenEditorForAsset(&MetaSound)
571 Возвращает bSuccess
```

<a id="sym-678416"></a>

## UMetaSoundEditorSubsystem::UnregisterToolbarExtender

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 574 · function

```
bool UMetaSoundEditorSubsystem::UnregisterToolbarExtender(TSharedRef<FExtender> InExtender)
```

AST · строки 574–578

```
576 Объявляет — const int32 NumRemoved = EditorToolbarExtenders.RemoveAllSwap([&InExtender](const TSharedRef<FExtender>& Extender) { return Extender == InExtender; });
577 Возвращает NumRemoved > 0
```

<a id="sym-678417"></a>

## UMetaSoundEditorSubsystem::UnregisterToolbarExtender::__anonf25dae2f0202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 576 · function

```
UMetaSoundEditorSubsystem::UnregisterToolbarExtender::__anonf25dae2f0202(const TSharedRef<FExtender>& Extender)
```

Лямбда AST · строки 576–576

```
576 Захват лямбды — [&InExtender]
576 Возвращает Extender == InExtender
```

<a id="sym-678418"></a>

## UMetaSoundEditorSubsystem::SetNodeLocation

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 580 · function

```
void UMetaSoundEditorSubsystem::SetNodeLocation(UMetaSoundBuilderBase * InBuilder,const FMetaSoundNodeHandle & InNode,const FVector2D & InLocation,EMetaSoundBuilderResult & OutResult)
```

AST · строки 580–594

```
586 Если (InBuilder)
588   Вызывает InBuilder->SetNodeLocation(InNode, InLocation, OutResult)
590 Иначе
592   Записывает в OutResult значение EMetaSoundBuilderResult::Failed
```

<a id="sym-678419"></a>

## UMetaSoundEditorSubsystem::SetSoundWaveSettingsFromTemplate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundEditorSubsystem.cpp, строка 596 · function

```
void UMetaSoundEditorSubsystem::SetSoundWaveSettingsFromTemplate(USoundWave & NewMetaSoundWave,const USoundWave & TemplateSoundWave) const
```

AST · строки 596–639

```
599 Записывает в NewMetaSoundWave.Volume значение TemplateSoundWave.Volume
600 Записывает в NewMetaSoundWave.Pitch значение TemplateSoundWave.Pitch
601 Записывает в NewMetaSoundWave.SoundClassObject значение TemplateSoundWave.SoundClassObject
604 Записывает в NewMetaSoundWave.AttenuationSettings значение TemplateSoundWave.AttenuationSettings
605 Записывает в NewMetaSoundWave.bDebug значение TemplateSoundWave.bDebug
608 Записывает в NewMetaSoundWave.bEnableBusSends значение TemplateSoundWave.bEnableBusSends
609 Записывает в NewMetaSoundWave.SourceEffectChain значение TemplateSoundWave.SourceEffectChain
610 Записывает в NewMetaSoundWave.BusSends значение TemplateSoundWave.BusSends
611 Записывает в NewMetaSoundWave.PreEffectBusSends значение TemplateSoundWave.PreEffectBusSends
613 Записывает в NewMetaSoundWave.bEnableBaseSubmix значение TemplateSoundWave.bEnableBaseSubmix
614 Записывает в NewMetaSoundWave.SoundSubmixObject значение TemplateSoundWave.SoundSubmixObject
615 Записывает в NewMetaSoundWave.bEnableSubmixSends значение TemplateSoundWave.bEnableSubmixSends
616 Записывает в NewMetaSoundWave.SoundSubmixSends значение TemplateSoundWave.SoundSubmixSends
619 Записывает в NewMetaSoundWave.ModulationSettings значение TemplateSoundWave.ModulationSettings
622 Записывает в NewMetaSoundWave.VirtualizationMode значение TemplateSoundWave.VirtualizationMode
623 Записывает в NewMetaSoundWave.bOverrideConcurrency значение TemplateSoundWave.bOverrideConcurrency
624 Записывает в NewMetaSoundWave.ConcurrencySet значение TemplateSoundWave.ConcurrencySet
625 Записывает в NewMetaSoundWave.ConcurrencyOverrides значение TemplateSoundWave.ConcurrencyOverrides
627 Записывает в NewMetaSoundWave.bBypassVolumeScaleForPriority значение TemplateSoundWave.bBypassVolumeScaleForPriority
628 Записывает в NewMetaSoundWave.Priority значение TemplateSoundWave.Priority
631 Записывает в NewMetaSoundWave.AudioPropertiesSheet значение TemplateSoundWave.AudioPropertiesSheet
633 Если (NewMetaSoundWave.AudioPropertiesSheet)
635   Вызывает NewMetaSoundWave.AudioPropertiesSheet->CopyToObjectProperties(&NewMetaSoundWave)
638 Завершает вызов без значения
```

<a id="sym-678420"></a>

## UMetaSoundBaseFactory::UMetaSoundBaseFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundFactory.cpp, строка 20 · function

```
UMetaSoundBaseFactory::UMetaSoundBaseFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–26

```
21 Инициализирует — : Super(ObjectInitializer)
23 Записывает в bCreateNew значение true
24 Записывает в bEditorImport значение false
25 Записывает в bEditAfterNew значение true
```

<a id="sym-678421"></a>

## UMetaSoundFactory::UMetaSoundFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundFactory.cpp, строка 28 · function

```
UMetaSoundFactory::UMetaSoundFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–32

```
29 Инициализирует — : Super(ObjectInitializer)
31 Записывает в SupportedClass значение UMetaSoundPatch::StaticClass()
```

<a id="sym-678422"></a>

## UMetaSoundFactory::FactoryCreateNew

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundFactory.cpp, строка 34 · function

```
UObject * UMetaSoundFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

AST · строки 34–49

```
36 Объявляет — using namespace Metasound::Editor;
38 Объявляет — UMetaSoundPatch* NewPatch = NewObject<UMetaSoundPatch>(InParent, InName, InFlags);
39 Вызывает check(NewPatch)
41 Вызывает UMetaSoundEditorSubsystem::GetChecked().InitAsset(*NewPatch, UMetaSoundEditorSubsystem::FInitAssetArgs { .Template = Template, .SelectedObjects = SelectedObjects })
47 Вызывает FGraphBuilder::RegisterGraphWithFrontend(*NewPatch)
48 Возвращает NewPatch
```

<a id="sym-678423"></a>

## UMetaSoundSourceFactory::UMetaSoundSourceFactory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundFactory.cpp, строка 51 · function

```
UMetaSoundSourceFactory::UMetaSoundSourceFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 51–55

```
52 Инициализирует — : Super(ObjectInitializer)
54 Записывает в SupportedClass значение UMetaSoundSource::StaticClass()
```

<a id="sym-678424"></a>

## UMetaSoundSourceFactory::FactoryCreateNew

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundFactory.cpp, строка 57 · function

```
UObject * UMetaSoundSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InFeedbackContext)
```

AST · строки 57–86

```
59 Объявляет — using namespace Metasound::Editor;
61 Объявляет — UMetaSoundSource* NewSource = NewObject<UMetaSoundSource>(InParent, InName, InFlags);
62 Вызывает check(NewSource)
64 Вызывает UMetaSoundEditorSubsystem::GetChecked().InitAsset(*NewSource, UMetaSoundEditorSubsystem::FInitAssetArgs { .Template = Template, .SelectedObjects = SelectedObjects })
71 Объявляет — const IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
72 Если (MetaSoundEditorModule.IsRestrictedMode())
74   Если (const FMetaSoundFrontendPresetTemplate* PresetTemplate = Template.GetPtr<FMetaSoundFrontendPresetTemplate>())
76     Если (const USoundWave* ParentWave = Cast<const USoundWave>(PresetTemplate->Parent.GetObject()))
78       Вызывает UMetaSoundEditorSubsystem::GetChecked().SetSoundWaveSettingsFromTemplate(*NewSource, *ParentWave)
83 Вызывает NewSource->ConformObjectToDocument()
84 Вызывает FGraphBuilder::RegisterGraphWithFrontend(*NewSource)
85 Возвращает NewSource
```

<a id="sym-678425"></a>

## Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildRowAdded

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeConfigurationCustomization.cpp, строка 13 · function

```
void Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildRowAdded(IDetailPropertyRow & ChildRow)
```

AST · строки 13–24

```
15 Вызывает FInstancedStructDataDetails::OnChildRowAdded(ChildRow)
17 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ChildRow.GetPropertyHandle();
18 Если (ChildHandle)
20   Объявляет — TDelegate<void(const FPropertyChangedEvent&)> OnValueChangedDelegate = TDelegate<void(const FPropertyChangedEvent&)>::CreateSP(this, &FMetaSoundNodeConfigurationCustomization::OnChildPropertyChanged);
21   Вызывает ChildHandle->SetOnPropertyValueChangedWithData(OnValueChangedDelegate)
22   Вызывает ChildHandle->SetOnChildPropertyValueChangedWithData(OnValueChangedDelegate)
```

<a id="sym-678426"></a>

## Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeConfigurationCustomization.cpp, строка 26 · function

```
void Metasound::Editor::FMetaSoundNodeConfigurationCustomization::OnChildPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 26–39

```
28 Если (GraphNode.IsValid())
31   Если (InPropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
34     Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = GraphNode->GetBuilderChecked().GetBuilder();
35     Объявляет — const FGuid& NodeID = GraphNode->GetNodeID();
36     Вызывает DocBuilder.UpdateNodeInterfaceFromConfiguration(NodeID)
```

<a id="sym-678427"></a>

## Metasound::Editor::MemberCustomizationPrivate::GetDataTypeFromElementPropertyHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 78 · function

```
bool Metasound::Editor::MemberCustomizationPrivate::GetDataTypeFromElementPropertyHandle(TSharedPtr<IPropertyHandle> ElementPropertyHandle,Frontend::FDataTypeRegistryInfo & OutDataTypeInfo)
```

AST · строки 78–116

```
80 Объявляет — using namespace Frontend;
82 Если (!ElementPropertyHandle.IsValid())
84   Возвращает false
87 Записывает в OutDataTypeInfo значение { }
88 Объявляет — TArray<UObject*>OuterObjects;
89 Вызывает ElementPropertyHandle->GetOuterObjects(OuterObjects)
90 Если (OuterObjects.Num() == 1)
92   Объявляет — UObject* Outer = OuterObjects.Last();
93   Если (const UMetasoundEditorGraphMemberDefaultLiteral* DefaultLiteral = Cast<UMetasoundEditorGraphMemberDefaultLiteral>(Outer))
95     Если (const UMetasoundEditorGraphMember* Member = DefaultLiteral->FindMember())
97       Объявляет — FName DataTypeName = Member->GetDataType();
98       Вызывает ensure(IDataTypeRegistry::Get().GetDataTypeInfo(DataTypeName, OutDataTypeInfo))
99       Если (OutDataTypeInfo.bIsArrayType)
101         Записывает в DataTypeName значение CreateElementTypeNameFromArrayTypeName(DataTypeName)
102         Объявляет — const bool bIsHiddenType = HiddenInputTypeNames.Contains(DataTypeName);
103         Записывает в OutDataTypeInfo значение { }
104         Если (!bIsHiddenType)
106           Вызывает ensure(IDataTypeRegistry::Get().GetDataTypeInfo(DataTypeName, OutDataTypeInfo))
110       Возвращает true
115 Возвращает false
```

<a id="sym-678428"></a>

## Metasound::Editor::MemberCustomizationPrivate::GetPrimitiveTypeName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 120 · function

```
FName Metasound::Editor::MemberCustomizationPrivate::GetPrimitiveTypeName(const Frontend::FDataTypeRegistryInfo & InDataTypeInfo)
```

AST · строки 120–125

```
122 Возвращает InDataTypeInfo.bIsArrayType ? CreateElementTypeNameFromArrayTypeName(InDataTypeInfo.DataTypeName) : InDataTypeInfo.DataTypeName
```

<a id="sym-678429"></a>

## Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectPasteExecuteAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 128 · function

```
FExecuteAction Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectPasteExecuteAction(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 128–226

```
130 Возвращает FExecuteAction::CreateLambda([PropertyHandle]() { const FScopedTransaction Transaction(LOCTEXT("PasteObjectArrayProperty", "Paste Property")); FString ClipboardValue; FPlatformApplicationMisc::ClipboardPaste(ClipboardValue); if (ClipboardValue.IsEmpty()) { return; } Frontend::FDataTypeRegistryInfo DataTypeInfo; const bool bMemberFound = MemberCustomizationPrivate::GetDataTypeFromElementPropertyHandle(PropertyHandle, DataTypeInfo); UClass* ProxyGenClass = DataTypeInfo.ProxyGeneratorClass; if (!bMemberFound || !ProxyGenClass) { return; } FTopLevelAssetPath ClassPath = ProxyGenClass->GetClassPathName(); // Try to reformat string // Split into array of objects TArray<FString> Values; // Copying from other MS, still parse to verify object type // or copying from BP if ((ClipboardValue.StartsWith("((") && ClipboardValue.EndsWith("))")) || (ClipboardValue.StartsWith("(\"") && ClipboardValue.EndsWith("\")"))) { // Remove first and last parentheses ClipboardValue.LeftChop(1).RightChop(1).ParseIntoArrayWS(Values, TEXT(","), true); } // Copying from content browser else { ClipboardValue.ParseIntoArrayWS(Values, TEXT(","), true); } if (!Values.IsEmpty()) { const bool bIsArray = PropertyHandle->AsArray().IsValid(); TStringBuilder<512> Builder; if (bIsArray) { Builder << TEXT("("); } for (FString& Value : Values) { // Remove (Object= ) wrapper (other MetaSound case) if (Value.Contains(TEXT("Object="))) { Value = Value.LeftChop(2).RightChop(9); } FString ValueClassPath; const int32 CommaIndex = Value.Find("'"); if (CommaIndex != INDEX_NONE) { // Validate the class path (before the first ') ValueClassPath = Value.Left(CommaIndex); // Remove beginning quote (BP case) if (ValueClassPath.StartsWith(TEXT("\""))) { ValueClassPath.RightChopInline(1); } } // Wrap objects in (Object=*) if (ValueClassPath == ClassPath.ToString()) { Builder << TEXT("(Object="); Builder << Value; Builder << TEXT("),"); } else { UE_LOGF(LogMetaSound, Warning, "Failed to paste object of type %ls which does not match default value type %ls", *ValueClassPath, *ClassPath.ToString()); } } // Remove last comma if (Builder.Len() > 0) { Builder.RemoveSuffix(1); } if (bIsArray) { Builder << TEXT(")"); } FString FormattedString = Builder.ToString(); PropertyHandle->SetValueFromFormattedString(FormattedString, EPropertyValueSetFlags::InstanceObjects); } })
```

<a id="sym-678430"></a>

## Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectPasteExecuteAction::__anon4ef8cdab0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 131 · function

```
Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectPasteExecuteAction::__anon4ef8cdab0102()
```

Лямбда AST · строки 131–225

```
130 Захват лямбды — [PropertyHandle]
132 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteObjectArrayProperty", "Paste Property"));
134 Объявляет — FString ClipboardValue;
135 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardValue)
136 Если (ClipboardValue.IsEmpty())
138   Завершает вызов без значения
141 Объявляет — Frontend::FDataTypeRegistryInfo DataTypeInfo;
142 Объявляет — const bool bMemberFound = MemberCustomizationPrivate::GetDataTypeFromElementPropertyHandle(PropertyHandle, DataTypeInfo);
143 Объявляет — UClass* ProxyGenClass = DataTypeInfo.ProxyGeneratorClass;
144 Если (!bMemberFound || !ProxyGenClass)
146   Завершает вызов без значения
148 Объявляет — FTopLevelAssetPath ClassPath = ProxyGenClass->GetClassPathName();
152 Объявляет — TArray<FString> Values;
155 Если ((ClipboardValue.StartsWith("((") && ClipboardValue.EndsWith("))")) || (ClipboardValue.StartsWith("(\"") && ClipboardValue.EndsWith("\")")))
159   Вызывает ClipboardValue.LeftChop(1).RightChop(1).ParseIntoArrayWS(Values, TEXT(","), true)
162 Иначе
164   Вызывает ClipboardValue.ParseIntoArrayWS(Values, TEXT(","), true)
167 Если (!Values.IsEmpty())
169   Объявляет — const bool bIsArray = PropertyHandle->AsArray().IsValid();
170   Объявляет — TStringBuilder<512> Builder;
171   Если (bIsArray)
173     Операция — Builder << TEXT("(")
176   Перебор — for (FString& Value : Values)
179     Если (Value.Contains(TEXT("Object=")))
181       Записывает в Value значение Value.LeftChop(2).RightChop(9)
184     Объявляет — FString ValueClassPath;
186     Объявляет — const int32 CommaIndex = Value.Find("'");
187     Если (CommaIndex != INDEX_NONE)
190       Записывает в ValueClassPath значение Value.Left(CommaIndex)
192       Если (ValueClassPath.StartsWith(TEXT("\"")))
194         Вызывает ValueClassPath.RightChopInline(1)
199     Если (ValueClassPath == ClassPath.ToString())
201       Операция — Builder << TEXT("(Object=")
202       Операция — Builder << Value
203       Операция — Builder << TEXT("),")
205     Иначе
207       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to paste object of type %ls which does not match default value type %ls", *ValueClassPath, *ClassPath.ToString())
212   Если (Builder.Len() > 0)
214     Вызывает Builder.RemoveSuffix(1)
217   Если (bIsArray)
219     Операция — Builder << TEXT(")")
222   Объявляет — FString FormattedString = Builder.ToString();
223   Вызывает PropertyHandle->SetValueFromFormattedString(FormattedString, EPropertyValueSetFlags::InstanceObjects)
```

<a id="sym-678431"></a>

## Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 229 · function

```
void Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions(FDetailWidgetRow & InWidgetRow,TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 229–295

```
232 Объявляет — FUIAction CopyAction;
233 Записывает в CopyAction.ExecuteAction значение FExecuteAction::CreateLambda([PropertyHandle]() { FString Value; if (PropertyHandle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success) { FPlatformApplicationMisc::ClipboardCopy(*Value); } })
243 Объявляет — TArray<UObject*> OuterObjects;
244 Объявляет — UMetasoundEditorGraphMember* GraphMember = nullptr;
245 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
246 Если (!OuterObjects.IsEmpty())
248   Если (UMetasoundEditorGraphMemberDefaultLiteral* Literal = Cast<UMetasoundEditorGraphMemberDefaultLiteral>(OuterObjects[0]))
250     Записывает в GraphMember значение Literal->FindMember()
254 Объявляет — FUIAction PasteAction;
257 Записывает в PasteAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([MemberPtr = TWeakObjectPtr<UMetasoundEditorGraphMember>(GraphMember)]() { using namespace Frontend; if (!MemberPtr.IsValid()) { return false; } const bool bIsGraphEditable = MemberPtr->GetOwningGraph()->IsEditable(); if (bIsGraphEditable) { if (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(MemberPtr.Get())) { if (Input->IsInterfaceMember()) { return false; } if (const FDocumentVertexTemplate* DocTemplate = Input->GetFrontendBuilderChecked().GetConstTemplateAs<FDocumentVertexTemplate>()) { if (const FTemplateVertexMetadata* VertexMetadata = DocTemplate->FindConstVertexMetadata(Input->NodeID)) { return VertexMetadata->IsDefaultEditable(); } } } return true; } return false; })
291 Записывает в PasteAction.ExecuteAction значение CreateDefaultValueObjectPasteExecuteAction(PropertyHandle)
293 Вызывает InWidgetRow.CopyAction(CopyAction)
294 Вызывает InWidgetRow.PasteAction(PasteAction)
```

<a id="sym-678432"></a>

## Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions::__anon4ef8cdab0202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 234 · function

```
Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions::__anon4ef8cdab0202()
```

Лямбда AST · строки 234–240

```
233 Захват лямбды — [PropertyHandle]
235 Объявляет — FString Value;
236 Если (PropertyHandle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
238   Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-678433"></a>

## Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions::__anon4ef8cdab0302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 258 · function

```
Metasound::Editor::MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions::__anon4ef8cdab0302()
```

Лямбда AST · строки 258–289

```
257 Захват лямбды — [MemberPtr = TWeakObjectPtr<UMetasoundEditorGraphMember>(GraphMember)]
259 Объявляет — using namespace Frontend;
261 Если (!MemberPtr.IsValid())
263   Возвращает false
266 Объявляет — const bool bIsGraphEditable = MemberPtr->GetOwningGraph()->IsEditable();
267 Если (bIsGraphEditable)
269   Если (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(MemberPtr.Get()))
271     Если (Input->IsInterfaceMember())
273       Возвращает false
276     Если (const FDocumentVertexTemplate* DocTemplate = Input->GetFrontendBuilderChecked().GetConstTemplateAs<FDocumentVertexTemplate>())
278       Если (const FTemplateVertexMetadata* VertexMetadata = DocTemplate->FindConstVertexMetadata(Input->NodeID))
280         Возвращает VertexMetadata->IsDefaultEditable()
285   Возвращает true
288 Возвращает false
```

<a id="sym-678434"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomization::~FMetasoundFloatLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 298 · function

```
Metasound::Editor::FMetasoundFloatLiteralCustomization::~FMetasoundFloatLiteralCustomization()
```

AST · строки 298–304

```
300 Если (FloatLiteral.IsValid())
302   Вызывает FloatLiteral->OnClampChanged.Remove(OnClampChangedDelegateHandle)
```

<a id="sym-678435"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 306 · function

```
void Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 306–414

```
308 Вызывает check(DefaultCategoryBuilder)
310 Объявляет — TArray<UObject*> EditLiterals;
311 Если (UMetasoundEditorGraphMemberDefaultFloat* CastLiteral = Cast<UMetasoundEditorGraphMemberDefaultFloat>(&InLiteral); ensure(CastLiteral))
313   Записывает в EditLiterals значение { CastLiteral }
314   Записывает в FloatLiteral значение CastLiteral
316 Иначе
318   Вызывает FloatLiteral.Reset()
319   Завершает вызов без значения
322 Вызывает FMetasoundDefaultLiteralCustomizationBase::CustomizeDefaults(InLiteral, InDetailLayout)
324 Объявляет — TAttribute<EVisibility> DefaultVisibility = GetDefaultVisibility();
326 Объявляет — IDetailCategoryBuilder& EditorOptionsBuilder = InDetailLayout.EditCategory("DefaultEditorOptions");
327 Объявляет — auto AddOptionPropRow = [&](FName PropertyName) { IDetailPropertyRow* Row = EditorOptionsBuilder.AddExternalObjectProperty(EditLiterals, PropertyName); if (ensure(Row)) { Row->Visibility(DefaultVisibility); Row->IsEnabled(GetEnabled()); } return Row; };
338 Если (IDetailPropertyRow* ClampRow = AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, ClampDefault)))
343   Объявляет — const bool bUsingWidget = FloatLiteral->WidgetType != EMetasoundMemberDefaultWidget::None;
344   Объявляет — const UMetasoundEditorGraphMember* Member = FloatLiteral->FindMember();
345   Объявляет — const bool bIsPreset = Member ? Member->GetFrontendBuilderChecked().IsPreset() : false;
346   Объявляет — const bool bIsInput = Member ? Cast<UMetasoundEditorGraphInput>(Member) != nullptr : true;
347   Объявляет — const bool bClampActiveWithoutWidget = !bUsingWidget || bIsPreset || !bIsInput;
348   Объявляет — const bool bApplyRange = FloatLiteral->ClampDefault || !bClampActiveWithoutWidget;
350   Вызывает ClampRow->Visibility(bClampActiveWithoutWidget ? DefaultVisibility : EVisibility::Hidden)
351   Перебор — for (TSharedPtr<IPropertyHandle>& DefaultValueHandle : DefaultProperties)
353     Если (DefaultValueHandle.IsValid())
355       Если (bApplyRange)
357         Объявляет — FVector2D Range = FloatLiteral->GetRange();
358         Вызывает DefaultValueHandle->SetInstanceMetaData("ClampMin", FString::Printf(TEXT("%f"), Range.X))
359         Вызывает DefaultValueHandle->SetInstanceMetaData("ClampMax", FString::Printf(TEXT("%f"), Range.Y))
361       Иначе
363         Вызывает DefaultValueHandle->SetInstanceMetaData("ClampMin", "")
364         Вызывает DefaultValueHandle->SetInstanceMetaData("ClampMax", "")
369   Вызывает FloatLiteral->OnClampChanged.Remove(OnClampChangedDelegateHandle)
370   Записывает в OnClampChangedDelegateHandle значение FloatLiteral->OnClampChanged.AddLambda([this](bool ClampInput) { if (FloatLiteral.IsValid()) { FloatLiteral->OnClampChanged.Remove(OnClampChangedDelegateHandle); if (const UMetasoundEditorGraphMember* Member = FloatLiteral->FindMember()) { FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*FloatLiteral); MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() }); } } })
383   Если (bApplyRange)
385     Вызывает AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, Range))
390 Объявляет — bool bShowWidgetOptions = false;
391 Если (const UMetasoundEditorGraphInput* ParentMember = Cast<UMetasoundEditorGraphInput>(InLiteral.FindMember()))
393   Если (const UMetasoundEditorGraph* OwningGraph = ParentMember->GetOwningGraph())
395     Записывает в bShowWidgetOptions значение OwningGraph->IsEditable()
400 Если (bShowWidgetOptions)
402   Вызывает AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, WidgetType))
403   Вызывает AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, WidgetOrientation))
404   Вызывает AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, WidgetUnitValueType))
405   Если (FloatLiteral->WidgetType != EMetasoundMemberDefaultWidget::None && FloatLiteral->WidgetUnitValueType == EAudioUnitsValueType::Volume)
407     Вызывает AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, VolumeWidgetUseLinearOutput))
408     Если (FloatLiteral->VolumeWidgetUseLinearOutput)
410       Вызывает AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultFloat, VolumeWidgetDecibelRange))
```

<a id="sym-678436"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults::__anon4ef8cdab0402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 328 · function

```
Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults::__anon4ef8cdab0402(FName PropertyName)
```

Лямбда AST · строки 328–336

```
327 Захват лямбды — [&]
329 Объявляет — IDetailPropertyRow* Row = EditorOptionsBuilder.AddExternalObjectProperty(EditLiterals, PropertyName);
330 Если (ensure(Row))
332   Вызывает Row->Visibility(DefaultVisibility)
333   Вызывает Row->IsEnabled(GetEnabled())
335 Возвращает Row
```

<a id="sym-678437"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults::__anon4ef8cdab0502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 371 · function

```
Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults::__anon4ef8cdab0502(bool ClampInput)
```

Лямбда AST · строки 371–381

```
370 Захват лямбды — [this]
372 Если (FloatLiteral.IsValid())
374   Вызывает FloatLiteral->OnClampChanged.Remove(OnClampChangedDelegateHandle)
375   Если (const UMetasoundEditorGraphMember* Member = FloatLiteral->FindMember())
377     Объявляет — FMetasoundAssetBase& MetasoundAsset = Editor::FGraphBuilder::GetOutermostMetaSoundChecked(*FloatLiteral);
378     Вызывает MetasoundAsset.GetModifyContext().AddMemberIDsModified({ Member->GetMemberID() })
```

<a id="sym-678438"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::~FMetasoundBoolLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 416 · function

```
Metasound::Editor::FMetasoundBoolLiteralCustomization::~FMetasoundBoolLiteralCustomization()
```

AST · строки 416–418

```
417 Пустое тело функции.
```

<a id="sym-678439"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 420 · function

```
void Metasound::Editor::FMetasoundBoolLiteralCustomization::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 420–485

```
422 Вызывает check(DefaultCategoryBuilder)
424 Объявляет — TArray<UObject*> EditLiterals;
425 Если (UMetasoundEditorGraphMemberDefaultBool* CastLiteral = Cast<UMetasoundEditorGraphMemberDefaultBool>(&InLiteral); ensure(CastLiteral))
427   Записывает в EditLiterals значение { CastLiteral }
428   Записывает в BoolLiteral значение CastLiteral
430 Иначе
432   Вызывает BoolLiteral.Reset()
433   Завершает вызов без значения
436 Объявляет — bool bIsTrigger = false;
437 Объявляет — const UMetasoundEditorGraphMember* Member = BoolLiteral->FindMember();
438 Если (!Member)
440   Завершает вызов без значения
444 Записывает в bIsTrigger значение Member->GetDataType() == Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>()
445 Если (bIsTrigger && !Member->IsA<UMetasoundEditorGraphInput>())
447   Завершает вызов без значения
450 Вызывает FMetasoundDefaultLiteralCustomizationBase::CustomizeDefaults(InLiteral, InDetailLayout)
452 Объявляет — TAttribute<EVisibility> DefaultVisibility = GetDefaultVisibility();
454 Объявляет — IDetailCategoryBuilder& EditorOptionsBuilder = InDetailLayout.EditCategory("DefaultEditorOptions");
455 Объявляет — auto AddOptionPropRow = [&](FName PropertyName) { IDetailPropertyRow* Row = EditorOptionsBuilder.AddExternalObjectProperty(EditLiterals, PropertyName); if (ensure(Row)) { Row->Visibility(DefaultVisibility); } return Row; };
465 Объявляет — bool bShowWidgetOptions = false;
467 Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
468 Вызывает check(EditorSettings)
470 Если (EditorSettings->bUseAudioMaterialWidgets)
472   Если (!bIsTrigger)
474     Если (const UMetasoundEditorGraph* OwningGraph = Member->GetOwningGraph())
476       Записывает в bShowWidgetOptions значение OwningGraph->IsEditable()
481 Если (bShowWidgetOptions)
483   Вызывает AddOptionPropRow(GET_MEMBER_NAME_CHECKED(UMetasoundEditorGraphMemberDefaultBool, WidgetType))
```

<a id="sym-678440"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::CustomizeDefaults::__anon4ef8cdab0602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 456 · function

```
Metasound::Editor::FMetasoundBoolLiteralCustomization::CustomizeDefaults::__anon4ef8cdab0602(FName PropertyName)
```

Лямбда AST · строки 456–463

```
455 Захват лямбды — [&]
457 Объявляет — IDetailPropertyRow* Row = EditorOptionsBuilder.AddExternalObjectProperty(EditLiterals, PropertyName);
458 Если (ensure(Row))
460   Вызывает Row->Visibility(DefaultVisibility)
462 Возвращает Row
```

<a id="sym-678441"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 487 · function

```
TAttribute<EVisibility> Metasound::Editor::FMetasoundBoolLiteralCustomization::GetDefaultVisibility() const
```

AST · строки 487–503

```
489 Если (UMetasoundEditorGraphMemberDefaultBool* DefaultBool = BoolLiteral.Pin().Get())
491   Объявляет — const UMetasoundEditorGraphMember* Member = DefaultBool->FindMember();
492   Если (Member && !Member->IsA<UMetasoundEditorGraphInput>())
494     Объявляет — const bool bIsTrigger = Member->GetDataType() == Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>();
495     Если (bIsTrigger)
497       Возвращает EVisibility::Collapsed
502 Возвращает FMetasoundDefaultLiteralCustomizationBase::GetDefaultVisibility()
```

<a id="sym-678442"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 505 · function

```
void Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 505–510

```
507 Вызывает check(DefaultCategoryBuilder)
509 Вызывает FMetasoundDefaultLiteralCustomizationBase::CustomizePageDefaultRows(InLiteral, InDetailLayout)
```

<a id="sym-678443"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 512 · function

```
void Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget(IDetailPropertyRow & ValueRow,TSharedPtr<IPropertyHandle> ValueProperty)
```

AST · строки 512–569

```
514 Если (!ValueProperty.IsValid())
516   Завершает вызов без значения
519 Операция — (*ValueRow.CustomValueWidget()) [ SNew(SAssetDropTarget) .bSupportsMultiDrop(true) .OnAreAssetsAcceptableForDropWithReason_Lambda([this, ValueProperty](TArrayView<FAssetData> InAssets, FText& OutReason) { Frontend::FDataTypeRegistryInfo DataTypeInfo; const bool bMemberFound = MemberCustomizationPrivate::GetDataTypeFromElementPropertyHandle(ValueProperty, DataTypeInfo); bool bCanDrop = bMemberFound; if (UClass* ProxyGenClass = DataTypeInfo.ProxyGeneratorClass; bCanDrop && bMemberFound) { bCanDrop = true; for (const FAssetData& AssetData : InAssets) { if (UClass* Class = AssetData.GetClass()) { if (DataTypeInfo.bIsExplicit) { bCanDrop &= Class == DataTypeInfo.ProxyGeneratorClass; } else { bCanDrop &= Class->IsChildOf(DataTypeInfo.ProxyGeneratorClass); } } } } return bCanDrop; }) .OnAssetsDropped_Lambda([this, ValueProperty](const FDragDropEvent& DragDropEvent, TArrayView<FAssetData> InAssets) { TSharedPtr<IPropertyHandleArray> ArrayProperty = ValueProperty->AsArray(); if (ArrayProperty.IsValid()) { FScopedTransaction Transaction(LOCTEXT("DragDropInputAssets", "Drop Asset(s) on MetaSound Input")); for (const FAssetData& AssetData : InAssets) { uint32 AddIndex = INDEX_NONE; ArrayProperty->GetNumElements(AddIndex); ArrayProperty->AddItem(); TSharedPtr<IPropertyHandle> ElementHandle = ArrayProperty->GetElement(static_cast<int32>(AddIndex)); TSharedPtr<IPropertyHandle> ObjectHandle = ElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorGraphMemberDefaultObjectRef, Object)); ObjectHandle->SetValue(AssetData.GetAsset()); } } }) [ ValueProperty->CreatePropertyValueWidget() ] ]
```

<a id="sym-678444"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget::__anon4ef8cdab0702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 524 · function

```
Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget::__anon4ef8cdab0702(TArrayView<FAssetData> InAssets, FText& OutReason)
```

Лямбда AST · строки 524–547

```
523 Захват лямбды — [this, ValueProperty]
525 Объявляет — Frontend::FDataTypeRegistryInfo DataTypeInfo;
526 Объявляет — const bool bMemberFound = MemberCustomizationPrivate::GetDataTypeFromElementPropertyHandle(ValueProperty, DataTypeInfo);
527 Объявляет — bool bCanDrop = bMemberFound;
528 Если (UClass* ProxyGenClass = DataTypeInfo.ProxyGeneratorClass; bCanDrop && bMemberFound)
530   Записывает в bCanDrop значение true
531   Перебор — for (const FAssetData& AssetData : InAssets)
533     Если (UClass* Class = AssetData.GetClass())
535       Если (DataTypeInfo.bIsExplicit)
537         Обновляет bCanDrop операцией &= с Class == DataTypeInfo.ProxyGeneratorClass
539       Иначе
541         Обновляет bCanDrop операцией &= с Class->IsChildOf(DataTypeInfo.ProxyGeneratorClass)
546 Возвращает bCanDrop
```

<a id="sym-678445"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget::__anon4ef8cdab0802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 549 · function

```
Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget::__anon4ef8cdab0802(const FDragDropEvent& DragDropEvent, TArrayView<FAssetData> InAssets)
```

Лямбда AST · строки 549–564

```
548 Захват лямбды — [this, ValueProperty]
550 Объявляет — TSharedPtr<IPropertyHandleArray> ArrayProperty = ValueProperty->AsArray();
551 Если (ArrayProperty.IsValid())
553   Объявляет — FScopedTransaction Transaction(LOCTEXT("DragDropInputAssets", "Drop Asset(s) on MetaSound Input"));
554   Перебор — for (const FAssetData& AssetData : InAssets)
556     Объявляет — uint32 AddIndex = INDEX_NONE;
557     Вызывает ArrayProperty->GetNumElements(AddIndex)
558     Вызывает ArrayProperty->AddItem()
559     Объявляет — TSharedPtr<IPropertyHandle> ElementHandle = ArrayProperty->GetElement(static_cast<int32>(AddIndex));
560     Объявляет — TSharedPtr<IPropertyHandle> ObjectHandle = ElementHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorGraphMemberDefaultObjectRef, Object));
561     Вызывает ObjectHandle->SetValue(AssetData.GetAsset())
```

<a id="sym-678446"></a>

## Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::GetPropertyNameOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 571 · function

```
FText Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::GetPropertyNameOverride() const
```

AST · строки 571–581

```
573 Объявляет — using namespace MemberCustomizationPrivate;
575 Если (GetPrimitiveTypeName(DataTypeInfo) == Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>())
577   Возвращает LOCTEXT("TriggerInput_SimulateTitle", "Simulate")
580 Возвращает FText::GetEmpty()
```

<a id="sym-678447"></a>

## Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::CreateStructureWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 583 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::CreateStructureWidget(TSharedPtr<IPropertyHandle> & StructPropertyHandle) const
```

AST · строки 583–626

```
585 Объявляет — using namespace Frontend;
586 Объявляет — using namespace MemberCustomizationPrivate;
588 Объявляет — TSharedPtr<IPropertyHandle> ValueProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorGraphMemberDefaultBoolRef, Value));
589 Если (ValueProperty.IsValid())
592   Если (GetPrimitiveTypeName(DataTypeInfo) != Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>())
594     Возвращает ValueProperty->CreatePropertyValueWidget()
597   Объявляет — TAttribute<bool> EnablementAttribute = false;
598   Объявляет — TAttribute<EVisibility> VisibilityAttribute = EVisibility::Visible;
600   Объявляет — TArray<UObject*> OuterObjects;
601   Вызывает ValueProperty->GetOuterObjects(OuterObjects)
602   Если (!OuterObjects.IsEmpty())
604     Если (UMetasoundEditorGraphMemberDefaultLiteral* Literal = Cast<UMetasoundEditorGraphMemberDefaultLiteral>(OuterObjects.Last()))
606       Если (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(Literal->FindMember()))
610         Объявляет — FName RouterName;
611         Объявляет — const bool bFound = IInterfaceRegistry::Get().FindInterfaceRouter(Input->GetInterfaceVersion(), RouterName);
612         Если (!bFound || RouterName == Audio::IParameterTransmitter::RouterName)
614           Записывает в EnablementAttribute значение true
615           Возвращает SMetaSoundGraphNode::CreateTriggerSimulationWidget(*Literal, MoveTemp(VisibilityAttribute), MoveTemp(EnablementAttribute))
618         Объявляет — const FText DisabledToolTip = LOCTEXT("NonTransmittibleInputTriggerSimulationDisabledTooltip", "Trigger simulation disabled: Parent interface does not support being updated by game thread parameters.");
619         Возвращает SMetaSoundGraphNode::CreateTriggerSimulationWidget(*Literal, MoveTemp(VisibilityAttribute), MoveTemp(EnablementAttribute), &DisabledToolTip)
625 Возвращает SNullWidget::NullWidget
```

<a id="sym-678448"></a>

## Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 628 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget(TSharedPtr<IPropertyHandle> & StructPropertyHandle) const
```

AST · строки 628–712

```
630 Объявляет — using namespace Frontend;
631 Объявляет — using namespace MemberCustomizationPrivate;
635 Объявляет — const bool bIsValidDataType = !DataTypeInfo.DataTypeName.IsNone();
636 Если (bIsValidDataType)
638   Объявляет — TSharedPtr<IPropertyHandle> ValueProperty = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorGraphMemberDefaultIntRef, Value));
639   Если (ValueProperty.IsValid())
641     Объявляет — TSharedPtr<const IEnumDataTypeInterface> EnumInterface = IDataTypeRegistry::Get().GetEnumInterfaceForDataType(GetPrimitiveTypeName(DataTypeInfo));
644     Если (!EnumInterface.IsValid())
646       Возвращает ValueProperty->CreatePropertyValueWidget()
649     Объявляет — auto GetAll = [Interface = EnumInterface](TArray<TSharedPtr<FString>>& OutStrings, TArray<TSharedPtr<SToolTip>>& OutTooltips, TArray<bool>&) { for (const IEnumDataTypeInterface::FGenericInt32Entry& i : Interface->GetAllEntries()) { OutTooltips.Emplace(SNew(SToolTip).Text(i.Tooltip)); OutStrings.Emplace(MakeShared<FString>(i.DisplayName.ToString())); } };
657     Объявляет — auto GetValue = [Interface = EnumInterface, Prop = ValueProperty]() { int32 IntValue; if (Prop->GetValue(IntValue) != FPropertyAccess::Success) { IntValue = Interface->GetDefaultValue(); UE_LOGF(LogMetasoundEditor, Warning, "Failed to read int Property '%ls', defaulting.", *GetNameSafe(Prop->GetProperty())); } if (TOptional<IEnumDataTypeInterface::FGenericInt32Entry> Result = Interface->FindByValue(IntValue)) { return Result->DisplayName.ToString(); } UE_LOGF(LogMetasoundEditor, Warning, "Failed to resolve int value '%d' to a valid enum value for enum '%ls'", IntValue, *Interface->GetNamespace().ToString()); // Return default (should always succeed as we can't have empty Enums and we must have a default). return Interface->FindByValue(Interface->GetDefaultValue())->DisplayName.ToString(); };
675     Объявляет — auto SelectedValue = [Interface = EnumInterface, Prop = ValueProperty](const FString& InSelected) { TOptional<IEnumDataTypeInterface::FGenericInt32Entry> Found = Interface->FindEntryBy([TextSelected = FText::FromString(InSelected)](const IEnumDataTypeInterface::FGenericInt32Entry& i) { return i.DisplayName.EqualTo(TextSelected); }); if (Found) { // Only save the changes if its different and we can read the old value to check that. int32 CurrentValue; bool bReadCurrentValue = Prop->GetValue(CurrentValue) == FPropertyAccess::Success; if ((bReadCurrentValue && CurrentValue != Found->Value) || !bReadCurrentValue) { ensure(Prop->SetValue(Found->Value) == FPropertyAccess::Success); } } else { UE_LOGF(LogMetasoundEditor, Warning, "Failed to Set Valid Value for Property '%ls' with Value of '%ls', writing default.", *GetNameSafe(Prop->GetProperty()), *InSelected); ensure(Prop->SetValue(Interface->GetDefaultValue()) == FPropertyAccess::Success); } };
702     Возвращает PropertyCustomizationHelpers::MakePropertyComboBox( nullptr, FOnGetPropertyComboBoxStrings::CreateLambda(GetAll), FOnGetPropertyComboBoxValue::CreateLambda(GetValue), FOnPropertyComboBoxValueSelected::CreateLambda(SelectedValue) )
711 Возвращает SNullWidget::NullWidget
```

<a id="sym-678449"></a>

## Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 650 · function

```
Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0902(TArray<TSharedPtr<FString>>& OutStrings, TArray<TSharedPtr<SToolTip>>& OutTooltips, TArray<bool>&)
```

Лямбда AST · строки 650–656

```
649 Захват лямбды — [Interface = EnumInterface]
651 Перебор — for (const IEnumDataTypeInterface::FGenericInt32Entry& i : Interface->GetAllEntries())
653   Вызывает OutTooltips.Emplace(SNew(SToolTip).Text(i.Tooltip))
654   Вызывает OutStrings.Emplace(MakeShared<FString>(i.DisplayName.ToString()))
```

<a id="sym-678450"></a>

## Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 658 · function

```
Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0a02()
```

Лямбда AST · строки 658–674

```
657 Захват лямбды — [Interface = EnumInterface, Prop = ValueProperty]
659 Объявляет — int32 IntValue;
660 Если (Prop->GetValue(IntValue) != FPropertyAccess::Success)
662   Записывает в IntValue значение Interface->GetDefaultValue()
663   Вызывает UE_LOGF(LogMetasoundEditor, Warning, "Failed to read int Property '%ls', defaulting.", *GetNameSafe(Prop->GetProperty()))
665 Если (TOptional<IEnumDataTypeInterface::FGenericInt32Entry> Result = Interface->FindByValue(IntValue))
667   Возвращает Result->DisplayName.ToString()
669 Вызывает UE_LOGF(LogMetasoundEditor, Warning, "Failed to resolve int value '%d' to a valid enum value for enum '%ls'", IntValue, *Interface->GetNamespace().ToString())
673 Возвращает Interface->FindByValue(Interface->GetDefaultValue())->DisplayName.ToString()
```

<a id="sym-678451"></a>

## Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 676 · function

```
Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0b02(const FString& InSelected)
```

Лямбда AST · строки 676–700

```
675 Захват лямбды — [Interface = EnumInterface, Prop = ValueProperty]
677 Объявляет — TOptional<IEnumDataTypeInterface::FGenericInt32Entry> Found = Interface->FindEntryBy([TextSelected = FText::FromString(InSelected)](const IEnumDataTypeInterface::FGenericInt32Entry& i) { return i.DisplayName.EqualTo(TextSelected); });
683 Если (Found)
686   Объявляет — int32 CurrentValue;
687   Объявляет — bool bReadCurrentValue = Prop->GetValue(CurrentValue) == FPropertyAccess::Success;
688   Если ((bReadCurrentValue && CurrentValue != Found->Value) || !bReadCurrentValue)
690     Вызывает ensure(Prop->SetValue(Found->Value) == FPropertyAccess::Success)
693 Иначе
695   Вызывает UE_LOGF(LogMetasoundEditor, Warning, "Failed to Set Valid Value for Property '%ls' with Value of '%ls', writing default.", *GetNameSafe(Prop->GetProperty()), *InSelected)
698   Вызывает ensure(Prop->SetValue(Interface->GetDefaultValue()) == FPropertyAccess::Success)
```

<a id="sym-678452"></a>

## Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0b02::__anon4ef8cdab0c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 679 · function

```
Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget::__anon4ef8cdab0b02::__anon4ef8cdab0c02(const IEnumDataTypeInterface::FGenericInt32Entry& i)
```

Лямбда AST · строки 679–681

```
678 Захват лямбды — [TextSelected = FText::FromString(InSelected)]
680 Возвращает i.DisplayName.EqualTo(TextSelected)
```

<a id="sym-678453"></a>

## Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 714 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget(TSharedPtr<IPropertyHandle> & StructPropertyHandle) const
```

AST с фрагментами · строки 714–776

```
716 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = StructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorGraphMemberDefaultObjectRef, Object));
718 Объявляет — const IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
719 Объявляет — auto FilterAsset = [InEditorModule = &EditorModule, &InDataTypeInfo = DataTypeInfo](const FAssetData& InAsset) { if (InDataTypeInfo.ProxyGeneratorClass) { if (UClass* Class = InAsset.GetClass()) { PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InEditorModule->IsExplicitProxyClass(*InDataTypeInfo.ProxyGeneratorClass)) { return Class != InDataTypeInfo.ProxyGeneratorClass; } PRAGMA_ENABLE_DEPRECATION_WARNINGS if (InDataTypeInfo.bIsExplicit) { return Class != InDataTypeInfo.ProxyGeneratorClass; } return !Class->IsChildOf(InDataTypeInfo.ProxyGeneratorClass); } } return true; };
743 Объявляет — auto ValidateAsset = [FilterAsset](const FAssetData& InAsset) { // A null asset reference is a valid default return InAsset.IsValid() ? !FilterAsset(InAsset) : true; };
749 Объявляет — auto GetAssetPath = [PropertyHandle = PropertyHandle]() { UObject* Object = nullptr; if (PropertyHandle->GetValue(Object) == FPropertyAccess::Success) { if (Object) { return Object->GetPathName(); } } return FString(); };
762 Объявляет — const bool bAllowCreate = DataTypeInfo.DataTypeName != GetMetasoundDataTypeName<FWaveAsset>();
764 Возвращает SNew(SObjectPropertyEntryBox) .AllowClear(true) .AllowCreate(bAllowCreate) .AllowedClass(DataTypeInfo.ProxyGeneratorClass) .DisplayBrowse(true) .DisplayThumbnail(true) .DisplayUseSelected(true) .NewAssetFactories(PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses({DataTypeInfo.ProxyGeneratorClass })) .ObjectPath_Lambda(GetAssetPath) .OnShouldFilterAsset_Lambda(FilterAsset) .OnShouldSetAsset_Lambda(ValidateAsset) .PropertyHandle(PropertyHandle)
```

<a id="sym-678454"></a>

## Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget::__anon4ef8cdab0d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 720 · function

```
Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget::__anon4ef8cdab0d02(const FAssetData& InAsset)
```

Лямбда AST с фрагментами · строки 720–741

```
719 Захват лямбды — [InEditorModule = &EditorModule, &InDataTypeInfo = DataTypeInfo]
721 Если (InDataTypeInfo.ProxyGeneratorClass)
723   Если (UClass* Class = InAsset.GetClass())
725     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InEditorModule->IsExplicitProxyClass(*InDataTypeInfo.ProxyGeneratorClass))
728     Возвращает Class != InDataTypeInfo.ProxyGeneratorClass
730     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (InDataTypeInfo.bIsExplicit)
733     Возвращает Class != InDataTypeInfo.ProxyGeneratorClass
736     Возвращает !Class->IsChildOf(InDataTypeInfo.ProxyGeneratorClass)
740 Возвращает true
```

<a id="sym-678455"></a>

## Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget::__anon4ef8cdab0e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 744 · function

```
Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget::__anon4ef8cdab0e02(const FAssetData& InAsset)
```

Лямбда AST · строки 744–747

```
743 Захват лямбды — [FilterAsset]
746 Возвращает InAsset.IsValid() ? !FilterAsset(InAsset) : true
```

<a id="sym-678456"></a>

## Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget::__anon4ef8cdab0f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 750 · function

```
Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget::__anon4ef8cdab0f02()
```

Лямбда AST · строки 750–760

```
749 Захват лямбды — [PropertyHandle = PropertyHandle]
751 Объявляет — UObject* Object = nullptr;
752 Если (PropertyHandle->GetValue(Object) == FPropertyAccess::Success)
754   Если (Object)
756     Возвращает Object->GetPathName()
759 Возвращает FString()
```

<a id="sym-678457"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateNameWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 778 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateNameWidget(TSharedPtr<IPropertyHandle> StructPropertyHandle) const
```

AST · строки 778–791

```
780 Объявляет — const FText PropertyName = GetPropertyNameOverride();
781 Если (!PropertyName.IsEmpty())
783   Возвращает SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(PropertyName)
788 Возвращает SNew(STextBlock) .Text(MemberCustomizationStyle::DefaultPropertyText) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-678458"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 793 · function

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateValueWidget(TSharedPtr<IPropertyHandleArray> ParentPropertyHandleArray,TSharedPtr<IPropertyHandle> StructPropertyHandle) const
```

Возвращает результат CreateStructureWidget с аргументами StructPropertyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 793–796

```
795 Возвращает CreateStructureWidget(StructPropertyHandle)
```

<a id="sym-678459"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeChildren

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 798 · function

```
void Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 798–869

```
800 Объявляет — TSharedPtr<IPropertyHandleArray> ParentPropertyHandleArray;
801 Объявляет — TSharedRef<IPropertyHandle> ElementPropertyHandle = StructPropertyHandle;
803 Объявляет — TSharedPtr<IPropertyHandle> ParentProperty = StructPropertyHandle->GetParentHandle();
804 Если (ParentProperty.IsValid() && ParentProperty->GetProperty() != nullptr)
806   Записывает в ParentPropertyHandleArray значение ParentProperty->AsArray()
807   Если (ParentPropertyHandleArray.IsValid())
809     Записывает в ElementPropertyHandle значение ParentProperty.ToSharedRef()
814 Объявляет — const bool bMemberFound = MemberCustomizationPrivate::GetDataTypeFromElementPropertyHandle(ElementPropertyHandle, DataTypeInfo);
815 Вызывает ensureAlways(bMemberFound)
817 Объявляет — IDetailPropertyRow& ValueRow = ChildBuilder.AddProperty(StructPropertyHandle);
818 Объявляет — TSharedPtr<SWidget> NameWidget;
819 Объявляет — TSharedPtr<SWidget> ValueWidget;
820 Вызывает ValueRow.GetDefaultWidgets(NameWidget, ValueWidget)
822 Объявляет — constexpr bool bShowChildren = false;
823 Вызывает ValueRow.CustomWidget(bShowChildren)
824 Если (ParentPropertyHandleArray.IsValid())
826   Операция — (*ValueRow.CustomNameWidget()) [ StructPropertyHandle->CreatePropertyNameWidget() ]
831 Иначе
833   Операция — (*ValueRow.CustomNameWidget()) [ CreateNameWidget(StructPropertyHandle) ]
840 Объявляет — TArray<UObject*> OuterObjects;
841 Вызывает StructPropertyHandle->GetOuterObjects(OuterObjects)
842 Объявляет — TArray<TWeakObjectPtr<UMetasoundEditorGraphInput>> Inputs;
843 Перебор — for (UObject* Object : OuterObjects)
845   Если (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(Object))
847     Вызывает Inputs.Add(Input)
851 Объявляет — FSimpleDelegate UpdateFrontendDefaultLiteral = FSimpleDelegate::CreateLambda([InInputs = MoveTemp(Inputs)]() { for (const TWeakObjectPtr<UMetasoundEditorGraphInput>& GraphInput : InInputs) { if (GraphInput.IsValid()) { constexpr bool bPostTransaction = true; GraphInput->UpdateFrontendDefaultLiteral(bPostTransaction); } } });
862 Вызывает StructPropertyHandle->SetOnChildPropertyValueChanged(UpdateFrontendDefaultLiteral)
865 Операция — (*ValueRow.CustomValueWidget()) [ CreateValueWidget(ParentPropertyHandleArray, StructPropertyHandle) ]
```

<a id="sym-678460"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeChildren::__anon4ef8cdab1002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 852 · function

```
Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeChildren::__anon4ef8cdab1002()
```

Лямбда AST · строки 852–861

```
851 Захват лямбды — [InInputs = MoveTemp(Inputs)]
853 Перебор — for (const TWeakObjectPtr<UMetasoundEditorGraphInput>& GraphInput : InInputs)
855   Если (GraphInput.IsValid())
857     Объявляет — constexpr bool bPostTransaction = true;
858     Вызывает GraphInput->UpdateFrontendDefaultLiteral(bPostTransaction)
```

<a id="sym-678461"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeHeader

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 871 · function

```
void Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 871–873

```
872 Пустое тело функции.
```

<a id="sym-678462"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 875 · function

```
FName Metasound::Editor::FMetasoundDataTypeSelector::GetDataType() const
```

AST · строки 875–883

```
877 Если (GraphMember.IsValid())
879   Возвращает GraphMember->GetDataType()
882 Возвращает FName()
```

<a id="sym-678463"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 885 · function

```
void Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeSelected(FName InSelectedTypeName)
```

AST · строки 885–930

```
887 Объявляет — FName NewDataTypeName;
888 Объявляет — FName ArrayDataTypeName = CreateArrayTypeNameFromElementTypeName(InSelectedTypeName);
892 Если (DataTypeArrayCheckbox->GetCheckedState() == ECheckBoxState::Checked)
894   Если (Frontend::IDataTypeRegistry::Get().IsRegistered(ArrayDataTypeName))
896     Записывает в NewDataTypeName значение ArrayDataTypeName
898   Иначе
900     Вызывает ensure(Frontend::IDataTypeRegistry::Get().IsRegistered(InSelectedTypeName))
901     Записывает в NewDataTypeName значение InSelectedTypeName
904 Иначе
906   Если (Frontend::IDataTypeRegistry::Get().IsRegistered(InSelectedTypeName))
908     Записывает в NewDataTypeName значение InSelectedTypeName
910   Иначе
912     Вызывает ensure(Frontend::IDataTypeRegistry::Get().IsRegistered(ArrayDataTypeName))
913     Записывает в NewDataTypeName значение ArrayDataTypeName
917 Если (NewDataTypeName == GraphMember->GetDataType())
919   Завершает вызов без значения
923 Вызывает check(GEditor)
924 Вызывает GEditor->ResetPreviewAudioComponent()
926 Если (GraphMember.IsValid())
928   Вызывает GraphMember->SetDataType(NewDataTypeName)
```

<a id="sym-678464"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 932 · function

```
void Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector(IDetailLayoutBuilder & InDetailLayout,const FText & InRowName,TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember,bool bIsEnabled)
```

AST · строки 932–1057

```
934 Объявляет — using namespace Frontend;
936 Если (!InGraphMember.IsValid())
938   Завершает вызов без значения
941 Записывает в GraphMember значение InGraphMember
943 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
944 Если (!ensure(IDataTypeRegistry::Get().GetDataTypeInfo(InGraphMember->GetDataType(), DataTypeInfo)))
946   Завершает вызов без значения
949 Если (DataTypeInfo.bIsArrayType)
951   Записывает в ArrayTypeName значение GraphMember->GetDataType()
952   Записывает в BaseTypeName значение CreateElementTypeNameFromArrayTypeName(InGraphMember->GetDataType())
954 Иначе
956   Записывает в ArrayTypeName значение CreateArrayTypeNameFromElementTypeName(InGraphMember->GetDataType())
957   Записывает в BaseTypeName значение GraphMember->GetDataType()
960 Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
964 Объявляет — const bool bIsArrayTypeRegistered = IDataTypeRegistry::Get().IsRegistered(ArrayTypeName);
965 Объявляет — const bool bIsArrayTypeRegisteredHidden = MemberCustomizationPrivate::HiddenInputTypeNames.Contains(ArrayTypeName);
967 Объявляет — TArray<FName> BaseDataTypes;
968 Вызывает IDataTypeRegistry::Get().IterateDataTypeInfo([&BaseDataTypes](const FDataTypeRegistryInfo& RegistryInfo) { // Hide the type from the combo selector if any of the following is true const bool bIsHiddenType = MemberCustomizationPrivate::HiddenInputTypeNames.Contains(RegistryInfo.DataTypeName); const bool bHideBaseType = RegistryInfo.bIsArrayType || RegistryInfo.bIsVariable || bIsHiddenType; if (!bHideBaseType) { BaseDataTypes.Add(RegistryInfo.DataTypeName); } })
979 Вызывает BaseDataTypes.Sort([](const FName& DataTypeNameL, const FName& DataTypeNameR) { return DataTypeNameL.LexicalLess(DataTypeNameR); })
984 Вызывает Algo::Transform(BaseDataTypes, ComboOptions, [](const FName& Name) { return MakeShared<FString>(Name.ToString()); })
986 Операция — InDetailLayout.EditCategory("General").AddCustomRow(InRowName) .IsEnabled(bIsEnabled) .NameContent() [ SNew(STextBlock) .Text(InRowName) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(1.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(DataTypeComboBox, SSearchableComboBox) .OptionsSource(&ComboOptions) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InItem) { return SNew(STextBlock) .Text(FText::FromString(*InItem)); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FString> InNewName, ESelectInfo::Type InSelectInfo) { if (InSelectInfo != ESelectInfo::OnNavigation) { OnDataTypeSelected(FName(*InNewName)); } }) .bAlwaysSelectItem(true) .Content() [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromName(BaseTypeName); }) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(DataTypeArrayCheckbox, SCheckBox) .IsEnabled(bIsArrayTypeRegistered && !bIsArrayTypeRegisteredHidden) .IsChecked_Lambda([this, InGraphMember]() { return OnGetDataTypeArrayCheckState(InGraphMember); }) .OnCheckStateChanged_Lambda([this, InGraphMember](ECheckBoxState InNewState) { OnDataTypeArrayChanged(InGraphMember, InNewState); }) [ SNew(STextBlock) .Text(LOCTEXT("Node_IsArray", "Is Array")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] ]
1051 Объявляет — auto NameMatchesPredicate = [TypeString = BaseTypeName.ToString()](const TSharedPtr<FString>& Item) { return *Item == TypeString; };
1052 Объявляет — const TSharedPtr<FString>* SelectedItem = ComboOptions.FindByPredicate(NameMatchesPredicate);
1053 Если (ensure(SelectedItem))
1055   Вызывает DataTypeComboBox->SetSelectedItem(*SelectedItem, ESelectInfo::Direct)
```

<a id="sym-678465"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 969 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1102(const FDataTypeRegistryInfo& RegistryInfo)
```

Лямбда AST · строки 969–977

```
968 Захват лямбды — [&BaseDataTypes]
971 Объявляет — const bool bIsHiddenType = MemberCustomizationPrivate::HiddenInputTypeNames.Contains(RegistryInfo.DataTypeName);
972 Объявляет — const bool bHideBaseType = RegistryInfo.bIsArrayType || RegistryInfo.bIsVariable || bIsHiddenType;
973 Если (!bHideBaseType)
975   Вызывает BaseDataTypes.Add(RegistryInfo.DataTypeName)
```

<a id="sym-678466"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 980 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1202(const FName& DataTypeNameL, const FName& DataTypeNameR)
```

Лямбда AST · строки 980–982

```
979 Захват лямбды — []
981 Возвращает DataTypeNameL.LexicalLess(DataTypeNameR)
```

<a id="sym-678467"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 984 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1302(const FName& Name)
```

Лямбда AST · строки 984–984

```
984 Захват лямбды — []
984 Возвращает MakeShared<FString>(Name.ToString())
```

<a id="sym-678468"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1006 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1402(TSharedPtr<FString> InItem)
```

Лямбда AST · строки 1006–1009

```
1005 Захват лямбды — []
1007 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem))
```

<a id="sym-678469"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1011 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1502(TSharedPtr<FString> InNewName, ESelectInfo::Type InSelectInfo)
```

Лямбда AST · строки 1011–1016

```
1010 Захват лямбды — [this]
1012 Если (InSelectInfo != ESelectInfo::OnNavigation)
1014   Вызывает OnDataTypeSelected(FName(*InNewName))
```

<a id="sym-678470"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1022 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1602()
```

Лямбда AST · строки 1022–1024

```
1021 Захват лямбды — [this]
1023 Возвращает FText::FromName(BaseTypeName)
```

<a id="sym-678471"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1036 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1702()
```

Лямбда AST · строки 1036–1038

```
1035 Захват лямбды — [this, InGraphMember]
1037 Возвращает OnGetDataTypeArrayCheckState(InGraphMember)
```

<a id="sym-678472"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1040 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1802(ECheckBoxState InNewState)
```

Лямбда AST · строки 1040–1042

```
1039 Захват лямбды — [this, InGraphMember]
1041 Вызывает OnDataTypeArrayChanged(InGraphMember, InNewState)
```

<a id="sym-678473"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1051 · function

```
Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector::__anon4ef8cdab1902(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 1051–1051

```
1051 Захват лямбды — [TypeString = BaseTypeName.ToString()]
1051 Возвращает *Item == TypeString
```

<a id="sym-678474"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::OnGetDataTypeArrayCheckState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1059 · function

```
ECheckBoxState Metasound::Editor::FMetasoundDataTypeSelector::OnGetDataTypeArrayCheckState(TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember) const
```

AST · строки 1059–1073

```
1061 Объявляет — using namespace Frontend;
1063 Если (InGraphMember.IsValid())
1065   Объявляет — FDataTypeRegistryInfo DataTypeInfo;
1066   Если (ensure(IDataTypeRegistry::Get().GetDataTypeInfo(InGraphMember->GetDataType(), DataTypeInfo)))
1068     Возвращает DataTypeInfo.bIsArrayType ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1072 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-678475"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeArrayChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1075 · function

```
void Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeArrayChanged(TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember,ECheckBoxState InNewState)
```

AST · строки 1075–1090

```
1077 Если (InGraphMember.IsValid() && DataTypeComboBox.IsValid())
1079   Объявляет — TSharedPtr<FString> DataTypeRoot = DataTypeComboBox->GetSelectedItem();
1080   Если (ensure(DataTypeRoot.IsValid()))
1083     Вызывает check(GEditor)
1084     Вызывает GEditor->ResetPreviewAudioComponent()
1086     Объявляет — const FName DataType = InNewState == ECheckBoxState::Checked ? ArrayTypeName : BaseTypeName;
1087     Вызывает InGraphMember->SetDataType(DataType)
```

<a id="sym-678476"></a>

## Metasound::Editor::FMetaSoundNodeDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1092 · function

```
void Metasound::Editor::FMetaSoundNodeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1092–1178

```
1094 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
1095 Вызывает InDetailLayout.GetObjectsBeingCustomized(Objects)
1096 Если (!Objects.IsEmpty())
1098   Объявляет — UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Objects.Last().Get());
1099   Если (!Node)
1101     Завершает вызов без значения
1103   Объявляет — const UEdGraph* EdGraph = Node->GetGraph();
1104   Объявляет — const UMetasoundEditorGraph* MetasoundGraph = CastChecked<UMetasoundEditorGraph>(EdGraph);
1105   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = MetasoundGraph->GetBuilderChecked().GetBuilder();
1107   Если (DocBuilder.FindNodeConfiguration(Node->GetNodeID()).IsValid())
1110     Объявляет — TSharedPtr<IPropertyHandle> DocumentHandle = InDetailLayout.AddObjectPropertyData({ MetasoundGraph->GetMetasound() }, FName(TEXT("RootMetasoundDocument")));
1111     Если (!DocumentHandle || !DocumentHandle->IsValidHandle())
1113       Завершает вызов без значения
1115     Объявляет — TSharedPtr<IPropertyHandle> RootGraphHandle = DocumentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundFrontendDocument, RootGraph));
1116     Если (!RootGraphHandle || !RootGraphHandle->IsValidHandle())
1118       Завершает вызов без значения
1120     Объявляет — TSharedPtr<IPropertyHandle> PagedGraphsHandle = RootGraphHandle->GetChildHandle(FName(TEXT("PagedGraphs")));
1121     Если (!PagedGraphsHandle || !PagedGraphsHandle->IsValidHandle() || !PagedGraphsHandle->AsArray())
1123       Завершает вызов без значения
1126     Объявляет — const FGuid& PageID = DocBuilder.GetBuildPageID();
1127     Объявляет — const int32 PageIndex = DocBuilder.FindGraphPageIndex(PageID);
1128     Объявляет — uint32 NumPages = 0;
1129     Вызывает PagedGraphsHandle->AsArray()->GetNumElements(NumPages)
1130     Если (PageIndex < 0 || (uint32)PageIndex >= NumPages)
1132       Завершает вызов без значения
1134     Объявляет — TSharedRef<IPropertyHandle> GraphHandle = PagedGraphsHandle->AsArray()->GetElement(PageIndex);
1135     Объявляет — TSharedPtr<IPropertyHandle> NodesHandle = GraphHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundFrontendGraph, Nodes));
1136     Если (!NodesHandle || !NodesHandle->IsValidHandle())
1138       Завершает вызов без значения
1141     Объявляет — const int32* NodeIndex = DocBuilder.FindNodeIndex(Node->GetNodeID());
1142     Если (NodeIndex != nullptr)
1144       Объявляет — TSharedRef<IPropertyHandle> NodeHandle = NodesHandle->AsArray()->GetElement(*NodeIndex);
1145       Объявляет — TSharedPtr<IPropertyHandle> ConfigurationHandle = NodeHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundFrontendNode, Configuration));
1149       Если (ConfigurationHandle && ConfigurationHandle->IsValidHandle())
1151         Объявляет — const IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
1154         Объявляет — FName StructName;
1155         Вызывает ConfigurationHandle->EnumerateRawData([&StructName](void* RawData, const int32 DataIndex, const int32 /*NumDatas*/) { if (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData)) { StructName = InstancedStruct->GetScriptStruct()->GetFName(); } return true; })
1164         Объявляет — const FCreateNodeConfigurationDetails* CreateDetailsFunc = !StructName.IsNone() ? MetaSoundEditorModule.FindCreateCustomNodeConfigurationDetailsCustomization(StructName) : nullptr;
1167         Объявляет — TSharedRef<IDetailCustomNodeBuilder> DataDetailsBuilder = CreateDetailsFunc ? // User custom registered details (*CreateDetailsFunc)(ConfigurationHandle, TWeakObjectPtr<UMetasoundEditorGraphNode>(Node)) : // Default details MakeShared<FMetaSoundNodeConfigurationCustomization>(ConfigurationHandle, TWeakObjectPtr<UMetasoundEditorGraphNode>(Node));
1173         Вызывает InDetailLayout.EditCategory("General").AddCustomBuilder(DataDetailsBuilder)
```

<a id="sym-678477"></a>

## Metasound::Editor::FMetaSoundNodeDetailCustomization::CustomizeDetails::__anon4ef8cdab1a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1156 · function

```
Metasound::Editor::FMetaSoundNodeDetailCustomization::CustomizeDetails::__anon4ef8cdab1a02(void* RawData, const int32 DataIndex, const int32 )
```

Лямбда AST · строки 1156–1162

```
1155 Захват лямбды — [&StructName]
1157 Если (FInstancedStruct* InstancedStruct = static_cast<FInstancedStruct*>(RawData))
1159   Записывает в StructName значение InstancedStruct->GetScriptStruct()->GetFName()
1161 Возвращает true
```

<a id="sym-678478"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::UpdateRenameDelegate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1180 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::UpdateRenameDelegate(UMetasoundEditorGraphMember & InMember)
```

AST · строки 1180–1193

```
1182 Если (InMember.CanRename())
1184   Если (!RenameRequestedHandle.IsValid())
1186     Вызывает InMember.OnRenameRequested.Clear()
1187     Записывает в RenameRequestedHandle значение InMember.OnRenameRequested.AddLambda([this]() { FSlateApplication::Get().SetKeyboardFocus(NameEditableTextBox.ToSharedRef(), EFocusCause::SetDirectly); })
```

<a id="sym-678479"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::UpdateRenameDelegate::__anon4ef8cdab1b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1188 · function

```
Metasound::Editor::FMetasoundMemberDetailCustomization::UpdateRenameDelegate::__anon4ef8cdab1b02()
```

Лямбда AST · строки 1188–1190

```
1187 Захват лямбды — [this]
1189 Вызывает FSlateApplication::Get().SetKeyboardFocus(NameEditableTextBox.ToSharedRef(), EFocusCause::SetDirectly)
```

<a id="sym-678480"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CacheMemberData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1195 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CacheMemberData(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1195–1211

```
1197 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
1198 Вызывает InDetailLayout.GetObjectsBeingCustomized(Objects)
1199 Если (!Objects.IsEmpty())
1201   Записывает в GraphMember значение Cast<UMetasoundEditorGraphMember>(Objects.Last().Get())
1203   Объявляет — TSharedPtr<IPropertyHandle> LiteralHandle = InDetailLayout.GetProperty(UMetasoundEditorGraphMember::GetLiteralPropertyName());
1204   Если (ensure(GraphMember.IsValid()) && ensure(LiteralHandle.IsValid()))
1208     Вызывает LiteralHandle->MarkHiddenByCustomization()
```

<a id="sym-678481"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDefaultCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1213 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDefaultCategory(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1213–1255

```
1215 Если (!GraphMember.IsValid())
1217   Завершает вызов без значения
1220 Вызывает UpdateRenameDelegate(*GraphMember)
1222 Если (UMetasoundEditorGraphMemberDefaultLiteral* MemberDefaultLiteral = GraphMember->GetLiteral())
1224   Объявляет — UClass* MemberClass = MemberDefaultLiteral->GetClass();
1225   Вызывает check(MemberClass)
1227   Объявляет — IDetailCategoryBuilder& DefaultCategoryBuilder = GetDefaultCategoryBuilder(InDetailLayout);
1228   Объявляет — IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
1229   Записывает в LiteralCustomization значение EditorModule.CreateMemberDefaultLiteralCustomization(*MemberClass, DefaultCategoryBuilder)
1231   Объявляет — TAttribute<EVisibility> Visibility = TAttribute<EVisibility>::CreateSPLambda(AsShared(), [this]() { return GetDefaultVisibility(); });
1236   Если (LiteralCustomization.IsValid())
1238     Вызывает LiteralCustomization->SetDefaultVisibility(Visibility)
1239     Вызывает LiteralCustomization->SetEnabled(GetEnabled())
1240     Вызывает ConfigureLiteralCustomization(*LiteralCustomization)
1241     Вызывает LiteralCustomization->CustomizeDefaults(*MemberDefaultLiteral, InDetailLayout)
1243   Иначе
1245     Объявляет — IDetailPropertyRow* DefaultPropertyRow = DefaultCategoryBuilder.AddExternalObjectProperty(TArray<UObject*>({ MemberDefaultLiteral }), "Default");
1246     Если (ensureMsgf(DefaultPropertyRow, TEXT("Class '%s' missing expected 'Default' member." "Either add/rename default member or register customization to display default value/opt out appropriately."), *MemberClass->GetName()))
1250       Вызывает DefaultPropertyRow->Visibility(Visibility)
1251       Вызывает DefaultPropertyRow->IsEnabled(GetEnabled())
```

<a id="sym-678482"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDefaultCategory::__anon4ef8cdab1c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1232 · function

```
Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDefaultCategory::__anon4ef8cdab1c02()
```

Лямбда AST · строки 1232–1234

```
1231 Захват лямбды — [this]
1233 Возвращает GetDefaultVisibility()
```

<a id="sym-678483"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1257 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1257–1350

```
1259 Объявляет — IDetailCategoryBuilder& CategoryBuilder = GetGeneralCategoryBuilder(InDetailLayout);
1260 Объявляет — const bool bIsReadOnly = IsInterfaceMember() || !IsGraphEditable();
1263 Объявляет — auto GenerateCopyPasteActions = [](FDetailWidgetRow& Row, const FString& Value) { FUIAction CopyAction(FExecuteAction::CreateLambda([Value]() { FPlatformApplicationMisc::ClipboardCopy(*Value); })); Row.CopyAction(CopyAction); // Create a dummy paste action // Needed because the custom copy action will only be set // if both the copy and paste actions are bound // Pasting is still available directly via the text box if editable const static FUIAction PasteAction(FExecuteAction::CreateLambda([]() {}), FCanExecuteAction::CreateLambda([]() { return false; })); Row.PasteAction(PasteAction); };
1279 Записывает в NameEditableTextBox значение SNew(SEditableTextBox) .Text(this, &FMetasoundMemberDetailCustomization::GetName) .OnTextChanged(this, &FMetasoundMemberDetailCustomization::OnNameChanged) .OnTextCommitted(this, &FMetasoundMemberDetailCustomization::OnNameCommitted) .IsReadOnly(bIsReadOnly) .SelectAllTextWhenFocused(true) .Font(IDetailLayoutBuilder::GetDetailFont())
1287 Объявляет — static const FText MemberNameToolTipFormat = LOCTEXT("GraphMember_NameDescriptionFormat", "Name used within the MetaSounds editor(s) and transacting systems (ex. Blueprints) if applicable to reference the given {0}.");
1288 Объявляет — FDetailWidgetRow& NameRow = CategoryBuilder.AddCustomRow(LOCTEXT("GraphMember_NameProperty", "Name")) .EditCondition(!bIsReadOnly, nullptr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(GraphMember->GetGraphMemberLabel()) .ToolTipText(FText::Format(MemberNameToolTipFormat, GraphMember->GetGraphMemberLabel())) ] .ValueContent() [ NameEditableTextBox.ToSharedRef() ];
1301 Вызывает GenerateCopyPasteActions(NameRow, GetName().ToString())
1303 Объявляет — static const FText MemberDisplayNameText = LOCTEXT("GraphMember_DisplayNameProperty", "Display Name");
1304 Объявляет — static const FText MemberDisplayNameToolTipFormat = LOCTEXT("GraphMember_DisplayNameDescriptionFormat", "Optional, localized name used within the MetaSounds editor(s) to describe the given {0}.");
1305 Объявляет — const FText MemberDisplayNameTooltipText = FText::Format(MemberDisplayNameToolTipFormat, GraphMember->GetGraphMemberLabel());
1307 Объявляет — TSharedRef<FGraphMemberEditableTextDisplayName> DisplayNameValueText = MakeShared<FGraphMemberEditableTextDisplayName>(GraphMember, MemberDisplayNameTooltipText);
1308 Объявляет — FDetailWidgetRow& DisplayNameRow = CategoryBuilder.AddCustomRow(MemberDisplayNameText) .EditCondition(!bIsReadOnly, nullptr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(MemberDisplayNameText) .ToolTipText(MemberDisplayNameTooltipText) ] .ValueContent() [ SNew(STextPropertyEditableTextBox, DisplayNameValueText) .WrapTextAt(500) .MinDesiredWidth(25.0f) .MaxDesiredHeight(200) ];
1324 Вызывает GenerateCopyPasteActions(DisplayNameRow, DisplayNameValueText->GetText(0).ToString())
1326 Объявляет — static const FText MemberDescriptionText = LOCTEXT("Member_DescriptionPropertyName", "Description");
1327 Объявляет — static const FText MemberDescriptionToolTipFormat = LOCTEXT("Member_DescriptionToolTipFormat", "Description for {0}. For example, used as a tooltip when displayed on another graph's referencing node.");
1328 Объявляет — const FText MemberDescriptionToolTipText = FText::Format(MemberDescriptionToolTipFormat, GraphMember->GetGraphMemberLabel());
1329 Объявляет — TSharedRef<FGraphMemberEditableTextDescription> DescriptionValueText = MakeShared<FGraphMemberEditableTextDescription>(GraphMember, MemberDescriptionToolTipText);
1330 Объявляет — FDetailWidgetRow& DescriptionRow = CategoryBuilder.AddCustomRow(MemberDescriptionText) .IsEnabled(true) .EditCondition(!bIsReadOnly, nullptr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(MemberDescriptionText) .ToolTipText(MemberDescriptionToolTipText) ] .ValueContent() [ SNew(STextPropertyEditableTextBox, DescriptionValueText) .WrapTextAt(500) .MinDesiredWidth(25.0f) .MaxDesiredHeight(200) ];
1347 Вызывает GenerateCopyPasteActions(DescriptionRow, DescriptionValueText->GetText(0).ToString())
1349 Вызывает DataTypeSelector.AddDataTypeSelector(InDetailLayout, MemberCustomizationStyle::DataTypeNameText, GraphMember, !bIsReadOnly)
```

<a id="sym-678484"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1264 · function

```
Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02(FDetailWidgetRow& Row, const FString& Value)
```

Лямбда AST · строки 1264–1277

```
1263 Захват лямбды — []
1265 Объявляет — FUIAction CopyAction(FExecuteAction::CreateLambda([Value]() { FPlatformApplicationMisc::ClipboardCopy(*Value); }));
1269 Вызывает Row.CopyAction(CopyAction)
1275 Объявляет — const static FUIAction PasteAction(FExecuteAction::CreateLambda([]() {}), FCanExecuteAction::CreateLambda([]() { return false; }));
1276 Вызывает Row.PasteAction(PasteAction)
```

<a id="sym-678485"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02::__anon4ef8cdab1e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1266 · function

```
Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02::__anon4ef8cdab1e02()
```

Лямбда AST · строки 1266–1268

```
1265 Захват лямбды — [Value]
1267 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-678486"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02::__anon4ef8cdab1f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1275 · function

```
Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02::__anon4ef8cdab1f02()
```

Комментарий исходника

```
Create a dummy paste action
Needed because the custom copy action will only be set
if both the copy and paste actions are bound
Pasting is still available directly via the text box if editable
```

<a id="sym-678487"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02::__anon4ef8cdab2002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1275 · function

```
Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab1d02::__anon4ef8cdab2002()
```

Комментарий исходника

```
Create a dummy paste action
Needed because the custom copy action will only be set
if both the copy and paste actions are bound
Pasting is still available directly via the text box if editable
```

<a id="sym-678488"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1352 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1352–1360

```
1354 Вызывает CacheMemberData(InDetailLayout)
1355 Если (GraphMember.IsValid())
1357   Вызывает CustomizeGeneralCategory(InDetailLayout)
1358   Вызывает CustomizeDefaultCategory(InDetailLayout)
```

<a id="sym-678489"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1362 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameChanged(const FText & InNewName)
```

AST · строки 1362–1380

```
1364 Объявляет — using namespace Frontend;
1366 Записывает в bIsNameInvalid значение false
1367 Вызывает NameEditableTextBox->SetError(FText::GetEmpty())
1369 Если (!ensure(GraphMember.IsValid()))
1371   Завершает вызов без значения
1374 Объявляет — FText Error;
1375 Если (!GraphMember->CanRename(InNewName, Error))
1377   Записывает в bIsNameInvalid значение true
1378   Вызывает NameEditableTextBox->SetError(Error)
```

<a id="sym-678490"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1382 · function

```
FMetaSoundFrontendDocumentBuilder * Metasound::Editor::FMetasoundMemberDetailCustomization::GetBuilder() const
```

AST · строки 1382–1394

```
1384 Если (UMetasoundEditorGraphMember* MemberPtr = GraphMember.Get())
1386   Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = MemberPtr->GetFrontendBuilderChecked();
1387   Если (DocBuilder.IsValid())
1389     Возвращает &DocBuilder
1393 Возвращает nullptr
```

<a id="sym-678491"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1396 · function

```
FText Metasound::Editor::FMetasoundMemberDetailCustomization::GetName() const
```

AST · строки 1396–1404

```
1398 Если (GraphMember.IsValid())
1400   Возвращает FText::FromName(GraphMember->GetMemberName())
1403 Возвращает FText::GetEmpty()
```

<a id="sym-678492"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::IsGraphEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1406 · function

```
bool Metasound::Editor::FMetasoundMemberDetailCustomization::IsGraphEditable() const
```

AST · строки 1406–1417

```
1408 Если (GraphMember.IsValid())
1410   Если (const UMetasoundEditorGraph* OwningGraph = GraphMember->GetOwningGraph())
1412     Возвращает OwningGraph->IsEditable()
1416 Возвращает false
```

<a id="sym-678493"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1419 · function

```
FText Metasound::Editor::FMetasoundMemberDetailCustomization::GetDisplayName() const
```

AST · строки 1419–1429

```
1421 Объявляет — using namespace Frontend;
1423 Если (GraphMember.IsValid())
1425   Возвращает GraphMember->GetDisplayName()
1428 Возвращает FText::GetEmpty()
```

<a id="sym-678494"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::OnTooltipCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1431 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::OnTooltipCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 1431–1440

```
1433 Объявляет — using namespace Frontend;
1435 Если (GraphMember.IsValid())
1437   Объявляет — constexpr bool bPostTransaction = true;
1438   Вызывает GraphMember->SetDescription(InNewText, bPostTransaction)
```

<a id="sym-678495"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1442 · function

```
FText Metasound::Editor::FMetasoundMemberDetailCustomization::GetTooltip() const
```

AST · строки 1442–1450

```
1444 Если (GraphMember.IsValid())
1446   Возвращает GraphMember->GetDescription()
1449 Возвращает FText::GetEmpty()
```

<a id="sym-678496"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::GetConstTemplateMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1452 · function

```
const Frontend::FTemplateVertexMetadata * Metasound::Editor::FMetasoundVertexDetailCustomization::GetConstTemplateMetadata() const
```

AST · строки 1452–1465

```
1454 Объявляет — using namespace Frontend;
1456 Если (UMetasoundEditorGraphMember* MemberPtr = GraphMember.Get())
1458   Если (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetBuilder())
1460     Возвращает DocBuilder->FindConstVertexMetadata<FTemplateVertexMetadata>(MemberPtr->GetMemberID())
1464 Возвращает nullptr
```

<a id="sym-678497"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::GetTemplateMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1467 · function

```
Frontend::FTemplateVertexMetadata * Metasound::Editor::FMetasoundVertexDetailCustomization::GetTemplateMetadata() const
```

AST · строки 1467–1480

```
1469 Объявляет — using namespace Frontend;
1471 Если (UMetasoundEditorGraphMember* MemberPtr = GraphMember.Get())
1473   Если (const FMetaSoundFrontendDocumentBuilder* DocBuilder = GetBuilder())
1475     Возвращает DocBuilder->FindVertexMetadata<FTemplateVertexMetadata>(MemberPtr->GetMemberID())
1479 Возвращает nullptr
```

<a id="sym-678498"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1482 · function

```
EVisibility Metasound::Editor::FMetasoundVertexDetailCustomization::GetDefaultVisibility() const
```

AST · строки 1482–1501

```
1484 Объявляет — using namespace Frontend;
1486 Если (GraphMember.IsValid())
1488   Объявляет — bool bIsInputConnected = false;
1489   Объявляет — FConstNodeHandle NodeHandle = CastChecked<UMetasoundEditorGraphVertex>(GraphMember)->GetConstNodeHandle();
1490   Если (NodeHandle->IsValid())
1492     Вызывает NodeHandle->IterateConstInputs([&bIsInputConnected](FConstInputHandle InputHandle) { bIsInputConnected |= InputHandle->IsConnectionUserModifiable() && InputHandle->IsConnected(); })
1497   Возвращает bIsInputConnected ? EVisibility::Collapsed : EVisibility::Visible
1500 Возвращает EVisibility::Collapsed
```

<a id="sym-678499"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::GetDefaultVisibility::__anon4ef8cdab2102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1493 · function

```
Metasound::Editor::FMetasoundVertexDetailCustomization::GetDefaultVisibility::__anon4ef8cdab2102(FConstInputHandle InputHandle)
```

Лямбда AST · строки 1493–1495

```
1492 Захват лямбды — [&bIsInputConnected]
1494 Обновляет bIsInputConnected операцией |= с InputHandle->IsConnectionUserModifiable() && InputHandle->IsConnected()
```

<a id="sym-678500"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1503 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

AST · строки 1503–1525

```
1505 Объявляет — using namespace Frontend;
1507 Если (!bIsNameInvalid && GraphMember.IsValid())
1509   Если (GraphMember->GetMemberName() == InNewName.ToString())
1511     Завершает вызов без значения
1514   Объявляет — const FText SetMemberNameTransactionLabelFormat = LOCTEXT("Commit_RenameGraphVertexMemberNameFormat", "Set MetaSound {0} Namespace and Name from '{1}' to '{2}' (DisplayName cleared)");
1515   Объявляет — const FText TransactionLabel = FText::Format(SetMemberNameTransactionLabelFormat, GraphMember->GetGraphMemberLabel(), FText::FromName(GraphMember->GetMemberName()), InNewName);
1516   Объявляет — const FScopedTransaction Transaction(TransactionLabel);
1518   Объявляет — constexpr bool bPostTransaction = false;
1519   Вызывает GraphMember->SetDisplayName(FText::GetEmpty(), bPostTransaction)
1520   Вызывает GraphMember->SetMemberName(*InNewName.ToString(), bPostTransaction)
1523 Вызывает NameEditableTextBox->SetError(FText::GetEmpty())
1524 Записывает в bIsNameInvalid значение false
```

<a id="sym-678501"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1527 · function

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1527–1562

```
1529 Операция — InDetailLayout.EditCategory("General").AddCustomRow(MemberCustomizationPrivate::ConstructorPinText) .IsEnabled(IsGraphEditable() && !IsInterfaceMember()) .NameContent() [ SNew(STextBlock) .Text(MemberCustomizationPrivate::ConstructorPinText) .ToolTipText(MemberCustomizationPrivate::ConstructorPinTooltip) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] .ValueContent() [ SAssignNew(ConstructorPinCheckbox, SCheckBox) .IsChecked_Lambda([this]() { if (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get())) { return OnGetConstructorPinCheckboxState(Vertex); } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InNewState) { if (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get())) { OnConstructorPinStateChanged(Vertex, InNewState); } }) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-678502"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow::__anon4ef8cdab2202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1542 · function

```
Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow::__anon4ef8cdab2202()
```

Лямбда AST · строки 1542–1549

```
1541 Захват лямбды — [this]
1543 Если (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get()))
1545   Возвращает OnGetConstructorPinCheckboxState(Vertex)
1548 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-678503"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow::__anon4ef8cdab2302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1551 · function

```
Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow::__anon4ef8cdab2302(ECheckBoxState InNewState)
```

Лямбда AST · строки 1551–1556

```
1550 Захват лямбды — [this]
1552 Если (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get()))
1554   Вызывает OnConstructorPinStateChanged(Vertex, InNewState)
```

<a id="sym-678504"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1565 · function

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1565–1601

```
1568 Операция — InDetailLayout.EditCategory("General").AddCustomRow(MemberCustomizationPrivate::AdvancedPinText) .IsEnabled(IsGraphEditable() && !IsInterfaceMember()) .NameContent() [ SNew(STextBlock) .Text(MemberCustomizationPrivate::AdvancedPinText) .ToolTipText(MemberCustomizationPrivate::AdvancedPinTooltip) .Font(IDetailLayoutBuilder::GetDetailFontBold()) ] .ValueContent() [ SAssignNew(AdvancedPinCheckbox, SCheckBox) .IsChecked_Lambda([this]() { if (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get())) { return OnGetAdvancedPinCheckboxState(Vertex); } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InNewState) { if (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get())) { OnAdvancedPinStateChanged(Vertex, InNewState); } }) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-678505"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow::__anon4ef8cdab2402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1581 · function

```
Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow::__anon4ef8cdab2402()
```

Лямбда AST · строки 1581–1588

```
1580 Захват лямбды — [this]
1582 Если (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get()))
1584   Возвращает OnGetAdvancedPinCheckboxState(Vertex)
1587 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-678506"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow::__anon4ef8cdab2502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1590 · function

```
Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow::__anon4ef8cdab2502(ECheckBoxState InNewState)
```

Лямбда AST · строки 1590–1595

```
1589 Захват лямбды — [this]
1591 Если (UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get()))
1593   Вызывает OnAdvancedPinStateChanged(Vertex, InNewState)
```

<a id="sym-678507"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1604 · function

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1604–1682

```
1606 Вызывает FMetasoundMemberDetailCustomization::CustomizeGeneralCategory(InDetailLayout)
1607 Объявляет — UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get());
1608 Если (!ensure(Vertex))
1610   Завершает вызов без значения
1614 Объявляет — Frontend::FDataTypeRegistryInfo DataTypeInfo;
1615 Вызывает Frontend::IDataTypeRegistry::Get().GetDataTypeInfo(Vertex->GetDataType(), DataTypeInfo)
1616 Если (DataTypeInfo.bIsConstructorType)
1618   Вызывает AddConstructorPinRow(InDetailLayout)
1621 Вызывает AddAdvancedPinRow(InDetailLayout)
1624 Объявляет — IDetailCategoryBuilder& CategoryBuilder = FMetasoundMemberDetailCustomization::GetGeneralCategoryBuilder(InDetailLayout);
1625 Объявляет — TWeakObjectPtr<UMetasoundEditorGraphVertex> VertexPtr = Vertex;
1626 Объявляет — static const FText SortOrderText = LOCTEXT("Vertex_SortOrderPropertyName", "Sort Order");
1627 Объявляет — static const FText SortOrderToolTipFormat = LOCTEXT("Vertex_SortOrderToolTipFormat", "Sort Order for {0}. Used to organize pins in node view. The higher the number, the lower in the list.");
1628 Объявляет — const FText SortOrderToolTipText = FText::Format(SortOrderToolTipFormat, GraphMember->GetGraphMemberLabel());
1629 Операция — CategoryBuilder.AddCustomRow(SortOrderText) .EditCondition(IsGraphEditable(), nullptr) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .Text(SortOrderText) .ToolTipText(SortOrderToolTipText) ] .ValueContent() [ SNew(SNumericEntryBox<int32>) .Value_Lambda([VertexPtr]() { if (VertexPtr.IsValid()) { return VertexPtr->GetSortOrderIndex(); } return 0; }) .AllowSpin(false) .UndeterminedString(LOCTEXT("Vertex_SortOrder_MultipleValues", "Multiple")) .OnValueCommitted_Lambda([VertexPtr](int32 NewValue, ETextCommit::Type CommitInfo) { if (!VertexPtr.IsValid()) { return; } const FText TransactionTitle = FText::Format(LOCTEXT("SetVertexSortOrderFormat", "Set MetaSound Graph {0} '{1}' SortOrder to {2}"), VertexPtr->GetGraphMemberLabel(), VertexPtr->GetDisplayName(), FText::AsNumber(NewValue)); FScopedTransaction Transaction(TransactionTitle); UObject* MetaSoundObject = VertexPtr->GetOutermostObject(); FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject); check(MetaSoundAsset); MetaSoundObject->Modify(); MetaSoundAsset->GetGraphChecked().Modify(); VertexPtr->Modify(); VertexPtr->SetSortOrderIndex(NewValue); { Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions(); RegOptions.bForceViewSynchronization = true; FGraphBuilder::RegisterGraphWithFrontend(*MetaSoundObject, MoveTemp(RegOptions)); } }) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-678508"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab2602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1642 · function

```
Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab2602()
```

Лямбда AST · строки 1642–1648

```
1641 Захват лямбды — [VertexPtr]
1643 Если (VertexPtr.IsValid())
1645   Возвращает VertexPtr->GetSortOrderIndex()
1647 Возвращает 0
```

<a id="sym-678509"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab2702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1652 · function

```
Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory::__anon4ef8cdab2702(int32 NewValue, ETextCommit::Type CommitInfo)
```

Лямбда AST · строки 1652–1679

```
1651 Захват лямбды — [VertexPtr]
1653 Если (!VertexPtr.IsValid())
1655   Завершает вызов без значения
1658 Объявляет — const FText TransactionTitle = FText::Format(LOCTEXT("SetVertexSortOrderFormat", "Set MetaSound Graph {0} '{1}' SortOrder to {2}"), VertexPtr->GetGraphMemberLabel(), VertexPtr->GetDisplayName(), FText::AsNumber(NewValue));
1662 Объявляет — FScopedTransaction Transaction(TransactionTitle);
1664 Объявляет — UObject* MetaSoundObject = VertexPtr->GetOutermostObject();
1665 Объявляет — FMetasoundAssetBase* MetaSoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(MetaSoundObject);
1666 Вызывает check(MetaSoundAsset)
1668 Вызывает MetaSoundObject->Modify()
1669 Вызывает MetaSoundAsset->GetGraphChecked().Modify()
1670 Вызывает VertexPtr->Modify()
1672 Вызывает VertexPtr->SetSortOrderIndex(NewValue)
1675 Объявляет — Frontend::FMetaSoundAssetRegistrationOptions RegOptions = FGraphBuilder::GetDefaultRegistrationOptions();
1676 Записывает в RegOptions.bForceViewSynchronization значение true
1677 Вызывает FGraphBuilder::RegisterGraphWithFrontend(*MetaSoundObject, MoveTemp(RegOptions))
```

<a id="sym-678510"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1684 · function

```
bool Metasound::Editor::FMetasoundVertexDetailCustomization::IsInterfaceMember() const
```

AST · строки 1684–1692

```
1686 Если (GraphMember.IsValid())
1688   Возвращает CastChecked<UMetasoundEditorGraphVertex>(GraphMember)->IsInterfaceMember()
1691 Возвращает false
```

<a id="sym-678511"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetConstructorPinCheckboxState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1694 · function

```
ECheckBoxState Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetConstructorPinCheckboxState(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphVertex) const
```

AST · строки 1694–1702

```
1696 Если (InGraphVertex.IsValid())
1698   Возвращает InGraphVertex->GetVertexAccessType() == EMetasoundFrontendVertexAccessType::Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1701 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-678512"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetAdvancedPinCheckboxState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1705 · function

```
ECheckBoxState Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetAdvancedPinCheckboxState(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphVertex) const
```

AST · строки 1705–1714

```
1707 Если (InGraphVertex.IsValid())
1709   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = InGraphVertex->GetFrontendBuilderChecked();
1710   Возвращает DocumentBuilder.GetIsAdvancedDisplay(InGraphVertex->GetMemberName(), InGraphVertex->GetClassType()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1713 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-678513"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnConstructorPinStateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1717 · function

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::OnConstructorPinStateChanged(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphVertex,ECheckBoxState InNewState)
```

AST · строки 1717–1740

```
1719 Если (InGraphVertex.IsValid() && ConstructorPinCheckbox.IsValid())
1721   Объявляет — EMetasoundFrontendVertexAccessType NewAccessType = InNewState == ECheckBoxState::Checked ? EMetasoundFrontendVertexAccessType::Value : EMetasoundFrontendVertexAccessType::Reference;
1724   Если (InGraphVertex->GetVertexAccessType() == NewAccessType)
1726     Завершает вызов без значения
1730   Вызывает check(GEditor)
1731   Вызывает GEditor->ResetPreviewAudioComponent()
1733   Вызывает InGraphVertex->SetVertexAccessType(NewAccessType)
1735   Если (FMetasoundAssetBase* MetasoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(GraphMember->GetOutermostObject()))
1737     Вызывает MetasoundAsset->GetModifyContext().AddMemberIDsModified({ GraphMember->GetMemberID() })
```

<a id="sym-678514"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnAdvancedPinStateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1743 · function

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::OnAdvancedPinStateChanged(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphVertex,ECheckBoxState InNewState)
```

AST · строки 1743–1755

```
1745 Если (InGraphVertex.IsValid() && AdvancedPinCheckbox.IsValid())
1747   Объявляет — const bool Checked = InNewState == ECheckBoxState::Checked;
1748   Вызывает InGraphVertex->SetIsAdvancedDisplay(Checked)
1750   Если (FMetasoundAssetBase* MetasoundAsset = Metasound::IMetasoundUObjectRegistry::Get().GetObjectAsAssetBase(GraphMember->GetOutermostObject()))
1752     Вызывает MetasoundAsset->GetModifyContext().AddMemberIDsModified({ GraphMember->GetMemberID() })
```

<a id="sym-678515"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::ConfigureLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1757 · function

```
void Metasound::Editor::FMetasoundInputDetailCustomization::ConfigureLiteralCustomization(FMetasoundDefaultLiteralCustomizationBase & InLiteralCustomization)
```

AST · строки 1757–1834

```
1759 Объявляет — UMetasoundEditorGraphInput* InputMember = Cast<UMetasoundEditorGraphInput>(GraphMember.Get());
1760 Если (!InputMember)
1762   Завершает вызов без значения
1765 Объявляет — TWeakObjectPtr<UMetasoundEditorGraphInput> EditorGraphInput(InputMember);
1766 Вызывает InLiteralCustomization.SetResetOverride(FResetToDefaultOverride::Create( FResetToDefaultHandler::CreateLambda([EditorGraphInput](TSharedPtr<IPropertyHandle> PropertyHandle) { using namespace Frontend; if (!EditorGraphInput.IsValid()) { return; } // Navigate from value property to parent element to get Page ID FGuid PageID = DefaultPageID; if (PropertyHandle) { if (TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle()) { if (TSharedPtr<IPropertyHandle> PageIDHandle = ParentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorMemberPageDefault, PageID))) { PageID = LiteralCustomization::GetGuidPropertyValue(PageIDHandle); } } } UMetasoundEditorGraphMemberDefaultLiteral* Literal = EditorGraphInput->GetLiteral(); if (ensure(Literal)) { FMetaSoundFrontendDocumentBuilder& Builder = EditorGraphInput->GetFrontendBuilderChecked(); UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>(); const FName InputName = EditorGraphInput->GetMemberName(); // If preset, reset to the inherited parent default (but keep it as an override rather than removing the paged value) // rather than resetting to the type's default (ex. 0 for floats) const FMetasoundFrontendLiteral* InheritedLiteral = nullptr; if (const FMetaSoundFrontendPresetTemplate* PresetTemplate = Builder.GetConstTemplateAs<FMetaSoundFrontendPresetTemplate>()) { if (PresetTemplate->Parent.GetObject()) { const FMetaSoundFrontendDocumentBuilder& ParentBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(PresetTemplate->Parent); if (const FMetasoundFrontendClassInput* ParentInput = ParentBuilder.FindGraphInput(InputName)) { InheritedLiteral = ParentInput->FindConstDefault(PageID); if (!InheritedLiteral) { InheritedLiteral = ParentInput->FindConstDefault(DefaultPageID); } } } } MetaSound.Modify(); Literal->Modify(); if (InheritedLiteral) { Literal->SetFromLiteral(*InheritedLiteral, PageID); } else { Literal->InitDefault(PageID); } constexpr bool bPostTransaction = false; EditorGraphInput->UpdateFrontendDefaultLiteral(bPostTransaction, &PageID); FGraphBuilder::RegisterGraphWithFrontend(MetaSound); } }) ))
```

<a id="sym-678516"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::ConfigureLiteralCustomization::__anon4ef8cdab2802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1768 · function

```
Metasound::Editor::FMetasoundInputDetailCustomization::ConfigureLiteralCustomization::__anon4ef8cdab2802(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 1768–1832

```
1767 Захват лямбды — [EditorGraphInput]
1769 Объявляет — using namespace Frontend;
1771 Если (!EditorGraphInput.IsValid())
1773   Завершает вызов без значения
1777 Объявляет — FGuid PageID = DefaultPageID;
1778 Если (PropertyHandle)
1780   Если (TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle())
1782     Если (TSharedPtr<IPropertyHandle> PageIDHandle = ParentHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FMetasoundEditorMemberPageDefault, PageID)))
1784       Записывает в PageID значение LiteralCustomization::GetGuidPropertyValue(PageIDHandle)
1789 Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* Literal = EditorGraphInput->GetLiteral();
1790 Если (ensure(Literal))
1792   Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = EditorGraphInput->GetFrontendBuilderChecked();
1793   Объявляет — UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>();
1794   Объявляет — const FName InputName = EditorGraphInput->GetMemberName();
1798   Объявляет — const FMetasoundFrontendLiteral* InheritedLiteral = nullptr;
1799   Если (const FMetaSoundFrontendPresetTemplate* PresetTemplate = Builder.GetConstTemplateAs<FMetaSoundFrontendPresetTemplate>())
1801     Если (PresetTemplate->Parent.GetObject())
1803       Объявляет — const FMetaSoundFrontendDocumentBuilder& ParentBuilder = IDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(PresetTemplate->Parent);
1805       Если (const FMetasoundFrontendClassInput* ParentInput = ParentBuilder.FindGraphInput(InputName))
1807         Записывает в InheritedLiteral значение ParentInput->FindConstDefault(PageID)
1808         Если (!InheritedLiteral)
1810           Записывает в InheritedLiteral значение ParentInput->FindConstDefault(DefaultPageID)
1816   Вызывает MetaSound.Modify()
1817   Вызывает Literal->Modify()
1819   Если (InheritedLiteral)
1821     Вызывает Literal->SetFromLiteral(*InheritedLiteral, PageID)
1823   Иначе
1825     Вызывает Literal->InitDefault(PageID)
1828   Объявляет — constexpr bool bPostTransaction = false;
1829   Вызывает EditorGraphInput->UpdateFrontendDefaultLiteral(bPostTransaction, &PageID)
1830   Вызывает FGraphBuilder::RegisterGraphWithFrontend(MetaSound)
```

<a id="sym-678517"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1835 · function

```
void Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

AST · строки 1835–1958

```
1837 Объявляет — using namespace Frontend;
1839 Вызывает CacheMemberData(InDetailLayout)
1840 Если (!GraphMember.IsValid())
1842   Завершает вызов без значения
1845 Вызывает CustomizeGeneralCategory(InDetailLayout)
1847 Объявляет — UMetasoundEditorGraphMemberDefaultLiteral* MemberDefaultLiteral = GraphMember->GetLiteral();
1848 Если (!MemberDefaultLiteral)
1850   Завершает вызов без значения
1853 Объявляет — FMetaSoundFrontendDocumentBuilder* DocBuilder = GetBuilder();
1854 Если (!DocBuilder)
1856   Завершает вызов без значения
1859 Объявляет — TStructView<FMetaSoundFrontendDocumentTemplate> TemplateStruct = DocBuilder->GetDocumentTemplate();
1860 Если (FDocumentVertexTemplate* Template = TemplateStruct.GetPtr<FDocumentVertexTemplate>())
1862   Объявляет — const FGuid& MemberID = GraphMember->GetMemberID();
1863   Если (FTemplateVertexMetadata* Metadata = Template->FindVertexMetadata(MemberID))
1865     Объявляет — const UScriptStruct* StructClass = Template->GetVertexMetadataStruct(MemberID);
1866     Если (const TSharedPtr<FStructOnScope> DataView = MakeShared<FStructOnScope>(StructClass, reinterpret_cast<uint8*>(Metadata)))
1868       Объявляет — TArray<TSharedPtr<IPropertyHandle>> StructPropHandles = GetDefaultCategoryBuilder(InDetailLayout).AddAllExternalStructureProperties(DataView.ToSharedRef());
1870       Объявляет — const auto OnTemplatePreChange = TDelegate<void()>::CreateSPLambda(AsShared(), [this]() { if (GEditor && GraphMember.IsValid()) { if (UMetasoundEditorGraphMemberDefaultLiteral* MemberDefaultLiteral = GraphMember->GetLiteral()) { GEditor->BeginTransaction(LOCTEXT("GraphMemberDocTemplate_Transact", "Set GraphMember Template Vertex Metadata")); GraphMember->GetOutermost()->Modify(); GraphMember->GetOutermostObject()->Modify(); GraphMember->Modify(); MemberDefaultLiteral->Modify(); } } });
1885       Объявляет — const auto OnTemplatePropChanged = TDelegate<void(const FPropertyChangedEvent&)>::CreateSPLambda(AsShared(), [this](const FPropertyChangedEvent& InEvent) { if (FTemplateVertexMetadata* ThisMetadata = GetTemplateMetadata()) { if (FMetaSoundFrontendDocumentBuilder* DocBuilder = GetBuilder()) { if (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(GraphMember.Get())) { if (const FMetasoundFrontendClassVertex* InputVertex = Input->GetFrontendClassVertex()) { ThisMetadata->OnPropertyChanged(InEvent, *DocBuilder, *InputVertex); } if (UMetasoundEditorGraphMemberDefaultLiteral* Literal = Input->GetLiteral()) { Literal->ForceRefresh(); } if (UObject* Metasound = Input->GetOutermostObject()) { FGraphBuilder::RegisterGraphWithFrontend(*Metasound); } } if (GEditor) { GEditor->EndTransaction(); } } } });
1917       Перебор — for (TSharedPtr<IPropertyHandle> StructPropHandle : StructPropHandles)
1920         Вызывает StructPropHandle->SetOnPropertyValuePreChange(OnTemplatePreChange)
1921         Вызывает StructPropHandle->SetOnPropertyValueChangedWithData(OnTemplatePropChanged)
1927 Записывает в Enabled значение TAttribute<bool>::CreateSPLambda(AsShared(), [this] { using namespace Frontend; if (const FTemplateVertexMetadata* VertexMetadata = GetConstTemplateMetadata()) { return VertexMetadata->IsDefaultEditable(); } if (GraphMember.IsValid()) { if (UMetasoundEditorGraphMemberDefaultLiteral* MemberDefaultLiteral = GraphMember->GetLiteral()) { // Make default value uneditable while playing for constructor inputs const UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(MemberDefaultLiteral->FindMember()); if (Input) { if (Input->GetVertexAccessType() == EMetasoundFrontendVertexAccessType::Value) { UObject* MetaSoundObject = Input->GetOutermostObject(); if (TSharedPtr<FEditor> MetaSoundEditor = FGraphBuilder::GetEditorForMetasound(*MetaSoundObject)) { return !MetaSoundEditor->IsPlaying(); } } } } } return true; })
1957 Вызывает CustomizeDefaultCategory(InDetailLayout)
```

<a id="sym-678518"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails::__anon4ef8cdab2902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1871 · function

```
Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails::__anon4ef8cdab2902()
```

Лямбда AST · строки 1871–1883

```
1870 Захват лямбды — [this]
1872 Если (GEditor && GraphMember.IsValid())
1874   Если (UMetasoundEditorGraphMemberDefaultLiteral* MemberDefaultLiteral = GraphMember->GetLiteral())
1876     Вызывает GEditor->BeginTransaction(LOCTEXT("GraphMemberDocTemplate_Transact", "Set GraphMember Template Vertex Metadata"))
1877     Вызывает GraphMember->GetOutermost()->Modify()
1878     Вызывает GraphMember->GetOutermostObject()->Modify()
1879     Вызывает GraphMember->Modify()
1880     Вызывает MemberDefaultLiteral->Modify()
```

<a id="sym-678519"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails::__anon4ef8cdab2a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1886 · function

```
Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails::__anon4ef8cdab2a02(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 1886–1915

```
1885 Захват лямбды — [this]
1887 Если (FTemplateVertexMetadata* ThisMetadata = GetTemplateMetadata())
1889   Если (FMetaSoundFrontendDocumentBuilder* DocBuilder = GetBuilder())
1891     Если (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(GraphMember.Get()))
1893       Если (const FMetasoundFrontendClassVertex* InputVertex = Input->GetFrontendClassVertex())
1895         Вызывает ThisMetadata->OnPropertyChanged(InEvent, *DocBuilder, *InputVertex)
1898       Если (UMetasoundEditorGraphMemberDefaultLiteral* Literal = Input->GetLiteral())
1900         Вызывает Literal->ForceRefresh()
1903       Если (UObject* Metasound = Input->GetOutermostObject())
1905         Вызывает FGraphBuilder::RegisterGraphWithFrontend(*Metasound)
1909     Если (GEditor)
1911       Вызывает GEditor->EndTransaction()
```

<a id="sym-678520"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails::__anon4ef8cdab2b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1928 · function

```
Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails::__anon4ef8cdab2b02
```

Лямбда AST · строки 1928–1955

```
1927 Захват лямбды — [this]
1929 Объявляет — using namespace Frontend;
1930 Если (const FTemplateVertexMetadata* VertexMetadata = GetConstTemplateMetadata())
1932   Возвращает VertexMetadata->IsDefaultEditable()
1935 Если (GraphMember.IsValid())
1937   Если (UMetasoundEditorGraphMemberDefaultLiteral* MemberDefaultLiteral = GraphMember->GetLiteral())
1940     Объявляет — const UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(MemberDefaultLiteral->FindMember());
1941     Если (Input)
1943       Если (Input->GetVertexAccessType() == EMetasoundFrontendVertexAccessType::Value)
1945         Объявляет — UObject* MetaSoundObject = Input->GetOutermostObject();
1946         Если (TSharedPtr<FEditor> MetaSoundEditor = FGraphBuilder::GetEditorForMetasound(*MetaSoundObject))
1948           Возвращает !MetaSoundEditor->IsPlaying()
1954 Возвращает true
```

<a id="sym-678521"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::GetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1960 · function

```
TAttribute<bool> Metasound::Editor::FMetasoundInputDetailCustomization::GetEnabled() const
```

AST · строки 1960–1963

```
1962 Возвращает Enabled
```

<a id="sym-678522"></a>

## Metasound::Editor::FMetasoundVariableDetailCustomization::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1965 · function

```
EVisibility Metasound::Editor::FMetasoundVariableDetailCustomization::GetDefaultVisibility() const
```

AST · строки 1965–1985

```
1967 Объявляет — using namespace Frontend;
1969 Если (GraphMember.IsValid())
1971   Объявляет — bool bIsInputConnected = false;
1972   Объявляет — const UMetasoundEditorGraphVariable* Variable = CastChecked<UMetasoundEditorGraphVariable>(GraphMember);
1973   Объявляет — FConstNodeHandle NodeHandle = Variable->GetConstVariableHandle()->FindMutatorNode();
1974   Если (NodeHandle->IsValid())
1976     Вызывает NodeHandle->IterateConstInputs([&bIsInputConnected](FConstInputHandle InputHandle) { bIsInputConnected |= InputHandle->IsConnectionUserModifiable() && InputHandle->IsConnected(); })
1981   Возвращает bIsInputConnected ? EVisibility::Collapsed : EVisibility::Visible
1984 Возвращает EVisibility::Collapsed
```

<a id="sym-678523"></a>

## Metasound::Editor::FMetasoundVariableDetailCustomization::GetDefaultVisibility::__anon4ef8cdab2c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1977 · function

```
Metasound::Editor::FMetasoundVariableDetailCustomization::GetDefaultVisibility::__anon4ef8cdab2c02(FConstInputHandle InputHandle)
```

Лямбда AST · строки 1977–1979

```
1976 Захват лямбды — [&bIsInputConnected]
1978 Обновляет bIsInputConnected операцией |= с InputHandle->IsConnectionUserModifiable() && InputHandle->IsConnected()
```

<a id="sym-678524"></a>

## Metasound::Editor::FMetaSoundNodeExtensionHandler::IsPropertyExtendable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1987 · function

```
bool Metasound::Editor::FMetaSoundNodeExtensionHandler::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

AST · строки 1987–1990

```
1989 Возвращает InObjectClass == UMetasoundEditorGraphMemberDefaultObjectArray::StaticClass()
```

<a id="sym-678525"></a>

## Metasound::Editor::FMetaSoundNodeExtensionHandler::ExtendWidgetRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.cpp, строка 1992 · function

```
void Metasound::Editor::FMetaSoundNodeExtensionHandler::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

Передаёт управление MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions с аргументами InWidgetRow, PropertyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1992–1995

```
1994 Вызывает MemberCustomizationPrivate::CreateDefaultValueObjectCopyPasteActions(InWidgetRow, PropertyHandle)
```

<a id="sym-678526"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::FGraphMemberEditableTextBase

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 53 · function

```
Metasound::Editor::FGraphMemberEditableTextBase::FGraphMemberEditableTextBase(TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember,const FText & InToolTip)
```

AST · строки 53–57

```
54 Инициализирует — : GraphMember(InGraphMember) , ToolTip(InToolTip)
56 Пустое тело функции.
```

<a id="sym-678527"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::~FGraphMemberEditableTextBase

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 59 · prototype

```
Metasound::Editor::FGraphMemberEditableTextBase::~FGraphMemberEditableTextBase()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678528"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::IsMultiLineText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 61 · function

```
bool Metasound::Editor::FGraphMemberEditableTextBase::IsMultiLineText() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–61

```
61 Возвращает true
```

<a id="sym-678529"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::IsPassword

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 62 · function

```
bool Metasound::Editor::FGraphMemberEditableTextBase::IsPassword() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-678530"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::IsReadOnly

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 63 · function

```
bool Metasound::Editor::FGraphMemberEditableTextBase::IsReadOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-678531"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::GetNumTexts

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 64 · function

```
int32 Metasound::Editor::FGraphMemberEditableTextBase::GetNumTexts() const
```

AST · строки 64–64

```
64 Возвращает 1
```

<a id="sym-678532"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::IsValidText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 65 · function

```
bool Metasound::Editor::FGraphMemberEditableTextBase::IsValidText(const FText & InText,FText & OutErrorMsg) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-678533"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::GetToolTipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 67 · function

```
FText Metasound::Editor::FGraphMemberEditableTextBase::GetToolTipText() const
```

AST · строки 67–70

```
69 Возвращает ToolTip
```

<a id="sym-678534"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::IsDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 72 · function

```
bool Metasound::Editor::FGraphMemberEditableTextBase::IsDefaultValue() const
```

AST · строки 72–75

```
74 Возвращает GetText(0).EqualTo(FText::GetEmpty())
```

<a id="sym-678535"></a>

## Metasound::Editor::FGraphMemberEditableTextBase::GetStableTextId

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 78 · function

```
void Metasound::Editor::FGraphMemberEditableTextBase::GetStableTextId(const int32 InIndex,const ETextPropertyEditAction InEditAction,const FString & InTextSource,const FString & InProposedNamespace,const FString & InProposedKey,FString & OutStableNamespace,FString & OutStableKey) const
```

AST · строки 78–82

```
80 Вызывает check(InIndex == 0)
81 Вызывает StaticStableTextId(GraphMember->GetPackage(), InEditAction, InTextSource, InProposedNamespace, InProposedKey, OutStableNamespace, OutStableKey)
```

<a id="sym-678536"></a>

## Metasound::Editor::FGraphMemberEditableTextDescription::FGraphMemberEditableTextDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 90 · function

```
Metasound::Editor::FGraphMemberEditableTextDescription::FGraphMemberEditableTextDescription(TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember,const FText & InToolTip)
```

AST · строки 90–93

```
91 Инициализирует — : FGraphMemberEditableTextBase(InGraphMember, InToolTip)
92 Пустое тело функции.
```

<a id="sym-678537"></a>

## Metasound::Editor::FGraphMemberEditableTextDescription::~FGraphMemberEditableTextDescription

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 95 · prototype

```
Metasound::Editor::FGraphMemberEditableTextDescription::~FGraphMemberEditableTextDescription()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678538"></a>

## Metasound::Editor::FGraphMemberEditableTextDescription::GetText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 97 · function

```
FText Metasound::Editor::FGraphMemberEditableTextDescription::GetText(const int32 InIndex) const
```

AST · строки 97–107

```
99 Вызывает check(InIndex == 0)
101 Если (GraphMember.IsValid())
103   Возвращает GraphMember->GetDescription()
106 Возвращает FText::GetEmpty()
```

<a id="sym-678539"></a>

## Metasound::Editor::FGraphMemberEditableTextDescription::SetText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 109 · function

```
void Metasound::Editor::FGraphMemberEditableTextDescription::SetText(const int32 InIndex,const FText & InText)
```

AST · строки 109–117

```
111 Вызывает check(InIndex == 0)
113 Если (GraphMember.IsValid())
115   Вызывает GraphMember->SetDescription(InText, true)
```

<a id="sym-678540"></a>

## Metasound::Editor::FGraphMemberEditableTextDisplayName::FGraphMemberEditableTextDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 123 · function

```
Metasound::Editor::FGraphMemberEditableTextDisplayName::FGraphMemberEditableTextDisplayName(TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember,const FText & InToolTip)
```

AST · строки 123–126

```
124 Инициализирует — : FGraphMemberEditableTextBase(InGraphMember, InToolTip)
125 Пустое тело функции.
```

<a id="sym-678541"></a>

## Metasound::Editor::FGraphMemberEditableTextDisplayName::~FGraphMemberEditableTextDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 128 · prototype

```
Metasound::Editor::FGraphMemberEditableTextDisplayName::~FGraphMemberEditableTextDisplayName()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678542"></a>

## Metasound::Editor::FGraphMemberEditableTextDisplayName::GetText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 130 · function

```
FText Metasound::Editor::FGraphMemberEditableTextDisplayName::GetText(const int32 InIndex) const
```

AST · строки 130–150

```
132 Вызывает check(InIndex == 0)
134 Если (GraphMember.IsValid())
136   Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(GraphMember.Get()))
138     Возвращает Vertex->GetConstNodeHandle()->GetDisplayName()
141   Если (const UMetasoundEditorGraphVariable* Variable = Cast<UMetasoundEditorGraphVariable>(GraphMember.Get()))
143     Возвращает Variable->GetConstVariableHandle()->GetDisplayName()
146   Возвращает GraphMember->GetDisplayName()
149 Возвращает FText::GetEmpty()
```

<a id="sym-678543"></a>

## Metasound::Editor::FGraphMemberEditableTextDisplayName::SetText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 152 · function

```
void Metasound::Editor::FGraphMemberEditableTextDisplayName::SetText(const int32 InIndex,const FText & InText)
```

AST · строки 152–163

```
154 Вызывает check(InIndex == 0)
156 Если (GraphMember.IsValid())
161   Вызывает GraphMember->SetDisplayName(FText::FromString(InText.ToString().Left(NAME_SIZE - 1)), true)
```

<a id="sym-678544"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomization::FMetasoundFloatLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 186 · function

```
Metasound::Editor::FMetasoundFloatLiteralCustomization::FMetasoundFloatLiteralCustomization(IDetailCategoryBuilder & InDefaultCategoryBuilder)
```

AST · строки 186–189

```
187 Инициализирует — : FMetasoundDefaultLiteralCustomizationBase(InDefaultCategoryBuilder)
188 Пустое тело функции.
```

<a id="sym-678545"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomization::~FMetasoundFloatLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 190 · prototype

```
Metasound::Editor::FMetasoundFloatLiteralCustomization::~FMetasoundFloatLiteralCustomization()
```

[Разбор связанной реализации](symbols-0679.md#sym-678434)

<a id="sym-678546"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 192 · prototype

```
void Metasound::Editor::FMetasoundFloatLiteralCustomization::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678435)

<a id="sym-678547"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::FMetasoundBoolLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 200 · function

```
Metasound::Editor::FMetasoundBoolLiteralCustomization::FMetasoundBoolLiteralCustomization(IDetailCategoryBuilder & InDefaultCategoryBuilder)
```

AST · строки 200–203

```
201 Инициализирует — : FMetasoundDefaultLiteralCustomizationBase(InDefaultCategoryBuilder)
202 Пустое тело функции.
```

<a id="sym-678548"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::~FMetasoundBoolLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 204 · prototype

```
Metasound::Editor::FMetasoundBoolLiteralCustomization::~FMetasoundBoolLiteralCustomization()
```

[Разбор связанной реализации](symbols-0679.md#sym-678438)

<a id="sym-678549"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 206 · prototype

```
void Metasound::Editor::FMetasoundBoolLiteralCustomization::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678439)

<a id="sym-678550"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomization::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 207 · prototype

```
TAttribute<EVisibility> Metasound::Editor::FMetasoundBoolLiteralCustomization::GetDefaultVisibility() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678441)

<a id="sym-678551"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::FMetasoundObjectArrayLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 215 · function

```
Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::FMetasoundObjectArrayLiteralCustomization(IDetailCategoryBuilder & InDefaultCategoryBuilder)
```

AST · строки 215–218

```
216 Инициализирует — : FMetasoundDefaultLiteralCustomizationBase(InDefaultCategoryBuilder)
217 Пустое тело функции.
```

<a id="sym-678552"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::~FMetasoundObjectArrayLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 220 · prototype

```
Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::~FMetasoundObjectArrayLiteralCustomization()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678553"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 222 · prototype

```
void Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::BuildDefaultValueWidget(IDetailPropertyRow & ValueRow,TSharedPtr<IPropertyHandle> ValueProperty)
```

[Разбор связанной реализации](symbols-0679.md#sym-678443)

<a id="sym-678554"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::CustomizeDefaults

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 223 · prototype

```
void Metasound::Editor::FMetasoundObjectArrayLiteralCustomization::CustomizeDefaults(UMetasoundEditorGraphMemberDefaultLiteral & InLiteral,IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678442)

<a id="sym-678555"></a>

## Metasound::Editor::FMetasoundDefaultLiteralCustomizationFactory::CreateLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 229 · function

```
TUniquePtr<FMetasoundDefaultLiteralCustomizationBase> Metasound::Editor::FMetasoundDefaultLiteralCustomizationFactory::CreateLiteralCustomization(IDetailCategoryBuilder & DefaultCategoryBuilder) const
```

AST · строки 229–232

```
231 Возвращает TUniquePtr<FMetasoundDefaultLiteralCustomizationBase>(new FMetasoundDefaultLiteralCustomizationBase(DefaultCategoryBuilder))
```

<a id="sym-678556"></a>

## Metasound::Editor::FMetasoundFloatLiteralCustomizationFactory::CreateLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 239 · function

```
TUniquePtr<FMetasoundDefaultLiteralCustomizationBase> Metasound::Editor::FMetasoundFloatLiteralCustomizationFactory::CreateLiteralCustomization(IDetailCategoryBuilder & DefaultCategoryBuilder) const
```

AST · строки 239–242

```
241 Возвращает TUniquePtr<FMetasoundDefaultLiteralCustomizationBase>(new FMetasoundFloatLiteralCustomization(DefaultCategoryBuilder))
```

<a id="sym-678557"></a>

## Metasound::Editor::FMetasoundBoolLiteralCustomizationFactory::CreateLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 249 · function

```
TUniquePtr<FMetasoundDefaultLiteralCustomizationBase> Metasound::Editor::FMetasoundBoolLiteralCustomizationFactory::CreateLiteralCustomization(IDetailCategoryBuilder & DefaultCategoryBuilder) const
```

AST · строки 249–252

```
251 Возвращает TUniquePtr<FMetasoundDefaultLiteralCustomizationBase>(new FMetasoundBoolLiteralCustomization(DefaultCategoryBuilder))
```

<a id="sym-678558"></a>

## Metasound::Editor::FMetasoundObjectArrayLiteralCustomizationFactory::CreateLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 258 · function

```
TUniquePtr<FMetasoundDefaultLiteralCustomizationBase> Metasound::Editor::FMetasoundObjectArrayLiteralCustomizationFactory::CreateLiteralCustomization(IDetailCategoryBuilder & DefaultCategoryBuilder) const
```

AST · строки 258–261

```
260 Возвращает TUniquePtr<FMetasoundDefaultLiteralCustomizationBase>(new FMetasoundObjectArrayLiteralCustomization(DefaultCategoryBuilder))
```

<a id="sym-678559"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeHeader

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 268 · prototype

```
void Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0679.md#sym-678461)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-678560"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeChildren

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 269 · prototype

```
void Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0679.md#sym-678459)

<a id="sym-678561"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::GetPropertyNameOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 273 · function

```
FText Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::GetPropertyNameOverride() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает FText::GetEmpty()
```

<a id="sym-678562"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateStructureWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 276 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateStructureWidget(TSharedPtr<IPropertyHandle> & PropertyHandle) const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-678563"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateNameWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 281 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateNameWidget(TSharedPtr<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678457)

<a id="sym-678564"></a>

## Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 282 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundDefaultMemberElementDetailCustomizationBase::CreateValueWidget(TSharedPtr<IPropertyHandleArray> ParentArrayProperty,TSharedPtr<IPropertyHandle> StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678458)

<a id="sym-678565"></a>

## Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::GetPropertyNameOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 288 · prototype

```
FText Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::GetPropertyNameOverride() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678446)

<a id="sym-678566"></a>

## Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::CreateStructureWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 289 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundMemberDefaultBoolDetailCustomization::CreateStructureWidget(TSharedPtr<IPropertyHandle> & StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678447)

<a id="sym-678567"></a>

## Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 295 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundMemberDefaultIntDetailCustomization::CreateStructureWidget(TSharedPtr<IPropertyHandle> & StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678448)

<a id="sym-678568"></a>

## Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 301 · prototype

```
TSharedRef<SWidget> Metasound::Editor::FMetasoundMemberDefaultObjectDetailCustomization::CreateStructureWidget(TSharedPtr<IPropertyHandle> & StructPropertyHandle) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678453)

<a id="sym-678569"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 307 · prototype

```
void Metasound::Editor::FMetasoundDataTypeSelector::AddDataTypeSelector(IDetailLayoutBuilder & InDetailLayoutBuilder,const FText & InRowName,TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember,bool bInIsInterfaceMember)
```

[Разбор связанной реализации](symbols-0679.md#sym-678464)

<a id="sym-678570"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeArrayChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 308 · prototype

```
void Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeArrayChanged(TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember,ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0679.md#sym-678475)

<a id="sym-678571"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::OnGetDataTypeArrayCheckState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 311 · prototype

```
ECheckBoxState Metasound::Editor::FMetasoundDataTypeSelector::OnGetDataTypeArrayCheckState(TWeakObjectPtr<UMetasoundEditorGraphMember> InGraphMember) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678474)

<a id="sym-678572"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 312 · prototype

```
void Metasound::Editor::FMetasoundDataTypeSelector::OnDataTypeSelected(FName InSelectedTypeName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678463)

<a id="sym-678573"></a>

## Metasound::Editor::FMetasoundDataTypeSelector::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 313 · prototype

```
FName Metasound::Editor::FMetasoundDataTypeSelector::GetDataType() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678462)

<a id="sym-678574"></a>

## Metasound::Editor::FMetaSoundNodeDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 328 · prototype

```
void Metasound::Editor::FMetaSoundNodeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678476)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-678575"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::~FMetasoundMemberDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 335 · function

```
Metasound::Editor::FMetasoundMemberDetailCustomization::~FMetasoundMemberDetailCustomization()
```

Передаёт управление RenameRequestedHandle.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает RenameRequestedHandle.Reset()
```

<a id="sym-678576"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetDefaultCategoryBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 341 · function

```
IDetailCategoryBuilder & Metasound::Editor::FMetasoundMemberDetailCustomization::GetDefaultCategoryBuilder(IDetailLayoutBuilder & InDetailLayout)
```

Возвращает результат InDetailLayout.EditCategory с аргументами "DefaultValue". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 341–344

```
343 Возвращает InDetailLayout.EditCategory("DefaultValue")
```

<a id="sym-678577"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetGeneralCategoryBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 346 · function

```
IDetailCategoryBuilder & Metasound::Editor::FMetasoundMemberDetailCustomization::GetGeneralCategoryBuilder(IDetailLayoutBuilder & InDetailLayout)
```

Возвращает результат InDetailLayout.EditCategory с аргументами "General". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–349

```
348 Возвращает InDetailLayout.EditCategory("General")
```

<a id="sym-678578"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::UpdateRenameDelegate

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 351 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::UpdateRenameDelegate(UMetasoundEditorGraphMember & InMember)
```

[Разбор связанной реализации](symbols-0679.md#sym-678478)

<a id="sym-678579"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CacheMemberData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 352 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CacheMemberData(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678480)

<a id="sym-678580"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDefaultCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 354 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDefaultCategory(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678481)

<a id="sym-678581"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 355 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeGeneralCategory(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678483)

<a id="sym-678582"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::ConfigureLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 356 · function

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::ConfigureLiteralCustomization(FMetasoundDefaultLiteralCustomizationBase &)
```

AST · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-678583"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 358 · function

```
EVisibility Metasound::Editor::FMetasoundMemberDetailCustomization::GetDefaultVisibility() const
```

AST · строки 358–358

```
358 Возвращает EVisibility::Visible
```

<a id="sym-678584"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 359 · function

```
TAttribute<bool> Metasound::Editor::FMetasoundMemberDetailCustomization::GetEnabled() const
```

AST · строки 359–359

```
359 Возвращает { }
```

<a id="sym-678585"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 361 · function

```
bool Metasound::Editor::FMetasoundMemberDetailCustomization::IsInterfaceMember() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 361–361

```
361 Возвращает false
```

<a id="sym-678586"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 364 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678488)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-678587"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 367 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameChanged(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678489)

<a id="sym-678588"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 368 · prototype

```
FText Metasound::Editor::FMetasoundMemberDetailCustomization::GetName() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678491)

<a id="sym-678589"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::IsGraphEditable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 369 · prototype

```
bool Metasound::Editor::FMetasoundMemberDetailCustomization::IsGraphEditable() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678492)

<a id="sym-678590"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 370 · prototype

```
FText Metasound::Editor::FMetasoundMemberDetailCustomization::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678493)

<a id="sym-678591"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::OnTooltipCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 371 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::OnTooltipCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0679.md#sym-678494)

<a id="sym-678592"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 372 · prototype

```
FText Metasound::Editor::FMetasoundMemberDetailCustomization::GetTooltip() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678495)

<a id="sym-678593"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 373 · prototype

```
void Metasound::Editor::FMetasoundMemberDetailCustomization::OnNameCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0679.md#sym-678500)

<a id="sym-678594"></a>

## Metasound::Editor::FMetasoundMemberDetailCustomization::GetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 376 · prototype

```
FMetaSoundFrontendDocumentBuilder * Metasound::Editor::FMetasoundMemberDetailCustomization::GetBuilder() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678490)

<a id="sym-678595"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::~FMetasoundVertexDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 394 · prototype

```
Metasound::Editor::FMetasoundVertexDetailCustomization::~FMetasoundVertexDetailCustomization()
```

Явное объявление · строки 394–394

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678596"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 397 · prototype

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::CustomizeGeneralCategory(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678507)

<a id="sym-678597"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 398 · prototype

```
EVisibility Metasound::Editor::FMetasoundVertexDetailCustomization::GetDefaultVisibility() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678498)

<a id="sym-678598"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 399 · prototype

```
bool Metasound::Editor::FMetasoundVertexDetailCustomization::IsInterfaceMember() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678510)

<a id="sym-678599"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 401 · prototype

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::AddConstructorPinRow(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678501)

<a id="sym-678600"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetConstructorPinCheckboxState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 402 · prototype

```
ECheckBoxState Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetConstructorPinCheckboxState(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphMember) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678511)

<a id="sym-678601"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnConstructorPinStateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 403 · prototype

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::OnConstructorPinStateChanged(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphMember,ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0679.md#sym-678513)

<a id="sym-678602"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::GetConstTemplateMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 405 · prototype

```
const Frontend::FTemplateVertexMetadata * Metasound::Editor::FMetasoundVertexDetailCustomization::GetConstTemplateMetadata() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678496)

<a id="sym-678603"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::GetTemplateMetadata

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 406 · prototype

```
Frontend::FTemplateVertexMetadata * Metasound::Editor::FMetasoundVertexDetailCustomization::GetTemplateMetadata() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678497)

<a id="sym-678604"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 411 · prototype

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::AddAdvancedPinRow(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678504)

<a id="sym-678605"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetAdvancedPinCheckboxState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 412 · prototype

```
ECheckBoxState Metasound::Editor::FMetasoundVertexDetailCustomization::OnGetAdvancedPinCheckboxState(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphMember) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678512)

<a id="sym-678606"></a>

## Metasound::Editor::FMetasoundVertexDetailCustomization::OnAdvancedPinStateChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 413 · prototype

```
void Metasound::Editor::FMetasoundVertexDetailCustomization::OnAdvancedPinStateChanged(TWeakObjectPtr<UMetasoundEditorGraphVertex> InGraphMember,ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0679.md#sym-678514)

<a id="sym-678607"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::~FMetasoundInputDetailCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 423 · prototype

```
Metasound::Editor::FMetasoundInputDetailCustomization::~FMetasoundInputDetailCustomization()
```

Явное объявление · строки 423–423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678608"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 425 · prototype

```
void Metasound::Editor::FMetasoundInputDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailLayout)
```

[Разбор связанной реализации](symbols-0679.md#sym-678517)

<a id="sym-678609"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::ConfigureLiteralCustomization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 426 · prototype

```
void Metasound::Editor::FMetasoundInputDetailCustomization::ConfigureLiteralCustomization(FMetasoundDefaultLiteralCustomizationBase & InLiteralCustomization)
```

[Разбор связанной реализации](symbols-0679.md#sym-678515)

<a id="sym-678610"></a>

## Metasound::Editor::FMetasoundInputDetailCustomization::GetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 427 · prototype

```
TAttribute<bool> Metasound::Editor::FMetasoundInputDetailCustomization::GetEnabled() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678521)

<a id="sym-678611"></a>

## Metasound::Editor::FMetasoundVariableDetailCustomization::GetDefaultVisibility

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 435 · prototype

```
EVisibility Metasound::Editor::FMetasoundVariableDetailCustomization::GetDefaultVisibility() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678522)

<a id="sym-678612"></a>

## Metasound::Editor::FMetaSoundNodeExtensionHandler::IsPropertyExtendable

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 444 · prototype

```
bool Metasound::Editor::FMetaSoundNodeExtensionHandler::IsPropertyExtendable(const UClass * InObjectClass,const IPropertyHandle & PropertyHandle) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678524)

Комментарий исходника

```
IDetailPropertyExtensionHandler interface
```

<a id="sym-678613"></a>

## Metasound::Editor::FMetaSoundNodeExtensionHandler::ExtendWidgetRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundNodeDetailCustomization.h, строка 445 · prototype

```
void Metasound::Editor::FMetaSoundNodeExtensionHandler::ExtendWidgetRow(FDetailWidgetRow & InWidgetRow,const IDetailLayoutBuilder & InDetailBuilder,const UClass * InObjectClass,TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0679.md#sym-678525)

<a id="sym-678614"></a>

## Metasound::Editor::FMetasoundPinAudioInspectorPrivate::ResolvePinObjectAsOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.cpp, строка 21 · function

```
UEdGraphPin * Metasound::Editor::FMetasoundPinAudioInspectorPrivate::ResolvePinObjectAsOutput(UEdGraphPin * InPin)
```

AST · строки 21–34

```
23 Если (InPin && !InPin->LinkedTo.IsEmpty())
26   Если (InPin->Direction == EGPD_Input)
28     Записывает в InPin значение InPin->LinkedTo.Last()
29     Вызывает check(InPin->Direction == EGPD_Output)
33 Возвращает InPin
```

<a id="sym-678615"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::FMetasoundPinAudioInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.cpp, строка 37 · function

```
Metasound::Editor::FMetasoundPinAudioInspector::FMetasoundPinAudioInspector(FEdGraphPinReference InPinRef)
```

AST · строки 37–78

```
38 Инициализирует — : GraphPinObj(FMetasoundPinAudioInspectorPrivate::ResolvePinObjectAsOutput(InPinRef.Get()))
40 Объявляет — using namespace Audio;
43 Объявляет — const FDeviceId AudioDeviceId = GEditor->GetMainAudioDeviceID();
45 Объявляет — constexpr int32 NumChannels = 1;
47 Объявляет — const FAudioOscilloscopePanelStyle* OscilloscopePanelStyle = nullptr;
48 Если (const ISlateStyle* StyleSet = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
50   Записывает в OscilloscopePanelStyle значение &StyleSet->GetWidgetStyle<FAudioOscilloscopePanelStyle>("AudioOscilloscope.PanelStyle")
53 Записывает в Oscilloscope значение MakeShared<AudioWidgets::FAudioOscilloscope>(AudioDeviceId, NumChannels, /*InTimeWindowMs*/ 10.0f, /*InMaxTimeWindowMs*/ 10.0f, /*InAnalysisPeriodMs*/ 10.0f, /*InPanelLayoutType*/ EAudioPanelLayoutType::Basic, /*InOscilloscopePanelStyle*/ OscilloscopePanelStyle )
62 Записывает в PinAudioInspectorWidget значение SNew(SMetasoundPinAudioInspector) .VisualizationWidget(Oscilloscope->GetPanelWidget())
65 Вызывает Oscilloscope->StartProcessing()
68 Если (GraphPinObj && !GraphPinObj->LinkedTo.IsEmpty() && GraphPinObj->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryAudio)
70   Если (FGraphConnectionManager* ConnectionManager = GetConnectionManager())
72     Объявляет — const Frontend::FConstOutputHandle OutputHandle = FGraphBuilder::FindReroutedConstOutputHandleFromPin(GraphPinObj);
73     Объявляет — const FGuid NodeID = OutputHandle->GetOwningNodeID();
74     Объявляет — const FName OutputName = OutputHandle->GetName();
75     Записывает в AnalyzerInstanceID значение ConnectionManager->AddAudioBusWriter(NodeID, OutputName, AudioDeviceId, Oscilloscope->GetAudioBus())
```

<a id="sym-678616"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::~FMetasoundPinAudioInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.cpp, строка 80 · function

```
Metasound::Editor::FMetasoundPinAudioInspector::~FMetasoundPinAudioInspector()
```

AST · строки 80–104

```
83 Если (AnalyzerInstanceID.IsValid())
85   Если (FGraphConnectionManager* ConnectionManager = GetConnectionManager())
87     Вызывает ConnectionManager->RemoveAudioBusWriter(AnalyzerInstanceID)
88     Вызывает AnalyzerInstanceID.Invalidate()
93 Если (UWorld* EditorWorld = GEditor->GetEditorWorldContext().World())
95   Если (Audio::FMixerDevice* MixerDevice = static_cast<Audio::FMixerDevice*>(EditorWorld->GetAudioDeviceRaw()))
97     Если (UAudioBusSubsystem* AudioBusSubsystem = MixerDevice->GetSubsystem<UAudioBusSubsystem>())
99       Объявляет — const uint32 AudioBusId = Oscilloscope->GetAudioBus()->GetUniqueID();
100       Вызывает AudioBusSubsystem->StopAudioBus(Audio::FAudioBusKey(AudioBusId))
```

<a id="sym-678617"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::GetWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.cpp, строка 106 · function

```
TSharedPtr<SMetasoundPinAudioInspector> Metasound::Editor::FMetasoundPinAudioInspector::GetWidget()
```

AST · строки 106–109

```
108 Возвращает PinAudioInspectorWidget
```

<a id="sym-678618"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::GetReroutedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.cpp, строка 111 · function

```
const UMetasoundEditorGraphNode & Metasound::Editor::FMetasoundPinAudioInspector::GetReroutedNode() const
```

Границы Ctags · строки 111–119

```
113 Объявляет — const UMetasoundEditorGraphNode* Node = FGraphBuilder::FindReroutedOutputPin(GraphPinObj) ? Cast<UMetasoundEditorGraphNode>(GraphPinObj->GetOwningNode()) : nullptr;
116 Вызывает check(Node)
118 Возвращает *Node
```

<a id="sym-678619"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.cpp, строка 121 · function

```
FGraphConnectionManager * Metasound::Editor::FMetasoundPinAudioInspector::GetConnectionManager()
```

AST · строки 121–127

```
123 Объявляет — const UMetasoundEditorGraphNode& Node = GetReroutedNode();
124 Объявляет — TSharedPtr<FEditor> Editor = FGraphBuilder::GetEditorForNode(Node);
126 Возвращает Editor.IsValid() ? &Editor->GetConnectionManager() : nullptr
```

<a id="sym-678620"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::FMetasoundPinAudioInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.h, строка 26 · prototype

```
UE_API Metasound::Editor::FMetasoundPinAudioInspector::FMetasoundPinAudioInspector(FEdGraphPinReference InPinRef)
```

[Разбор связанной реализации](symbols-0679.md#sym-678615)

<a id="sym-678621"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::~FMetasoundPinAudioInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.h, строка 27 · prototype

```
UE_API Metasound::Editor::FMetasoundPinAudioInspector::~FMetasoundPinAudioInspector()
```

[Разбор связанной реализации](symbols-0679.md#sym-678616)

<a id="sym-678622"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::GetWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.h, строка 29 · prototype

```
UE_API TSharedPtr<SMetasoundPinAudioInspector> Metasound::Editor::FMetasoundPinAudioInspector::GetWidget()
```

[Разбор связанной реализации](symbols-0679.md#sym-678617)

<a id="sym-678623"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::GetReroutedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.h, строка 32 · prototype

```
UE_API const UMetasoundEditorGraphNode & Metasound::Editor::FMetasoundPinAudioInspector::GetReroutedNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678618)

<a id="sym-678624"></a>

## Metasound::Editor::FMetasoundPinAudioInspector::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundPinAudioInspector.h, строка 33 · prototype

```
UE_API FGraphConnectionManager * Metasound::Editor::FMetasoundPinAudioInspector::GetConnectionManager()
```

[Разбор связанной реализации](symbols-0679.md#sym-678619)

<a id="sym-678625"></a>

## Metasound::Console::HandleSoloMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundWaveConsole.cpp, строка 14 · function

```
void Metasound::Console::HandleSoloMetaSound(const TArray<FString> & InArgs,UWorld * World)
```

AST · строки 14–62

```
16 Вызывает check(GEngine)
17 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
18 Если (!DeviceManager)
20   Завершает вызов без значения
23 Объявляет — FAudioDeviceHandle AudioDevice = DeviceManager->GetActiveAudioDevice();
24 Если (!AudioDevice)
26   Завершает вызов без значения
29 Объявляет — TArray<FString> MetaSoundWaves;
31 Объявляет — const int32 WorldID = World->GetUniqueID();
32 Объявляет — const TArray<FActiveSound*>& ActiveSounds = AudioDevice->GetActiveSounds();
33 Перебор — for (const FActiveSound* const& ActiveSound : ActiveSounds)
35   Если (WorldID == ActiveSound->GetWorldID())
38     Если (Cast<UMetaSoundSource>(ActiveSound->GetSound()))
40       Перебор — for (const TPair<UPTRINT, FWaveInstance*>& WaveInstancePair : ActiveSound->GetWaveInstances())
42         Объявляет — const FWaveInstance* WaveInstance = WaveInstancePair.Value;
43         Вызывает MetaSoundWaves.Add(WaveInstance->GetName())
49 Если (InArgs.Num() == 1)
51   Перебор — for (const FString& Wave : MetaSoundWaves)
54     Объявляет — const bool bMute = !Wave.Contains(InArgs[0], ESearchCase::IgnoreCase);
55     Вызывает DeviceManager->GetDebugger().SetMuteSoundWave(*Wave, bMute)
58 Иначе
60   Вызывает UE_LOGF(LogMetaSound, Error, "You can solo ONLY ONE MetaSound!")
```

<a id="sym-678626"></a>

## Metasound::Console::HandleMuteMetaSound

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/MetasoundWaveConsole.cpp, строка 64 · function

```
void Metasound::Console::HandleMuteMetaSound(const TArray<FString> & InArgs,UWorld * World)
```

AST · строки 64–109

```
66 Вызывает check(GEngine)
67 Объявляет — FAudioDeviceManager* DeviceManager = GEngine->GetAudioDeviceManager();
68 Если (!DeviceManager)
70   Завершает вызов без значения
73 Объявляет — FAudioDeviceHandle AudioDevice = DeviceManager->GetActiveAudioDevice();
74 Если (!AudioDevice)
76   Завершает вызов без значения
79 Объявляет — TArray<FString> MetaSoundWaves;
81 Объявляет — const int32 WorldID = World->GetUniqueID();
82 Объявляет — const TArray<FActiveSound*>& ActiveSounds = AudioDevice->GetActiveSounds();
83 Перебор — for (const FActiveSound* const& ActiveSound : ActiveSounds)
85   Если (WorldID == ActiveSound->GetWorldID())
88     Если (Cast<UMetaSoundSource>(ActiveSound->GetSound()))
90       Перебор — for (const TPair<UPTRINT, FWaveInstance*>& WaveInstancePair : ActiveSound->GetWaveInstances())
92         Объявляет — const FWaveInstance* WaveInstance = WaveInstancePair.Value;
93         Вызывает MetaSoundWaves.Add(WaveInstance->GetName())
99 Перебор — for (const FString& Arg : InArgs)
101   Перебор — for (const FString& Wave : MetaSoundWaves)
103     Если (Wave.Contains(Arg, ESearchCase::IgnoreCase))
105       Вызывает DeviceManager->GetDebugger().SetMuteSoundWave(*Wave, true)
```

<a id="sym-678627"></a>

## Metasound::Editor::SMetasoundActionFavoriteToggle::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 36 · function

```
Metasound::Editor::SMetasoundActionFavoriteToggle::SLATE_BEGIN_ARGS(SMetasoundActionFavoriteToggle)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-678628"></a>

## Metasound::Editor::SMetasoundActionFavoriteToggle::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 40 · function

```
void Metasound::Editor::SMetasoundActionFavoriteToggle::Construct(const FArguments & InArgs,const FCustomExpanderData & CustomExpanderData)
```

AST · строки 40–65

```
42 Записывает в Container значение CustomExpanderData.WidgetContainer
44 Если (CustomExpanderData.RowAction.IsValid() && CustomExpanderData.RowAction->GetTypeId() == SchemaUtils::MetasoundGraphSchemaActionType)
46   Записывает в ActionPtr значение StaticCastSharedPtr<FMetasoundGraphSchemaAction>(CustomExpanderData.RowAction)
49 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Center) .FillWidth(1.0) [ SNew(SCheckBox) .Visibility(this, &SMetasoundActionFavoriteToggle::IsVisible) .ToolTipText(this, &SMetasoundActionFavoriteToggle::GetToolTipText) .IsChecked(this, &SMetasoundActionFavoriteToggle::GetFavoritedState) .OnCheckStateChanged(this, &SMetasoundActionFavoriteToggle::OnFavoriteToggled) .Style(FAppStyle::Get(), "Kismet.Palette.FavoriteToggleStyle") ] ]
```

<a id="sym-678629"></a>

## Metasound::Editor::SMetasoundActionFavoriteToggle::IsVisible

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 74 · function

```
EVisibility Metasound::Editor::SMetasoundActionFavoriteToggle::IsVisible() const
```

AST · строки 74–89

```
76 Объявляет — EVisibility CurrentVisibility = EVisibility::Hidden;
77 Если (TSharedPtr<FMetasoundGraphSchemaAction> Action = ActionPtr.Pin())
79   Если (Action->Grouping != static_cast<int32>(EPrimaryContextGroup::Common))
81     Если (Container->IsHovered() || GetDefault<UMetasoundEditorSettings>()->IsFavoriteMetaSoundsGraphAction(Action->GetUniqueStableFavoriteKey()))
83       Записывает в CurrentVisibility значение EVisibility::Visible
88 Возвращает CurrentVisibility
```

<a id="sym-678630"></a>

## Metasound::Editor::SMetasoundActionFavoriteToggle::GetToolTipText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 97 · function

```
FText Metasound::Editor::SMetasoundActionFavoriteToggle::GetToolTipText() const
```

AST · строки 97–104

```
99 Если (GetFavoritedState() == ECheckBoxState::Checked)
101   Возвращает LOCTEXT("Unfavorite", "Click to remove this item from your favorites.")
103 Возвращает LOCTEXT("Favorite", "Click to add this item to your favorites.")
```

<a id="sym-678631"></a>

## Metasound::Editor::SMetasoundActionFavoriteToggle::GetFavoritedState

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 106 · function

```
ECheckBoxState Metasound::Editor::SMetasoundActionFavoriteToggle::GetFavoritedState() const
```

AST · строки 106–116

```
108 Объявляет — ECheckBoxState FavoriteState = ECheckBoxState::Unchecked;
110 Если (TSharedPtr<FMetasoundGraphSchemaAction> Action = ActionPtr.Pin())
112   Записывает в FavoriteState значение GetDefault<UMetasoundEditorSettings>()->IsFavoriteMetaSoundsGraphAction(Action->GetUniqueStableFavoriteKey()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
115 Возвращает FavoriteState
```

<a id="sym-678632"></a>

## Metasound::Editor::SMetasoundActionFavoriteToggle::OnFavoriteToggled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 118 · function

```
void Metasound::Editor::SMetasoundActionFavoriteToggle::OnFavoriteToggled(ECheckBoxState InNewState)
```

AST · строки 118–131

```
120 Если (TSharedPtr<FMetasoundGraphSchemaAction> Action = ActionPtr.Pin())
122   Если (InNewState == ECheckBoxState::Checked)
124     Вызывает GetMutableDefault<UMetasoundEditorSettings>()->AddFavoriteMetaSoundsGraphAction(Action->GetUniqueStableFavoriteKey())
126   Иначе
128     Вызывает GetMutableDefault<UMetasoundEditorSettings>()->RemoveFavoriteMetaSoundsGraphAction(Action->GetUniqueStableFavoriteKey())
```

<a id="sym-678633"></a>

## Metasound::Editor::SMetasoundActionMenuExpanderArrow::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 134 · function

```
void Metasound::Editor::SMetasoundActionMenuExpanderArrow::Construct(const FArguments & InArgs,const FCustomExpanderData & ActionMenuData)
```

AST · строки 134–155

```
136 Записывает в OwnerRowPtr значение ActionMenuData.TableRow
137 Вызывает SetIndentAmount(InArgs._IndentAmount)
138 Записывает в ActionPtr значение ActionMenuData.RowAction
140 Если (ActionPtr.IsValid())
142   Операция — ChildSlot .Padding(TAttribute<FMargin>(this, &SMetasoundActionMenuExpanderArrow::GetCustomIndentPadding)) [ SNew(SMetasoundActionFavoriteToggle, ActionMenuData) ]
148 Иначе
150   Объявляет — SExpanderArrow::FArguments SuperArgs;
151   Записывает в SuperArgs._IndentAmount значение InArgs._IndentAmount
153   Вызывает SExpanderArrow::Construct(SuperArgs, ActionMenuData.TableRow)
```

<a id="sym-678634"></a>

## Metasound::Editor::SMetasoundActionMenuExpanderArrow::GetCustomIndentPadding

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 157 · function

```
FMargin Metasound::Editor::SMetasoundActionMenuExpanderArrow::GetCustomIndentPadding() const
```

Возвращает результат SExpanderArrow::GetExpanderPadding без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает SExpanderArrow::GetExpanderPadding()
```

<a id="sym-678635"></a>

## Metasound::Editor::SMetasoundActionMenu::~SMetasoundActionMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 162 · function

```
Metasound::Editor::SMetasoundActionMenu::~SMetasoundActionMenu()
```

AST · строки 162–166

```
164 Вызывает OnClosedCallback.ExecuteIfBound()
165 Вызывает OnCloseReasonCallback.ExecuteIfBound(bActionExecuted, false, !DraggedFromPins.IsEmpty())
```

<a id="sym-678636"></a>

## Metasound::Editor::SMetasoundActionMenu::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 168 · function

```
void Metasound::Editor::SMetasoundActionMenu::Construct(const FArguments & InArgs)
```

AST · строки 168–294

```
170 Объявляет — using namespace Metasound::Editor;
171 Объявляет — using namespace Metasound::Frontend;
173 Записывает в Graph значение InArgs._Graph
174 Записывает в DraggedFromPins значение InArgs._DraggedFromPins
175 Записывает в NewNodePosition значение InArgs._NewNodePosition
176 Записывает в OnClosedCallback значение InArgs._OnClosedCallback
177 Записывает в bAutoExpandActionMenu значение InArgs._AutoExpandActionMenu
178 Записывает в OnCloseReasonCallback значение InArgs._OnCloseReason
180 Объявляет — FSlateColor TypeColor;
181 Объявляет — const FSlateBrush* PinBrush = nullptr;
182 Если (!DraggedFromPins.IsEmpty())
184   Если (const UEdGraphPin* Pin = DraggedFromPins[0])
186     Объявляет — FDataTypeRegistryInfo RegistryInfo;
188     Если (Pin->Direction == EGPD_Input)
190       Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(Pin);
191       Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(InputHandle->GetDataType(), RegistryInfo)
193     Иначе
195       Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(Pin);
196       Вызывает IDataTypeRegistry::Get().GetDataTypeInfo(OutputHandle->GetDataType(), RegistryInfo)
199     Записывает в TypeColor значение FMetaSoundGraphPanelPinFactory::GetChecked()->GetPinColor(Pin->PinType)
201     Если (RegistryInfo.bIsArrayType)
203       Записывает в PinBrush значение FAppStyle::GetBrush("Graph.ArrayPin.Connected")
205     Иначе
205       Если (Pin->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryTrigger)
207         Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
209           Записывает в PinBrush значение MetasoundStyle->GetBrush(TEXT("MetasoundEditor.Graph.TriggerPin.Connected"))
213     Если (!PinBrush)
215       Записывает в PinBrush значение FAppStyle::GetBrush("Graph.Pin.Connected")
220 Объявляет — FText MenuTitle;
221 Если (DraggedFromPins.IsEmpty())
223   Записывает в MenuTitle значение LOCTEXT("ContextText", "All MetaSound Node Classes")
225 Иначе
225   Если (DraggedFromPins[0]->Direction == EGPD_Input)
227     Объявляет — FConstInputHandle InputHandle = FGraphBuilder::GetConstInputHandleFromPin(DraggedFromPins[0]);
228     Записывает в MenuTitle значение FText::Format(LOCTEXT("ContextTypeFilteredText_Output", "Classes with output of type '{0}'"), FText::FromName(InputHandle->GetDataType()))
230   Иначе
232     Объявляет — FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(DraggedFromPins[0]);
233     Записывает в MenuTitle значение FText::Format(LOCTEXT("ContextTypeFilteredText_Input", "Classes with input of type '{0}'"), FText::FromName(OutputHandle->GetDataType()))
236 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) .WidthOverride(400) .HeightOverride(400) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2, 2, 2, 5) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 5, 0) [ SNew(SImage) .ColorAndOpacity(TypeColor) .Visibility(DraggedFromPins.IsEmpty() ? EVisibility::Hidden : EVisibility::Visible) .Image(PinBrush) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(MenuTitle) // TODO: Move to Metasound Style .Font(FAppStyle::GetFontStyle("BlueprintEditor.ActionMenu.ContextDescriptionFont")) .ToolTip(IDocumentation::Get()->CreateToolTip( LOCTEXT("ActionMenuContextTextTooltip", "Describes the current context of the action list"), nullptr, TEXT("Shared/Editors/MetasoundEditor"), TEXT("MetasoundActionMenuContextText"))) .WrapTextAt(280) ] ] +SVerticalBox::Slot() [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SMetasoundActionMenu::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(this, &SMetasoundActionMenu::OnCreateWidgetForAction)) .OnCollectAllActions(this, &SMetasoundActionMenu::CollectAllActions) .OnCreateCustomRowExpander_Lambda([](const FCustomExpanderData& InCustomExpanderData) { return SNew(SMetasoundActionMenuExpanderArrow, InCustomExpanderData); }) .DraggedFromPins(DraggedFromPins) .GraphObj(Graph) .AlphaSortItems(true) .bAllowPreselectedItemActivation(true) ] ] ] )
```

<a id="sym-678637"></a>

## Metasound::Editor::SMetasoundActionMenu::Construct::__anonc6b5b4bf0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 283 · function

```
Metasound::Editor::SMetasoundActionMenu::Construct::__anonc6b5b4bf0102(const FCustomExpanderData& InCustomExpanderData)
```

Лямбда AST · строки 283–285

```
282 Захват лямбды — []
284 Возвращает SNew(SMetasoundActionMenuExpanderArrow, InCustomExpanderData)
```

<a id="sym-678638"></a>

## Metasound::Editor::SMetasoundActionMenu::CollectAllActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 296 · function

```
void Metasound::Editor::SMetasoundActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 296–319

```
298 Если (!Graph)
300   Завершает вызов без значения
303 Объявляет — FGraphContextMenuBuilder MenuBuilder(Graph);
304 Если (!DraggedFromPins.IsEmpty())
306   Записывает в MenuBuilder.FromPin значение DraggedFromPins[0]
310 Если (!UE::IsSavingPackage() && !IsGarbageCollecting())
312   Если (const UMetasoundEditorGraphSchema* Schema = GetDefault<UMetasoundEditorGraphSchema>())
314     Вызывает Schema->GetGraphContextActions(MenuBuilder)
318 Вызывает OutAllActions.Append(MenuBuilder)
```

<a id="sym-678639"></a>

## Metasound::Editor::SMetasoundActionMenu::GetFilterTextBox

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 321 · function

```
TSharedRef<SEditableTextBox> Metasound::Editor::SMetasoundActionMenu::GetFilterTextBox()
```

Возвращает результат GraphActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает GraphActionMenu->GetFilterTextBox()
```

<a id="sym-678640"></a>

## Metasound::Editor::SMetasoundActionMenu::OnCreateWidgetForAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 326 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundActionMenu::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 326–367

```
328 Объявляет — using namespace Metasound;
329 Объявляет — using namespace Metasound::Frontend;
331 Вызывает check(InCreateData)
332 Записывает в InCreateData->bHandleMouseButtonDown значение false
334 Объявляет — const FSlateBrush* IconBrush = nullptr;
335 Объявляет — FLinearColor IconColor;
336 Объявляет — TSharedPtr<FMetasoundGraphSchemaAction> Action = StaticCastSharedPtr<FMetasoundGraphSchemaAction>(InCreateData->Action);
337 Если (Action.IsValid())
339   Записывает в IconBrush значение Action->GetIconBrush()
340   Записывает в IconColor значение Action->GetIconColor()
343 Объявляет — TSharedPtr<SHorizontalBox> WidgetBox = SNew(SHorizontalBox);
344 Если (IconBrush)
346   Операция — WidgetBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5, 0, 0, 0) [ SNew(SImage) .ColorAndOpacity(IconColor) .Image(IconBrush) .DesiredSizeOverride(FVector2D(16.f, 16.f)) ]
358 Операция — WidgetBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 0, 0) [ SNew(SGraphPaletteItem, InCreateData) ]
366 Возвращает WidgetBox->AsShared()
```

<a id="sym-678641"></a>

## Metasound::Editor::SMetasoundActionMenu::OnActionSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.cpp, строка 369 · function

```
void Metasound::Editor::SMetasoundActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

AST · строки 369–399

```
371 Если (!Graph)
373   Завершает вызов без значения
376 Если (InSelectionType != ESelectInfo::OnMouseClick && InSelectionType != ESelectInfo::OnKeyPress && !SelectedAction.IsEmpty())
378   Завершает вызов без значения
381 Объявляет — UMetasoundEditorSettings* Settings = GetMutableDefault<UMetasoundEditorSettings>();
382 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : SelectedAction)
384   Если (Action.IsValid() && Graph)
386     Если (!bActionExecuted && (Action->GetTypeId() != FEdGraphSchemaAction_Dummy::StaticGetTypeId()))
388       Вызывает FSlateApplication::Get().DismissAllMenus()
389       Записывает в bActionExecuted значение true
390       Вызывает Settings->AddRecentlyUsedMetaSoundsGraphAction(StaticCastSharedPtr<FMetasoundGraphSchemaAction>(Action)->GetUniqueStableFavoriteKey())
393     Если (Action->PerformAction(Graph, DraggedFromPins, NewNodePosition) != nullptr)
395       Обновляет NewNodePosition операцией += с Frontend::DisplayStyle::NodeLayout::DefaultOffsetX
```

<a id="sym-678642"></a>

## Metasound::Editor::SMetasoundActionMenuExpanderArrow::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 29 · function

```
Metasound::Editor::SMetasoundActionMenuExpanderArrow::SLATE_BEGIN_ARGS(SMetasoundActionMenuExpanderArrow)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-678643"></a>

## Metasound::Editor::SMetasoundActionMenuExpanderArrow::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 37 · prototype

```
void Metasound::Editor::SMetasoundActionMenuExpanderArrow::Construct(const FArguments & InArgs,const FCustomExpanderData & ActionMenuData)
```

[Разбор связанной реализации](symbols-0679.md#sym-678633)

<a id="sym-678644"></a>

## Metasound::Editor::SMetasoundActionMenuExpanderArrow::GetCustomIndentPadding

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 40 · prototype

```
FMargin Metasound::Editor::SMetasoundActionMenuExpanderArrow::GetCustomIndentPadding() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678634)

<a id="sym-678645"></a>

## Metasound::Editor::SMetasoundActionMenu::DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 49 · prototype

```
Metasound::Editor::SMetasoundActionMenu::DECLARE_DELEGATE_ThreeParams(FClosedReason,bool,bool,bool)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (FClosedReason,bool,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-678646"></a>

## Metasound::Editor::SMetasoundActionMenu::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 51 · function

```
Metasound::Editor::SMetasoundActionMenu::SLATE_BEGIN_ARGS(SMetasoundActionMenu)
```

AST · строки 51–56

```
52 Инициализирует — : _Graph(static_cast<UEdGraph*>(nullptr)) , _NewNodePosition(FVector2f::ZeroVector) , _AutoExpandActionMenu(false)
55 Пустое тело функции.
```

<a id="sym-678647"></a>

## Metasound::Editor::SMetasoundActionMenu::SLATE_ARGUMENT

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 57 · prototype

```
Metasound::Editor::SMetasoundActionMenu::SLATE_ARGUMENT(UEdGraph *,Graph)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-678648"></a>

## Metasound::Editor::SMetasoundActionMenu::~SMetasoundActionMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 67 · prototype

```
Metasound::Editor::SMetasoundActionMenu::~SMetasoundActionMenu()
```

[Разбор связанной реализации](symbols-0679.md#sym-678635)

<a id="sym-678649"></a>

## Metasound::Editor::SMetasoundActionMenu::GetFilterTextBox

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 69 · prototype

```
TSharedRef<SEditableTextBox> Metasound::Editor::SMetasoundActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0679.md#sym-678639)

<a id="sym-678650"></a>

## Metasound::Editor::SMetasoundActionMenu::OnActionSelected

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 72 · prototype

```
void Metasound::Editor::SMetasoundActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0679.md#sym-678641)

<a id="sym-678651"></a>

## Metasound::Editor::SMetasoundActionMenu::OnCreateWidgetForAction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 74 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0679.md#sym-678640)

<a id="sym-678652"></a>

## Metasound::Editor::SMetasoundActionMenu::CollectAllActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundActionMenu.h, строка 77 · prototype

```
void Metasound::Editor::SMetasoundActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0679.md#sym-678638)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-678653"></a>

## Metasound::Editor::SMetasoundFilterFrequencyResponsePlotsPrivate::IsConnectedAudioOutputPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 18 · function

```
bool Metasound::Editor::SMetasoundFilterFrequencyResponsePlotsPrivate::IsConnectedAudioOutputPin(const UEdGraphPin * Pin)
```

AST · строки 18–23

```
20 Объявляет — const bool bIsPinConnected = !Pin->LinkedTo.IsEmpty();
21 Объявляет — const bool bIsAudioOutputPin = Pin->Direction == EGPD_Output && Pin->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryAudio;
22 Возвращает (bIsAudioOutputPin && bIsPinConnected)
```

<a id="sym-678654"></a>

## Metasound::Editor::CreateMetaSoundBiquadFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 26 · function

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundBiquadFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

AST · строки 26–42

```
28 Объявляет — const FName FilterType(TEXT("Type"));
29 Объявляет — const FName CutoffFrequency(TEXT("Cutoff Frequency"));
30 Объявляет — const FName Bandwidth(TEXT("Bandwidth"));
31 Объявляет — const FName GainDb(TEXT("Gain"));
33 Возвращает SNew(SBox) .MinDesiredHeight(125.0f) [ SNew(SMetaSoundBiquadFilterFrequencyResponsePlot) .FilterType_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<Audio::EBiquadFilter::Type>, FilterType) .CutoffFrequency_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, CutoffFrequency) .Bandwidth_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, Bandwidth) .GainDb_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, GainDb) ]
```

<a id="sym-678655"></a>

## Metasound::Editor::CreateMetaSoundLadderFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 44 · function

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundLadderFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

AST · строки 44–56

```
46 Объявляет — const FName CutoffFrequency(TEXT("Cutoff Frequency"));
47 Объявляет — const FName Resonance(TEXT("Resonance"));
49 Возвращает SNew(SBox) .MinDesiredHeight(125.0f) [ SNew(SMetaSoundLadderFilterFrequencyResponsePlot) .CutoffFrequency_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, CutoffFrequency) .Resonance_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, Resonance) ]
```

<a id="sym-678656"></a>

## Metasound::Editor::CreateMetaSoundOnePoleHighPassFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 58 · function

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundOnePoleHighPassFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

AST · строки 58–68

```
60 Объявляет — const FName CutoffFrequency(TEXT("Cutoff Frequency"));
62 Возвращает SNew(SBox) .MinDesiredHeight(125.0f) [ SNew(SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot) .CutoffFrequency_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, CutoffFrequency) ]
```

<a id="sym-678657"></a>

## Metasound::Editor::CreateMetaSoundOnePoleLowPassFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 70 · function

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundOnePoleLowPassFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

AST · строки 70–80

```
72 Объявляет — const FName CutoffFrequency(TEXT("Cutoff Frequency"));
74 Возвращает SNew(SBox) .MinDesiredHeight(125.0f) [ SNew(SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot) .CutoffFrequency_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, CutoffFrequency) ]
```

<a id="sym-678658"></a>

## Metasound::Editor::CreateMetaSoundStateVariableFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 82 · function

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundStateVariableFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

AST · строки 82–96

```
84 Объявляет — const FName CutoffFrequency(TEXT("Cutoff Frequency"));
85 Объявляет — const FName Resonance(TEXT("Resonance"));
86 Объявляет — const FName BandStopControl(TEXT("Band Stop Control"));
88 Возвращает SNew(SBox) .MinDesiredHeight(125.0f) [ SNew(SMetaSoundStateVariableFilterFrequencyResponsePlot, InParams.MetaSoundNode) .CutoffFrequency_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, CutoffFrequency) .Resonance_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, Resonance) .BandStopControl_UObject(InParams.MetaSoundNode, &UMetasoundEditorGraphNode::GetPinVisualizationValue<float>, BandStopControl) ]
```

<a id="sym-678659"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 101 · function

```
void Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct()
```

AST · строки 101–115

```
103 Операция — ChildSlot [ SAssignNew(FrequencyResponsePlot, SAudioSpectrumPlot) .Clipping(EWidgetClipping::ClipToBounds) .ViewMinSoundLevel(-24.0f) .TiltExponent_Lambda([] { return 0.0f; }) // Binding this property has the effect of hiding its context menu entry (Tilting the spectrum is not desired here). .FrequencyAxisPixelBucketMode_Lambda([]() { return EAudioSpectrumPlotFrequencyAxisPixelBucketMode::Sample; }) // Binding this property has the effect of hiding its context menu entry (PixelBucketMode is not much use here). .OnGetAudioSpectrumData(this, &SMetaSoundFilterFrequencyResponsePlot::GetAudioSpectrumData) .Style(FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"), "AudioSpectrumPlot.Style") ]
114 Записывает в ContextMenuExtension значение FrequencyResponsePlot->AddContextMenuExtension(EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateSP(this, &SMetaSoundFilterFrequencyResponsePlot::ExtendSpectrumPlotContextMenu))
```

<a id="sym-678660"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct::__anon852ee2e50102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 108 · function

```
Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct::__anon852ee2e50102
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — []
108 Возвращает 0.0f
```

<a id="sym-678661"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct::__anon852ee2e50202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 109 · function

```
Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct::__anon852ee2e50202()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — []
109 Возвращает EAudioSpectrumPlotFrequencyAxisPixelBucketMode::Sample
```

<a id="sym-678662"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::~SMetaSoundFilterFrequencyResponsePlot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 117 · function

```
Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::~SMetaSoundFilterFrequencyResponsePlot()
```

AST · строки 117–123

```
119 Если (ContextMenuExtension.IsValid())
121   Вызывает FrequencyResponsePlot->RemoveContextMenuExtension(ContextMenuExtension.ToSharedRef())
```

<a id="sym-678663"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Tick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 125 · function

```
void Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 125–128

```
127 Записывает в bHasFilterParams значение UpdateFilterParams()
```

<a id="sym-678664"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::GetAudioSpectrumData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 130 · function

```
FAudioPowerSpectrumData Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::GetAudioSpectrumData()
```

AST · строки 130–172

```
132 Если (!bHasFilterParams || !FrequencyResponsePlot.IsValid())
134   Возвращает FAudioPowerSpectrumData()
138 Вызывает CenterFrequencies.Reset()
139 Объявляет — float LocalX = 0.0f;
140 Объявляет — const float LocalXEnd = FrequencyResponsePlot->GetPaintSpaceGeometry().GetLocalSize().X;
141 Объявляет — const FAudioSpectrumPlotScaleInfo ScaleInfo = FrequencyResponsePlot->GetScaleInfo();
142 Цикл с условием — while (LocalX <= LocalXEnd)
144   Объявляет — const float Frequency = ScaleInfo.LocalXToFrequency(LocalX);
145   Вызывает CenterFrequencies.Add(Frequency)
146   Обновляет LocalX операцией += с 1.0f
150 Объявляет — const int32 NumFrequencies = CenterFrequencies.Num();
151 Объявляет — TArray<float> ComplexValues;
152 Вызывает ComplexValues.SetNumUninitialized(2 * NumFrequencies)
153 Объявляет — const float HzToOmega = UE_TWO_PI / SampleRate;
154 Цикл — for (int32 Index = 0; Index < NumFrequencies; Index++)
156   Объявляет — const float Omega = HzToOmega * CenterFrequencies[Index];
157   Вызывает FMath::SinCos(&ComplexValues[2 * Index + 1], &ComplexValues[2 * Index + 0], Omega)
161 Вызывает ArrayCalculateFilterResponseInPlace(ComplexValues)
164 Вызывает SquaredMagnitudes.SetNumUninitialized(NumFrequencies)
165 Вызывает Audio::ArrayComplexToPower(ComplexValues, SquaredMagnitudes)
167 Возвращает FAudioPowerSpectrumData { .CenterFrequencies = CenterFrequencies, .SquaredMagnitudes = SquaredMagnitudes, }
```

<a id="sym-678665"></a>

## Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 176 · function

```
void Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::Construct(const FArguments & InArgs)
```

AST · строки 176–184

```
178 Вызывает SMetaSoundFilterFrequencyResponsePlot::Construct()
180 Записывает в FilterType значение InArgs._FilterType
181 Записывает в CutoffFrequency значение InArgs._CutoffFrequency
182 Записывает в Bandwidth значение InArgs._Bandwidth
183 Записывает в GainDb значение InArgs._GainDb
```

<a id="sym-678666"></a>

## Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 186 · function

```
bool Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::UpdateFilterParams()
```

AST · строки 186–215

```
189 Объявляет — const TOptional<Audio::EBiquadFilter::Type> FilterTypeValue = FilterType.Get();
190 Объявляет — const TOptional<float> CutoffFrequencyValue = CutoffFrequency.Get();
191 Объявляет — const TOptional<float> BandwidthValue = Bandwidth.Get();
192 Объявляет — const TOptional<float> GainDbValue = GainDb.Get();
193 Если (!FilterTypeValue.IsSet() || !CutoffFrequencyValue.IsSet() || !BandwidthValue.IsSet() || !GainDbValue.IsSet())
195   Возвращает false
198 Объявляет — const float MaxCutoffFrequency = 0.5f * SampleRate;
199 Объявляет — const float CurrentFrequency = FMath::Clamp(*CutoffFrequencyValue, 0.f, MaxCutoffFrequency);
200 Объявляет — const float CurrentBandwidth = FMath::Max(*BandwidthValue, 0.f);
201 Объявляет — const float CurrentFilterGainDb = FMath::Clamp(*GainDbValue, -90.0f, 20.0f);
204 Если (Filter.GetNumChannels() == 0)
206   Объявляет — constexpr int32 NumChannels = 1;
207   Вызывает Filter.Init(SampleRate, NumChannels, static_cast<Audio::EBiquadFilter::Type>(*FilterTypeValue), CurrentFrequency, CurrentBandwidth, CurrentFilterGainDb)
209 Иначе
211   Вызывает Filter.SetParams(static_cast<Audio::EBiquadFilter::Type>(*FilterTypeValue), CurrentFrequency, CurrentBandwidth, CurrentFilterGainDb)
214 Возвращает true
```

<a id="sym-678667"></a>

## Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 217 · function

```
void Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

Передаёт управление Filter.ArrayCalculateResponseInPlace с аргументами InOutComplexValues. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Filter.ArrayCalculateResponseInPlace(InOutComplexValues)
```

<a id="sym-678668"></a>

## Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 224 · function

```
void Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::Construct(const FArguments & InArgs)
```

AST · строки 224–233

```
226 Вызывает SMetaSoundFilterFrequencyResponsePlot::Construct()
228 Объявляет — constexpr int32 NumChannels = 1;
229 Вызывает Filter.Init(SampleRate, NumChannels)
231 Записывает в CutoffFrequency значение InArgs._CutoffFrequency
232 Записывает в Resonance значение InArgs._Resonance
```

<a id="sym-678669"></a>

## Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 235 · function

```
bool Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::UpdateFilterParams()
```

AST · строки 235–256

```
238 Объявляет — const TOptional<float> CutoffFrequencyValue = CutoffFrequency.Get();
239 Объявляет — const TOptional<float> ResonanceValue = Resonance.Get();
240 Если (!CutoffFrequencyValue.IsSet() || !ResonanceValue.IsSet())
242   Возвращает false
245 Объявляет — const float MaxCutoffFrequency = 0.5f * SampleRate;
246 Объявляет — const float CurrentFrequency = FMath::Clamp(*CutoffFrequencyValue, 0.f, MaxCutoffFrequency);
247 Объявляет — const float CurrentResonance = FMath::Clamp(*ResonanceValue, 1.0f, 10.0f);
250 Вызывает Filter.SetQ(CurrentResonance)
251 Вызывает Filter.SetFrequency(CurrentFrequency)
253 Вызывает Filter.Update()
255 Возвращает true
```

<a id="sym-678670"></a>

## Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 258 · function

```
void Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

Передаёт управление Filter.ArrayCalculateResponseInPlace с аргументами InOutComplexValues. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает Filter.ArrayCalculateResponseInPlace(InOutComplexValues)
```

<a id="sym-678671"></a>

## Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 265 · function

```
void Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::Construct(const FArguments & InArgs)
```

AST · строки 265–273

```
267 Вызывает SMetaSoundFilterFrequencyResponsePlot::Construct()
269 Объявляет — constexpr int32 NumChannels = 1;
270 Вызывает Filter.Init(SampleRate, NumChannels)
272 Записывает в CutoffFrequency значение InArgs._CutoffFrequency
```

<a id="sym-678672"></a>

## Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 275 · function

```
bool Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::UpdateFilterParams()
```

AST · строки 275–290

```
278 Объявляет — const TOptional<float> Frequency = CutoffFrequency.Get();
279 Если (!Frequency.IsSet())
281   Возвращает false
284 Объявляет — const float ClampedFreq = FMath::Clamp(0.0f, *Frequency, SampleRate);
287 Вызывает Filter.StartFrequencyInterpolation(ClampedFreq)
289 Возвращает true
```

<a id="sym-678673"></a>

## Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 292 · function

```
void Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

Передаёт управление Filter.ArrayCalculateResponseInPlace с аргументами InOutComplexValues. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает Filter.ArrayCalculateResponseInPlace(InOutComplexValues)
```

<a id="sym-678674"></a>

## Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 299 · function

```
void Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::Construct(const FArguments & InArgs)
```

AST · строки 299–307

```
301 Вызывает SMetaSoundFilterFrequencyResponsePlot::Construct()
303 Объявляет — constexpr int32 NumChannels = 1;
304 Вызывает Filter.Init(SampleRate, NumChannels)
306 Записывает в CutoffFrequency значение InArgs._CutoffFrequency
```

<a id="sym-678675"></a>

## Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 309 · function

```
bool Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::UpdateFilterParams()
```

AST · строки 309–324

```
312 Объявляет — const TOptional<float> Frequency = CutoffFrequency.Get();
313 Если (!Frequency.IsSet())
315   Возвращает false
318 Объявляет — const float ClampedFreq = FMath::Clamp(0.0f, *Frequency, SampleRate);
321 Вызывает Filter.StartFrequencyInterpolation(ClampedFreq)
323 Возвращает true
```

<a id="sym-678676"></a>

## Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 326 · function

```
void Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

Передаёт управление Filter.ArrayCalculateResponseInPlace с аргументами InOutComplexValues. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает Filter.ArrayCalculateResponseInPlace(InOutComplexValues)
```

<a id="sym-678677"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SMetaSoundStateVariableFilterFrequencyResponsePlot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 338 · function

```
Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SMetaSoundStateVariableFilterFrequencyResponsePlot()
```

AST · строки 338–343

```
339 Инициализирует — : DisplayedFilterResponse(LowPassFilter)
341 Объявляет — constexpr int32 NumChannels = 1;
342 Вызывает Filter.Init(SampleRate, NumChannels)
```

<a id="sym-678678"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 345 · function

```
void Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::Construct(const FArguments & InArgs,UMetasoundEditorGraphNode * InMetaSoundNode)
```

AST · строки 345–354

```
347 Вызывает SMetaSoundFilterFrequencyResponsePlot::Construct()
349 Записывает в CutoffFrequency значение InArgs._CutoffFrequency
350 Записывает в Resonance значение InArgs._Resonance
351 Записывает в BandStopControl значение InArgs._BandStopControl
353 Записывает в MetaSoundNode значение InMetaSoundNode
```

<a id="sym-678679"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 356 · function

```
bool Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::UpdateFilterParams()
```

AST · строки 356–420

```
358 Объявляет — using namespace SMetasoundFilterFrequencyResponsePlotsPrivate;
360 Объявляет — const TStrongObjectPtr<UMetasoundEditorGraphNode> GraphNode = MetaSoundNode.Pin();
361 Если (!GraphNode.IsValid())
363   Возвращает false
367 Объявляет — UEdGraphPin** FirstConnectedAudioOutputPin = GraphNode->Pins.FindByPredicate(IsConnectedAudioOutputPin);
368 Если (FirstConnectedAudioOutputPin != nullptr)
370   Перебор — for (UEdGraphPin* Pin : GraphNode->Pins)
372     Объявляет — const bool bIsPinConnected = !Pin->LinkedTo.IsEmpty();
373     Если (Pin->PinName == DisplayedFilterResponse && !bIsPinConnected)
375       Записывает в DisplayedFilterResponse значение (*FirstConnectedAudioOutputPin)->PinName
381 Если (DisplayedFilterResponse == LowPassFilter)
383   Вызывает Filter.SetFilterType(Audio::EFilter::LowPass)
385 Иначе
385   Если (DisplayedFilterResponse == HighPassFilter)
387     Вызывает Filter.SetFilterType(Audio::EFilter::HighPass)
389   Иначе
389     Если (DisplayedFilterResponse == BandPass)
391       Вызывает Filter.SetFilterType(Audio::EFilter::BandPass)
393     Иначе
393       Если (DisplayedFilterResponse == BandStop)
395         Вызывает Filter.SetFilterType(Audio::EFilter::BandStop)
399 Объявляет — const TOptional<float> CutoffFrequencyValue = CutoffFrequency.Get();
400 Объявляет — const TOptional<float> ResonanceValue = Resonance.Get();
401 Объявляет — const TOptional<float> BandStopControlValue = BandStopControl.Get();
402 Если (!CutoffFrequencyValue.IsSet() || !ResonanceValue.IsSet() || !BandStopControl.IsSet())
404   Возвращает false
407 Объявляет — const float MaxCutoffFrequency = 0.5f * SampleRate;
408 Объявляет — const float CurrentFrequency = FMath::Clamp(*CutoffFrequencyValue, 0.f, MaxCutoffFrequency);
409 Объявляет — const float CurrentResonance = FMath::Clamp(*ResonanceValue, 0.f, 10.f);
410 Объявляет — const float CurrentBandStopControl = FMath::Clamp(*BandStopControlValue, 0.f, 1.f);
413 Вызывает Filter.SetQ(CurrentResonance)
414 Вызывает Filter.SetFrequency(CurrentFrequency)
415 Вызывает Filter.SetBandStopControl(CurrentBandStopControl)
417 Вызывает Filter.Update()
419 Возвращает true
```

<a id="sym-678680"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 422 · function

```
void Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

Передаёт управление Filter.ArrayCalculateResponseInPlace с аргументами InOutComplexValues. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает Filter.ArrayCalculateResponseInPlace(InOutComplexValues)
```

<a id="sym-678681"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ExtendSpectrumPlotContextMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 427 · function

```
void Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ExtendSpectrumPlotContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 427–444

```
429 Объявляет — using namespace SMetasoundFilterFrequencyResponsePlotsPrivate;
431 Объявляет — const TStrongObjectPtr<UMetasoundEditorGraphNode> GraphNode = MetaSoundNode.Pin();
432 Если (GraphNode.IsValid())
435   Объявляет — const int NumConnectedAudioOutputPins = Algo::CountIf(GraphNode->Pins, IsConnectedAudioOutputPin);
436   Если (NumConnectedAudioOutputPins == 0 || NumConnectedAudioOutputPins > 1)
438     Вызывает MenuBuilder.AddSubMenu( LOCTEXT("DisplayedFilterResponse", "Displayed Filter Response"), FText(), FNewMenuDelegate::CreateSP(this, &SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu))
```

<a id="sym-678682"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 446 · function

```
void Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu(FMenuBuilder & SubMenu)
```

AST · строки 446–478

```
448 Объявляет — using namespace SMetasoundFilterFrequencyResponsePlotsPrivate;
450 Объявляет — const TStrongObjectPtr<UMetasoundEditorGraphNode> GraphNode = MetaSoundNode.Pin();
451 Если (GraphNode.IsValid())
454   Объявляет — const bool bHasConnectedAudioOutputPins = GraphNode->Pins.ContainsByPredicate(IsConnectedAudioOutputPin);
455   Перебор — for (UEdGraphPin* Pin : GraphNode->Pins)
457     Объявляет — const bool bIsAudioOutputPin = Pin->Direction == EGPD_Output && Pin->PinType.PinCategory == FMetaSoundGraphPanelPinFactory::PinCategoryAudio;
458     Если (bIsAudioOutputPin)
460       Объявляет — const bool bIsPinConnected = !Pin->LinkedTo.IsEmpty();
461       Если (bIsPinConnected || !bHasConnectedAudioOutputPins)
463         Вызывает SubMenu.AddMenuEntry( FText::FromName(Pin->PinName), FText::FromString(Pin->PinToolTip), FSlateIcon(), FUIAction( FExecuteAction::CreateSPLambda(this, [this, PinName = Pin->PinName]() { DisplayedFilterResponse = PinName; }), FCanExecuteAction(), FIsActionChecked::CreateSPLambda(this, [this, PinName = Pin->PinName]() { return DisplayedFilterResponse == PinName; }) ), NAME_None, EUserInterfaceActionType::ToggleButton)
```

<a id="sym-678683"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu::__anon852ee2e50302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 468 · function

```
Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu::__anon852ee2e50302()
```

Лямбда AST · строки 468–468

```
468 Захват лямбды — [this, PinName = Pin->PinName]
468 Записывает в DisplayedFilterResponse значение PinName
```

<a id="sym-678684"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu::__anon852ee2e50402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.cpp, строка 470 · function

```
Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu::__anon852ee2e50402()
```

Лямбда AST · строки 470–470

```
470 Захват лямбды — [this, PinName = Pin->PinName]
470 Возвращает DisplayedFilterResponse == PinName
```

<a id="sym-678685"></a>

## Metasound::Editor::CreateMetaSoundBiquadFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 13 · prototype

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundBiquadFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-0679.md#sym-678654)

<a id="sym-678686"></a>

## Metasound::Editor::CreateMetaSoundLadderFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 14 · prototype

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundLadderFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-0679.md#sym-678655)

<a id="sym-678687"></a>

## Metasound::Editor::CreateMetaSoundOnePoleHighPassFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 15 · prototype

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundOnePoleHighPassFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-0679.md#sym-678656)

<a id="sym-678688"></a>

## Metasound::Editor::CreateMetaSoundOnePoleLowPassFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 16 · prototype

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundOnePoleLowPassFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-0679.md#sym-678657)

<a id="sym-678689"></a>

## Metasound::Editor::CreateMetaSoundStateVariableFilterGraphNodeVisualizationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 17 · prototype

```
TSharedRef<SWidget> Metasound::Editor::CreateMetaSoundStateVariableFilterGraphNodeVisualizationWidget(const FCreateGraphNodeVisualizationWidgetParams & InParams)
```

[Разбор связанной реализации](symbols-0679.md#sym-678658)

<a id="sym-678690"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 25 · prototype

```
void Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Construct()
```

[Разбор связанной реализации](symbols-0679.md#sym-678659)

<a id="sym-678691"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::~SMetaSoundFilterFrequencyResponsePlot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 26 · prototype

```
Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::~SMetaSoundFilterFrequencyResponsePlot()
```

[Разбор связанной реализации](symbols-0679.md#sym-678662)

<a id="sym-678692"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 30 · prototype

```
bool Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::UpdateFilterParams()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-678693"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 33 · prototype

```
void Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-678694"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::ExtendSpectrumPlotContextMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 36 · function

```
void Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::ExtendSpectrumPlotContextMenu(FMenuBuilder & MenuBuilder)
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-678695"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Tick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 39 · prototype

```
void Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0679.md#sym-678663)

Комментарий исходника

```
Begin SWidget overrides.
```

<a id="sym-678696"></a>

## Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::GetAudioSpectrumData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 45 · prototype

```
FAudioPowerSpectrumData Metasound::Editor::SMetaSoundFilterFrequencyResponsePlot::GetAudioSpectrumData()
```

[Разбор связанной реализации](symbols-0679.md#sym-678664)

<a id="sym-678697"></a>

## Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 58 · function

```
Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS(SMetaSoundBiquadFilterFrequencyResponsePlot)
```

AST · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-678698"></a>

## Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::SLATE_ATTRIBUTE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 60 · prototype

```
Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::SLATE_ATTRIBUTE(TOptional<Audio::EBiquadFilter::Type>,FilterType)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-678699"></a>

## Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 69 · prototype

```
bool Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::UpdateFilterParams()
```

[Разбор связанной реализации](symbols-0679.md#sym-678666)

<a id="sym-678700"></a>

## Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 70 · prototype

```
void Metasound::Editor::SMetaSoundBiquadFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678667)

<a id="sym-678701"></a>

## Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 85 · function

```
Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS(SMetaSoundLadderFilterFrequencyResponsePlot)
```

AST · строки 85–86

```
86 Пустое тело функции.
```

<a id="sym-678702"></a>

## Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::SLATE_ATTRIBUTE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 87 · prototype

```
Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::SLATE_ATTRIBUTE(TOptional<float>,CutoffFrequency)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-678703"></a>

## Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 94 · prototype

```
bool Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::UpdateFilterParams()
```

[Разбор связанной реализации](symbols-0679.md#sym-678669)

<a id="sym-678704"></a>

## Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 95 · prototype

```
void Metasound::Editor::SMetaSoundLadderFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678670)

<a id="sym-678705"></a>

## Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 108 · function

```
Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS(SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot)
```

AST · строки 108–109

```
109 Пустое тело функции.
```

<a id="sym-678706"></a>

## Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::SLATE_ATTRIBUTE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 110 · prototype

```
Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::SLATE_ATTRIBUTE(TOptional<float>,CutoffFrequency)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-678707"></a>

## Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 116 · prototype

```
bool Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::UpdateFilterParams()
```

[Разбор связанной реализации](symbols-0679.md#sym-678672)

<a id="sym-678708"></a>

## Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 117 · prototype

```
void Metasound::Editor::SMetaSoundOnePoleHighPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678673)

<a id="sym-678709"></a>

## Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 128 · function

```
Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS(SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot)
```

AST · строки 128–129

```
129 Пустое тело функции.
```

<a id="sym-678710"></a>

## Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::SLATE_ATTRIBUTE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 130 · prototype

```
Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::SLATE_ATTRIBUTE(TOptional<float>,CutoffFrequency)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-678711"></a>

## Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 136 · prototype

```
bool Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::UpdateFilterParams()
```

[Разбор связанной реализации](symbols-0679.md#sym-678675)

<a id="sym-678712"></a>

## Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 137 · prototype

```
void Metasound::Editor::SMetaSoundOnePoleLowPassFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678676)

<a id="sym-678713"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SMetaSoundStateVariableFilterFrequencyResponsePlot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 148 · prototype

```
Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SMetaSoundStateVariableFilterFrequencyResponsePlot()
```

[Разбор связанной реализации](symbols-0679.md#sym-678677)

<a id="sym-678714"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 150 · function

```
Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SLATE_BEGIN_ARGS(SMetaSoundStateVariableFilterFrequencyResponsePlot)
```

AST · строки 150–151

```
151 Пустое тело функции.
```

<a id="sym-678715"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SLATE_ATTRIBUTE

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 152 · prototype

```
Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::SLATE_ATTRIBUTE(TOptional<float>,CutoffFrequency)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-678716"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::UpdateFilterParams

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 160 · prototype

```
bool Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::UpdateFilterParams()
```

[Разбор связанной реализации](symbols-0679.md#sym-678679)

<a id="sym-678717"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 161 · prototype

```
void Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ArrayCalculateFilterResponseInPlace(TArrayView<float> InOutComplexValues) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678680)

<a id="sym-678718"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ExtendSpectrumPlotContextMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 162 · prototype

```
void Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::ExtendSpectrumPlotContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0679.md#sym-678681)

<a id="sym-678719"></a>

## Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundFilterFrequencyResponsePlots.h, строка 165 · prototype

```
void Metasound::Editor::SMetaSoundStateVariableFilterFrequencyResponsePlot::BuildFilterOutputSubMenu(FMenuBuilder & SubMenu)
```

[Разбор связанной реализации](symbols-0679.md#sym-678682)

<a id="sym-678720"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 14 · function

```
void Metasound::Editor::SMetasoundGraphEnumPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 14–18

```
16 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
17 Вызывает CacheAccessType()
```

<a id="sym-678721"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::GetDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 20 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundGraphEnumPin::GetDefaultValueWidget()
```

AST · строки 20–47

```
23 Объявляет — TArray< TSharedPtr<int32> > ComboItems;
24 Вызывает GenerateComboBoxIndexes(ComboItems)
28 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(ComboBox, SPinComboBox) .ComboItemList(ComboItems) .VisibleText(this, &SMetasoundGraphEnumPin::OnGetText) .OnSelectionChanged(this, &SMetasoundGraphEnumPin::ComboBoxSelectionChanged) .IsEnabled(this, &SGraphPin::GetDefaultValueIsEditable) .Visibility(this, &SGraphPin::GetDefaultValueVisibility) .OnGetDisplayName(this, &SMetasoundGraphEnumPin::OnGetFriendlyName) .OnGetTooltip(this, &SMetasoundGraphEnumPin::OnGetTooltip) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateResetToDefaultWidget() ]
```

<a id="sym-678722"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::FindEnumInterfaceFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 50 · function

```
TSharedPtr<const Frontend::IEnumDataTypeInterface> Metasound::Editor::SMetasoundGraphEnumPin::FindEnumInterfaceFromPin(UEdGraphPin * InPin)
```

AST · строки 50–63

```
52 Объявляет — using namespace Frontend;
53 Если (const UMetasoundEditorGraphNode* MetasoundEditorNode = Cast<UMetasoundEditorGraphNode>(InPin->GetOwningNode()))
55   Объявляет — const UMetaSoundBuilderBase& Builder = MetasoundEditorNode->GetBuilderChecked();
56   Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(Builder.GetConstBuilder(), InPin))
58     Объявляет — const FName DataType = Vertex->TypeName;
59     Возвращает IDataTypeRegistry::Get().GetEnumInterfaceForDataType(DataType)
62 Возвращает nullptr
```

<a id="sym-678723"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::OnGetText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 65 · function

```
FString Metasound::Editor::SMetasoundGraphEnumPin::OnGetText() const
```

AST · строки 65–81

```
67 Объявляет — using namespace Frontend;
69 Если (const TSharedPtr<const IEnumDataTypeInterface> EnumInterface = FindEnumInterfaceFromPin(GraphPinObj); EnumInterface.IsValid())
71   Если (GetPinObj())
73     Объявляет — const int32 SelectedValue = FCString::Atoi(*GraphPinObj->GetDefaultAsString());
74     Если (TOptional<IEnumDataTypeInterface::FGenericInt32Entry> Result = EnumInterface->FindByValue(SelectedValue); Result.IsSet() )
76       Возвращает Result->DisplayName.ToString()
80 Возвращает {}
```

<a id="sym-678724"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::GenerateComboBoxIndexes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 83 · function

```
void Metasound::Editor::SMetasoundGraphEnumPin::GenerateComboBoxIndexes(TArray<TSharedPtr<int32>> & OutComboBoxIndexes)
```

AST · строки 83–94

```
85 Объявляет — using namespace Frontend;
86 Если (const TSharedPtr<const IEnumDataTypeInterface> EnumInterface = FindEnumInterfaceFromPin(GraphPinObj); EnumInterface.IsValid())
88   Объявляет — const TArray<IEnumDataTypeInterface::FGenericInt32Entry>& Entries = EnumInterface->GetAllEntries();
89   Цикл — for (int32 i = 0; i < Entries.Num(); ++i)
91     Вызывает OutComboBoxIndexes.Add(MakeShared<int32>(i))
```

<a id="sym-678725"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::ComboBoxSelectionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 96 · function

```
void Metasound::Editor::SMetasoundGraphEnumPin::ComboBoxSelectionChanged(TSharedPtr<int32> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 96–130

```
98 Объявляет — using namespace Frontend;
100 Если (const TSharedPtr<const IEnumDataTypeInterface> EnumInterface = FindEnumInterfaceFromPin(SGraphPin::GetPinObj()); EnumInterface.IsValid())
102   Объявляет — const TArray<IEnumDataTypeInterface::FGenericInt32Entry>& Entries = EnumInterface->GetAllEntries();
104   Если (NewSelection.IsValid() && Entries.IsValidIndex(*NewSelection))
106     Объявляет — const int32 EnumValue = Entries[*NewSelection].Value;
107     Объявляет — const FString EnumValueString = FString::FromInt(EnumValue);
108     Если (GraphPinObj->GetDefaultAsString() != EnumValueString)
110       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("MetaSoundEditor", "ChangeEnumPinValue", "Change MetaSound Node Default Input Enum Value"));
111       Вызывает GraphPinObj->Modify()
113       Если (UMetasoundEditorGraphNode* MetaSoundNode = Cast<UMetasoundEditorGraphNode>(GraphPinObj->GetOwningNode()))
115         Если (UMetasoundEditorGraph* Graph = Cast<UMetasoundEditorGraph>(MetaSoundNode->GetGraph()))
117           Вызывает Graph->Modify()
118           Вызывает Graph->GetMetasoundChecked().Modify()
123       Если (ensure(GraphPinObj->GetSchema()))
125         Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, EnumValueString)
```

<a id="sym-678726"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::OnGetFriendlyName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 132 · function

```
FText Metasound::Editor::SMetasoundGraphEnumPin::OnGetFriendlyName(int32 EnumIndex)
```

AST · строки 132–144

```
134 Объявляет — using namespace Frontend;
136 Если (const TSharedPtr<const IEnumDataTypeInterface> Interface = FindEnumInterfaceFromPin(GetPinObj()); Interface.IsValid())
138   Объявляет — const TArray<IEnumDataTypeInterface::FGenericInt32Entry>& Entries = Interface->GetAllEntries();
139   Вызывает check(Entries.IsValidIndex(EnumIndex))
141   Возвращает Entries[EnumIndex].DisplayName
143 Возвращает {}
```

<a id="sym-678727"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::OnGetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.cpp, строка 146 · function

```
FText Metasound::Editor::SMetasoundGraphEnumPin::OnGetTooltip(int32 EnumIndex)
```

AST · строки 146–158

```
148 Объявляет — using namespace Frontend;
150 Если (const TSharedPtr<const IEnumDataTypeInterface> Interface = FindEnumInterfaceFromPin(GraphPinObj))
152   Объявляет — const TArray<IEnumDataTypeInterface::FGenericInt32Entry>& Entries = Interface->GetAllEntries();
153   Вызывает check(Entries.IsValidIndex(EnumIndex))
155   Возвращает Entries[EnumIndex].Tooltip
157 Возвращает {}
```

<a id="sym-678728"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 23 · function

```
Metasound::Editor::SMetasoundGraphEnumPin::SLATE_BEGIN_ARGS(SMetasoundGraphEnumPin)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-678729"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 26 · prototype

```
Metasound::Editor::SMetasoundGraphEnumPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-678730"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::FindEnumInterfaceFromPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 30 · prototype

```
TSharedPtr<const Metasound::Frontend::IEnumDataTypeInterface> Metasound::Editor::SMetasoundGraphEnumPin::FindEnumInterfaceFromPin(UEdGraphPin * InPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-678731"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::GetDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 33 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundGraphEnumPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0679.md#sym-678721)

<a id="sym-678732"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::OnGetText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 38 · prototype

```
FString Metasound::Editor::SMetasoundGraphEnumPin::OnGetText() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678723)

<a id="sym-678733"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::GenerateComboBoxIndexes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 40 · prototype

```
void Metasound::Editor::SMetasoundGraphEnumPin::GenerateComboBoxIndexes(TArray<TSharedPtr<int32>> & OutComboBoxIndexes)
```

[Разбор связанной реализации](symbols-0679.md#sym-678724)

<a id="sym-678734"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::ComboBoxSelectionChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 42 · prototype

```
void Metasound::Editor::SMetasoundGraphEnumPin::ComboBoxSelectionChanged(TSharedPtr<int32> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0679.md#sym-678725)

<a id="sym-678735"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::OnGetFriendlyName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 44 · prototype

```
FText Metasound::Editor::SMetasoundGraphEnumPin::OnGetFriendlyName(int32 EnumIndex)
```

[Разбор связанной реализации](symbols-0679.md#sym-678726)

<a id="sym-678736"></a>

## Metasound::Editor::SMetasoundGraphEnumPin::OnGetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphEnumPin.h, строка 46 · prototype

```
FText Metasound::Editor::SMetasoundGraphEnumPin::OnGetTooltip(int32 EnumIndex)
```

[Разбор связанной реализации](symbols-0679.md#sym-678727)

<a id="sym-678737"></a>

## Metasound::Editor::SMetaSoundGraphNode::~SMetaSoundGraphNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 74 · function

```
Metasound::Editor::SMetaSoundGraphNode::~SMetaSoundGraphNode()
```

AST · строки 74–107

```
77 Объявляет — UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
78 Если (UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(&Node))
80   Если (UMetasoundEditorGraphMember* GraphMember = MemberNode->GetMember())
84     Если (bIsInputWidgetTransacting)
86       Вызывает GEditor->EndTransaction()
87       Если (UMetasoundEditorGraph* Graph = GraphMember->GetOwningGraph())
89         Объявляет — constexpr bool bPostTransaction = false;
90         Вызывает GraphMember->UpdateFrontendDefaultLiteral(bPostTransaction)
91         Вызывает FGraphBuilder::GetOutermostMetaSoundChecked(*Graph).GetModifyContext().AddMemberIDsModified({ GraphMember->GetMemberID() })
95     Если (UMetasoundEditorGraphMemberDefaultFloat* DefaultFloat = Cast<UMetasoundEditorGraphMemberDefaultFloat>(GraphMember->GetLiteral()))
97       Вызывает DefaultFloat->OnDefaultValueChanged.Remove(InputSliderOnValueChangedDelegateHandle)
98       Вызывает DefaultFloat->OnRangeChanged.Remove(InputSliderOnRangeChangedDelegateHandle)
101     Иначе
101       Если (UMetasoundEditorGraphMemberDefaultBool* DefaultBool = Cast<UMetasoundEditorGraphMemberDefaultBool>(GraphMember->GetLiteral()))
103         Вызывает DefaultBool->OnDefaultStateChanged.Remove(InputButtonOnStateChangedDelegateHandle)
```

<a id="sym-678738"></a>

## Metasound::Editor::SMetaSoundGraphNode::IsVariableAccessor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 109 · function

```
bool Metasound::Editor::SMetaSoundGraphNode::IsVariableAccessor() const
```

AST · строки 109–113

```
111 Возвращает ClassType == EMetasoundFrontendClassType::VariableAccessor || ClassType == EMetasoundFrontendClassType::VariableDeferredAccessor
```

<a id="sym-678739"></a>

## Metasound::Editor::SMetaSoundGraphNode::IsVariableMutator

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 115 · function

```
bool Metasound::Editor::SMetaSoundGraphNode::IsVariableMutator() const
```

Результат определяет оператор == для левого операнда ClassType и правого операнда EMetasoundFrontendClassType::VariableMutator.

AST · строки 115–118

```
117 Возвращает ClassType == EMetasoundFrontendClassType::VariableMutator
```

<a id="sym-678740"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetShadowBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 120 · function

```
const FSlateBrush * Metasound::Editor::SMetaSoundGraphNode::GetShadowBrush(bool bSelected) const
```

AST · строки 120–128

```
122 Если (IsVariableAccessor() || IsVariableMutator())
124   Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.VarNode.ShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.VarNode.Shadow"))
127 Возвращает SGraphNode::GetShadowBrush(bSelected)
```

<a id="sym-678741"></a>

## Metasound::Editor::SMetaSoundGraphNode::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 130 · function

```
void Metasound::Editor::SMetaSoundGraphNode::Construct(const FArguments & InArgs,class UEdGraphNode * InNode)
```

AST · строки 130–138

```
132 Записывает в GraphNode значение InNode
133 Объявляет — Frontend::FConstNodeHandle NodeHandle = GetMetaSoundNode().GetConstNodeHandle();
134 Записывает в ClassType значение NodeHandle->GetClassMetadata().GetType()
136 Вызывает SetCursor(EMouseCursor::CardinalCross)
137 Вызывает UpdateGraphNode()
```

<a id="sym-678742"></a>

## Metasound::Editor::SMetaSoundGraphNode::ExecuteTrigger

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 140 · function

```
void Metasound::Editor::SMetaSoundGraphNode::ExecuteTrigger(UMetasoundEditorGraphMemberDefaultLiteral & Literal)
```

AST · строки 140–165

```
142 Объявляет — UMetasoundEditorGraphMember* Member = Literal.FindMember();
143 Если (!ensure(Member))
145   Завершает вызов без значения
148 Если (UMetasoundEditorGraph* Graph = Member->GetOwningGraph())
150   Если (!Graph->IsPreviewing())
152     Объявляет — TSharedPtr<FEditor> MetaSoundEditor = FGraphBuilder::GetEditorForMetasound(Graph->GetMetasoundChecked());
153     Если (!MetaSoundEditor.IsValid())
155       Завершает вызов без значения
157     Вызывает MetaSoundEditor->Play()
161 Если (UAudioComponent* PreviewComponent = GEditor->GetPreviewAudioComponent())
163   Вызывает PreviewComponent->SetTriggerParameter(Member->GetMemberName())
```

<a id="sym-678743"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetSimulationVisibilityAttribute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 167 · function

```
TAttribute<EVisibility> Metasound::Editor::SMetaSoundGraphNode::GetSimulationVisibilityAttribute() const
```

AST · строки 167–205

```
169 Возвращает TAttribute<EVisibility>::CreateSPLambda(AsShared(), [this]() { using namespace Frontend; if (const UMetasoundEditorGraphMemberNode* Node = Cast<UMetasoundEditorGraphMemberNode>(&GetMetaSoundNode())) { if (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(Node->GetMember())) { if (const UMetasoundEditorGraph* Graph = Vertex->GetOwningGraph()) { if (!Graph->IsPreviewing()) { return EVisibility::Hidden; } } // Don't enable trigger simulation widget if its a trigger provided by an interface // that does not support transmission. FName RouterName; if (IInterfaceRegistry::Get().FindInterfaceRouter(Vertex->GetInterfaceVersion(), RouterName) && RouterName != Audio::IParameterTransmitter::RouterName) { return EVisibility::Hidden; } else if (const UMetasoundEditorGraphMemberDefaultLiteral* Literal = Vertex->GetLiteral()) { if (!Literal) { return EVisibility::Hidden; } } } } return EVisibility::Visible; })
```

<a id="sym-678744"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetSimulationVisibilityAttribute::__anonc2fa69c40102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 170 · function

```
Metasound::Editor::SMetaSoundGraphNode::GetSimulationVisibilityAttribute::__anonc2fa69c40102()
```

Лямбда AST · строки 170–204

```
169 Захват лямбды — [this]
171 Объявляет — using namespace Frontend;
173 Если (const UMetasoundEditorGraphMemberNode* Node = Cast<UMetasoundEditorGraphMemberNode>(&GetMetaSoundNode()))
175   Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(Node->GetMember()))
177     Если (const UMetasoundEditorGraph* Graph = Vertex->GetOwningGraph())
179       Если (!Graph->IsPreviewing())
181         Возвращает EVisibility::Hidden
187     Объявляет — FName RouterName;
188     Если (IInterfaceRegistry::Get().FindInterfaceRouter(Vertex->GetInterfaceVersion(), RouterName) && RouterName != Audio::IParameterTransmitter::RouterName)
191       Возвращает EVisibility::Hidden
193     Иначе
193       Если (const UMetasoundEditorGraphMemberDefaultLiteral* Literal = Vertex->GetLiteral())
195         Если (!Literal)
197           Возвращает EVisibility::Hidden
203 Возвращает EVisibility::Visible
```

<a id="sym-678745"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTriggerSimulationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 207 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTriggerSimulationWidget(UMetasoundEditorGraphMemberDefaultLiteral & InputLiteral,TAttribute<EVisibility> && InVisibility,TAttribute<bool> && InEnablement,const FText * InToolTip)
```

AST · строки 207–245

```
209 Объявляет — const FText ToolTip = InToolTip ? *InToolTip : LOCTEXT("MetasoundGraphNode_TriggerTestToolTip", "Executes trigger if currently previewing MetaSound.");
213 Объявляет — TSharedPtr<SButton> SimulationButton;
214 Объявляет — TSharedRef<SWidget> SimulationWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(7.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(SimulationButton, SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([LiteralPtr = TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultLiteral>(&InputLiteral)]() { if (LiteralPtr.IsValid()) { ExecuteTrigger(*LiteralPtr.Get()); } return FReply::Handled(); }) .ToolTipText(ToolTip) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(0) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] .Visibility(MoveTemp(InVisibility)) ];
242 Вызывает SimulationButton->SetEnabled(MoveTemp(InEnablement))
244 Возвращает SimulationWidget
```

<a id="sym-678746"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTriggerSimulationWidget::__anonc2fa69c40202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 223 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateTriggerSimulationWidget::__anonc2fa69c40202()
```

Лямбда AST · строки 223–229

```
222 Захват лямбды — [LiteralPtr = TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultLiteral>(&InputLiteral)]
224 Если (LiteralPtr.IsValid())
226   Вызывает ExecuteTrigger(*LiteralPtr.Get())
228 Возвращает FReply::Handled()
```

<a id="sym-678747"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputSideAddButton

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 247 · function

```
void Metasound::Editor::SMetaSoundGraphNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

AST · строки 247–264

```
249 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( LOCTEXT("MetasoundGraphNode_AddPinInputButton", "Add Input"), LOCTEXT("MetasoundGraphNode_AddPinInputButton_Tooltip", "Add an input to the parent Metasound node.") );
254 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
255 Обновляет AddPinPadding.Top операцией += с 6.0f
257 Операция — InputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-678748"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateOutputSideAddButton

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 266 · function

```
void Metasound::Editor::SMetaSoundGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 266–283

```
268 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent( LOCTEXT("MetasoundGraphNode_AddPinOutputButton", "Add Output"), LOCTEXT("MetasoundGraphNode_AddPinOutputButton_Tooltip", "Add an output to the parent Metasound node.") );
273 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
274 Обновляет AddPinPadding.Top операцией += с 6.0f
276 Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-678749"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 285 · function

```
UMetasoundEditorGraphNode & Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundNode() const
```

Границы Ctags · строки 285–288

```
287 Возвращает *CastChecked<UMetasoundEditorGraphNode>(GraphNode)
```

<a id="sym-678750"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreatePinWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 290 · function

```
TSharedPtr<SGraphPin> Metasound::Editor::SMetaSoundGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

AST · строки 290–320

```
292 Объявляет — TSharedPtr<SGraphPin> PinWidget;
294 Если (const UMetasoundEditorGraphSchema* GraphSchema = Cast<const UMetasoundEditorGraphSchema>(InPin->GetSchema()))
297   Если (InPin->PinType.ContainerType != EPinContainerType::None)
299     Записывает в PinWidget значение SNew(SMetasoundGraphPin, InPin)
301   Иначе
303     Записывает в PinWidget значение FMetaSoundGraphPanelPinFactory::GetChecked()->CreatePin(InPin)
307 Если (!PinWidget.IsValid())
309   Записывает в PinWidget значение SNew(SMetasoundGraphPin, InPin)
312 Объявляет — const FSlateBrush* PinConnectedIcon = nullptr;
313 Объявляет — const FSlateBrush* PinDisconnectedIcon = nullptr;
314 Если (FMetaSoundGraphPanelPinFactory::GetChecked()->GetCustomPinIcons(InPin, PinConnectedIcon, PinDisconnectedIcon))
316   Вызывает PinWidget->SetCustomPinIcon(PinConnectedIcon, PinDisconnectedIcon)
319 Возвращает PinWidget
```

<a id="sym-678751"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 322 · function

```
void Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget(UEdGraphPin * InPin)
```

AST · строки 322–386

```
324 Вызывает check(InPin)
327 Объявляет — const FGuid NodeID = GetMetaSoundNode().GetNodeID();
328 Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = GetMetaSoundNode().GetBuilderChecked().GetConstBuilder();
329 Если (const FMetasoundFrontendNode* FrontendNode = Builder.FindNode(NodeID))
331   Объявляет — const FMetasoundFrontendNodeStyle& Style = FrontendNode->Style;
332   Вызывает InPin->SafeSetHidden(Style.bUnconnectedPinsHidden)
334   Если (const FMetasoundFrontendClass* FrontendClass = Builder.FindDependency(FrontendNode->ClassID))
336     Если (InPin->Direction == EGPD_Input)
338       Объявляет — const FMetasoundFrontendVertex* InputVertex = FGraphBuilder::GetPinVertex(Builder, InPin);
339       Объявляет — auto IsPinMetadata = [&InputVertex](const FMetasoundFrontendClassVertex& Vertex) { return Vertex.Name == InputVertex->Name; };
340       Если (const FMetasoundFrontendClassVertex* ClassVertex = FrontendClass->GetInterfaceForNode(*FrontendNode).Inputs.FindByPredicate(IsPinMetadata))
342         Если (ClassVertex->Metadata.bIsAdvancedDisplay != InPin->bAdvancedView)
344           Вызывает FGraphBuilder::RefreshPinMetadata(*InPin, ClassVertex->Metadata.bIsAdvancedDisplay)
348     Иначе
348       Если (InPin->Direction == EGPD_Output)
350         Объявляет — const FMetasoundFrontendVertex* OutputVertex = FGraphBuilder::GetPinVertex(Builder, InPin);
351         Объявляет — auto IsPinMetadata = [&OutputVertex](const FMetasoundFrontendClassVertex& Vertex) { return Vertex.Name == OutputVertex->Name; };
352         Если (const FMetasoundFrontendClassVertex* ClassVertex = FrontendClass->GetInterfaceForNode(*FrontendNode).Outputs.FindByPredicate(IsPinMetadata))
354           Если (ClassVertex->Metadata.bIsAdvancedDisplay != InPin->bAdvancedView)
356             Вызывает FGraphBuilder::RefreshPinMetadata(*InPin, ClassVertex->Metadata.bIsAdvancedDisplay)
361     Объявляет — const bool bShowPin = ShouldPinBeHidden(InPin);
362     Если (bShowPin)
364       Объявляет — TSharedPtr<SGraphPin> NewPin = CreatePinWidget(InPin);
365       Вызывает check(NewPin.IsValid())
367       Если (InPin->Direction == EGPD_Input)
369         Если (!FrontendClass->Style.Display.bShowInputNames)
371           Вызывает NewPin->SetShowLabel(false)
374       Иначе
374         Если (InPin->Direction == EGPD_Output)
376           Если (!FrontendClass->Style.Display.bShowOutputNames)
378             Вызывает NewPin->SetShowLabel(false)
382       Вызывает AddPin(NewPin.ToSharedRef())
```

<a id="sym-678752"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget::__anonc2fa69c40302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 339 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget::__anonc2fa69c40302(const FMetasoundFrontendClassVertex& Vertex)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [&InputVertex]
339 Возвращает Vertex.Name == InputVertex->Name
```

<a id="sym-678753"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget::__anonc2fa69c40402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 351 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget::__anonc2fa69c40402(const FMetasoundFrontendClassVertex& Vertex)
```

Лямбда AST · строки 351–351

```
351 Захват лямбды — [&OutputVertex]
351 Возвращает Vertex.Name == OutputVertex->Name
```

<a id="sym-678754"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateBelowPinControls

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 388 · function

```
void Metasound::Editor::SMetaSoundGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 388–405

```
390 Если (MainBox.IsValid())
392   Объявляет — UMetasoundEditorGraphNode& MetaSoundNode = GetMetaSoundNode();
394   Объявляет — const FName NodeClassName = MetaSoundNode.GetBreadcrumb().ClassName.GetFullName();
395   Объявляет — const FCreateGraphNodeVisualizationWidgetParams CreateParams{ .MetaSoundNode = &MetaSoundNode };
396   Если (TSharedPtr<SWidget> VisualizationWidget = FGraphNodeVisualizationRegistry::Get().CreateVisualizationWidget(NodeClassName, CreateParams))
398     Операция — MainBox->AddSlot() .Padding(1.0f, 0.0f) [ VisualizationWidget.ToSharedRef() ]
```

<a id="sym-678755"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTitleWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 407 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 407–430

```
409 Объявляет — TSharedRef<SWidget> DefaultTitle = SGraphNode::CreateTitleWidget(NodeTitle);
411 Объявляет — const UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
412 Объявляет — const FMetasoundFrontendClass* FrontendClass = Node.GetFrontendClass();
413 Если (!FrontendClass || !FrontendClass->Style.Display.bShowName)
415   Возвращает SNullWidget::NullWidget
418 Объявляет — const TSharedPtr<SHorizontalBox> TitleBoxWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SGraphNode::CreateTitleWidget(NodeTitle) ];
427 Вызывает InlineEditableText->SetColorAndOpacity(TAttribute<FLinearColor>::Create(TAttribute<FLinearColor>::FGetter::CreateSP(this, &SMetaSoundGraphNode::GetNodeTitleColorOverride)))
429 Возвращает TitleBoxWidget.ToSharedRef()
```

<a id="sym-678756"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetOverlayBrushes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 432 · function

```
void Metasound::Editor::SMetaSoundGraphNode::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 432–448

```
434 Объявляет — FName CornerIcon = GetMetaSoundNode().GetCornerIcon();
435 Если (CornerIcon != NAME_None)
438   Если (const FSlateBrush* Brush = FAppStyle::GetBrush(CornerIcon))
440     Объявляет — FOverlayBrushInfo OverlayInfo = { Brush };
443     Записывает в OverlayInfo.OverlayOffset.X значение (WidgetSize.X - (OverlayInfo.Brush->ImageSize.X / 2.f)) - 3.f
444     Записывает в OverlayInfo.OverlayOffset.Y значение (OverlayInfo.Brush->ImageSize.Y / -2.f) + 2.f
445     Вызывает Brushes.Add(MoveTemp(OverlayInfo))
```

<a id="sym-678757"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnCommentBubbleToggled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 450 · function

```
void Metasound::Editor::SMetaSoundGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

AST · строки 450–468

```
452 Объявляет — using namespace Metasound::Engine;
454 Объявляет — UMetasoundEditorGraphNode& EdNode = GetMetaSoundNode();
455 Объявляет — UObject& MetaSound = EdNode.GetMetasoundChecked();
456 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
457 Если (const FMetasoundFrontendNode* Node = Builder.GetConstBuilder().FindNode(EdNode.GetNodeID()))
459   Если (bInCommentBubbleVisible != Node->Style.Display.bCommentVisible)
461     Объявляет — const FScopedTransaction Transaction(LOCTEXT("GraphNodeCommentToggled", "Graph Node Comment Bubble Toggled"));
462     Вызывает MetaSound.Modify()
463     Объявляет — EMetaSoundBuilderResult Result;
464     Записывает в EdNode.bCommentBubbleVisible значение bInCommentBubbleVisible
465     Вызывает Builder.SetNodeCommentVisible(Node->GetID(), bInCommentBubbleVisible, Result)
```

<a id="sym-678758"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnCommentTextCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 470 · function

```
void Metasound::Editor::SMetaSoundGraphNode::OnCommentTextCommitted(const FText & NewComment,ETextCommit::Type CommitInfo)
```

AST · строки 470–489

```
472 Объявляет — using namespace Metasound::Engine;
474 Объявляет — FString NewCommentString = NewComment.ToString();
475 Объявляет — UMetasoundEditorGraphNode& EdNode = GetMetaSoundNode();
476 Объявляет — UObject& MetaSound = EdNode.GetMetasoundChecked();
477 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
478 Если (const FMetasoundFrontendNode* Node = Builder.GetConstBuilder().FindNode(EdNode.GetNodeID()))
480   Если (!Node->Style.Display.Comment.Equals(NewCommentString))
482     Объявляет — const FScopedTransaction Transaction(LOCTEXT("GraphNodeCommentChanged", "Graph Node Comment Changed"));
483     Вызывает MetaSound.Modify()
484     Объявляет — EMetaSoundBuilderResult Result;
485     Записывает в EdNode.NodeComment значение MoveTemp(NewCommentString)
486     Вызывает Builder.SetNodeComment(Node->GetID(), EdNode.NodeComment, Result)
```

<a id="sym-678759"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnAdvancedViewChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 491 · function

```
void Metasound::Editor::SMetaSoundGraphNode::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 491–501

```
493 Если (NewCheckedState == ECheckBoxState::Checked)
495   Если (UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(&GetMetaSoundNode()))
497     Вызывает ExternalNode->HideUnconnectedPins(false)
500 Вызывает SGraphNode::OnAdvancedViewChanged(NewCheckedState)
```

<a id="sym-678760"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetNodeTitleColorOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 503 · function

```
FLinearColor Metasound::Editor::SMetaSoundGraphNode::GetNodeTitleColorOverride() const
```

AST · строки 503–513

```
505 Объявляет — const UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
506 Объявляет — FLinearColor TitleColor = GraphNode->IsDeprecated() ? FLinearColor::Red : Node.GetNodeTitleTextColor();
507 Если (ClassType != EMetasoundFrontendClassType::External)
509   Записывает в TitleColor.A значение FadeCurve.GetLerp()
512 Возвращает TitleColor
```

<a id="sym-678761"></a>

## Metasound::Editor::SMetaSoundGraphNode::SetDefaultTitleAreaWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 515 · function

```
void Metasound::Editor::SMetaSoundGraphNode::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

AST · строки 515–607

```
517 Вызывает SGraphNode::SetDefaultTitleAreaWidget(DefaultTitleAreaWidget)
519 Объявляет — const UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
521 Объявляет — FMetasoundFrontendClassStyleDisplay StyleDisplay;
522 Если (const FMetasoundFrontendClass* FrontendClass = Node.GetFrontendClass())
524   Записывает в StyleDisplay значение FrontendClass->Style.Display
527 Если (!StyleDisplay.bShowName)
529   Вызывает DefaultTitleAreaWidget->SetVisibility(EVisibility::Collapsed)
530   Завершает вызов без значения
533 Вызывает DefaultTitleAreaWidget->ClearChildren()
535 Объявляет — const bool bShowTitleIcon = Node.ShouldShowTitleIcon();
536 Объявляет — const TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
538 Объявляет — const TSharedRef<SWidget> TitleTextBlock = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(bShowTitleIcon ? HAlign_Left : HAlign_Center) [ CreateTitleWidget(NodeTitle) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(bShowTitleIcon ? HAlign_Left : HAlign_Center) [ NodeTitle.ToSharedRef() ];
553 Объявляет — TSharedRef<SWidget> TitleContent = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 6, 0) [ CreateTitleIcon() ] + SHorizontalBox::Slot() .FillWidth(1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ TitleTextBlock ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateTitleRightWidget() ];
577 Объявляет — const TSharedRef<SWidget> MainTitleArea = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.Node.ColorSpill")) .Padding(FMargin(10.f, 5.f, 10.f, 3.f)) .BorderBackgroundColor(Node.GetNodeTitleColor()) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ TitleContent ];
588 Операция — DefaultTitleAreaWidget->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ MainTitleArea ]
595 Операция — DefaultTitleAreaWidget->AddSlot() .VAlign(VAlign_Top) [ SNew(SBorder) .Visibility(EVisibility::HitTestInvisible) .BorderImage( FAppStyle::GetBrush( "Graph.Node.TitleHighlight" ) ) .BorderBackgroundColor( this, &SGraphNode::GetNodeTitleIconColor ) [ SNew(SSpacer) .Size(FVector2D(20,20)) ] ]
```

<a id="sym-678762"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTitleIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 609 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTitleIcon() const
```

AST · строки 609–663

```
611 Объявляет — const UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
612 Если (!Node.ShouldShowTitleIcon())
614   Возвращает SNullWidget::NullWidget
617 Объявляет — const FText& TooltipText = Node.GetNodeTitleIconTooltipText();
618 Объявляет — const bool bShowTooltip = !TooltipText.IsEmpty();
620 Объявляет — TSharedPtr<SToolTip> ToolTip;
621 Если (bShowTooltip)
623   Записывает в ToolTip значение SNew(SToolTip) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 2) [ SNew(STextBlock) .Text(TooltipText) ] ]
637 Возвращает SNew(SBox) .WidthOverride(20.f) .HeightOverride(20.f) .ToolTip(ToolTip) [ SNew(SBorder) .HAlign(HAlign_Fill) .BorderImage_Lambda([]() { static const FSlateRoundedBoxBrush RoundedBoxBrush(FLinearColor::White, 3.f); return &RoundedBoxBrush; }) .BorderBackgroundColor(FLinearColor(0, 0, 0, 0.33f)) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Node.GetNodeTitleIconBrush()) .ColorAndOpacity(FLinearColor::White) ] ] ]
```

<a id="sym-678763"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTitleIcon::__anonc2fa69c40502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 645 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateTitleIcon::__anonc2fa69c40502()
```

Лямбда AST · строки 645–648

```
644 Захват лямбды — []
646 Объявляет — static const FSlateRoundedBoxBrush RoundedBoxBrush(FLinearColor::White, 3.f);
647 Возвращает &RoundedBoxBrush
```

<a id="sym-678764"></a>

## Metasound::Editor::SMetaSoundGraphNode::MoveTo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 665 · function

```
void Metasound::Editor::SMetaSoundGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 665–673

```
667 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
669 Объявляет — UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
670 Вызывает Node.GetMetasoundChecked().Modify()
671 Вызывает Node.UpdateFrontendNodeLocation(FVector2D(NewPosition))
672 Вызывает Node.SyncLocationFromFrontendNode()
```

<a id="sym-678765"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetNodeBodyBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 675 · function

```
const FSlateBrush * Metasound::Editor::SMetaSoundGraphNode::GetNodeBodyBrush() const
```

AST · строки 675–700

```
678 Если (GraphNode)
680   Выбор ветви — switch (ClassType)
682     Ветка EMetasoundFrontendClassType::Variable
683     Ветка EMetasoundFrontendClassType::VariableAccessor
684     Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
685     Ветка EMetasoundFrontendClassType::VariableMutator
687       Возвращает FAppStyle::GetBrush("Graph.VarNode.Body")
690     Ветка EMetasoundFrontendClassType::Input
691     Ветка EMetasoundFrontendClassType::Output
692     Ветка default
695       Выходит из ближайшего цикла или switch — break;
699 Возвращает FAppStyle::GetBrush("Graph.Node.Body")
```

<a id="sym-678766"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetNodeTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 702 · function

```
FText Metasound::Editor::SMetaSoundGraphNode::GetNodeTooltip() const
```

AST · строки 702–726

```
704 Объявляет — FText TooltipText = FText::GetEmpty();
705 Если (GraphNode)
708   Перебор — for (UEdGraphPin* Pin : GraphNode->GetAllPins())
710     Объявляет — TSharedPtr<SGraphPin> PinWidget = FindWidgetForPin(Pin);
712     Если (PinWidget.IsValid() && PinWidget->HasInteractiveTooltip())
714       Возвращает TooltipText
718   Записывает в TooltipText значение GraphNode->GetTooltipText()
719   Если (TooltipText.IsEmpty())
721     Записывает в TooltipText значение GraphNode->GetNodeTitle(ENodeTitleType::FullTitle)
725 Возвращает TooltipText
```

<a id="sym-678767"></a>

## Metasound::Editor::SMetaSoundGraphNode::IsAddPinButtonVisible

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 728 · function

```
EVisibility Metasound::Editor::SMetaSoundGraphNode::IsAddPinButtonVisible() const
```

AST · строки 728–740

```
730 Объявляет — EVisibility DefaultVisibility = SGraphNode::IsAddPinButtonVisible();
731 Если (DefaultVisibility == EVisibility::Visible)
733   Если (!GetMetaSoundNode().CanAddInputPin())
735     Возвращает EVisibility::Collapsed
739 Возвращает DefaultVisibility
```

<a id="sym-678768"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnAddPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 742 · function

```
FReply Metasound::Editor::SMetaSoundGraphNode::OnAddPin()
```

AST · строки 742–747

```
744 Вызывает GetMetaSoundNode().CreateInputPin()
746 Возвращает FReply::Handled()
```

<a id="sym-678769"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetLiteralDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 749 · function

```
FName Metasound::Editor::SMetaSoundGraphNode::GetLiteralDataType() const
```

AST · строки 749–763

```
751 Объявляет — using namespace Frontend;
753 Объявляет — FName TypeName;
756 Объявляет — const UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
757 Вызывает Node.GetConstNodeHandle()->IterateConstOutputs([InTypeName = &TypeName](FConstOutputHandle OutputHandle) { *InTypeName = OutputHandle->GetDataType(); })
762 Возвращает TypeName
```

<a id="sym-678770"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetLiteralDataType::__anonc2fa69c40602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 758 · function

```
Metasound::Editor::SMetaSoundGraphNode::GetLiteralDataType::__anonc2fa69c40602(FConstOutputHandle OutputHandle)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — [InTypeName = &TypeName]
759 Записывает в *InTypeName значение OutputHandle->GetDataType()
```

<a id="sym-678771"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTitleRightWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 765 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTitleRightWidget()
```

AST · строки 765–787

```
767 Объявляет — using namespace Frontend;
769 Объявляет — const FName TypeName = GetLiteralDataType();
770 Если (TypeName == Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>())
772   Если (UMetasoundEditorGraphMemberNode* Node = Cast<UMetasoundEditorGraphMemberNode>(&GetMetaSoundNode()))
774     Если (UMetasoundEditorGraphInput* Input = Cast<UMetasoundEditorGraphInput>(Node->GetMember()))
776       Если (UMetasoundEditorGraphMemberDefaultLiteral* Literal = Input->GetLiteral())
778         Объявляет — TAttribute<EVisibility> SimVisibility = GetSimulationVisibilityAttribute();
779         Объявляет — TAttribute<bool> SimEnablement = true;
780         Возвращает CreateTriggerSimulationWidget(*Literal, MoveTemp(SimVisibility), MoveTemp(SimEnablement))
786 Возвращает SGraphNode::CreateTitleRightWidget()
```

<a id="sym-678772"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 789 · function

```
UMetasoundEditorGraphMember * Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMember()
```

AST · строки 789–797

```
791 Если (UMetasoundEditorGraphMemberNode* MemberNode = GetMetaSoundMemberNode())
793   Возвращает MemberNode->GetMember()
796 Возвращает nullptr
```

<a id="sym-678773"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 799 · function

```
TAttribute<bool> Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetEnabled() const
```

AST · строки 799–809

```
801 Возвращает TAttribute<bool>::Create([this]() { if (const UMetasoundEditorGraphMemberNode* Node = GetMetaSoundMemberNode()) { return Node->EnableInteractWidgets(); } return false; })
```

<a id="sym-678774"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetEnabled::__anonc2fa69c40702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 802 · function

```
Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetEnabled::__anonc2fa69c40702()
```

Лямбда AST · строки 802–808

```
801 Захват лямбды — [this]
803 Если (const UMetasoundEditorGraphMemberNode* Node = GetMetaSoundMemberNode())
805   Возвращает Node->EnableInteractWidgets()
807 Возвращает false
```

<a id="sym-678775"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 811 · function

```
FText Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetTooltip() const
```

AST · строки 811–818

```
813 Если (const UMetasoundEditorGraphMemberNode* Node = GetMetaSoundMemberNode())
815   Возвращает Node->GetTooltipText()
817 Возвращает FText()
```

<a id="sym-678776"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMemberNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 820 · function

```
UMetasoundEditorGraphMemberNode * Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMemberNode() const
```

AST · строки 820–823

```
822 Возвращает Cast<UMetasoundEditorGraphMemberNode>(&GetMetaSoundNode())
```

<a id="sym-678777"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 825 · function

```
TSharedPtr<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea(const FMetaSoundFrontendDocumentBuilder & InBuilder,TSharedRef<SHorizontalBox> ContentBox)
```

AST · строки 825–1252

```
827 Объявляет — using namespace Engine;
829 Объявляет — TSharedPtr<SWidget> OuterContentBox;
830 Объявляет — TWeakObjectPtr<UMetasoundEditorGraphInput> GraphMember;
832 Записывает в GraphMember значение Cast<UMetasoundEditorGraphInput>(GetMetaSoundMember())
833 Если (!GraphMember.IsValid())
835   Возвращает OuterContentBox
839 Объявляет — const UMetasoundEditorSettings* EditorSettings = GetDefault<UMetasoundEditorSettings>();
840 Объявляет — const UMetaSoundSettings* MetaSoundSettings = GetDefault<UMetaSoundSettings>();
841 Если (!EditorSettings || !MetaSoundSettings)
843   Возвращает OuterContentBox
846 Объявляет — const UMetasoundEditorGraph* OwningGraph = GraphMember->GetOwningGraph();
847 Если (!OwningGraph || !OwningGraph->IsEditable() || GraphMember->GetVertexAccessType() == EMetasoundFrontendVertexAccessType::Unset)
849   Возвращает OuterContentBox
852 Объявляет — const bool bUseAudioMaterialWidgets = EditorSettings->bUseAudioMaterialWidgets;
853 Объявляет — TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultFloat> DefaultFloat = Cast<UMetasoundEditorGraphMemberDefaultFloat>(GraphMember->GetLiteral());
854 Если (DefaultFloat.IsValid() && DefaultFloat->WidgetType != EMetasoundMemberDefaultWidget::None)
856   Объявляет — constexpr float WidgetPadding = 3.0f;
857   Объявляет — static const FVector2D SliderDesiredSizeVertical = FVector2D(30.0f, 250.0f);
858   Объявляет — static const FVector2D RadialSliderDesiredSize = FVector2D(56.0f, 87.0f);
860   Объявляет — auto OnValueChangedLambda = [DefaultFloat, GraphMember, this](float Value) { BeginOrUpdateValueTransaction(GraphMember, [this, DefaultFloat, Value](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member) { if (DefaultFloat.IsValid() && FloatInputWidget.IsValid()) { DefaultFloat->Modify(); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FloatInputWidget->GetOutputValue(Value)); DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID); } constexpr bool bPostTransaction = false; Member.UpdateFrontendDefaultLiteral(bPostTransaction, &BuildPageID); } }); };
880   Объявляет — auto OnValueCommittedLambda = [this, GraphMember, DefaultFloat](float Value) { FinalizeValueTransaction(GraphMember, [&](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction) { if (DefaultFloat.IsValid() && FloatInputWidget.IsValid()) { DefaultFloat->Modify(); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FloatInputWidget->GetOutputValue(Value)); DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID); } Member.UpdateFrontendDefaultLiteral(bPostTransaction); DefaultFloat->OnDefaultValueChanged.Broadcast(BuildPageID, Value); } }); };
899   Если (DefaultFloat->WidgetType == EMetasoundMemberDefaultWidget::Slider)
901     Если (bUseAudioMaterialWidgets)
903       Вызывает SAssignNew(FloatInputWidget, SAudioMaterialLabeledSlider) .Owner(GraphMember->GetOwningGraph()) .Style(FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"), "AudioMaterialSlider.Style") .AudioUnitsValueType(DefaultFloat->WidgetUnitValueType) .bUseLinearOutput(DefaultFloat->VolumeWidgetUseLinearOutput) .OnValueChanged_Lambda(OnValueChangedLambda) .OnValueCommitted_Lambda(OnValueCommittedLambda)
911     Иначе
914       Если (DefaultFloat->WidgetUnitValueType == EAudioUnitsValueType::Frequency)
916         Вызывает SAssignNew(FloatInputWidget, SAudioFrequencySlider) .OnValueChanged_Lambda(OnValueChangedLambda) .OnValueCommitted_Lambda(OnValueCommittedLambda)
920       Иначе
920         Если (DefaultFloat->WidgetUnitValueType == EAudioUnitsValueType::Volume)
922           Вызывает SAssignNew(FloatInputWidget, SAudioVolumeSlider) .OnValueChanged_Lambda(OnValueChangedLambda) .OnValueCommitted_Lambda(OnValueCommittedLambda)
925           Вызывает StaticCastSharedPtr<SAudioVolumeSlider>(FloatInputWidget)->SetUseLinearOutput(DefaultFloat->VolumeWidgetUseLinearOutput)
927         Иначе
929           Вызывает SAssignNew(FloatInputWidget, SAudioSlider) .OnValueChanged_Lambda(OnValueChangedLambda) .OnValueCommitted_Lambda(OnValueCommittedLambda)
932           Вызывает FloatInputWidget->SetShowUnitsText(false)
936     Если (DefaultFloat->WidgetOrientation == Orient_Vertical)
938       Операция — SAssignNew(OuterContentBox, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoHeight() [ ContentBox ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(WidgetPadding, 0.0f, WidgetPadding, WidgetPadding) .AutoHeight() [ FloatInputWidget.ToSharedRef() ]
955       Если (!bUseAudioMaterialWidgets)
957         Вызывает FloatInputWidget->SetDesiredSizeOverride(SliderDesiredSizeVertical)
960     Иначе
962       Объявляет — UMetasoundEditorGraphMemberNode* MemberNode = GetMetaSoundMemberNode();
963       Объявляет — TSharedPtr<SWidget> Slot1;
964       Объявляет — TSharedPtr<SWidget> Slot2;
965       Если (MemberNode->IsA<UMetasoundEditorGraphInputNode>())
967         Записывает в Slot1 значение FloatInputWidget
968         Записывает в Slot2 значение ContentBox
970       Иначе
972         Записывает в Slot1 значение ContentBox
973         Записывает в Slot2 значение FloatInputWidget
976       Операция — SAssignNew(OuterContentBox, SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(WidgetPadding, 0.0f, WidgetPadding, 0.0f) .AutoWidth() [ Slot1.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .AutoWidth() [ Slot2.ToSharedRef() ]
993       Если (!bUseAudioMaterialWidgets)
995         Вызывает FloatInputWidget->SetDesiredSizeOverride(FVector2D(SliderDesiredSizeVertical.Y, SliderDesiredSizeVertical.X))
999     Если (bUseAudioMaterialWidgets)
1002       Вызывает StaticCastSharedPtr<SAudioMaterialLabeledSlider>(FloatInputWidget)->SetOrientation(DefaultFloat->WidgetOrientation)
1004     Иначе
1007       Вызывает StaticCastSharedPtr<SAudioSliderBase>(FloatInputWidget)->SetOrientation(DefaultFloat->WidgetOrientation)
1010   Иначе
1010     Если (DefaultFloat->WidgetType == EMetasoundMemberDefaultWidget::RadialSlider)
1012       Объявляет — auto OnRadialSliderMouseCaptureBeginLambda = [this, GraphMember]() { BeginOrUpdateValueTransaction(GraphMember, [](const FGuid&, UMetasoundEditorGraphMember&) { }); };
1017       Объявляет — auto OnRadialSliderMouseCaptureEndLambda = [this, GraphMember, DefaultFloat]() { FinalizeValueTransaction(GraphMember, [this, DefaultFloat](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction) { if (DefaultFloat.IsValid()) { DefaultFloat->Modify(); const float FinalValue = DefaultFloat->GetDefaultAs<float>(BuildPageID); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FinalValue); DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID); } Member.UpdateFrontendDefaultLiteral(bPostTransaction); DefaultFloat->OnDefaultValueChanged.Broadcast(BuildPageID, FinalValue); } }); };
1038       Если (bUseAudioMaterialWidgets)
1040         Вызывает SAssignNew(FloatInputWidget, SAudioMaterialLabeledKnob) .Owner(GraphMember->GetOwningGraph()) .Style(FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"), "AudioMaterialKnob.Style") .OnValueChanged_Lambda(OnValueChangedLambda) .AudioUnitsValueType(DefaultFloat->WidgetUnitValueType) .bUseLinearOutput(DefaultFloat->VolumeWidgetUseLinearOutput) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda)
1049       Иначе
1052         Если (DefaultFloat->WidgetUnitValueType == EAudioUnitsValueType::Frequency)
1054           Вызывает SAssignNew(FloatInputWidget, SAudioFrequencyRadialSlider) .OnValueChanged_Lambda(OnValueChangedLambda) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda)
1059         Иначе
1059           Если (DefaultFloat->WidgetUnitValueType == EAudioUnitsValueType::Volume)
1061             Вызывает SAssignNew(FloatInputWidget, SAudioVolumeRadialSlider) .OnValueChanged_Lambda(OnValueChangedLambda) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda)
1065             Вызывает StaticCastSharedPtr<SAudioVolumeRadialSlider>(FloatInputWidget)->SetUseLinearOutput(DefaultFloat->VolumeWidgetUseLinearOutput)
1067           Иначе
1069             Вызывает SAssignNew(FloatInputWidget, SAudioRadialSlider) .OnValueChanged_Lambda(OnValueChangedLambda) .OnMouseCaptureBegin_Lambda(OnRadialSliderMouseCaptureBeginLambda) .OnMouseCaptureEnd_Lambda(OnRadialSliderMouseCaptureEndLambda)
1073             Вызывает FloatInputWidget->SetShowUnitsText(false)
1077       Операция — SAssignNew(OuterContentBox, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoHeight() [ ContentBox ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(WidgetPadding, 0.0f, WidgetPadding, WidgetPadding) .AutoHeight() [ FloatInputWidget.ToSharedRef() ]
1093       Вызывает FloatInputWidget->SetDesiredSizeOverride(RadialSliderDesiredSize)
1096   Объявляет — const FMetasoundFrontendClassInput* ClassInput = InBuilder.FindGraphInput(GraphMember->GetMemberName());
1097   Объявляет — FGuid ResolvedPageID = Frontend::DefaultPageID;
1098   Если (ensure(ClassInput))
1100     Записывает в ResolvedPageID значение EditorSettings->ResolveAuditionPage(*ClassInput, InBuilder.GetBuildPageID())
1103   Вызывает FloatInputWidget->SetOutputRange(DefaultFloat->GetRange())
1104   Вызывает FloatInputWidget->SetUnitsTextReadOnly(true)
1105   Вызывает FloatInputWidget->SetSliderValue(FloatInputWidget->GetSliderValue(DefaultFloat->GetDefaultAs<float>(ResolvedPageID)))
1106   Вызывает FloatInputWidget->SetEnabled(GetInputWidgetEnabled())
1107   Вызывает FloatInputWidget->SetToolTipText(GetInputWidgetTooltip())
1109   Если (InputSliderOnValueChangedDelegateHandle.IsValid())
1111     Вызывает DefaultFloat->OnDefaultValueChanged.Remove(InputSliderOnValueChangedDelegateHandle)
1112     Вызывает InputSliderOnValueChangedDelegateHandle.Reset()
1115   Записывает в InputSliderOnValueChangedDelegateHandle значение DefaultFloat->OnDefaultValueChanged.AddLambda([this, Widget = FloatInputWidget](const FGuid& PageID, float Value) { using namespace Metasound::Engine; if (Widget.IsValid()) { UMetasoundEditorGraphNode& EdNode = GetMetaSoundNode(); UObject& MetaSound = EdNode.GetMetasoundChecked(); UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound); if (Builder.GetConstBuilder().GetBuildPageID() == PageID) { const float SliderValue = Widget->GetSliderValue(Value); Widget->SetSliderValue(SliderValue); } } })
1133   Если (InputSliderOnRangeChangedDelegateHandle.IsValid())
1135     Вызывает DefaultFloat->OnRangeChanged.Remove(InputSliderOnRangeChangedDelegateHandle)
1136     Вызывает InputSliderOnRangeChangedDelegateHandle.Reset()
1139   Записывает в InputSliderOnRangeChangedDelegateHandle значение DefaultFloat->OnRangeChanged.AddLambda([Widget = FloatInputWidget](FVector2D Range) { if (Widget.IsValid()) { Widget->SetOutputRange(Range); } })
1147 Иначе
1149   Объявляет — TWeakObjectPtr<UMetasoundEditorGraphMemberDefaultBool> DefaultBool = Cast<UMetasoundEditorGraphMemberDefaultBool>(GraphMember->GetLiteral());
1150   Если (DefaultBool.IsValid())
1152     Если (bUseAudioMaterialWidgets)
1154       Объявляет — bool bIsNotTriggerNode = GraphMember->GetDataType() != Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>();
1156       Если ((bIsNotTriggerNode && DefaultBool.IsValid()) && DefaultBool->WidgetType != EMetasoundBoolMemberDefaultWidget::None)
1158         Объявляет — constexpr float WidgetPadding = 3.0f;
1159         Объявляет — static const FVector2D ButtonDesiredSize = FVector2D(56.0f, 87.0f);
1161         Объявляет — auto OnBoolValueChangedLambda = [this, GraphMember, DefaultBool](bool Value) { BeginOrUpdateValueTransaction(GraphMember, [this, DefaultBool, Value](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member) { if (DefaultBool.IsValid()) { DefaultBool->Modify(); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(Value); DefaultBool->SetFromLiteral(OutputLiteral, BuildPageID); } constexpr bool bPostTransaction = false; Member.UpdateFrontendDefaultLiteral(bPostTransaction, &BuildPageID); } }); };
1181         Объявляет — auto OnBoolMouseCaptureEndLambda = [this, GraphMember, DefaultBool]() { FinalizeValueTransaction(GraphMember, [this, DefaultBool](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction) { if (DefaultBool.IsValid()) { DefaultBool->Modify(); const bool FinalValue = DefaultBool->GetDefaultAs<bool>(BuildPageID); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FinalValue); DefaultBool->SetFromLiteral(OutputLiteral, BuildPageID); } Member.UpdateFrontendDefaultLiteral(bPostTransaction); DefaultBool->OnDefaultStateChanged.Broadcast(FinalValue, BuildPageID); } }); };
1202         Вызывает SAssignNew(MaterialButtonWidget, SAudioMaterialButton) .AudioMaterialButtonStyle(FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"), "AudioMaterialButton.Style") .OnBooleanValueChanged_Lambda(OnBoolValueChangedLambda) .OnMouseCaptureEnd_Lambda(OnBoolMouseCaptureEndLambda) .bIsPressedAttribute(DefaultBool->GetDefaultAs<bool>())
1208         Операция — SAssignNew(OuterContentBox, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoHeight() [ ContentBox ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(WidgetPadding, 0.0f, WidgetPadding, WidgetPadding) .AutoHeight() [ MaterialButtonWidget.ToSharedRef() ]
1225         Вызывает MaterialButtonWidget->SetDesiredSizeOverride(ButtonDesiredSize)
1226         Вызывает MaterialButtonWidget->SetEnabled(GetInputWidgetEnabled())
1229         Если (InputButtonOnStateChangedDelegateHandle.IsValid())
1231           Вызывает DefaultBool->OnDefaultStateChanged.Remove(InputButtonOnStateChangedDelegateHandle)
1232           Вызывает InputButtonOnStateChangedDelegateHandle.Reset()
1235         Записывает в InputButtonOnStateChangedDelegateHandle значение DefaultBool->OnDefaultStateChanged.AddLambda([this, Widget = MaterialButtonWidget](bool bValue, const FGuid& InPageID) { UMetasoundEditorGraphNode& EdNode = GetMetaSoundNode(); UObject& MetaSound = EdNode.GetMetasoundChecked(); UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound); const FGuid& BuildPageID = Builder.GetConstBuilder().GetBuildPageID(); if (Widget.IsValid() && BuildPageID == InPageID) { Widget->SetPressedState(bValue); } })
1251 Возвращает OuterContentBox
```

<a id="sym-678778"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 861 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40802(float Value)
```

Лямбда AST · строки 861–878

```
860 Захват лямбды — [DefaultFloat, GraphMember, this]
862 Вызывает BeginOrUpdateValueTransaction(GraphMember, [this, DefaultFloat, Value](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member) { if (DefaultFloat.IsValid() && FloatInputWidget.IsValid()) { DefaultFloat->Modify(); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FloatInputWidget->GetOutputValue(Value)); DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID); } constexpr bool bPostTransaction = false; Member.UpdateFrontendDefaultLiteral(bPostTransaction, &BuildPageID); } })
```

<a id="sym-678779"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40802::__anonc2fa69c40902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 863 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40802::__anonc2fa69c40902(const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member)
```

Лямбда AST · строки 863–877

```
862 Захват лямбды — [this, DefaultFloat, Value]
864 Если (DefaultFloat.IsValid() && FloatInputWidget.IsValid())
866   Вызывает DefaultFloat->Modify()
869   Объявляет — FMetasoundFrontendLiteral OutputLiteral;
870   Вызывает OutputLiteral.Set(FloatInputWidget->GetOutputValue(Value))
871   Вызывает DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID)
874   Объявляет — constexpr bool bPostTransaction = false;
875   Вызывает Member.UpdateFrontendDefaultLiteral(bPostTransaction, &BuildPageID)
```

<a id="sym-678780"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 881 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40a02(float Value)
```

Лямбда AST · строки 881–897

```
880 Захват лямбды — [this, GraphMember, DefaultFloat]
882 Вызывает FinalizeValueTransaction(GraphMember, [&](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction) { if (DefaultFloat.IsValid() && FloatInputWidget.IsValid()) { DefaultFloat->Modify(); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FloatInputWidget->GetOutputValue(Value)); DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID); } Member.UpdateFrontendDefaultLiteral(bPostTransaction); DefaultFloat->OnDefaultValueChanged.Broadcast(BuildPageID, Value); } })
```

<a id="sym-678781"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40a02::__anonc2fa69c40b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 883 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40a02::__anonc2fa69c40b02(const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction)
```

Лямбда AST · строки 883–896

```
882 Захват лямбды — [&]
884 Если (DefaultFloat.IsValid() && FloatInputWidget.IsValid())
886   Вызывает DefaultFloat->Modify()
888   Объявляет — FMetasoundFrontendLiteral OutputLiteral;
889   Вызывает OutputLiteral.Set(FloatInputWidget->GetOutputValue(Value))
890   Вызывает DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID)
893   Вызывает Member.UpdateFrontendDefaultLiteral(bPostTransaction)
894   Вызывает DefaultFloat->OnDefaultValueChanged.Broadcast(BuildPageID, Value)
```

<a id="sym-678782"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1013 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40c02()
```

Лямбда AST · строки 1013–1015

```
1012 Захват лямбды — [this, GraphMember]
1014 Вызывает BeginOrUpdateValueTransaction(GraphMember, [](const FGuid&, UMetasoundEditorGraphMember&) { })
```

<a id="sym-678783"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40c02::__anonc2fa69c40d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1014 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40c02::__anonc2fa69c40d02(const FGuid&, UMetasoundEditorGraphMember&)
```

Лямбда AST · строки 1014–1014

```
1014 Захват лямбды — []
1014 Пустое тело функции.
```

<a id="sym-678784"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1018 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40e02()
```

Лямбда AST · строки 1018–1036

```
1017 Захват лямбды — [this, GraphMember, DefaultFloat]
1019 Вызывает FinalizeValueTransaction(GraphMember, [this, DefaultFloat](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction) { if (DefaultFloat.IsValid()) { DefaultFloat->Modify(); const float FinalValue = DefaultFloat->GetDefaultAs<float>(BuildPageID); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FinalValue); DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID); } Member.UpdateFrontendDefaultLiteral(bPostTransaction); DefaultFloat->OnDefaultValueChanged.Broadcast(BuildPageID, FinalValue); } })
```

<a id="sym-678785"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40e02::__anonc2fa69c40f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1020 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c40e02::__anonc2fa69c40f02(const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction)
```

Лямбда AST · строки 1020–1035

```
1019 Захват лямбды — [this, DefaultFloat]
1021 Если (DefaultFloat.IsValid())
1023   Вызывает DefaultFloat->Modify()
1024   Объявляет — const float FinalValue = DefaultFloat->GetDefaultAs<float>(BuildPageID);
1027   Объявляет — FMetasoundFrontendLiteral OutputLiteral;
1028   Вызывает OutputLiteral.Set(FinalValue)
1029   Вызывает DefaultFloat->SetFromLiteral(OutputLiteral, BuildPageID)
1032   Вызывает Member.UpdateFrontendDefaultLiteral(bPostTransaction)
1033   Вызывает DefaultFloat->OnDefaultValueChanged.Broadcast(BuildPageID, FinalValue)
```

<a id="sym-678786"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1116 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41002(const FGuid& PageID, float Value)
```

Лямбда AST · строки 1116–1131

```
1115 Захват лямбды — [this, Widget = FloatInputWidget]
1117 Объявляет — using namespace Metasound::Engine;
1119 Если (Widget.IsValid())
1121   Объявляет — UMetasoundEditorGraphNode& EdNode = GetMetaSoundNode();
1122   Объявляет — UObject& MetaSound = EdNode.GetMetasoundChecked();
1123   Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
1125   Если (Builder.GetConstBuilder().GetBuildPageID() == PageID)
1127     Объявляет — const float SliderValue = Widget->GetSliderValue(Value);
1128     Вызывает Widget->SetSliderValue(SliderValue)
```

<a id="sym-678787"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1140 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41102(FVector2D Range)
```

Лямбда AST · строки 1140–1145

```
1139 Захват лямбды — [Widget = FloatInputWidget]
1141 Если (Widget.IsValid())
1143   Вызывает Widget->SetOutputRange(Range)
```

<a id="sym-678788"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1162 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41202(bool Value)
```

Лямбда AST · строки 1162–1179

```
1161 Захват лямбды — [this, GraphMember, DefaultBool]
1163 Вызывает BeginOrUpdateValueTransaction(GraphMember, [this, DefaultBool, Value](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member) { if (DefaultBool.IsValid()) { DefaultBool->Modify(); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(Value); DefaultBool->SetFromLiteral(OutputLiteral, BuildPageID); } constexpr bool bPostTransaction = false; Member.UpdateFrontendDefaultLiteral(bPostTransaction, &BuildPageID); } })
```

<a id="sym-678789"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41202::__anonc2fa69c41302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1164 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41202::__anonc2fa69c41302(const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member)
```

Лямбда AST · строки 1164–1178

```
1163 Захват лямбды — [this, DefaultBool, Value]
1165 Если (DefaultBool.IsValid())
1167   Вызывает DefaultBool->Modify()
1170   Объявляет — FMetasoundFrontendLiteral OutputLiteral;
1171   Вызывает OutputLiteral.Set(Value)
1172   Вызывает DefaultBool->SetFromLiteral(OutputLiteral, BuildPageID)
1175   Объявляет — constexpr bool bPostTransaction = false;
1176   Вызывает Member.UpdateFrontendDefaultLiteral(bPostTransaction, &BuildPageID)
```

<a id="sym-678790"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1182 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41402()
```

Лямбда AST · строки 1182–1200

```
1181 Захват лямбды — [this, GraphMember, DefaultBool]
1183 Вызывает FinalizeValueTransaction(GraphMember, [this, DefaultBool](const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction) { if (DefaultBool.IsValid()) { DefaultBool->Modify(); const bool FinalValue = DefaultBool->GetDefaultAs<bool>(BuildPageID); { FMetasoundFrontendLiteral OutputLiteral; OutputLiteral.Set(FinalValue); DefaultBool->SetFromLiteral(OutputLiteral, BuildPageID); } Member.UpdateFrontendDefaultLiteral(bPostTransaction); DefaultBool->OnDefaultStateChanged.Broadcast(FinalValue, BuildPageID); } })
```

<a id="sym-678791"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41402::__anonc2fa69c41502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1184 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41402::__anonc2fa69c41502(const FGuid& BuildPageID, UMetasoundEditorGraphMember& Member, bool bPostTransaction)
```

Лямбда AST · строки 1184–1199

```
1183 Захват лямбды — [this, DefaultBool]
1185 Если (DefaultBool.IsValid())
1187   Вызывает DefaultBool->Modify()
1188   Объявляет — const bool FinalValue = DefaultBool->GetDefaultAs<bool>(BuildPageID);
1191   Объявляет — FMetasoundFrontendLiteral OutputLiteral;
1192   Вызывает OutputLiteral.Set(FinalValue)
1193   Вызывает DefaultBool->SetFromLiteral(OutputLiteral, BuildPageID)
1196   Вызывает Member.UpdateFrontendDefaultLiteral(bPostTransaction)
1197   Вызывает DefaultBool->OnDefaultStateChanged.Broadcast(FinalValue, BuildPageID)
```

<a id="sym-678792"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1236 · function

```
Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea::__anonc2fa69c41602(bool bValue, const FGuid& InPageID)
```

Лямбда AST · строки 1236–1245

```
1235 Захват лямбды — [this, Widget = MaterialButtonWidget]
1237 Объявляет — UMetasoundEditorGraphNode& EdNode = GetMetaSoundNode();
1238 Объявляет — UObject& MetaSound = EdNode.GetMetasoundChecked();
1239 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
1240 Объявляет — const FGuid& BuildPageID = Builder.GetConstBuilder().GetBuildPageID();
1241 Если (Widget.IsValid() && BuildPageID == InPageID)
1243   Вызывает Widget->SetPressedState(bValue)
```

<a id="sym-678793"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateNodeContentArea

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1254 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateNodeContentArea()
```

AST · строки 1254–1315

```
1256 Объявляет — using namespace Engine;
1257 Объявляет — using namespace Frontend;
1259 Объявляет — FConstNodeHandle NodeHandle = GetMetaSoundNode().GetConstNodeHandle();
1260 Объявляет — const FMetasoundFrontendClassStyleDisplay& StyleDisplay = NodeHandle->GetClassStyle().Display;
1261 Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
1263 Объявляет — UMetasoundEditorGraphNode& EdNode = GetMetaSoundNode();
1264 Объявляет — UObject& MetaSound = EdNode.GetMetasoundChecked();
1265 Объявляет — UMetaSoundBuilderBase& Builder = FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(MetaSound);
1267 Объявляет — TSharedPtr<SWidget> InputContent = CreateInputNodeContentArea(Builder.GetConstBuilder(), ContentBox);
1270 Объявляет — const float GrabPadding = IsVariableMutator() ? 28.0f : 0.0f;
1272 Объявляет — const EVerticalAlignment PinNodeAlignInput = (!StyleDisplay.bShowInputNames && NodeHandle->GetNumInputs() == 1) ? VAlign_Center : VAlign_Top;
1273 Операция — ContentBox->AddSlot() .HAlign(HAlign_Left) .VAlign(PinNodeAlignInput) .FillWidth(1.0f) .Padding(0.0f, 0.0f, GrabPadding, 0.0f) [ SAssignNew(LeftNodeBox, SVerticalBox) ]
1282 Если (!StyleDisplay.ImageName.IsNone())
1284   Объявляет — const FSlateBrush& ImageBrush = Metasound::Editor::Style::GetSlateBrushSafe(StyleDisplay.ImageName);
1285   Операция — ContentBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(&ImageBrush) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(20, 20)) ]
1297 Объявляет — const EVerticalAlignment PinNodeAlignOutput = (!StyleDisplay.bShowInputNames && NodeHandle->GetNumOutputs() == 1) ? VAlign_Center : VAlign_Top;
1298 Операция — ContentBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(PinNodeAlignOutput) .Padding(GrabPadding, 0.0f, 0.0f, 0.0f) [ SAssignNew(RightNodeBox, SVerticalBox) ]
1307 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0,3)) [ InputContent.IsValid() ? InputContent.ToSharedRef() : ContentBox ]
```

<a id="sym-678794"></a>

## Metasound::Editor::SMetaSoundGraphNode::BeginOrUpdateValueTransaction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1317 · function

```
void Metasound::Editor::SMetaSoundGraphNode::BeginOrUpdateValueTransaction(TWeakObjectPtr<UMetasoundEditorGraphMember> GraphMemberPtr,TFunctionRef<void (const FGuid &,UMetasoundEditorGraphMember &)> SetValue)
```

AST · строки 1317–1344

```
1319 Объявляет — UMetasoundEditorGraphMember* GraphMember = GraphMemberPtr.Pin().Get();
1320 Если (!GraphMember)
1322   Завершает вызов без значения
1325 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GraphMember->GetFrontendBuilderChecked();
1326 Вызывает Builder.CastDocumentObjectChecked<UObject>().Modify()
1327 Объявляет — const FGuid BuildPageID = Builder.GetBuildPageID();
1329 Если (!bIsInputWidgetTransacting)
1331   Объявляет — const UMetaSoundSettings* MetaSoundSettings = GetDefault<UMetaSoundSettings>();
1332   Вызывает check(MetaSoundSettings)
1333   Объявляет — const FMetaSoundPageSettings* PageSettings = MetaSoundSettings->FindPageSettings(BuildPageID);
1335   Вызывает GEditor->BeginTransaction(FText::Format(LOCTEXT("MetaSoundGraphNode_SetMemberDefault", "Set MetaSound {0} '{1}' Default (Page: {2})"), GraphMember->GetGraphMemberLabel(), GraphMember->GetDisplayName(), PageSettings ? FText::FromName(PageSettings->Name) : LOCTEXT("MetaSoundGraphPage_Unknown", "Unknown") ))
1340   Записывает в bIsInputWidgetTransacting значение true
1343 Вызывает SetValue(BuildPageID, *GraphMember)
```

<a id="sym-678795"></a>

## Metasound::Editor::SMetaSoundGraphNode::FinalizeValueTransaction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1346 · function

```
void Metasound::Editor::SMetaSoundGraphNode::FinalizeValueTransaction(TWeakObjectPtr<UMetasoundEditorGraphMember> GraphMemberPtr,TFunctionRef<void (const FGuid &,UMetasoundEditorGraphMember &,bool)> SetValue)
```

AST · строки 1346–1388

```
1348 Объявляет — UMetasoundEditorGraphMember* GraphMember = GraphMemberPtr.Pin().Get();
1349 Если (!GraphMember)
1351   Завершает вызов без значения
1354 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = GraphMember->GetFrontendBuilderChecked();
1355 Объявляет — const FGuid& BuildPageID = Builder.GetBuildPageID();
1356 Объявляет — UObject& MetaSound = Builder.CastDocumentObjectChecked<UObject>();
1357 Вызывает MetaSound.Modify()
1359 Объявляет — bool bPostTransaction = false;
1360 Если (!bIsInputWidgetTransacting)
1362   Записывает в bPostTransaction значение true
1363   Вызывает UE_LOGF(LogMetaSound, Warning, "Unmatched MetaSound editor widget transaction.")
1366 Вызывает SetValue(BuildPageID, *GraphMember, bPostTransaction)
1368 Если (bIsInputWidgetTransacting)
1370   Вызывает GEditor->EndTransaction()
1371   Записывает в bIsInputWidgetTransacting значение false
1374 Если (UMetasoundEditorGraph* Graph = GraphMember->GetOwningGraph())
1376   Объявляет — FMetasoundFrontendDocumentModifyContext& ModifyContext = FGraphBuilder::GetOutermostMetaSoundChecked(*Graph).GetModifyContext();
1377   Вызывает ModifyContext.AddMemberIDsModified({ GraphMember->GetMemberID() })
1378   Вызывает ModifyContext.AddNodeIDModified(GetMetaSoundNode().GetNodeID())
1383   Если (GraphMember->IsA<UMetasoundEditorGraphInput>())
1385     Вызывает FGraphBuilder::RegisterGraphWithFrontend(Builder.CastDocumentObjectChecked<UObject>())
```

<a id="sym-678796"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::CreatePinWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1390 · function

```
TSharedPtr<SGraphPin> Metasound::Editor::SMetaSoundGraphNodeKnot::CreatePinWidget(UEdGraphPin * Pin) const
```

Возвращает результат SNew с аргументами SMetaSoundGraphPinKnot, Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1390–1393

```
1392 Возвращает SNew(SMetaSoundGraphPinKnot, Pin)
```

<a id="sym-678797"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1395 · function

```
void Metasound::Editor::SMetaSoundGraphNodeKnot::Construct(const FArguments & InArgs,class UEdGraphNode * InNode)
```

AST · строки 1395–1400

```
1397 Записывает в GraphNode значение InNode
1398 Вызывает SetCursor(EMouseCursor::CardinalCross)
1399 Вызывает UpdateGraphNode()
```

<a id="sym-678798"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::MoveTo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1402 · function

```
void Metasound::Editor::SMetaSoundGraphNodeKnot::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 1402–1410

```
1404 Вызывает SGraphNode::MoveTo(NewPosition, NodeFilter, bMarkDirty)
1406 Объявляет — UMetasoundEditorGraphNode& Node = GetMetaSoundNode();
1407 Вызывает Node.GetMetasoundChecked().Modify()
1408 Вызывает Node.UpdateFrontendNodeLocation(FVector2D(NewPosition))
1409 Вызывает Node.SyncLocationFromFrontendNode()
```

<a id="sym-678799"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1412 · function

```
UMetasoundEditorGraphNode & Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode()
```

Границы Ctags · строки 1412–1415

```
1414 Возвращает *CastChecked<UMetasoundEditorGraphNode>(GraphNode)
```

<a id="sym-678800"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.cpp, строка 1417 · function

```
const UMetasoundEditorGraphNode & Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode() const
```

Границы Ctags · строки 1417–1421

```
1419 Вызывает check(GraphNode)
1420 Возвращает *Cast<UMetasoundEditorGraphNode>(GraphNode)
```

<a id="sym-678801"></a>

## Metasound::Editor::SMetaSoundGraphNode::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 31 · function

```
Metasound::Editor::SMetaSoundGraphNode::SLATE_BEGIN_ARGS(SMetaSoundGraphNode)
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-678802"></a>

## Metasound::Editor::SMetaSoundGraphNode::~SMetaSoundGraphNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 36 · prototype

```
SLATE_END_ARGS () Metasound::Editor::SMetaSoundGraphNode::~SMetaSoundGraphNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-678803"></a>

## Metasound::Editor::SMetaSoundGraphNode::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 38 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::Construct(const FArguments & InArgs,class UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0679.md#sym-678741)

<a id="sym-678804"></a>

## Metasound::Editor::SMetaSoundGraphNode::IsVariableAccessor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 41 · prototype

```
bool Metasound::Editor::SMetaSoundGraphNode::IsVariableAccessor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678738)

<a id="sym-678805"></a>

## Metasound::Editor::SMetaSoundGraphNode::IsVariableMutator

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 42 · prototype

```
bool Metasound::Editor::SMetaSoundGraphNode::IsVariableMutator() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678739)

<a id="sym-678806"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetShadowBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 45 · prototype

```
const FSlateBrush * Metasound::Editor::SMetaSoundGraphNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678740)

Комментарий исходника

```
SGraphNode Interface
```

<a id="sym-678807"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputSideAddButton

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 46 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::CreateInputSideAddButton(TSharedPtr<SVerticalBox> InputBox)
```

[Разбор связанной реализации](symbols-0679.md#sym-678747)

<a id="sym-678808"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateOutputSideAddButton

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 47 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0679.md#sym-678748)

<a id="sym-678809"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreatePinWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 48 · prototype

```
TSharedPtr<SGraphPin> Metasound::Editor::SMetaSoundGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678750)

<a id="sym-678810"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 49 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::CreateStandardPinWidget(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0679.md#sym-678751)

<a id="sym-678811"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateBelowPinControls

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 50 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0679.md#sym-678754)

<a id="sym-678812"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateNodeContentArea

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 51 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0679.md#sym-678793)

<a id="sym-678813"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTitleWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 52 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0679.md#sym-678755)

<a id="sym-678814"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetNodeBodyBrush

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 53 · prototype

```
const FSlateBrush * Metasound::Editor::SMetaSoundGraphNode::GetNodeBodyBrush() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678765)

<a id="sym-678815"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetNodeTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 54 · prototype

```
FText Metasound::Editor::SMetaSoundGraphNode::GetNodeTooltip() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678766)

<a id="sym-678816"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTitleRightWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 55 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0679.md#sym-678771)

<a id="sym-678817"></a>

## Metasound::Editor::SMetaSoundGraphNode::IsAddPinButtonVisible

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 56 · prototype

```
EVisibility Metasound::Editor::SMetaSoundGraphNode::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678767)

<a id="sym-678818"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnAddPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 57 · prototype

```
FReply Metasound::Editor::SMetaSoundGraphNode::OnAddPin()
```

[Разбор связанной реализации](symbols-0679.md#sym-678768)

<a id="sym-678819"></a>

## Metasound::Editor::SMetaSoundGraphNode::MoveTo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 58 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678764)

<a id="sym-678820"></a>

## Metasound::Editor::SMetaSoundGraphNode::SetDefaultTitleAreaWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 59 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::SetDefaultTitleAreaWidget(TSharedRef<SOverlay> DefaultTitleAreaWidget)
```

[Разбор связанной реализации](symbols-0679.md#sym-678761)

<a id="sym-678821"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetOverlayBrushes

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 60 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678756)

<a id="sym-678822"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnCommentBubbleToggled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 61 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

[Разбор связанной реализации](symbols-0679.md#sym-678757)

<a id="sym-678823"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnCommentTextCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 62 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::OnCommentTextCommitted(const FText & NewComment,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0679.md#sym-678758)

<a id="sym-678824"></a>

## Metasound::Editor::SMetaSoundGraphNode::OnAdvancedViewChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 63 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::OnAdvancedViewChanged(const ECheckBoxState NewCheckedState)
```

[Разбор связанной реализации](symbols-0679.md#sym-678759)

<a id="sym-678825"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetNodeTitleColorOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 65 · prototype

```
FLinearColor Metasound::Editor::SMetaSoundGraphNode::GetNodeTitleColorOverride() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678760)

<a id="sym-678826"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetLiteralDataType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 67 · prototype

```
FName Metasound::Editor::SMetaSoundGraphNode::GetLiteralDataType() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678769)

<a id="sym-678827"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 68 · prototype

```
UMetasoundEditorGraphNode & Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678749)

<a id="sym-678828"></a>

## Metasound::Editor::SMetaSoundGraphNode::ExecuteTrigger

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 71 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::ExecuteTrigger(UMetasoundEditorGraphMemberDefaultLiteral & Literal)
```

[Разбор связанной реализации](symbols-0679.md#sym-678742)

<a id="sym-678829"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTriggerSimulationWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 72 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTriggerSimulationWidget(UMetasoundEditorGraphMemberDefaultLiteral & Literal,TAttribute<EVisibility> && InVisibility,TAttribute<bool> && InEnablement,const FText * InToolTip=nullptr)
```

[Разбор связанной реализации](symbols-0679.md#sym-678745)

<a id="sym-678830"></a>

## Metasound::Editor::SMetaSoundGraphNode::BeginOrUpdateValueTransaction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 75 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::BeginOrUpdateValueTransaction(TWeakObjectPtr<UMetasoundEditorGraphMember> GraphMemberPtr,TFunctionRef<void (const FGuid &,UMetasoundEditorGraphMember &)> SetValue)
```

[Разбор связанной реализации](symbols-0679.md#sym-678794)

<a id="sym-678831"></a>

## Metasound::Editor::SMetaSoundGraphNode::FinalizeValueTransaction

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 76 · prototype

```
void Metasound::Editor::SMetaSoundGraphNode::FinalizeValueTransaction(TWeakObjectPtr<UMetasoundEditorGraphMember> GraphMemberPtr,TFunctionRef<void (const FGuid &,UMetasoundEditorGraphMember &,bool)> SetValue)
```

[Разбор связанной реализации](symbols-0679.md#sym-678795)

<a id="sym-678832"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateTitleIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 78 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateTitleIcon() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678762)

<a id="sym-678833"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetEnabled

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 81 · prototype

```
TAttribute<bool> Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetEnabled() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678773)

Комментарий исходника

```
Returns attribute that returns whether or not the input widget should be enabled.
```

<a id="sym-678834"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetTooltip

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 84 · prototype

```
FText Metasound::Editor::SMetaSoundGraphNode::GetInputWidgetTooltip() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678775)

Комментарий исходника

```
Returns the input widget tooltip text.
```

<a id="sym-678835"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMember

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 87 · prototype

```
UMetasoundEditorGraphMember * Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMember()
```

[Разбор связанной реализации](symbols-0679.md#sym-678772)

Комментарий исходника

```
If this node represents a graph member node, returns corresponding member.
```

<a id="sym-678836"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMemberNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 90 · prototype

```
UMetasoundEditorGraphMemberNode * Metasound::Editor::SMetaSoundGraphNode::GetMetaSoundMemberNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678776)

Комментарий исходника

```
If this node represents a graph member node, returns cast node.
```

<a id="sym-678837"></a>

## Metasound::Editor::SMetaSoundGraphNode::GetSimulationVisibilityAttribute

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 92 · prototype

```
TAttribute<EVisibility> Metasound::Editor::SMetaSoundGraphNode::GetSimulationVisibilityAttribute() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678743)

<a id="sym-678838"></a>

## Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 95 · prototype

```
TSharedPtr<SWidget> Metasound::Editor::SMetaSoundGraphNode::CreateInputNodeContentArea(const FMetaSoundFrontendDocumentBuilder & InBuilder,TSharedRef<SHorizontalBox> ContentBox)
```

[Разбор связанной реализации](symbols-0679.md#sym-678777)

Комментарий исходника

```
Input node should be moved to own implementation
```

<a id="sym-678839"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 122 · function

```
Metasound::Editor::SMetaSoundGraphNodeKnot::SLATE_BEGIN_ARGS(SMetaSoundGraphNode)
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-678840"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 126 · prototype

```
Metasound::Editor::SMetaSoundGraphNodeKnot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-678841"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::CreatePinWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 130 · prototype

```
TSharedPtr<SGraphPin> Metasound::Editor::SMetaSoundGraphNodeKnot::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678796)

<a id="sym-678842"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::MoveTo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 131 · prototype

```
void Metasound::Editor::SMetaSoundGraphNodeKnot::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

[Разбор связанной реализации](symbols-0679.md#sym-678798)

<a id="sym-678843"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 133 · prototype

```
UMetasoundEditorGraphNode & Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode()
```

[Разбор связанной реализации](symbols-0679.md#sym-678799)

<a id="sym-678844"></a>

## Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNode.h, строка 134 · prototype

```
const UMetasoundEditorGraphNode & Metasound::Editor::SMetaSoundGraphNodeKnot::GetMetaSoundNode() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678800)

<a id="sym-678845"></a>

## Metasound::Editor::SMetasoundGraphNodeComment::MoveTo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNodeComment.cpp, строка 13 · function

```
void Metasound::Editor::SMetasoundGraphNodeComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 13–56

```
15 Вызывает SGraphNodeComment::MoveTo(NewPosition, NodeFilter, bMarkDirty)
18 Объявляет — UEdGraphNode* Node = GetNodeObj();
19 Если (UMetasoundEditorGraphCommentNode* MetaSoundCommentNode = Cast<UMetasoundEditorGraphCommentNode>(Node))
21   Вызывает MetaSoundCommentNode->GetMetasoundChecked().Modify()
22   Вызывает MetaSoundCommentNode->UpdateFrontendNodeLocation()
28 Объявляет — FModifierKeysState KeysState = FSlateApplication::Get().GetModifierKeys();
29 Если (!KeysState.IsShiftDown())
31   Объявляет — UMetasoundEditorGraphCommentNode* CommentNode = Cast<UMetasoundEditorGraphCommentNode>(GraphNode);
32   Если (CommentNode && CommentNode->MoveMode == ECommentBoxMode::GroupMovement)
34     Объявляет — FVector2f PositionDelta = NewPosition - GetPosition2f();
38     Объявляет — TSharedPtr< SGraphPanel > Panel = GetOwnerPanel();
39     Цикл — for (FCommentNodeSet::TConstIterator NodeIt(CommentNode->GetNodesUnderComment()); NodeIt; ++NodeIt)
41       Если (UMetasoundEditorGraphNode* MetasoundGraphNode = Cast<UMetasoundEditorGraphNode>(*NodeIt))
43         Объявляет — FVector2f MetasoundNodePosition = FVector2f(MetasoundGraphNode->NodePosX, MetasoundGraphNode->NodePosY);
44         Обновляет MetasoundNodePosition операцией += с PositionDelta
45         Вызывает MetasoundGraphNode->GetMetasoundChecked().Modify()
46         Вызывает MetasoundGraphNode->UpdateFrontendNodeLocation(FVector2D(MetasoundNodePosition))
48       Иначе
48         Если (UMetasoundEditorGraphCommentNode* MetasoundCommentNode = Cast<UMetasoundEditorGraphCommentNode>(*NodeIt))
50           Вызывает MetasoundCommentNode->GetMetasoundChecked().Modify()
51           Вызывает MetasoundCommentNode->UpdateFrontendNodeLocation()
```

<a id="sym-678846"></a>

## Metasound::Editor::SMetasoundGraphNodeComment::MoveTo

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphNodeComment.h, строка 15 · prototype

```
void Metasound::Editor::SMetasoundGraphNodeComment::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0679.md#sym-678845)

Комментарий исходника

```
SNodePanel::SNode interface
```

<a id="sym-678847"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::CanInspectPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.cpp, строка 15 · function

```
bool Metasound::Editor::SMetaSoundGraphPinKnot::CanInspectPin(const UEdGraphPin * InPin)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-678848"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.cpp, строка 20 · function

```
void Metasound::Editor::SMetaSoundGraphPinKnot::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 20–33

```
22 Вызывает SGraphPinKnot::Construct(SGraphPinKnot::FArguments(), InPin)
24 Объявляет — TSharedRef<SWidget> PinWidgetRef = SPinTypeSelector::ConstructPinTypeImage( MakeAttributeSP(this, &SMetaSoundGraphPinKnot::GetPinIcon), MakeAttributeSP(this, &SMetaSoundGraphPinKnot::GetPinColor), MakeAttributeSP(this, &SMetaSoundGraphPinKnot::GetSecondaryPinIcon), MakeAttributeSP(this, &SMetaSoundGraphPinKnot::GetSecondaryPinColor));
29 Записывает в PinImage значение PinWidgetRef
31 Вызывает CacheAccessType()
32 Вызывает CacheHasRequiredConnections()
```

<a id="sym-678849"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::CacheHasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.cpp, строка 35 · function

```
void Metasound::Editor::SMetaSoundGraphPinKnot::CacheHasRequiredConnections()
```

AST · строки 35–51

```
37 Объявляет — using namespace Frontend;
39 Записывает в bHasRequiredConnections значение false
40 Если (UEdGraphPin* Pin = SGraphPinKnot::GetPinObj())
42   Если (const UMetasoundEditorGraphExternalNode* OwningNode = Cast<UMetasoundEditorGraphExternalNode>(Pin->GetOwningNode()))
44     Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FRerouteNodeTemplate::GetRegistryKey()))
46       Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = GetBuilderChecked().GetConstBuilder();
47       Записывает в bHasRequiredConnections значение Template->HasRequiredConnections(DocBuilder, DocBuilder.GetBuildPageID(), OwningNode->GetNodeID())
```

<a id="sym-678850"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::GetPinColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.cpp, строка 53 · function

```
FSlateColor Metasound::Editor::SMetaSoundGraphPinKnot::GetPinColor() const
```

AST · строки 53–67

```
55 Если (const UEdGraphPin* Pin = SGraphPinKnot::GetPinObj())
57   Если (Pin->Direction == EGPD_Output)
59     Если (!bHasRequiredConnections || Pin->GetOwningNode()->ErrorType <= static_cast<uint32>(EMessageSeverity::Warning))
61       Возвращает FLinearColor::Yellow
66 Возвращает SGraphPinKnot::GetPinColor()
```

<a id="sym-678851"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::GetPinIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.cpp, строка 69 · function

```
const FSlateBrush * Metasound::Editor::SMetaSoundGraphPinKnot::GetPinIcon() const
```

AST · строки 69–98

```
71 Объявляет — using namespace Metasound::Frontend;
73 Если (const UEdGraphPin* Pin = SGraphPinKnot::GetPinObj())
75   Если (!bHasRequiredConnections || Pin->GetOwningNode()->ErrorType <= static_cast<uint32>(EMessageSeverity::Warning))
77     Возвращает &Editor::Style::GetSlateBrushSafe("MetasoundEditor.Graph.InvalidReroute")
81 Объявляет — const bool bIsConstructorPin = TMetasoundGraphPin<SGraphPinKnot>::AccessType == EMetasoundFrontendVertexAccessType::Value;
82 Если (bIsConstructorPin)
84   Объявляет — const bool bIsConnected = IsConnected();
85   Если (IsArray())
87     Объявляет — const FName BrushName = bIsConnected ? "MetasoundEditor.Graph.ConstructorPinArray" : "MetasoundEditor.Graph.ConstructorPinArrayDisconnected";
88     Возвращает &Editor::Style::GetSlateBrushSafe(BrushName)
90   Иначе
92     Объявляет — const FName BrushName = bIsConnected ? "MetasoundEditor.Graph.ConstructorPin" : "MetasoundEditor.Graph.ConstructorPinDisconnected";
93     Возвращает &Editor::Style::GetSlateBrushSafe(BrushName)
97 Возвращает SGraphPinKnot::GetPinIcon()
```

<a id="sym-678852"></a>

## Metasound::Editor::TMetasoundGraphPin::CanInspectPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 49 · function

```
bool Metasound::Editor::TMetasoundGraphPin::CanInspectPin(const UEdGraphPin * InPin)
```

Возвращает результат FGraphBuilder::CanInspectPin с аргументами InPin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FGraphBuilder::CanInspectPin(InPin)
```

<a id="sym-678853"></a>

## Metasound::Editor::TMetasoundGraphPin::OpenPinInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 54 · function

```
TWeakPtr<FPinValueInspectorTooltip> Metasound::Editor::TMetasoundGraphPin::OpenPinInspector(UEdGraphPin & InPin,TSharedPtr<SMetasoundPinValueInspector> & OutPinInspector)
```

AST · строки 54–65

```
56 Объявляет — TSharedPtr<SMetasoundPinValueInspector> NewPinInspector = SNew(SMetasoundPinValueInspector);
57 Объявляет — TWeakPtr<FPinValueInspectorTooltip> NewTooltip = FPinValueInspectorTooltip::SummonTooltip(&InPin, NewPinInspector);
58 Если (NewTooltip.IsValid())
60   Записывает в OutPinInspector значение NewPinInspector
61   Возвращает NewTooltip
64 Возвращает nullptr
```

<a id="sym-678854"></a>

## Metasound::Editor::TMetasoundGraphPin::UpdatePinInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 67 · function

```
void Metasound::Editor::TMetasoundGraphPin::UpdatePinInspector(UEdGraphPin & InPin,const bool bIsHoveringPin,TSharedPtr<SMetasoundPinValueInspector> & OutPinInspector,TWeakPtr<FPinValueInspectorTooltip> & OutInspectorTooltip,TFunctionRef<void (FVector2f &)> InGetTooltipLocation)
```

AST · строки 67–121

```
74 Если (bIsHoveringPin)
76   Объявляет — const bool bCanInspectPin = CanInspectPin(&InPin);
77   Если (bCanInspectPin)
79     Если (OutPinInspector.IsValid())
81       Объявляет — const UEdGraphPin* InspectedPin = OutPinInspector->GetPinRef().Get();
82       Если (InspectedPin == &InPin)
84         Вызывает OutPinInspector->UpdateMessage()
87     Иначе
89       Записывает в OutInspectorTooltip значение OpenPinInspector(InPin, OutPinInspector)
90       Объявляет — TSharedPtr<FPinValueInspectorTooltip> NewTooltip = OutInspectorTooltip.Pin();
91       Если (NewTooltip.IsValid())
93         Объявляет — FVector2f TooltipLocation;
94         Вызывает InGetTooltipLocation(TooltipLocation)
95         Вызывает NewTooltip->MoveTooltip(TooltipLocation)
99     Завершает вызов без значения
103 Если (OutPinInspector.IsValid())
105   Объявляет — TSharedPtr<FPinValueInspectorTooltip> InspectorTooltip = OutInspectorTooltip.Pin();
106   Если (InspectorTooltip.IsValid())
108     Если (InspectorTooltip->TooltipCanClose())
110       Объявляет — constexpr bool bForceDismiss = true;
111       Вызывает InspectorTooltip->TryDismissTooltip(bForceDismiss)
112       Вызывает OutInspectorTooltip.Reset()
113       Вызывает OutPinInspector.Reset()
116   Иначе
118     Вызывает OutPinInspector.Reset()
```

<a id="sym-678855"></a>

## Metasound::Editor::TMetasoundGraphPin::OpenPinAudioInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 123 · function

```
TWeakPtr<FPinValueInspectorTooltip> Metasound::Editor::TMetasoundGraphPin::OpenPinAudioInspector(UEdGraphPin & InPin,TSharedPtr<FMetasoundPinAudioInspector> & OutPinAudioInspector)
```

AST · строки 123–135

```
125 Объявляет — TSharedPtr<FMetasoundPinAudioInspector> NewPinAudioInspector = MakeShared<FMetasoundPinAudioInspector>(&InPin);
126 Объявляет — TWeakPtr<FPinValueInspectorTooltip> NewTooltip = FPinValueInspectorTooltip::SummonTooltip(&InPin, NewPinAudioInspector->GetWidget());
128 Если (NewTooltip.IsValid())
130   Записывает в OutPinAudioInspector значение NewPinAudioInspector
131   Возвращает NewTooltip
134 Возвращает nullptr
```

<a id="sym-678856"></a>

## Metasound::Editor::TMetasoundGraphPin::UpdatePinAudioInspector

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 137 · function

```
void Metasound::Editor::TMetasoundGraphPin::UpdatePinAudioInspector(UEdGraphPin & InPin,const bool bIsHoveringPin,TSharedPtr<FMetasoundPinAudioInspector> & OutPinAudioInspector,TWeakPtr<FPinValueInspectorTooltip> & OutInspectorTooltip,TFunctionRef<void (FVector2f &)> InGetTooltipLocation)
```

AST · строки 137–182

```
143 Если (bIsHoveringPin)
145   Объявляет — const bool bCanInspectPin = CanInspectPin(&InPin);
146   Если (bCanInspectPin)
148     Если (!OutPinAudioInspector.IsValid())
150       Записывает в OutInspectorTooltip значение OpenPinAudioInspector(InPin, OutPinAudioInspector)
151       Объявляет — TSharedPtr<FPinValueInspectorTooltip> NewTooltip = OutInspectorTooltip.Pin();
152       Если (NewTooltip.IsValid())
154         Объявляет — FVector2f TooltipLocation;
155         Вызывает InGetTooltipLocation(TooltipLocation)
156         Вызывает NewTooltip->MoveTooltip(TooltipLocation)
160     Завершает вызов без значения
164 Если (OutPinAudioInspector.IsValid())
166   Объявляет — TSharedPtr<FPinValueInspectorTooltip> InspectorTooltip = OutInspectorTooltip.Pin();
167   Если (InspectorTooltip.IsValid())
169     Если (InspectorTooltip->TooltipCanClose())
171       Объявляет — constexpr bool bForceDismiss = true;
172       Вызывает InspectorTooltip->TryDismissTooltip(bForceDismiss)
173       Вызывает OutInspectorTooltip.Reset()
174       Вызывает OutPinAudioInspector.Reset()
177   Иначе
179     Вызывает OutPinAudioInspector.Reset()
```

<a id="sym-678857"></a>

## Metasound::Editor::TMetasoundGraphPin::CacheAccessType

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 184 · function

```
void Metasound::Editor::TMetasoundGraphPin::CacheAccessType()
```

AST · строки 184–216

```
186 Записывает в AccessType значение EMetasoundFrontendVertexAccessType::Unset
188 Если (const UEdGraphPin* Pin = ParentPinType::GetPinObj())
190   Если (const UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Pin->GetOwningNode()))
192     Если (const UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(Node))
194       Если (const UMetasoundEditorGraphVertex* Vertex = Cast<UMetasoundEditorGraphVertex>(MemberNode->GetMember()))
196         Записывает в AccessType значение Vertex->GetVertexAccessType()
199     Иначе
199       Если (const UMetasoundEditorGraphExternalNode* ExternalNode = Cast<UMetasoundEditorGraphExternalNode>(Node))
201         Если (UMetaSoundBuilderBase* Builder = GetBuilder())
203           Объявляет — const FMetasoundFrontendVertexHandle VertexHandle = FGraphBuilder::GetPinVertexHandle(Builder->GetConstBuilder(), Pin);
204           Если (Pin->Direction == EGPD_Input)
206             Записывает в AccessType значение Builder->GetConstBuilder().GetNodeInputAccessType(VertexHandle.NodeID, VertexHandle.VertexID)
208           Иначе
208             Если (Pin->Direction == EGPD_Output)
210               Записывает в AccessType значение Builder->GetConstBuilder().GetNodeOutputAccessType(VertexHandle.NodeID, VertexHandle.VertexID)
```

<a id="sym-678858"></a>

## Metasound::Editor::TMetasoundGraphPin::CacheNodeOffset

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 218 · function

```
void Metasound::Editor::TMetasoundGraphPin::CacheNodeOffset(const FGeometry & AllottedGeometry)
```

AST · строки 218–223

```
220 Объявляет — const FVector2D UnscaledPosition = ParentPinType::OwnerNodePtr.Pin()->GetUnscaledPosition();
221 Записывает в ParentPinType::CachedNodeOffset значение FVector2D(AllottedGeometry.AbsolutePosition) / AllottedGeometry.Scale - UnscaledPosition
222 Обновляет ParentPinType::CachedNodeOffset.Y операцией += с AllottedGeometry.Size.Y * 0.5f
```

<a id="sym-678859"></a>

## Metasound::Editor::TMetasoundGraphPin::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 228 · function

```
Metasound::Editor::TMetasoundGraphPin::SLATE_BEGIN_ARGS(TMetasoundGraphPin<ParentPinType>)
```

AST · строки 228–230

```
229 Пустое тело функции.
```

<a id="sym-678860"></a>

## Metasound::Editor::TMetasoundGraphPin::~TMetasoundGraphPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 233 · prototype

```
SLATE_END_ARGS () Metasound::Editor::TMetasoundGraphPin::~TMetasoundGraphPin()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678861"></a>

## Metasound::Editor::TMetasoundGraphPin::GetOwningMetaSoundNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 235 · function

```
const UMetasoundEditorGraphNode * Metasound::Editor::TMetasoundGraphPin::GetOwningMetaSoundNode() const
```

AST · строки 235–244

```
237 Если (const UEdGraphPin* Pin = ParentPinType::GetPinObj())
239   Объявляет — UObject* Node = Pin->GetOwningNode();
240   Возвращает Cast<UMetasoundEditorGraphNode>(Node)
243 Возвращает nullptr
```

<a id="sym-678862"></a>

## Metasound::Editor::TMetasoundGraphPin::GetBuilderChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 246 · function

```
UMetaSoundBuilderBase & Metasound::Editor::TMetasoundGraphPin::GetBuilderChecked() const
```

Границы Ctags · строки 246–251

```
248 Объявляет — UMetaSoundBuilderBase* Builder = GetBuilder();
249 Вызывает check(Builder)
250 Возвращает *Builder
```

<a id="sym-678863"></a>

## Metasound::Editor::TMetasoundGraphPin::GetBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 253 · function

```
UMetaSoundBuilderBase * Metasound::Editor::TMetasoundGraphPin::GetBuilder() const
```

AST · строки 253–268

```
255 Объявляет — using namespace Metasound::Engine;
257 Если (UMetaSoundBuilderBase* Builder = BuilderPtr.Get())
259   Возвращает Builder
262 Объявляет — const UMetasoundEditorGraphNode* Node = GetOwningMetaSoundNode();
263 Вызывает check(Node)
264 Объявляет — UObject* Outermost = Node->GetOutermostObject();
265 Вызывает check(Outermost)
266 Записывает в BuilderPtr значение &FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(*Outermost)
267 Возвращает BuilderPtr.Get()
```

<a id="sym-678864"></a>

## Metasound::Editor::TMetasoundGraphPin::GetFrontendNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 270 · function

```
const FMetasoundFrontendNode * Metasound::Editor::TMetasoundGraphPin::GetFrontendNode() const
```

AST · строки 270–284

```
272 Объявляет — using namespace Metasound::Engine;
274 Если (const UMetasoundEditorGraphNode* Node = GetOwningMetaSoundNode())
276   Если (const UMetaSoundBuilderBase* Builder = GetBuilder())
278     Объявляет — const FGuid NodeID = Node->GetNodeID();
279     Возвращает Builder->GetConstBuilder().FindNode(NodeID)
283 Возвращает nullptr
```

<a id="sym-678865"></a>

## Metasound::Editor::TMetasoundGraphPin::GetFrontendVertex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 286 · function

```
const FMetasoundFrontendVertex * Metasound::Editor::TMetasoundGraphPin::GetFrontendVertex() const
```

AST · строки 286–299

```
288 Объявляет — using namespace Metasound::Engine;
290 Если (UEdGraphPin* Pin = ParentPinType::GetPinObj())
292   Если (UMetaSoundBuilderBase* Builder = GetBuilder())
294     Возвращает FGraphBuilder::GetPinVertex(Builder->GetConstBuilder(), Pin)
298 Возвращает nullptr
```

<a id="sym-678866"></a>

## Metasound::Editor::TMetasoundGraphPin::GetFrontendNodeChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 301 · function

```
const FMetasoundFrontendNode & Metasound::Editor::TMetasoundGraphPin::GetFrontendNodeChecked() const
```

Границы Ctags · строки 301–306

```
303 Объявляет — const FMetasoundFrontendNode* FrontendNode = GetFrontendNode();
304 Вызывает check(FrontendNode)
305 Возвращает *FrontendNode
```

<a id="sym-678867"></a>

## Metasound::Editor::TMetasoundGraphPin::ShowDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 308 · function

```
bool Metasound::Editor::TMetasoundGraphPin::ShowDefaultValueWidget() const
```

AST · строки 308–335

```
310 Объявляет — UEdGraphPin* Pin = ParentPinType::GetPinObj();
311 Если (!Pin)
313   Возвращает true
316 Объявляет — UMetasoundEditorGraphMemberNode* Node = Cast<UMetasoundEditorGraphMemberNode>(Pin->GetOwningNode());
317 Если (!Node)
319   Возвращает true
322 Объявляет — UMetasoundEditorGraphMember* Member = Node->GetMember();
323 Если (!Member)
325   Возвращает true
328 Объявляет — UMetasoundEditorGraphMemberDefaultFloat* DefaultFloat = Cast<UMetasoundEditorGraphMemberDefaultFloat>(Member->GetLiteral());
329 Если (!DefaultFloat)
331   Возвращает true
334 Возвращает DefaultFloat->WidgetType == EMetasoundMemberDefaultWidget::None
```

<a id="sym-678868"></a>

## Metasound::Editor::TMetasoundGraphPin::CreateResetToDefaultWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 337 · function

```
TSharedRef<SWidget> Metasound::Editor::TMetasoundGraphPin::CreateResetToDefaultWidget()
```

AST · строки 337–438

```
339 Возвращает SNew(SButton) .ToolTipText(LOCTEXT("ResetToClassDefaultToolTip", "Reset to class default")) .ButtonStyle(FAppStyle::Get(), TEXT("NoBorder")) .ContentPadding(0.0f) .Visibility(TAttribute<EVisibility>::CreateSPLambda(ParentPinType::AsShared(), [this]() { using namespace Frontend; if (!ParentPinType::IsConnected()) { UMetaSoundBuilderBase* Builder = GetBuilder(); UEdGraphPin* GraphPin = ParentPinType::GetPinObj(); if (!Builder || !Builder->GetBuilder().IsValid() || !GraphPin) { return EVisibility::Collapsed; } const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder(); const FMetasoundFrontendNode* FrontendNode = nullptr; if (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(DocBuilder, GraphPin, &FrontendNode)) { check(FrontendNode); if (const FMetasoundFrontendVertexLiteral* Literal = DocBuilder.FindNodeInputDefault(FrontendNode->GetID(), Vertex->Name)) { const bool bIsDefaultConstructed = Literal->Value.GetType() == EMetasoundFrontendLiteralType::None; const bool bIsTriggerDataType = Vertex->TypeName == GetMetasoundDataTypeName<FTrigger>(); bool bIsRerouteNode = false; if (UMetasoundEditorGraphExternalNode* Node = Cast<UMetasoundEditorGraphExternalNode>(GraphPin->GetOwningNode())) { if (Node->GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName) { bIsRerouteNode = true; } } if (!bIsDefaultConstructed && !bIsTriggerDataType && !bIsRerouteNode) { return EVisibility::Visible; } } } } return EVisibility::Collapsed; })) .OnClicked(FOnClicked::CreateSPLambda(ParentPinType::AsShared(), [this]() { using namespace Editor; using namespace Frontend; if (UEdGraphPin* Pin = ParentPinType::GetPinObj()) { if (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Pin->GetOwningNode())) { if (UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(Node->GetGraph())) { UObject& MetaSound = MetaSoundGraph->GetMetasoundChecked(); const FScopedTransaction Transaction(LOCTEXT("MetaSoundEditorResetToClassDefault", "Reset to Class Default")); MetaSound.Modify(); MetaSoundGraph->Modify(); if (UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(Node)) { FMetasoundFrontendDocumentModifyContext& ModifyContext = FGraphBuilder::GetOutermostMetaSoundChecked(MetaSound).GetModifyContext(); UMetasoundEditorGraphMember* Member = MemberNode->GetMember(); if (ensure(Member)) { Member->ResetToClassDefault(); ModifyContext.AddMemberIDsModified({ Member->GetMemberID() }); } else { ModifyContext.SetDocumentModified(); } } else { if (UMetaSoundBuilderBase* Builder = GetBuilder()) { FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder(); if (DocBuilder.IsValid()) { if (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(DocBuilder, Pin)) { Builder->GetBuilder().RemoveNodeInputDefault(Node->GetNodeID(), Vertex->VertexID); } } } } } } } return FReply::Handled(); })) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ]
```

<a id="sym-678869"></a>

## Metasound::Editor::TMetasoundGraphPin::CreateResetToDefaultWidget::__anon250aafca0102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 344 · function

```
Metasound::Editor::TMetasoundGraphPin::CreateResetToDefaultWidget::__anon250aafca0102()
```

Лямбда AST · строки 344–382

```
343 Захват лямбды — [this]
345 Объявляет — using namespace Frontend;
346 Если (!ParentPinType::IsConnected())
348   Объявляет — UMetaSoundBuilderBase* Builder = GetBuilder();
349   Объявляет — UEdGraphPin* GraphPin = ParentPinType::GetPinObj();
350   Если (!Builder || !Builder->GetBuilder().IsValid() || !GraphPin)
352     Возвращает EVisibility::Collapsed
355   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetConstBuilder();
356   Объявляет — const FMetasoundFrontendNode* FrontendNode = nullptr;
357   Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(DocBuilder, GraphPin, &FrontendNode))
359     Вызывает check(FrontendNode)
360     Если (const FMetasoundFrontendVertexLiteral* Literal = DocBuilder.FindNodeInputDefault(FrontendNode->GetID(), Vertex->Name))
362       Объявляет — const bool bIsDefaultConstructed = Literal->Value.GetType() == EMetasoundFrontendLiteralType::None;
363       Объявляет — const bool bIsTriggerDataType = Vertex->TypeName == GetMetasoundDataTypeName<FTrigger>();
364       Объявляет — bool bIsRerouteNode = false;
365       Если (UMetasoundEditorGraphExternalNode* Node = Cast<UMetasoundEditorGraphExternalNode>(GraphPin->GetOwningNode()))
367         Если (Node->GetBreadcrumb().ClassName == FRerouteNodeTemplate::ClassName)
369           Записывает в bIsRerouteNode значение true
373       Если (!bIsDefaultConstructed && !bIsTriggerDataType && !bIsRerouteNode)
375         Возвращает EVisibility::Visible
381 Возвращает EVisibility::Collapsed
```

<a id="sym-678870"></a>

## Metasound::Editor::TMetasoundGraphPin::CreateResetToDefaultWidget::__anon250aafca0202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 384 · function

```
Metasound::Editor::TMetasoundGraphPin::CreateResetToDefaultWidget::__anon250aafca0202()
```

Лямбда AST · строки 384–432

```
383 Захват лямбды — [this]
385 Объявляет — using namespace Editor;
386 Объявляет — using namespace Frontend;
388 Если (UEdGraphPin* Pin = ParentPinType::GetPinObj())
390   Если (UMetasoundEditorGraphNode* Node = Cast<UMetasoundEditorGraphNode>(Pin->GetOwningNode()))
392     Если (UMetasoundEditorGraph* MetaSoundGraph = CastChecked<UMetasoundEditorGraph>(Node->GetGraph()))
394       Объявляет — UObject& MetaSound = MetaSoundGraph->GetMetasoundChecked();
395       Объявляет — const FScopedTransaction Transaction(LOCTEXT("MetaSoundEditorResetToClassDefault", "Reset to Class Default"));
396       Вызывает MetaSound.Modify()
397       Вызывает MetaSoundGraph->Modify()
399       Если (UMetasoundEditorGraphMemberNode* MemberNode = Cast<UMetasoundEditorGraphMemberNode>(Node))
401         Объявляет — FMetasoundFrontendDocumentModifyContext& ModifyContext = FGraphBuilder::GetOutermostMetaSoundChecked(MetaSound).GetModifyContext();
402         Объявляет — UMetasoundEditorGraphMember* Member = MemberNode->GetMember();
403         Если (ensure(Member))
405           Вызывает Member->ResetToClassDefault()
406           Вызывает ModifyContext.AddMemberIDsModified({ Member->GetMemberID() })
408         Иначе
410           Вызывает ModifyContext.SetDocumentModified()
413       Иначе
415         Если (UMetaSoundBuilderBase* Builder = GetBuilder())
417           Объявляет — FMetaSoundFrontendDocumentBuilder& DocBuilder = Builder->GetBuilder();
418           Если (DocBuilder.IsValid())
420             Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(DocBuilder, Pin))
422               Вызывает Builder->GetBuilder().RemoveNodeInputDefault(Node->GetNodeID(), Vertex->VertexID)
431 Возвращает FReply::Handled()
```

<a id="sym-678871"></a>

## Metasound::Editor::TMetasoundGraphPin::GetDefaultValueWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 440 · function

```
TSharedRef<SWidget> Metasound::Editor::TMetasoundGraphPin::GetDefaultValueWidget()
```

AST · строки 440–471

```
442 Объявляет — using namespace Frontend;
443 Объявляет — TSharedRef<SWidget> DefaultWidget = ParentPinType::GetDefaultValueWidget();
445 Если (!ShowDefaultValueWidget())
447   Возвращает SNullWidget::NullWidget
453 Объявляет — const FMetasoundFrontendVertex* FrontendVertex = GetFrontendVertex();
454 Если (!FrontendVertex || ParentPinType::IsArray())
456   Возвращает DefaultWidget
459 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ DefaultWidget ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ CreateResetToDefaultWidget() ]
```

<a id="sym-678872"></a>

## Metasound::Editor::TMetasoundGraphPin::GetPinIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 473 · function

```
const FSlateBrush * Metasound::Editor::TMetasoundGraphPin::GetPinIcon() const
```

AST · строки 473–495

```
475 Объявляет — const bool bIsConnected = ParentPinType::IsConnected();
478 Если (AccessType == EMetasoundFrontendVertexAccessType::Value)
480   Если (const ISlateStyle* MetasoundStyle = FSlateStyleRegistry::FindSlateStyle("MetaSoundStyle"))
482     Если (ParentPinType::IsArray())
484       Возвращает bIsConnected ? MetasoundStyle->GetBrush(TEXT("MetasoundEditor.Graph.ConstructorPinArray")) : MetasoundStyle->GetBrush(TEXT("MetasoundEditor.Graph.ConstructorPinArrayDisconnected"))
487     Иначе
489       Возвращает bIsConnected ? MetasoundStyle->GetBrush(TEXT("MetasoundEditor.Graph.ConstructorPin")) : MetasoundStyle->GetBrush(TEXT("MetasoundEditor.Graph.ConstructorPinDisconnected"))
494 Возвращает SGraphPin::GetPinIcon()
```

<a id="sym-678873"></a>

## Metasound::Editor::TMetasoundGraphPin::Tick

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 497 · function

```
void Metasound::Editor::TMetasoundGraphPin::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 497–534

```
499 Вызывает CacheNodeOffset(AllottedGeometry)
501 Если (UEdGraphPin* GraphPin = ParentPinType::GetPinObj())
503   Объявляет — const bool bIsHoveringPin = ParentPinType::IsHovered();
506   Если (bIsHoveringPin || PinInspector.IsValid())
508     Вызывает UpdatePinInspector(*GraphPin, bIsHoveringPin, PinInspector, ParentPinType::ValueInspectorTooltip, [this](FVector2f& OutTooltipLocation) { ParentPinType::GetInteractiveTooltipLocation(OutTooltipLocation); })
516   Если (bIsHoveringPin || PinAudioInspector.IsValid())
518     Если (UMetaSoundBuilderBase* Builder = GetBuilder())
520       Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(Builder->GetConstBuilder(), GraphPin))
522         Если (Vertex->TypeName == GetMetasoundDataTypeName<FAudioBuffer>())
524           Вызывает UpdatePinAudioInspector(*GraphPin, bIsHoveringPin, PinAudioInspector, ParentPinType::ValueInspectorTooltip, [this](FVector2f& OutTooltipLocation) { ParentPinType::GetInteractiveTooltipLocation(OutTooltipLocation); })
```

<a id="sym-678874"></a>

## Metasound::Editor::TMetasoundGraphPin::Tick::__anon250aafca0302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 510 · function

```
Metasound::Editor::TMetasoundGraphPin::Tick::__anon250aafca0302(FVector2f& OutTooltipLocation)
```

Лямбда AST · строки 510–512

```
509 Захват лямбды — [this]
511 Вызывает ParentPinType::GetInteractiveTooltipLocation(OutTooltipLocation)
```

<a id="sym-678875"></a>

## Metasound::Editor::TMetasoundGraphPin::Tick::__anon250aafca0402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 526 · function

```
Metasound::Editor::TMetasoundGraphPin::Tick::__anon250aafca0402(FVector2f& OutTooltipLocation)
```

Лямбда AST · строки 526–528

```
525 Захват лямбды — [this]
527 Вызывает ParentPinType::GetInteractiveTooltipLocation(OutTooltipLocation)
```

<a id="sym-678876"></a>

## Metasound::Editor::SMetasoundGraphPin::~SMetasoundGraphPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 540 · prototype

```
Metasound::Editor::SMetasoundGraphPin::~SMetasoundGraphPin()
```

Явное объявление · строки 540–540

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678877"></a>

## Metasound::Editor::SMetasoundGraphPin::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 542 · function

```
void Metasound::Editor::SMetasoundGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 542–546

```
544 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
545 Вызывает CacheAccessType()
```

<a id="sym-678878"></a>

## Metasound::Editor::SMetasoundGraphPinBool::~SMetasoundGraphPinBool

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 552 · prototype

```
Metasound::Editor::SMetasoundGraphPinBool::~SMetasoundGraphPinBool()
```

Явное объявление · строки 552–552

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678879"></a>

## Metasound::Editor::SMetasoundGraphPinBool::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 554 · function

```
void Metasound::Editor::SMetasoundGraphPinBool::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 554–558

```
556 Вызывает SGraphPinBool::Construct(SGraphPinBool::FArguments(), InGraphPinObj)
557 Вызывает CacheAccessType()
```

<a id="sym-678880"></a>

## Metasound::Editor::SMetasoundGraphPinFloat::~SMetasoundGraphPinFloat

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 564 · prototype

```
Metasound::Editor::SMetasoundGraphPinFloat::~SMetasoundGraphPinFloat()
```

Явное объявление · строки 564–564

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678881"></a>

## Metasound::Editor::SMetasoundGraphPinFloat::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 566 · function

```
void Metasound::Editor::SMetasoundGraphPinFloat::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 566–570

```
568 Вызывает SGraphPinNum<float>::Construct(SGraphPinNum<float>::FArguments(), InGraphPinObj)
569 Вызывает CacheAccessType()
```

<a id="sym-678882"></a>

## Metasound::Editor::SMetasoundGraphPinInteger::~SMetasoundGraphPinInteger

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 576 · prototype

```
Metasound::Editor::SMetasoundGraphPinInteger::~SMetasoundGraphPinInteger()
```

Явное объявление · строки 576–576

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678883"></a>

## Metasound::Editor::SMetasoundGraphPinInteger::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 578 · function

```
void Metasound::Editor::SMetasoundGraphPinInteger::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 578–582

```
580 Вызывает SGraphPinInteger::Construct(SGraphPinInteger::FArguments(), InGraphPinObj)
581 Вызывает CacheAccessType()
```

<a id="sym-678884"></a>

## Metasound::Editor::SMetasoundGraphPinObject::~SMetasoundGraphPinObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 588 · prototype

```
Metasound::Editor::SMetasoundGraphPinObject::~SMetasoundGraphPinObject()
```

Явное объявление · строки 588–588

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678885"></a>

## Metasound::Editor::SMetasoundGraphPinObject::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 590 · function

```
void Metasound::Editor::SMetasoundGraphPinObject::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 590–594

```
592 Вызывает SGraphPinObject::Construct(SGraphPinObject::FArguments(), InGraphPinObj)
593 Вызывает CacheAccessType()
```

<a id="sym-678886"></a>

## Metasound::Editor::SMetasoundGraphPinString::~SMetasoundGraphPinString

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 600 · prototype

```
Metasound::Editor::SMetasoundGraphPinString::~SMetasoundGraphPinString()
```

Явное объявление · строки 600–600

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678887"></a>

## Metasound::Editor::SMetasoundGraphPinString::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 602 · function

```
void Metasound::Editor::SMetasoundGraphPinString::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 602–606

```
604 Вызывает SGraphPinString::Construct(SGraphPinString::FArguments(), InGraphPinObj)
605 Вызывает CacheAccessType()
```

<a id="sym-678888"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::~SMetaSoundGraphPinKnot

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 612 · prototype

```
Metasound::Editor::SMetaSoundGraphPinKnot::~SMetaSoundGraphPinKnot()
```

Явное объявление · строки 612–612

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-678889"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 614 · prototype

```
void Metasound::Editor::SMetaSoundGraphPinKnot::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0679.md#sym-678848)

<a id="sym-678890"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::GetPinColor

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 616 · prototype

```
FSlateColor Metasound::Editor::SMetaSoundGraphPinKnot::GetPinColor() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678850)

<a id="sym-678891"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::GetPinIcon

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 618 · prototype

```
const FSlateBrush * Metasound::Editor::SMetaSoundGraphPinKnot::GetPinIcon() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678851)

<a id="sym-678892"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::CanInspectPin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 621 · prototype

```
bool Metasound::Editor::SMetaSoundGraphPinKnot::CanInspectPin(const UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0679.md#sym-678847)

<a id="sym-678893"></a>

## Metasound::Editor::SMetaSoundGraphPinKnot::CacheHasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundGraphPin.h, строка 623 · prototype

```
void Metasound::Editor::SMetaSoundGraphPinKnot::CacheHasRequiredConnections()
```

[Разбор связанной реализации](symbols-0679.md#sym-678849)

<a id="sym-678894"></a>

## Metasound::Editor::InputBrowserPrivate::GetColorForTypeName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 50 · function

```
FLinearColor Metasound::Editor::InputBrowserPrivate::GetColorForTypeName(FName TypeName)
```

AST · строки 50–58

```
52 Объявляет — TSharedRef<FMetaSoundGraphPanelPinFactory> PinFactory = FMetaSoundGraphPanelPinFactory::GetChecked();
53 Если (const FEdGraphPinType* PinType = PinFactory->FindPinType(TypeName))
55   Возвращает PinFactory->GetPinColor(*PinType)
57 Возвращает PinFactory->GetPinColor(FEdGraphPinType())
```

<a id="sym-678895"></a>

## Metasound::Editor::InputBrowserPrivate::GetIconForTypeName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 60 · function

```
const FSlateBrush * Metasound::Editor::InputBrowserPrivate::GetIconForTypeName(FName TypeName)
```

AST · строки 60–65

```
62 Объявляет — const IMetasoundEditorModule& EditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
63 Объявляет — constexpr bool bIsConstructorType = false;
64 Возвращает EditorModule.GetIconBrush(TypeName, bIsConstructorType)
```

<a id="sym-678896"></a>

## Metasound::Editor::InputBrowserPrivate::HasNonDefaultPageOverrides

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 68 · function

```
bool Metasound::Editor::InputBrowserPrivate::HasNonDefaultPageOverrides(const FMetaSoundFrontendDocumentBuilder & Builder,FName InputName)
```

AST · строки 68–94

```
70 Объявляет — using namespace Metasound::Frontend;
72 Объявляет — const FMetasoundFrontendClassInput* GraphInput = Builder.FindGraphInput(InputName);
73 Если (!GraphInput)
75   Возвращает false
78 Объявляет — const FMetasoundFrontendLiteral* DefaultPageLiteral = GraphInput->FindConstDefault(DefaultPageID);
79 Если (!DefaultPageLiteral)
81   Возвращает false
84 Объявляет — bool bHasPageOverrides = false;
85 Вызывает GraphInput->IterateDefaults([&](const FGuid& PageID, const FMetasoundFrontendLiteral& Literal) { if (PageID != DefaultPageID && !Literal.IsEqual(*DefaultPageLiteral)) { bHasPageOverrides = true; } })
93 Возвращает bHasPageOverrides
```

<a id="sym-678897"></a>

## Metasound::Editor::InputBrowserPrivate::HasNonDefaultPageOverrides::__anondcec35000102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 86 · function

```
Metasound::Editor::InputBrowserPrivate::HasNonDefaultPageOverrides::__anondcec35000102(const FGuid& PageID, const FMetasoundFrontendLiteral& Literal)
```

Лямбда AST · строки 86–91

```
85 Захват лямбды — [&]
87 Если (PageID != DefaultPageID && !Literal.IsEqual(*DefaultPageLiteral))
89   Записывает в bHasPageOverrides значение true
```

<a id="sym-678898"></a>

## Metasound::Editor::FInputBrowserRow::GetDocumentInterface

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 101 · function

```
IMetaSoundDocumentInterface * Metasound::Editor::FInputBrowserRow::GetDocumentInterface() const
```

AST · строки 101–104

```
103 Возвращает Cast<IMetaSoundDocumentInterface>(Asset.Get())
```

<a id="sym-678899"></a>

## Metasound::Editor::FInputBrowserRow::ReadCellData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 106 · function

```
void Metasound::Editor::FInputBrowserRow::ReadCellData(FInputBrowserCellData & OutCell,const FMetasoundFrontendClassInput & Input,const FMetaSoundFrontendPresetTemplate * PresetTemplate)
```

AST · строки 106–129

```
111 Объявляет — using namespace Metasound::Frontend;
113 Записывает в OutCell.NodeID значение Input.NodeID
114 Записывает в OutCell.bIsPreset значение (PresetTemplate != nullptr)
115 Записывает в OutCell.bInputExists значение true
116 Записывает в OutCell.bOverridesDefault значение false
118 Если (PresetTemplate)
120   Объявляет — const FMetaSoundFrontendPresetVertexMetadata* VertexMeta = PresetTemplate->FindConstVertexMetadata<FMetaSoundFrontendPresetVertexMetadata>(Input.NodeID);
122   Записывает в OutCell.bOverridesDefault значение VertexMeta ? VertexMeta->bOverrideInheritedDefault : false
125 Если (const FMetasoundFrontendLiteral* DefaultLiteral = Input.FindConstDefault(DefaultPageID))
127   Записывает в OutCell.Value значение *DefaultLiteral
```

<a id="sym-678900"></a>

## Metasound::Editor::FInputBrowserRow::BuildRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 131 · function

```
TArray<FInputBrowserColumnDef> Metasound::Editor::FInputBrowserRow::BuildRow(TSharedPtr<FInputBrowserRow> & OutRow,UObject * InAsset)
```

AST · строки 131–172

```
133 Объявляет — using namespace Metasound::Frontend;
135 Объявляет — IMetaSoundDocumentInterface* DocInterface = Cast<IMetaSoundDocumentInterface>(InAsset);
136 Если (!DocInterface)
138   Возвращает {}
141 Объявляет — TArray<FInputBrowserColumnDef> FoundColumns;
143 Записывает в OutRow значение MakeShared<FInputBrowserRow>()
144 Записывает в OutRow->Asset значение InAsset
145 Записывает в OutRow->AssetName значение InAsset->GetName()
147 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
148 Объявляет — const FMetasoundFrontendClassInterface& Interface = Document.RootGraph.GetDefaultInterface();
150 Объявляет — const FMetaSoundFrontendPresetTemplate* PresetTemplate = Document.Template.GetPtr<FMetaSoundFrontendPresetTemplate>();
152 Перебор — for (const FMetasoundFrontendClassInput& Input : Interface.Inputs)
154   Если (Input.TypeName == InputBrowserPrivate::TriggerTypeName || Input.TypeName == InputBrowserPrivate::AudioTypeName)
156     Переходит к следующей итерации — continue;
159   Объявляет — FInputBrowserCellData CellData;
160   Вызывает ReadCellData(CellData, Input, PresetTemplate)
161   Вызывает OutRow->Cells.Add(Input.Name, MoveTemp(CellData))
163   Объявляет — FInputBrowserColumnDef ColDef;
164   Записывает в ColDef.InputName значение Input.Name
165   Записывает в ColDef.TypeName значение Input.TypeName
166   Объявляет — const FMetasoundFrontendLiteral* DefaultLiteral = Input.FindConstDefault(DefaultPageID);
167   Записывает в ColDef.LiteralType значение DefaultLiteral ? DefaultLiteral->GetType() : EMetasoundFrontendLiteralType::None
168   Вызывает FoundColumns.Add(MoveTemp(ColDef))
171 Возвращает FoundColumns
```

<a id="sym-678901"></a>

## Metasound::Editor::SMetasoundInputBrowser::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 178 · function

```
void Metasound::Editor::SMetasoundInputBrowser::Construct(const FArguments & InArgs)
```

AST · строки 178–323

```
180 Записывает в HeaderRow значение SNew(SHeaderRow)
182 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("FilterLabel", "Filter:")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SSearchBox) .HintText(LOCTEXT("SearchHint", "Filter inputs by name...")) .OnTextChanged(this, &SMetasoundInputBrowser::OnNameFilterChanged) ] ] // Splitter: Pin list | Table + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) // Left panel: Table + SSplitter::Slot() .Value(0.75f) [ SNew(SScrollBox) .Orientation(Orient_Horizontal) + SScrollBox::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<FInputBrowserRow>>) .ListItemsSource(&Rows) .OnGenerateRow(this, &SMetasoundInputBrowser::OnGenerateRow) .HeaderRow(HeaderRow) .SelectionMode(ESelectionMode::Single) .OnContextMenuOpening(this, &SMetasoundInputBrowser::OnAssetContextMenuOpening) ] ] // Right panel: Pinned columns list + SSplitter::Slot() .Value(0.25f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InputsHeader", "Inputs")) .Font(FAppStyle::GetFontStyle("BoldFont")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ShowAllTooltip", "Show All")) .OnClicked_Lambda([this]() { bHasExplicitPins = true; PinnedInputNames.Empty(); for (const FInputBrowserColumnDef& ColDef : AllColumns) { PinnedInputNames.Add(ColDef.InputName); } ApplyFilters(); RebuildColumns(); if (ListView.IsValid()) { ListView->RequestListRefresh(); } if (PinListView.IsValid()) { PinListView->RequestListRefresh(); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Pinned")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("HideAllTooltip", "Hide All")) .OnClicked_Lambda([this]() { bHasExplicitPins = true; PinnedInputNames.Empty(); ApplyFilters(); RebuildColumns(); if (ListView.IsValid()) { ListView->RequestListRefresh(); } if (PinListView.IsValid()) { PinListView->RequestListRefresh(); } return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Unpinned")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(PinListView, SListView<TSharedPtr<FInputBrowserColumnDef>>) .ListItemsSource(&FilteredPinListItems) .OnGenerateRow(this, &SMetasoundInputBrowser::OnGeneratePinRow) .SelectionMode(ESelectionMode::None) ] ] ] ]
322 Записывает в PostUndoRedoHandle значение FEditorDelegates::PostUndoRedo.AddSP(this, &SMetasoundInputBrowser::RefreshAllRows)
```

<a id="sym-678902"></a>

## Metasound::Editor::SMetasoundInputBrowser::Construct::__anondcec35000202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 265 · function

```
Metasound::Editor::SMetasoundInputBrowser::Construct::__anondcec35000202()
```

Лямбда AST · строки 265–277

```
264 Захват лямбды — [this]
266 Записывает в bHasExplicitPins значение true
267 Вызывает PinnedInputNames.Empty()
268 Перебор — for (const FInputBrowserColumnDef& ColDef : AllColumns)
270   Вызывает PinnedInputNames.Add(ColDef.InputName)
272 Вызывает ApplyFilters()
273 Вызывает RebuildColumns()
274 Если (ListView.IsValid())
274   Вызывает ListView->RequestListRefresh()
275 Если (PinListView.IsValid())
275   Вызывает PinListView->RequestListRefresh()
276 Возвращает FReply::Handled()
```

<a id="sym-678903"></a>

## Metasound::Editor::SMetasoundInputBrowser::Construct::__anondcec35000302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 293 · function

```
Metasound::Editor::SMetasoundInputBrowser::Construct::__anondcec35000302()
```

Лямбда AST · строки 293–301

```
292 Захват лямбды — [this]
294 Записывает в bHasExplicitPins значение true
295 Вызывает PinnedInputNames.Empty()
296 Вызывает ApplyFilters()
297 Вызывает RebuildColumns()
298 Если (ListView.IsValid())
298   Вызывает ListView->RequestListRefresh()
299 Если (PinListView.IsValid())
299   Вызывает PinListView->RequestListRefresh()
300 Возвращает FReply::Handled()
```

<a id="sym-678904"></a>

## Metasound::Editor::SMetasoundInputBrowser::~SMetasoundInputBrowser

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 325 · function

```
Metasound::Editor::SMetasoundInputBrowser::~SMetasoundInputBrowser()
```

AST · строки 325–329

```
327 Вызывает FEditorDelegates::PostUndoRedo.Remove(PostUndoRedoHandle)
328 Вызывает UnsubscribeAllBuilders()
```

<a id="sym-678905"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnFocusReceived

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 331 · function

```
FReply Metasound::Editor::SMetasoundInputBrowser::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 331–336

```
333 Вызывает RefreshAllRows()
334 Вызывает ScanAndSubscribeBuilders()
335 Возвращает SCompoundWidget::OnFocusReceived(MyGeometry, InFocusEvent)
```

<a id="sym-678906"></a>

## Metasound::Editor::SMetasoundInputBrowser::SetAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 338 · function

```
void Metasound::Editor::SMetasoundInputBrowser::SetAssets(const TArray<TWeakObjectPtr<UObject>> & InAssets)
```

AST · строки 338–346

```
342 Вызывает UnsubscribeAllBuilders()
344 Записывает в SourceAssets значение InAssets
345 Вызывает RebuildData()
```

<a id="sym-678907"></a>

## Metasound::Editor::SMetasoundInputBrowser::RebuildData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 348 · function

```
void Metasound::Editor::SMetasoundInputBrowser::RebuildData()
```

AST · строки 348–397

```
350 Вызывает Rows.Empty()
351 Вызывает AllColumns.Empty()
352 Вызывает PinnedInputNames.Empty()
353 Записывает в bHasExplicitPins значение false
355 Перебор — for (const TWeakObjectPtr<UObject>& WeakAsset : SourceAssets)
357   Объявляет — UObject* Asset = WeakAsset.Get();
358   Если (!Asset)
360     Переходит к следующей итерации — continue;
363   Объявляет — TSharedPtr<FInputBrowserRow> Row;
364   Объявляет — TArray<FInputBrowserColumnDef> AssetColumns = FInputBrowserRow::BuildRow(Row, Asset);
366   Если (Row.IsValid())
368     Вызывает Rows.Add(Row)
371     Перебор — for (const FInputBrowserColumnDef& ColDef : AssetColumns)
373       Вызывает AllColumns.AddUnique(ColDef)
379 Вызывает AllColumns.Sort([](const FInputBrowserColumnDef& A, const FInputBrowserColumnDef& B) { return A.InputName.LexicalLess(B.InputName); })
384 Вызывает ApplyFilters()
385 Вызывает RebuildColumns()
387 Если (ListView.IsValid())
389   Вызывает ListView->RebuildList()
391 Если (PinListView.IsValid())
393   Вызывает PinListView->RequestListRefresh()
396 Вызывает ScanAndSubscribeBuilders()
```

<a id="sym-678908"></a>

## Metasound::Editor::SMetasoundInputBrowser::RebuildData::__anondcec35000402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 380 · function

```
Metasound::Editor::SMetasoundInputBrowser::RebuildData::__anondcec35000402(const FInputBrowserColumnDef& A, const FInputBrowserColumnDef& B)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — []
381 Возвращает A.InputName.LexicalLess(B.InputName)
```

<a id="sym-678909"></a>

## Metasound::Editor::SMetasoundInputBrowser::ApplyFilters

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 399 · function

```
void Metasound::Editor::SMetasoundInputBrowser::ApplyFilters()
```

AST · строки 399–449

```
401 Вызывает FilteredColumns.Empty()
402 Вызывает FilteredPinListItems.Empty()
404 Перебор — for (const FInputBrowserColumnDef& ColDef : AllColumns)
407   Если (!NameFilter.IsEmpty())
409     Если (!ColDef.InputName.ToString().Contains(NameFilter))
411       Переходит к следующей итерации — continue;
416   Вызывает FilteredPinListItems.Add(MakeShared<FInputBrowserColumnDef>(ColDef))
419   Если (!bHasExplicitPins || PinnedInputNames.Contains(ColDef.InputName))
421     Вызывает FilteredColumns.Add(ColDef)
426 Перебор — for (TSharedPtr<FInputBrowserRow>& Row : Rows)
428   Объявляет — bool bHasAny = false;
429   Перебор — for (const FInputBrowserColumnDef& ColDef : FilteredColumns)
431     Объявляет — const FInputBrowserCellData* Cell = Row->Cells.Find(ColDef.InputName);
432     Если (Cell && Cell->bInputExists)
434       Записывает в bHasAny значение true
435       Выходит из ближайшего цикла или switch — break;
438   Записывает в Row->bHasVisibleInputs значение bHasAny
441 Вызывает Rows.StableSort([](const TSharedPtr<FInputBrowserRow>& A, const TSharedPtr<FInputBrowserRow>& B) { if (A->bHasVisibleInputs != B->bHasVisibleInputs) { return A->bHasVisibleInputs; // rows with visible inputs first } return false; // preserve original order otherwise })
```

<a id="sym-678910"></a>

## Metasound::Editor::SMetasoundInputBrowser::ApplyFilters::__anondcec35000502

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 442 · function

```
Metasound::Editor::SMetasoundInputBrowser::ApplyFilters::__anondcec35000502(const TSharedPtr<FInputBrowserRow>& A, const TSharedPtr<FInputBrowserRow>& B)
```

Лямбда AST · строки 442–448

```
441 Захват лямбды — []
443 Если (A->bHasVisibleInputs != B->bHasVisibleInputs)
445   Возвращает A->bHasVisibleInputs
447 Возвращает false
```

<a id="sym-678911"></a>

## Metasound::Editor::SMetasoundInputBrowser::RebuildColumns

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 451 · function

```
void Metasound::Editor::SMetasoundInputBrowser::RebuildColumns()
```

AST · строки 451–487

```
453 Если (!HeaderRow.IsValid())
455   Завершает вызов без значения
459 Объявляет — TArray<SHeaderRow::FColumn::FArguments> ColumnArgs;
462 Вызывает ColumnArgs.Add( SHeaderRow::Column(InputBrowserPrivate::Column_AssetName) .DefaultLabel(LOCTEXT("AssetNameColumn", "Asset")) .ManualWidth(200.0f) .ShouldGenerateWidget(true) )
470 Перебор — for (const FInputBrowserColumnDef& ColDef : FilteredColumns)
472   Объявляет — FText TypeSuffix = FText::FromName(ColDef.TypeName);
473   Объявляет — FText Label = FText::Format(LOCTEXT("InputColumnLabelFmt", "{0}"), FText::FromName(ColDef.InputName));
474   Объявляет — FText Tooltip = FText::Format(LOCTEXT("InputColumnTooltipFmt", "{0} ({1})"), FText::FromName(ColDef.InputName), TypeSuffix);
476   Вызывает ColumnArgs.Add( SHeaderRow::Column(ColDef.InputName) .DefaultLabel(Label) .DefaultTooltip(Tooltip) .ManualWidth(140.0f) .ShouldGenerateWidget(true) )
485 Вызывает HeaderRow->ClearColumns()
486 Вызывает HeaderRow->AddColumns(ColumnArgs)
```

<a id="sym-678912"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnGenerateRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 489 · function

```
TSharedRef<ITableRow> Metasound::Editor::SMetasoundInputBrowser::OnGenerateRow(TSharedPtr<FInputBrowserRow> InRow,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 489–496

```
493 Возвращает SNew(SMetasoundInputBrowserTableRow, OwnerTable) .RowData(InRow) .Browser(this)
```

<a id="sym-678913"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 498 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget(const TSharedRef<FInputBrowserRow> & InRow,const FInputBrowserColumnDef & InColumnDef)
```

AST · строки 498–772

```
502 Объявляет — FInputBrowserCellData* CellData = InRow->Cells.Find(InColumnDef.InputName);
504 Если (!CellData || !CellData->bInputExists)
507   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NAText", "\u2014")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Justification(ETextJustify::Center) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SBox).MinDesiredWidth(InputBrowserPrivate::ResetButtonWidth) ]
528 Объявляет — const bool bIsInherited = CellData->bIsPreset && !CellData->bOverridesDefault;
529 Объявляет — FText InheritedTooltip = bIsInherited ? LOCTEXT("InheritedTooltip", "Inherited from parent preset (not overridden)") : FText::GetEmpty();
533 Объявляет — TWeakPtr<FInputBrowserRow> WeakRow = InRow;
534 Объявляет — FName InputName = InColumnDef.InputName;
537 Объявляет — TSharedRef<SWidget> ValueWidget = SNullWidget::NullWidget;
539 Выбор ветви — switch (CellData->Value.GetType())
541   Ветка EMetasoundFrontendLiteralType::Boolean
543     Объявляет — bool bCurrentValue = false;
544     Вызывает CellData->Value.TryGet(bCurrentValue)
546     Записывает в ValueWidget значение SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .IsChecked(bCurrentValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda([this, WeakRow, InputName](ECheckBoxState NewState) { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { FMetasoundFrontendLiteral NewLiteral; NewLiteral.Set(NewState == ECheckBoxState::Checked); CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral); } }) .ToolTipText(InheritedTooltip) ]
563     Выходит из ближайшего цикла или switch — break;
566   Ветка EMetasoundFrontendLiteralType::Float
568     Объявляет — float CurrentValue = 0.0f;
569     Вызывает CellData->Value.TryGet(CurrentValue)
571     Записывает в ValueWidget значение SNew(SSpinBox<float>) .Value(CurrentValue) .OnValueCommitted_Lambda([this, WeakRow, InputName](float NewValue, ETextCommit::Type) { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { FMetasoundFrontendLiteral NewLiteral; NewLiteral.Set(NewValue); CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral); } }) .ToolTipText(InheritedTooltip)
583     Выходит из ближайшего цикла или switch — break;
586   Ветка EMetasoundFrontendLiteralType::Integer
588     Объявляет — int32 CurrentValue = 0;
589     Вызывает CellData->Value.TryGet(CurrentValue)
591     Записывает в ValueWidget значение SNew(SSpinBox<int32>) .Value(CurrentValue) .OnValueCommitted_Lambda([this, WeakRow, InputName](int32 NewValue, ETextCommit::Type) { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { FMetasoundFrontendLiteral NewLiteral; NewLiteral.Set(NewValue); CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral); } }) .ToolTipText(InheritedTooltip)
603     Выходит из ближайшего цикла или switch — break;
606   Ветка EMetasoundFrontendLiteralType::String
608     Объявляет — FString CurrentValue;
609     Вызывает CellData->Value.TryGet(CurrentValue)
611     Записывает в ValueWidget значение SNew(SEditableTextBox) .Text(FText::FromString(CurrentValue)) .OnTextCommitted_Lambda([this, WeakRow, InputName](const FText& NewText, ETextCommit::Type) { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { FMetasoundFrontendLiteral NewLiteral; NewLiteral.Set(NewText.ToString()); CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral); } }) .ToolTipText(InheritedTooltip)
623     Выходит из ближайшего цикла или switch — break;
626   Ветка default
629     Объявляет — FText FullText = FText::FromString(CellData->Value.ToString());
630     Объявляет — FText DisplayText;
632     Если (CellData->Value.IsArray())
634       Записывает в DisplayText значение FText::Format(LOCTEXT("ArrayElementCountFmt", "({0} element array)"), CellData->Value.GetArrayNum())
636     Иначе
636       Если (CellData->Value.GetType() == EMetasoundFrontendLiteralType::UObject)
638         Объявляет — UObject* Object = nullptr;
639         Вызывает CellData->Value.TryGet(Object)
640         Записывает в DisplayText значение Object ? FText::FromString(Object->GetName()) : LOCTEXT("NoneObject", "(None)")
644       Иначе
646         Записывает в DisplayText значение FullText
649     Записывает в ValueWidget значение SNew(STextBlock) .Text(DisplayText) .ToolTipText(FullText)
652     Выходит из ближайшего цикла или switch — break;
657 Если (!CellData->bIsPreset)
659   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ ValueWidget ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ SNew(SBox).MinDesiredWidth(InputBrowserPrivate::ResetButtonWidth) ]
678 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ SNew(SBox) .IsEnabled_Lambda([WeakRow, InputName]() { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { if (const FInputBrowserCellData* Cell = Row->Cells.Find(InputName)) { return Cell->bOverridesDefault; } } return false; }) [ ValueWidget ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ // Pencil icon: visible when inheriting, click to begin overriding SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("BeginOverrideTooltip", "Override inherited default")) .Visibility_Lambda([WeakRow, InputName]() { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { if (const FInputBrowserCellData* Cell = Row->Cells.Find(InputName)) { return Cell->bOverridesDefault ? EVisibility::Collapsed : EVisibility::Visible; } } return EVisibility::Collapsed; }) .OnClicked_Lambda([this, WeakRow, InputName]() { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { BeginOverride(Row.ToSharedRef(), InputName); } return FReply::Handled(); }) .ContentPadding(0) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ // Reset icon: visible when overriding, click to revert to inherited SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ResetToInheritedTooltip", "Reset to inherited default from parent preset")) .Visibility_Lambda([WeakRow, InputName]() { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { if (const FInputBrowserCellData* Cell = Row->Cells.Find(InputName)) { return Cell->bOverridesDefault ? EVisibility::Visible : EVisibility::Collapsed; } } return EVisibility::Collapsed; }) .OnClicked_Lambda([this, WeakRow, InputName]() { if (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin()) { ResetToDefault(Row.ToSharedRef(), InputName); } return FReply::Handled(); }) .ContentPadding(0) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-678914"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000602

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 553 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000602(ECheckBoxState NewState)
```

Лямбда AST · строки 553–560

```
552 Захват лямбды — [this, WeakRow, InputName]
554 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
556   Объявляет — FMetasoundFrontendLiteral NewLiteral;
557   Вызывает NewLiteral.Set(NewState == ECheckBoxState::Checked)
558   Вызывает CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral)
```

<a id="sym-678915"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000702

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 574 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000702(float NewValue, ETextCommit::Type)
```

Лямбда AST · строки 574–581

```
573 Захват лямбды — [this, WeakRow, InputName]
575 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
577   Объявляет — FMetasoundFrontendLiteral NewLiteral;
578   Вызывает NewLiteral.Set(NewValue)
579   Вызывает CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral)
```

<a id="sym-678916"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000802

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 594 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000802(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 594–601

```
593 Захват лямбды — [this, WeakRow, InputName]
595 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
597   Объявляет — FMetasoundFrontendLiteral NewLiteral;
598   Вызывает NewLiteral.Set(NewValue)
599   Вызывает CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral)
```

<a id="sym-678917"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000902

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 614 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000902(const FText& NewText, ETextCommit::Type)
```

Лямбда AST · строки 614–621

```
613 Захват лямбды — [this, WeakRow, InputName]
615 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
617   Объявляет — FMetasoundFrontendLiteral NewLiteral;
618   Вызывает NewLiteral.Set(NewText.ToString())
619   Вызывает CommitCellValue(Row.ToSharedRef(), InputName, NewLiteral)
```

<a id="sym-678918"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000a02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 686 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000a02()
```

Лямбда AST · строки 686–695

```
685 Захват лямбды — [WeakRow, InputName]
687 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
689   Если (const FInputBrowserCellData* Cell = Row->Cells.Find(InputName))
691     Возвращает Cell->bOverridesDefault
694 Возвращает false
```

<a id="sym-678919"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000b02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 711 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000b02()
```

Лямбда AST · строки 711–720

```
710 Захват лямбды — [WeakRow, InputName]
712 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
714   Если (const FInputBrowserCellData* Cell = Row->Cells.Find(InputName))
716     Возвращает Cell->bOverridesDefault ? EVisibility::Collapsed : EVisibility::Visible
719 Возвращает EVisibility::Collapsed
```

<a id="sym-678920"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000c02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 722 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000c02()
```

Лямбда AST · строки 722–728

```
721 Захват лямбды — [this, WeakRow, InputName]
723 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
725   Вызывает BeginOverride(Row.ToSharedRef(), InputName)
727 Возвращает FReply::Handled()
```

<a id="sym-678921"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000d02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 747 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000d02()
```

Лямбда AST · строки 747–756

```
746 Захват лямбды — [WeakRow, InputName]
748 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
750   Если (const FInputBrowserCellData* Cell = Row->Cells.Find(InputName))
752     Возвращает Cell->bOverridesDefault ? EVisibility::Visible : EVisibility::Collapsed
755 Возвращает EVisibility::Collapsed
```

<a id="sym-678922"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000e02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 758 · function

```
Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget::__anondcec35000e02()
```

Лямбда AST · строки 758–764

```
757 Захват лямбды — [this, WeakRow, InputName]
759 Если (TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin())
761   Вызывает ResetToDefault(Row.ToSharedRef(), InputName)
763 Возвращает FReply::Handled()
```

<a id="sym-678923"></a>

## Metasound::Editor::SMetasoundInputBrowser::CommitCellValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 775 · function

```
void Metasound::Editor::SMetasoundInputBrowser::CommitCellValue(const TSharedRef<FInputBrowserRow> & InRow,FName InputName,const FMetasoundFrontendLiteral & NewValue)
```

AST · строки 775–804

```
780 Объявляет — using namespace Metasound::Frontend;
782 Объявляет — IMetaSoundDocumentInterface* DocInterface = InRow->GetDocumentInterface();
783 Если (!DocInterface)
785   Завершает вызов без значения
788 Объявляет — UObject* Asset = InRow->Asset.Get();
790 Объявляет — FScopedTransaction Transaction(LOCTEXT("EditMetaSoundInput", "Edit MetaSound Input Value"));
791 Вызывает Asset->Modify()
793 Объявляет — IDocumentBuilderRegistry& Registry = IDocumentBuilderRegistry::GetChecked();
794 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Registry.FindOrBeginBuilding(TScriptInterface<IMetaSoundDocumentInterface>(Asset));
795 Вызывает SubscribeToBuilder(Builder, InRow)
796 Вызывает Builder.SetGraphInputDefault(InputName, NewValue, &DefaultPageID)
798 Вызывает RefreshRow(InRow)
800 Если (ListView.IsValid())
802   Вызывает ListView->RebuildList()
```

<a id="sym-678924"></a>

## Metasound::Editor::SMetasoundInputBrowser::ResetToDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 806 · function

```
void Metasound::Editor::SMetasoundInputBrowser::ResetToDefault(const TSharedRef<FInputBrowserRow> & InRow,FName InputName)
```

AST · строки 806–854

```
810 Объявляет — using namespace Metasound::Frontend;
812 Объявляет — IMetaSoundDocumentInterface* DocInterface = InRow->GetDocumentInterface();
813 Если (!DocInterface)
815   Завершает вызов без значения
818 Объявляет — UObject* Asset = InRow->Asset.Get();
820 Объявляет — IDocumentBuilderRegistry& Registry = IDocumentBuilderRegistry::GetChecked();
821 Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Registry.FindOrBeginBuilding(TScriptInterface<IMetaSoundDocumentInterface>(Asset));
822 Вызывает SubscribeToBuilder(Builder, InRow)
824 Если (InputBrowserPrivate::HasNonDefaultPageOverrides(Builder, InputName))
826   Объявляет — EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("ResetPagedDefaultsWarning", "This input has overridden values on non-default pages that will be lost.\n\n" "Are you sure you want to reset all pages to inherited default values?"), LOCTEXT("ResetPagedDefaultsTitle", "Reset Input Default"));
833   Если (Result != EAppReturnType::Yes)
835     Завершает вызов без значения
839 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetMetaSoundInput", "Reset MetaSound Input to Inherited Default"));
840 Вызывает Asset->Modify()
842 Вызывает Builder.ResetGraphInputDefault(InputName)
846 Вызывает Builder.ConfigureDocument()
848 Вызывает RefreshRow(InRow)
850 Если (ListView.IsValid())
852   Вызывает ListView->RebuildList()
```

<a id="sym-678925"></a>

## Metasound::Editor::SMetasoundInputBrowser::BeginOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 856 · function

```
void Metasound::Editor::SMetasoundInputBrowser::BeginOverride(const TSharedRef<FInputBrowserRow> & InRow,FName InputName)
```

AST · строки 856–870

```
860 Объявляет — FInputBrowserCellData* CellData = InRow->Cells.Find(InputName);
861 Если (!CellData || !CellData->bIsPreset)
863   Завершает вызов без значения
869 Вызывает CommitCellValue(InRow, InputName, CellData->Value)
```

<a id="sym-678926"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 872 · function

```
TSharedPtr<SWidget> Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening()
```

AST · строки 872–939

```
874 Если (!ListView.IsValid())
876   Возвращает nullptr
879 Объявляет — TArray<TSharedPtr<FInputBrowserRow>> SelectedItems = ListView->GetSelectedItems();
880 Если (SelectedItems.IsEmpty())
882   Возвращает nullptr
885 Объявляет — TSharedPtr<FInputBrowserRow> SelectedRow = SelectedItems[0];
886 Объявляет — UObject* Asset = SelectedRow->Asset.Get();
887 Если (!Asset)
889   Возвращает nullptr
892 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
894 Объявляет — FAssetData AssetData(Asset);
896 Вызывает MenuBuilder.BeginSection("AssetActions", LOCTEXT("AssetActionsSection", "Asset Actions"))
898 Объявляет — TWeakObjectPtr<UObject> WeakAsset = Asset;
899 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditAsset", "Edit Asset"), LOCTEXT("EditAssetTooltip", "Open this asset in its editor"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([WeakAsset]() { if (UObject* AssetPtr = WeakAsset.Get()) { if (GEditor) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetPtr); } } })) )
915 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BrowseToAsset", "Browse to Asset"), LOCTEXT("BrowseToAssetTooltip", "Show this asset in the Content Browser"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Search"), FUIAction(FExecuteAction::CreateLambda([AssetData]() { FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser"); ContentBrowserModule.Get().SyncBrowserToAssets(TArray<FAssetData>{ AssetData }); })) )
926 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyAssetReference", "Copy Reference"), LOCTEXT("CopyAssetReferenceTooltip", "Copy the asset reference path to the clipboard"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateLambda([AssetData]() { FPlatformApplicationMisc::ClipboardCopy(*AssetData.GetExportTextName()); })) )
936 Вызывает MenuBuilder.EndSection()
938 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-678927"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening::__anondcec35000f02

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 904 · function

```
Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening::__anondcec35000f02()
```

Лямбда AST · строки 904–912

```
903 Захват лямбды — [WeakAsset]
905 Если (UObject* AssetPtr = WeakAsset.Get())
907   Если (GEditor)
909     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(AssetPtr)
```

<a id="sym-678928"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening::__anondcec35001002

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 920 · function

```
Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening::__anondcec35001002()
```

Лямбда AST · строки 920–923

```
919 Захват лямбды — [AssetData]
921 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
922 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(TArray<FAssetData>{ AssetData })
```

<a id="sym-678929"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening::__anondcec35001102

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 931 · function

```
Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening::__anondcec35001102()
```

Лямбда AST · строки 931–933

```
930 Захват лямбды — [AssetData]
932 Вызывает FPlatformApplicationMisc::ClipboardCopy(*AssetData.GetExportTextName())
```

<a id="sym-678930"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnNameFilterChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 941 · function

```
void Metasound::Editor::SMetasoundInputBrowser::OnNameFilterChanged(const FText & InText)
```

AST · строки 941–955

```
943 Записывает в NameFilter значение InText.ToString()
944 Вызывает ApplyFilters()
945 Вызывает RebuildColumns()
947 Если (ListView.IsValid())
949   Вызывает ListView->RequestListRefresh()
951 Если (PinListView.IsValid())
953   Вызывает PinListView->RequestListRefresh()
```

<a id="sym-678931"></a>

## Metasound::Editor::SMetasoundInputBrowser::RefreshAllRows

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 961 · function

```
void Metasound::Editor::SMetasoundInputBrowser::RefreshAllRows()
```

AST · строки 961–975

```
963 Перебор — for (const TSharedPtr<FInputBrowserRow>& Row : Rows)
965   Если (Row.IsValid())
967     Вызывает RefreshRow(Row.ToSharedRef())
971 Если (ListView.IsValid())
973   Вызывает ListView->RebuildList()
```

<a id="sym-678932"></a>

## Metasound::Editor::SMetasoundInputBrowser::SubscribeToBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 977 · function

```
void Metasound::Editor::SMetasoundInputBrowser::SubscribeToBuilder(FMetaSoundFrontendDocumentBuilder & Builder,const TSharedRef<FInputBrowserRow> & InRow)
```

AST · строки 977–1004

```
979 Объявляет — FObjectKey AssetKey(InRow->Asset.Get());
980 Если (SubscribedBuilders.Contains(AssetKey))
982   Завершает вызов без значения
985 Объявляет — TWeakPtr<FInputBrowserRow> WeakRow = InRow;
986 Объявляет — TWeakPtr<SMetasoundInputBrowser> WeakThis = SharedThis(this);
988 Объявляет — FDelegateHandle Handle = Builder.GetDocumentDelegates().InterfaceDelegates.OnInputDefaultChanged.AddLambda( [WeakThis, WeakRow](const Metasound::Frontend::FDocumentArrayPagedInputArgs&) { TSharedPtr<SMetasoundInputBrowser> This = WeakThis.Pin(); TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin(); if (This && Row.IsValid()) { This->RefreshRow(Row.ToSharedRef()); if (This->ListView.IsValid()) { This->ListView->RebuildList(); } } });
1003 Вызывает SubscribedBuilders.Add(AssetKey, Handle)
```

<a id="sym-678933"></a>

## Metasound::Editor::SMetasoundInputBrowser::SubscribeToBuilder::__anondcec35001202

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 990 · function

```
Metasound::Editor::SMetasoundInputBrowser::SubscribeToBuilder::__anondcec35001202(const Metasound::Frontend::FDocumentArrayPagedInputArgs&)
```

Лямбда AST · строки 990–1001

```
989 Захват лямбды — [WeakThis, WeakRow]
991 Объявляет — TSharedPtr<SMetasoundInputBrowser> This = WeakThis.Pin();
992 Объявляет — TSharedPtr<FInputBrowserRow> Row = WeakRow.Pin();
993 Если (This && Row.IsValid())
995   Вызывает This->RefreshRow(Row.ToSharedRef())
996   Если (This->ListView.IsValid())
998     Вызывает This->ListView->RebuildList()
```

<a id="sym-678934"></a>

## Metasound::Editor::SMetasoundInputBrowser::ScanAndSubscribeBuilders

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1006 · function

```
void Metasound::Editor::SMetasoundInputBrowser::ScanAndSubscribeBuilders()
```

AST · строки 1006–1031

```
1008 Объявляет — using namespace Metasound::Frontend;
1010 Объявляет — IDocumentBuilderRegistry& Registry = IDocumentBuilderRegistry::GetChecked();
1012 Перебор — for (const TSharedPtr<FInputBrowserRow>& Row : Rows)
1014   Если (!Row.IsValid())
1016     Переходит к следующей итерации — continue;
1019   Объявляет — UObject* Asset = Row->Asset.Get();
1020   Если (!Asset)
1022     Переходит к следующей итерации — continue;
1025   Объявляет — FMetaSoundFrontendDocumentBuilder* Builder = Registry.FindBuilder(TScriptInterface<IMetaSoundDocumentInterface>(Asset));
1026   Если (Builder)
1028     Вызывает SubscribeToBuilder(*Builder, Row.ToSharedRef())
```

<a id="sym-678935"></a>

## Metasound::Editor::SMetasoundInputBrowser::UnsubscribeAllBuilders

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1033 · function

```
void Metasound::Editor::SMetasoundInputBrowser::UnsubscribeAllBuilders()
```

AST · строки 1033–1054

```
1035 Объявляет — using namespace Metasound::Frontend;
1037 Объявляет — IDocumentBuilderRegistry& Registry = IDocumentBuilderRegistry::GetChecked();
1039 Перебор — for (TPair<FObjectKey, FDelegateHandle>& Pair : SubscribedBuilders)
1041   Объявляет — UObject* Asset = Pair.Key.ResolveObjectPtr();
1042   Если (!Asset)
1044     Переходит к следующей итерации — continue;
1047   Объявляет — FMetaSoundFrontendDocumentBuilder* Builder = Registry.FindBuilder(TScriptInterface<IMetaSoundDocumentInterface>(Asset));
1048   Если (Builder)
1050     Вызывает Builder->GetDocumentDelegates().InterfaceDelegates.OnInputDefaultChanged.Remove(Pair.Value)
1053 Вызывает SubscribedBuilders.Empty()
```

<a id="sym-678936"></a>

## Metasound::Editor::SMetasoundInputBrowser::RefreshRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1056 · function

```
void Metasound::Editor::SMetasoundInputBrowser::RefreshRow(const TSharedRef<FInputBrowserRow> & InRow)
```

AST · строки 1056–1081

```
1058 Объявляет — using namespace Metasound::Frontend;
1060 Объявляет — IMetaSoundDocumentInterface* DocInterface = InRow->GetDocumentInterface();
1061 Если (!DocInterface)
1063   Завершает вызов без значения
1066 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
1067 Объявляет — const FMetasoundFrontendClassInterface& Interface = Document.RootGraph.GetDefaultInterface();
1069 Объявляет — const FMetaSoundFrontendPresetTemplate* PresetTemplate = Document.Template.GetPtr<FMetaSoundFrontendPresetTemplate>();
1072 Перебор — for (const FMetasoundFrontendClassInput& Input : Interface.Inputs)
1074   Если (Input.TypeName == InputBrowserPrivate::TriggerTypeName || Input.TypeName == InputBrowserPrivate::AudioTypeName)
1076     Переходит к следующей итерации — continue;
1079   Вызывает FInputBrowserRow::ReadCellData(InRow->Cells.FindOrAdd(Input.Name), Input, PresetTemplate)
```

<a id="sym-678937"></a>

## Metasound::Editor::SMetasoundInputBrowser::TogglePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1087 · function

```
void Metasound::Editor::SMetasoundInputBrowser::TogglePin(FName InputName)
```

AST · строки 1087–1119

```
1089 Если (!bHasExplicitPins)
1092   Записывает в bHasExplicitPins значение true
1093   Перебор — for (const FInputBrowserColumnDef& ColDef : AllColumns)
1095     Вызывает PinnedInputNames.Add(ColDef.InputName)
1099 Если (PinnedInputNames.Contains(InputName))
1101   Вызывает PinnedInputNames.Remove(InputName)
1103 Иначе
1105   Вызывает PinnedInputNames.Add(InputName)
1108 Вызывает ApplyFilters()
1109 Вызывает RebuildColumns()
1111 Если (ListView.IsValid())
1113   Вызывает ListView->RequestListRefresh()
1115 Если (PinListView.IsValid())
1117   Вызывает PinListView->RequestListRefresh()
```

<a id="sym-678938"></a>

## Metasound::Editor::SMetasoundInputBrowser::IsPinned

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1121 · function

```
bool Metasound::Editor::SMetasoundInputBrowser::IsPinned(FName InputName) const
```

AST · строки 1121–1124

```
1123 Возвращает !bHasExplicitPins || PinnedInputNames.Contains(InputName)
```

<a id="sym-678939"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1126 · function

```
TSharedRef<ITableRow> Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow(TSharedPtr<FInputBrowserColumnDef> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1126–1193

```
1130 Объявляет — const FName InputName = InItem->InputName;
1131 Объявляет — const FName TypeName = InItem->TypeName;
1132 Объявляет — const FLinearColor TypeColor = InputBrowserPrivate::GetColorForTypeName(TypeName);
1134 Возвращает SNew(STableRow<TSharedPtr<FInputBrowserColumnDef>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked_Lambda([this, InputName]() { TogglePin(InputName); return FReply::Handled(); }) .ContentPadding(0) [ SNew(SImage) .Image_Lambda([this, InputName]() { return IsPinned(InputName) ? FAppStyle::GetBrush("Icons.Pinned") : FAppStyle::GetBrush("Icons.Unpinned"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SImage) .Image(InputBrowserPrivate::GetIconForTypeName(TypeName)) .ColorAndOpacity(TypeColor) .DesiredSizeOverride(FVector2D(12.0f, 12.0f)) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromName(InputName)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromName(TypeName)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
```

<a id="sym-678940"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow::__anondcec35001302

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1146 · function

```
Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow::__anondcec35001302()
```

Лямбда AST · строки 1146–1149

```
1145 Захват лямбды — [this, InputName]
1147 Вызывает TogglePin(InputName)
1148 Возвращает FReply::Handled()
```

<a id="sym-678941"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow::__anondcec35001402

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1154 · function

```
Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow::__anondcec35001402()
```

Лямбда AST · строки 1154–1158

```
1153 Захват лямбды — [this, InputName]
1155 Возвращает IsPinned(InputName) ? FAppStyle::GetBrush("Icons.Pinned") : FAppStyle::GetBrush("Icons.Unpinned")
```

<a id="sym-678942"></a>

## Metasound::Editor::SMetasoundInputBrowserTableRow::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1199 · function

```
void Metasound::Editor::SMetasoundInputBrowserTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1199–1208

```
1201 Записывает в RowData значение InArgs._RowData
1202 Записывает в Browser значение InArgs._Browser
1204 Вызывает SMultiColumnTableRow<TSharedPtr<FInputBrowserRow>>::Construct( FSuperRowType::FArguments() .Style(FAppStyle::Get(), "TableView.AlternatingRow"), OwnerTable)
```

<a id="sym-678943"></a>

## Metasound::Editor::SMetasoundInputBrowserTableRow::GenerateWidgetForColumn

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.cpp, строка 1210 · function

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundInputBrowserTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1210–1246

```
1212 Если (!RowData.IsValid() || !Browser)
1214   Возвращает SNullWidget::NullWidget
1217 Объявляет — TSharedRef<SWidget> CellContent = SNullWidget::NullWidget;
1220 Если (ColumnName == InputBrowserPrivate::Column_AssetName)
1222   Записывает в CellContent значение SNew(STextBlock) .Text(FText::FromString(RowData->AssetName)) .Margin(FMargin(4.0f, 0.0f)) .ColorAndOpacity(RowData->bHasVisibleInputs ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground())
1227 Иначе
1230   Перебор — for (const FInputBrowserColumnDef& ColDef : Browser->FilteredColumns)
1232     Если (ColDef.InputName == ColumnName)
1234       Записывает в CellContent значение Browser->GenerateCellWidget(RowData.ToSharedRef(), ColDef)
1235       Выходит из ближайшего цикла или switch — break;
1240 Возвращает SNew(SBox) .MinDesiredHeight(20.0f) .VAlign(VAlign_Center) [ CellContent ]
```

<a id="sym-678944"></a>

## Metasound::Editor::FInputBrowserColumnDef::operator ==

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 27 · function

```
bool Metasound::Editor::FInputBrowserColumnDef::operator ==(const FInputBrowserColumnDef & Other) const
```

Результат определяет оператор == для левого операнда InputName и правого операнда Other.InputName.

AST · строки 27–30

```
29 Возвращает InputName == Other.InputName
```

<a id="sym-678945"></a>

## Metasound::Editor::FInputBrowserRow::GetDocumentInterface

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 52 · prototype

```
IMetaSoundDocumentInterface * Metasound::Editor::FInputBrowserRow::GetDocumentInterface() const
```

[Разбор связанной реализации](symbols-0679.md#sym-678898)

Комментарий исходника

```
Returns the document interface for this row's asset, or null if invalid.
```

<a id="sym-678946"></a>

## Metasound::Editor::FInputBrowserRow::ReadCellData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 55 · prototype

```
void Metasound::Editor::FInputBrowserRow::ReadCellData(FInputBrowserCellData & OutCell,const FMetasoundFrontendClassInput & Input,const FMetaSoundFrontendPresetTemplate * PresetTemplate)
```

[Разбор связанной реализации](symbols-0679.md#sym-678899)

Комментарий исходника

```
Populate a cell's data from a class input and optional preset template.
```

<a id="sym-678947"></a>

## Metasound::Editor::FInputBrowserRow::BuildRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 61 · prototype

```
TArray<FInputBrowserColumnDef> Metasound::Editor::FInputBrowserRow::BuildRow(TSharedPtr<FInputBrowserRow> & OutRow,UObject * InAsset)
```

[Разбор связанной реализации](symbols-0679.md#sym-678900)

Комментарий исходника

```
Populate this row's cell data from the given MetaSound asset. Returns the set of column defs found.
```

<a id="sym-678948"></a>

## Metasound::Editor::SMetasoundInputBrowser::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 73 · function

```
Metasound::Editor::SMetasoundInputBrowser::SLATE_BEGIN_ARGS(SMetasoundInputBrowser)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-678949"></a>

## Metasound::Editor::SMetasoundInputBrowser::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 74 · prototype

```
Metasound::Editor::SMetasoundInputBrowser::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-678950"></a>

## Metasound::Editor::SMetasoundInputBrowser::~SMetasoundInputBrowser

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 77 · prototype

```
Metasound::Editor::SMetasoundInputBrowser::~SMetasoundInputBrowser()
```

[Разбор связанной реализации](symbols-0679.md#sym-678904)

<a id="sym-678951"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnFocusReceived

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 79 · prototype

```
FReply Metasound::Editor::SMetasoundInputBrowser::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0679.md#sym-678905)

<a id="sym-678952"></a>

## Metasound::Editor::SMetasoundInputBrowser::SetAssets

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 82 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::SetAssets(const TArray<TWeakObjectPtr<UObject>> & InAssets)
```

[Разбор связанной реализации](symbols-0679.md#sym-678906)

Комментарий исходника

```
Populate the browser with the given MetaSound assets.
```

<a id="sym-678953"></a>

## Metasound::Editor::SMetasoundInputBrowser::RebuildData

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 86 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::RebuildData()
```

[Разбор связанной реализации](symbols-0679.md#sym-678907)

Комментарий исходника

```
Rebuild rows and column union from the current asset set.
```

<a id="sym-678954"></a>

## Metasound::Editor::SMetasoundInputBrowser::RebuildColumns

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 89 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::RebuildColumns()
```

[Разбор связанной реализации](symbols-0679.md#sym-678911)

Комментарий исходника

```
Rebuild the SHeaderRow columns from FilteredColumns.
```

<a id="sym-678955"></a>

## Metasound::Editor::SMetasoundInputBrowser::ApplyFilters

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 92 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::ApplyFilters()
```

[Разбор связанной реализации](symbols-0679.md#sym-678909)

Комментарий исходника

```
Apply name/type filters to AllColumns to produce FilteredColumns.
```

<a id="sym-678956"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnGenerateRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 97 · prototype

```
TSharedRef<ITableRow> Metasound::Editor::SMetasoundInputBrowser::OnGenerateRow(TSharedPtr<FInputBrowserRow> InRow,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0679.md#sym-678912)

Комментарий исходника

```
SListView callbacks.
```

<a id="sym-678957"></a>

## Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 100 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundInputBrowser::GenerateCellWidget(const TSharedRef<FInputBrowserRow> & InRow,const FInputBrowserColumnDef & InColumnDef)
```

[Разбор связанной реализации](symbols-0679.md#sym-678913)

Комментарий исходника

```
Generate a cell widget for a given row and column.
```

<a id="sym-678958"></a>

## Metasound::Editor::SMetasoundInputBrowser::CommitCellValue

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 103 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::CommitCellValue(const TSharedRef<FInputBrowserRow> & InRow,FName InputName,const FMetasoundFrontendLiteral & NewValue)
```

[Разбор связанной реализации](symbols-0679.md#sym-678923)

Комментарий исходника

```
Commit an edited value back to the asset.
```

<a id="sym-678959"></a>

## Metasound::Editor::SMetasoundInputBrowser::ResetToDefault

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 106 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::ResetToDefault(const TSharedRef<FInputBrowserRow> & InRow,FName InputName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678924)

Комментарий исходника

```
Reset a preset input to its inherited default value.
```

<a id="sym-678960"></a>

## Metasound::Editor::SMetasoundInputBrowser::BeginOverride

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 109 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::BeginOverride(const TSharedRef<FInputBrowserRow> & InRow,FName InputName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678925)

Комментарий исходника

```
Begin overriding an inherited preset input (copies the inherited value as an explicit override).
```

<a id="sym-678961"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnNameFilterChanged

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 112 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::OnNameFilterChanged(const FText & InText)
```

[Разбор связанной реализации](symbols-0679.md#sym-678930)

Комментарий исходника

```
Filter callback.
```

<a id="sym-678962"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 115 · prototype

```
TSharedPtr<SWidget> Metasound::Editor::SMetasoundInputBrowser::OnAssetContextMenuOpening()
```

[Разбор связанной реализации](symbols-0679.md#sym-678926)

Комментарий исходника

```
Context menu for right-clicking on an asset row.
```

<a id="sym-678963"></a>

## Metasound::Editor::SMetasoundInputBrowser::RefreshRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 118 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::RefreshRow(const TSharedRef<FInputBrowserRow> & InRow)
```

[Разбор связанной реализации](symbols-0679.md#sym-678936)

Комментарий исходника

```
Refresh a single row's cell data from its asset.
```

<a id="sym-678964"></a>

## Metasound::Editor::SMetasoundInputBrowser::RefreshAllRows

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 121 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::RefreshAllRows()
```

[Разбор связанной реализации](symbols-0679.md#sym-678931)

Комментарий исходника

```
Refresh all rows from their assets. Called when the widget regains focus.
```

<a id="sym-678965"></a>

## Metasound::Editor::SMetasoundInputBrowser::SubscribeToBuilder

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 124 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::SubscribeToBuilder(FMetaSoundFrontendDocumentBuilder & Builder,const TSharedRef<FInputBrowserRow> & InRow)
```

[Разбор связанной реализации](symbols-0679.md#sym-678932)

Комментарий исходника

```
Subscribe to OnInputDefaultChanged on a builder if not already subscribed.
```

<a id="sym-678966"></a>

## Metasound::Editor::SMetasoundInputBrowser::ScanAndSubscribeBuilders

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 127 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::ScanAndSubscribeBuilders()
```

[Разбор связанной реализации](symbols-0679.md#sym-678934)

Комментарий исходника

```
Scan all rows for existing builders and subscribe to their delegates.
```

<a id="sym-678967"></a>

## Metasound::Editor::SMetasoundInputBrowser::UnsubscribeAllBuilders

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 130 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::UnsubscribeAllBuilders()
```

[Разбор связанной реализации](symbols-0679.md#sym-678935)

Комментарий исходника

```
Unsubscribe from all builder delegates and clear the subscriptions map.
```

<a id="sym-678968"></a>

## Metasound::Editor::SMetasoundInputBrowser::TogglePin

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 133 · prototype

```
void Metasound::Editor::SMetasoundInputBrowser::TogglePin(FName InputName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678937)

Комментарий исходника

```
Pin column callbacks.
```

<a id="sym-678969"></a>

## Metasound::Editor::SMetasoundInputBrowser::IsPinned

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 134 · prototype

```
bool Metasound::Editor::SMetasoundInputBrowser::IsPinned(FName InputName) const
```

[Разбор связанной реализации](symbols-0679.md#sym-678938)

<a id="sym-678970"></a>

## Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 135 · prototype

```
TSharedRef<ITableRow> Metasound::Editor::SMetasoundInputBrowser::OnGeneratePinRow(TSharedPtr<FInputBrowserColumnDef> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0679.md#sym-678939)

<a id="sym-678971"></a>

## Metasound::Editor::SMetasoundInputBrowserTableRow::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 166 · function

```
Metasound::Editor::SMetasoundInputBrowserTableRow::SLATE_BEGIN_ARGS(SMetasoundInputBrowserTableRow)
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-678972"></a>

## Metasound::Editor::SMetasoundInputBrowserTableRow::SLATE_ARGUMENT

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 167 · prototype

```
Metasound::Editor::SMetasoundInputBrowserTableRow::SLATE_ARGUMENT(TSharedPtr<FInputBrowserRow>,RowData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-678973"></a>

## Metasound::Editor::SMetasoundInputBrowserTableRow::GenerateWidgetForColumn

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundInputBrowser.h, строка 172 · prototype

```
TSharedRef<SWidget> Metasound::Editor::SMetasoundInputBrowserTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0679.md#sym-678943)

<a id="sym-678974"></a>

## SMetasoundPalette::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPalette.cpp, строка 6 · function

```
void SMetasoundPalette::Construct(const FArguments & InArgs)
```

AST · строки 6–9

```
8 Вызывает SGraphPalette::Construct(SGraphPalette::FArguments().AutoExpandActionMenu(true))
```

<a id="sym-678975"></a>

## SMetasoundPalette::CollectAllActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPalette.cpp, строка 11 · function

```
void SMetasoundPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 11–19

```
13 Если (const UMetasoundEditorGraphSchema* Schema = GetDefault<UMetasoundEditorGraphSchema>())
15   Объявляет — FGraphActionMenuBuilder ActionMenuBuilder;
16   Вызывает Schema->GetPaletteActions(ActionMenuBuilder)
17   Вызывает OutAllActions.Append(ActionMenuBuilder)
```

<a id="sym-678976"></a>

## SMetasoundPalette::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPalette.h, строка 15 · function

```
SMetasoundPalette::SLATE_BEGIN_ARGS(SMetasoundPalette)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-678977"></a>

## SMetasoundPalette::SLATE_END_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPalette.h, строка 16 · prototype

```
SMetasoundPalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-678978"></a>

## SMetasoundPalette::CollectAllActions

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPalette.h, строка 22 · prototype

```
void SMetasoundPalette::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0679.md#sym-678975)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-678979"></a>

## Metasound::Editor::SMetasoundPinAudioInspector::Construct

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinAudioInspector.cpp, строка 12 · function

```
void Metasound::Editor::SMetasoundPinAudioInspector::Construct(const FArguments & InArgs)
```

AST · строки 12–26

```
14 Объявляет — SPinValueInspector::FArguments InspectorArgs;
15 Вызывает SPinValueInspector::Construct(InspectorArgs)
17 Операция — ChildSlot [ SNew(SBox) .MaxDesiredWidth(250) .MaxDesiredHeight(200) [ InArgs._VisualizationWidget ] ]
```

<a id="sym-678980"></a>

## Metasound::Editor::SMetasoundPinAudioInspector::SLATE_BEGIN_ARGS

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinAudioInspector.h, строка 19 · function

```
Metasound::Editor::SMetasoundPinAudioInspector::SLATE_BEGIN_ARGS(SMetasoundPinAudioInspector)
```

AST · строки 19–21

```
20 Инициализирует — : _VisualizationWidget(SNullWidget::NullWidget)
21 Пустое тело функции.
```

<a id="sym-678981"></a>

## Metasound::Editor::SMetasoundPinAudioInspector::SLATE_ARGUMENT

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinAudioInspector.h, строка 23 · prototype

```
Metasound::Editor::SMetasoundPinAudioInspector::SLATE_ARGUMENT(TSharedRef<SWidget>,VisualizationWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-678982"></a>

## Metasound::Editor::PinValueInspectorPrivate::IsMetasoundPrimitiveValueColorizationSupported

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 41 · function

```
bool Metasound::Editor::PinValueInspectorPrivate::IsMetasoundPrimitiveValueColorizationSupported(FName InDataType)
```

AST · строки 41–45

```
44 Возвращает InDataType != GetMetasoundDataTypeName<FString>()
```

<a id="sym-678983"></a>

## Metasound::Editor::PinValueInspectorPrivate::InitializeLiterals

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 47 · function

```
TArray<FMetasoundFrontendLiteral> Metasound::Editor::PinValueInspectorPrivate::InitializeLiterals(FName InDataType)
```

AST · строки 47–80

```
49 Объявляет — TArray<FMetasoundFrontendLiteral> Literals;
55 Вызывает Literals.SetNum(2)
57 Если (InDataType == GetMetasoundDataTypeName<float>())
59   Вызывает Literals[0].Set(0.0f)
60   Вызывает Literals[1].Set(1.0f)
62 Иначе
62   Если (InDataType == GetMetasoundDataTypeName<int32>())
64     Вызывает Literals[0].Set(0)
65     Вызывает Literals[1].Set(1)
67   Иначе
67     Если (InDataType == GetMetasoundDataTypeName<bool>())
69       Вызывает Literals[0].Set(false)
70       Вызывает Literals[1].Set(true)
79 Возвращает Literals
```

<a id="sym-678984"></a>

## Metasound::Editor::PinValueInspectorPrivate::ResolvePinObjectAsOutput

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 82 · function

```
UEdGraphPin * Metasound::Editor::PinValueInspectorPrivate::ResolvePinObjectAsOutput(UEdGraphPin * InPin)
```

AST · строки 82–95

```
84 Если (InPin && !InPin->LinkedTo.IsEmpty())
87   Если (InPin->Direction == EGPD_Input)
89     Записывает в InPin значение InPin->LinkedTo.Last()
90     Вызывает check(InPin->Direction == EGPD_Output)
94 Возвращает InPin
```

<a id="sym-678985"></a>

## Metasound::Editor::PinValueInspectorPrivate::SetLiteralFromText

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 97 · function

```
void Metasound::Editor::PinValueInspectorPrivate::SetLiteralFromText(const FName InDataType,const FText & InText,FMetasoundFrontendLiteral & OutLiteral)
```

AST · строки 97–119

```
99 Объявляет — const FString TextString = InText.ToString();
100 Если (InDataType == GetMetasoundDataTypeName<float>())
102   Объявляет — const float Value = FCString::Atof(*TextString);
103   Вызывает OutLiteral.Set(Value)
105 Иначе
105   Если (InDataType == GetMetasoundDataTypeName<int32>())
107     Объявляет — const int32 Value = FCString::Atoi(*TextString);
108     Вызывает OutLiteral.Set(Value)
110   Иначе
110     Если (InDataType == GetMetasoundDataTypeName<bool>())
112       Объявляет — const int32 Value = FCString::ToBool(*TextString);
113       Вызывает OutLiteral.Set(Value)
```

<a id="sym-678986"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FMetasoundNumericDebugLineItem

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 122 · function

```
Metasound::Editor::FMetasoundNumericDebugLineItem::FMetasoundNumericDebugLineItem(UEdGraphPin * InGraphPinObj,FGetValueStringFunction && InGetValueStringFunction)
```

AST · строки 122–133

```
123 Инициализирует — : FDebugLineItem(DLT_Message) , GraphPinObj(PinValueInspectorPrivate::ResolvePinObjectAsOutput(InGraphPinObj)) , GetValueStringFunction(MoveTemp(InGetValueStringFunction))
127 Объявляет — using namespace Frontend;
129 Объявляет — FConstOutputHandle ReroutedOutputHandle = GetConstReroutedOutputHandle();
130 Записывает в ColorLiterals значение PinValueInspectorPrivate::InitializeLiterals(ReroutedOutputHandle->GetDataType())
131 Вызывает Update()
132 Записывает в DisplayName значение FGraphBuilder::GetDisplayName(*ReroutedOutputHandle)
```

<a id="sym-678987"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::InitPickerArgs

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 135 · function

```
FColorPickerArgs Metasound::Editor::FMetasoundNumericDebugLineItem::InitPickerArgs()
```

AST · строки 135–144

```
137 Объявляет — FColorPickerArgs PickerArgs;
138 Записывает в PickerArgs.bIsModal значение true
139 Записывает в PickerArgs.bUseAlpha значение true
140 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
141 Записывает в PickerArgs.ParentWidget значение ValueWidget
143 Возвращает PickerArgs
```

<a id="sym-678988"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNode

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 146 · function

```
const UMetasoundEditorGraphNode * Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNode() const
```

AST · строки 146–154

```
148 Если (UEdGraphPin* ReroutedOutputPin = FGraphBuilder::FindReroutedOutputPin(GraphPinObj))
150   Возвращает Cast<UMetasoundEditorGraphNode>(ReroutedOutputPin->GetOwningNode())
153 Возвращает nullptr
```

<a id="sym-678989"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNodeChecked

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 156 · function

```
const UMetasoundEditorGraphNode & Metasound::Editor::FMetasoundNumericDebugLineItem::GetReroutedNodeChecked() const
```

Границы Ctags · строки 156–161

```
158 Объявляет — const UMetasoundEditorGraphNode* Node = GetReroutedNode();
159 Вызывает check(Node)
160 Возвращает *Node
```

<a id="sym-678990"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetOutermostObject

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 163 · function

```
UObject * Metasound::Editor::FMetasoundNumericDebugLineItem::GetOutermostObject()
```

AST · строки 163–174

```
165 Если (GraphPinObj)
167   Если (UEdGraphNode* OwningNode = GraphPinObj->GetOwningNode())
169     Возвращает OwningNode->GetOutermostObject()
173 Возвращает nullptr
```

<a id="sym-678991"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstReroutedOutputHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 176 · function

```
Frontend::FConstOutputHandle Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstReroutedOutputHandle() const
```

Возвращает результат FGraphBuilder::FindReroutedConstOutputHandleFromPin с аргументами GraphPinObj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FGraphBuilder::FindReroutedConstOutputHandleFromPin(GraphPinObj)
```

<a id="sym-678992"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetNodeIDAndOutputName

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 181 · function

```
bool Metasound::Editor::FMetasoundNumericDebugLineItem::GetNodeIDAndOutputName(FGuid & OutNodeID,FName & OutName) const
```

AST · строки 181–217

```
183 Если (UEdGraphPin* ReroutedOutputPin = FGraphBuilder::FindReroutedOutputPin(GraphPinObj))
185   Объявляет — const UMetasoundEditorGraphNode& OutputsNode = GetReroutedNodeChecked();
186   Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = OutputsNode.GetBuilderChecked().GetConstBuilder();
187   Если (const UMetasoundEditorGraphInputNode* InputNode = Cast<UMetasoundEditorGraphInputNode>(&OutputsNode))
189     Если (const UMetasoundEditorGraphMember* Member = InputNode->GetMember())
191       Записывает в OutNodeID значение Member->GetMemberID()
192       Если (const FMetasoundFrontendNode* RedirectedInputNode = Builder.FindNode(OutNodeID))
194         Записывает в OutName значение RedirectedInputNode->Interface.Outputs.Last().Name
195         Возвращает true
199   Иначе
201     Объявляет — const FMetasoundFrontendVertexHandle VertexHandle = FGraphBuilder::GetPinVertexHandle(Builder, ReroutedOutputPin);
202     Если (VertexHandle.IsSet())
204       Записывает в OutNodeID значение VertexHandle.NodeID
205       Если (const FMetasoundFrontendVertex* Vertex = FGraphBuilder::GetPinVertex(Builder, ReroutedOutputPin))
207         Записывает в OutName значение Vertex->Name
208         Возвращает true
214 Записывает в OutNodeID значение { }
215 Записывает в OutName значение { }
216 Возвращает false
```

<a id="sym-678993"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetEdgeStyleColorAtIndex

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 219 · function

```
FLinearColor Metasound::Editor::FMetasoundNumericDebugLineItem::GetEdgeStyleColorAtIndex(int32 InIndex) const
```

AST · строки 219–229

```
221 Если (const FMetasoundFrontendEdgeStyle* EdgeStyle = FindConstEdgeStyle())
223   Если (ensure(EdgeStyle->LiteralColorPairs.Num() > InIndex))
225     Возвращает EdgeStyle->LiteralColorPairs[InIndex].Color
228 Возвращает FLinearColor::Transparent
```

<a id="sym-678994"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::DisableValueColorization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 231 · function

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::DisableValueColorization()
```

AST · строки 231–252

```
233 Объявляет — using namespace Frontend;
235 Объявляет — FScopedTransaction Transaction(PinValueInspectorPrivate::DisableValueColorizationText);
237 Объявляет — UObject* ParentObject = GetOutermostObject();
238 Вызывает check(ParentObject)
239 Вызывает ParentObject->Modify()
241 Объявляет — FGuid NodeID;
242 Объявляет — FName OutputName;
243 Если (GetNodeIDAndOutputName(NodeID, OutputName))
245   Если (const UMetasoundEditorGraphNode* Node = GetReroutedNode(); ensure(Node))
247     Объявляет — FMetaSoundFrontendDocumentBuilder& Builder = Node->GetBuilderChecked().GetBuilder();
248     Вызывает Builder.RemoveEdgeStyle(NodeID, OutputName)
249     Записывает в bIsValueColorizationEnabled значение false
```

<a id="sym-678995"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::EnableValueColorization

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 254 · function

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::EnableValueColorization()
```

AST · строки 254–276

```
256 Объявляет — using namespace Frontend;
258 Объявляет — FScopedTransaction Transaction(PinValueInspectorPrivate::EnableValueColorizationText);
260 Объявляет — UObject* ParentObject = GetOutermostObject();
261 Вызывает check(ParentObject)
262 Вызывает ParentObject->Modify()
264 Объявляет — TArray<FMetasoundFrontendEdgeStyleLiteralColorPair> DefaultPairs { { ColorLiterals[0], FLinearColor::Transparent }, { ColorLiterals[1], FLinearColor::White } };
270 Если (FMetasoundFrontendEdgeStyle* EdgeStyle = FindOrAddEdgeStyle())
272   Записывает в EdgeStyle->LiteralColorPairs значение MoveTemp(DefaultPairs)
275 Записывает в bIsValueColorizationEnabled значение true
```

<a id="sym-678996"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 278 · function

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::OnColorCommitted(FLinearColor InColor,int32 InIndex)
```

AST · строки 278–299

```
280 Объявляет — using namespace Frontend;
282 Объявляет — static const FText SetValueFormat = LOCTEXT("PinValueInspector_SetMinColorFormat", "Set '{0}[{1}]' Color to '{2}'");
284 Объявляет — const FConstOutputHandle OutputHandle = GetConstReroutedOutputHandle();
285 Объявляет — const FName Name = OutputHandle->GetName();
286 Объявляет — FScopedTransaction Transaction(FText::Format(SetValueFormat, FText::FromName(Name), FText::AsNumber(InIndex), FText::FromString(InColor.ToString())));
288 Объявляет — UObject* ParentObject = GetOutermostObject();
289 Вызывает check(ParentObject)
290 Вызывает ParentObject->Modify()
292 Если (FMetasoundFrontendEdgeStyle* EdgeStyle = FindOrAddEdgeStyle())
294   Если (ensure(InIndex < EdgeStyle->LiteralColorPairs.Num()))
296     Записывает в EdgeStyle->LiteralColorPairs[InIndex].Color значение InColor
```

<a id="sym-678997"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::OnValueCommitted

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 301 · function

```
void Metasound::Editor::FMetasoundNumericDebugLineItem::OnValueCommitted(const FText & InValueText,FMetasoundFrontendLiteral & OutNewLiteral,int32 InIndex)
```

AST · строки 301–324

```
303 Объявляет — using namespace Frontend;
305 Объявляет — FConstOutputHandle OutputHandle = GetConstReroutedOutputHandle();
307 Объявляет — static const FText SetValueFormat = LOCTEXT("PinValueInspector_SetColorLiteralValueFormat", "Set '{0}[{1}]' EdgeStyle Color Value to '{2}'");
308 Объявляет — const FName Name = OutputHandle->GetName();
309 Объявляет — FScopedTransaction Transaction(FText::Format(SetValueFormat, FText::FromName(Name), FText::AsNumber(InIndex), InValueText));
311 Объявляет — UObject* ParentObject = GetOutermostObject();
312 Вызывает check(ParentObject)
313 Вызывает ParentObject->Modify()
315 Если (FMetasoundFrontendEdgeStyle* EdgeStyle = FindOrAddEdgeStyle())
317   Если (ensure(EdgeStyle->LiteralColorPairs.Num() > InIndex))
319     Объявляет — const FName DataType = OutputHandle->GetDataType();
320     Вызывает PinValueInspectorPrivate::SetLiteralFromText(DataType, InValueText, OutNewLiteral)
321     Записывает в EdgeStyle->LiteralColorPairs[InIndex].Value значение OutNewLiteral
```

<a id="sym-678998"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 326 · function

```
Frontend::FConstGraphHandle Metasound::Editor::FMetasoundNumericDebugLineItem::GetConstGraphHandle() const
```

AST · строки 326–330

```
328 Объявляет — Frontend::FConstOutputHandle OutputHandle = FGraphBuilder::GetConstOutputHandleFromPin(GraphPinObj);
329 Возвращает OutputHandle->GetOwningNode()->GetOwningGraph()
```

<a id="sym-678999"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::GetConnectionManager

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 332 · function

```
const FGraphConnectionManager * Metasound::Editor::FMetasoundNumericDebugLineItem::GetConnectionManager() const
```

AST · строки 332–344

```
334 Объявляет — using namespace Frontend;
336 Объявляет — const UMetasoundEditorGraphNode& Node = GetReroutedNodeChecked();
337 Объявляет — TSharedPtr<FEditor> Editor = FGraphBuilder::GetEditorForNode(Node);
338 Если (Editor.IsValid())
340   Возвращает &Editor->GetConnectionManager()
343 Возвращает nullptr
```

<a id="sym-679000"></a>

## Metasound::Editor::FMetasoundNumericDebugLineItem::FindConstEdgeStyle

Plugins/Runtime/Metasound/Source/MetasoundEditor/Private/SMetasoundPinValueInspector.cpp, строка 346 · function

```
const FMetasoundFrontendEdgeStyle * Metasound::Editor::FMetasoundNumericDebugLineItem::FindConstEdgeStyle() const
```

AST · строки 346–362

```
348 Объявляет — using namespace Frontend;
350 Объявляет — FGuid NodeID;
351 Объявляет — FName OutputName;
352 Если (GetNodeIDAndOutputName(NodeID, OutputName))
354   Если (const UMetasoundEditorGraphNode* Node = GetReroutedNode())
356     Объявляет — const FMetaSoundFrontendDocumentBuilder& Builder = Node->GetBuilderChecked().GetConstBuilder();
357     Возвращает Builder.FindConstEdgeStyle(NodeID, OutputName)
361 Возвращает nullptr
```

