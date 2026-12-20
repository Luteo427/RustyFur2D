# Записи 996001–997000

[По модулям](README.md) · [Предыдущий том](symbols-0996.md) · [Следующий том](symbols-0998.md)

<a id="sym-996001"></a>

## FAIGraphEditor::OnCreateComment

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 524 · function

```
void FAIGraphEditor::OnCreateComment()
```

AST · строки 524–535

```
526 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
527 Если (UEdGraph* EdGraph = CurrentGraphEditor.IsValid() ? CurrentGraphEditor->GetCurrentGraph() : nullptr)
529   Объявляет — TSharedPtr<FEdGraphSchemaAction> Action = EdGraph->GetSchema()->GetCreateCommentAction();
530   Если (Action.IsValid())
532     Вызывает Action->PerformAction(EdGraph, nullptr, FVector2f())
```

<a id="sym-996002"></a>

## FAIGraphEditor::OnClassListUpdated

Source/Editor/AIGraph/Private/AIGraphEditor.cpp, строка 537 · function

```
void FAIGraphEditor::OnClassListUpdated()
```

AST · строки 537–557

```
539 Объявляет — TSharedPtr<SGraphEditor> CurrentGraphEditor = UpdateGraphEdPtr.Pin();
540 Если (!CurrentGraphEditor.IsValid())
542   Завершает вызов без значения
545 Объявляет — UAIGraph* MyGraph = Cast<UAIGraph>(CurrentGraphEditor->GetCurrentGraph());
546 Если (MyGraph)
548   Объявляет — const bool bUpdated = MyGraph->UpdateUnknownNodeClasses();
549   Если (bUpdated)
551     Объявляет — FGraphPanelSelectionSet CurrentSelection = GetSelectedNodes();
552     Вызывает OnSelectedNodesChanged(CurrentSelection)
554     Вызывает MyGraph->UpdateAsset()
```

<a id="sym-996003"></a>

## IMPLEMENT_MODULE

Source/Editor/AIGraph/Private/AIGraphModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FAIGraphModule,AIGraph)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-996004"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/AIGraph/Private/AIGraphModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogAIGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-996005"></a>

## FAIGraphModule::StartupModule

Source/Editor/AIGraph/Private/AIGraphModule.cpp, строка 11 · function

```
void FAIGraphModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-996006"></a>

## FAIGraphModule::ShutdownModule

Source/Editor/AIGraph/Private/AIGraphModule.cpp, строка 15 · function

```
void FAIGraphModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-996007"></a>

## UAIGraphNode::UAIGraphNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 19 · function

```
UAIGraphNode::UAIGraphNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–25

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в NodeInstance значение nullptr
22 Записывает в CopySubNodeIndex значение 0
23 Записывает в bIsReadOnly значение false
24 Записывает в bIsSubNode значение false
```

<a id="sym-996008"></a>

## UAIGraphNode::InitializeInstance

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 27 · function

```
void UAIGraphNode::InitializeInstance()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-996009"></a>

## UAIGraphNode::PostPlacedNewNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 32 · function

```
void UAIGraphNode::PostPlacedNewNode()
```

AST · строки 32–49

```
36 Объявляет — UClass* NodeClass = ClassData.GetClass(true);
37 Если (NodeClass && (NodeInstance == nullptr))
39   Объявляет — UEdGraph* MyGraph = GetGraph();
40   Объявляет — UObject* GraphOwner = MyGraph ? MyGraph->GetOuter() : nullptr;
41   Если (GraphOwner)
43     Записывает в NodeInstance значение NewObject<UObject>(GraphOwner, NodeClass)
44     Вызывает NodeInstance->SetFlags(RF_Transactional)
45     Вызывает InitializeInstance()
46     Вызывает UpdateErrorMessage()
```

<a id="sym-996010"></a>

## UAIGraphNode::CanDuplicateNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 51 · function

```
bool UAIGraphNode::CanDuplicateNode() const
```

AST · строки 51–54

```
53 Возвращает bIsReadOnly ? false : Super::CanDuplicateNode()
```

<a id="sym-996011"></a>

## UAIGraphNode::CanUserDeleteNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 56 · function

```
bool UAIGraphNode::CanUserDeleteNode() const
```

AST · строки 56–59

```
58 Возвращает bIsReadOnly ? false : Super::CanUserDeleteNode()
```

<a id="sym-996012"></a>

## UAIGraphNode::PrepareForCopying

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 61 · function

```
void UAIGraphNode::PrepareForCopying()
```

AST · строки 61–68

```
63 Если (NodeInstance)
66   Вызывает NodeInstance->Rename(nullptr, this, REN_DontCreateRedirectors | REN_DoNotDirty)
```

<a id="sym-996013"></a>

## UAIGraphNode::PostEditImport

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 71 · function

```
void UAIGraphNode::PostEditImport()
```

AST · строки 71–79

```
73 Вызывает ResetNodeOwner()
75 Если (NodeInstance)
77   Вызывает InitializeInstance()
```

<a id="sym-996014"></a>

## UAIGraphNode::PostEditUndo

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 81 · function

```
void UAIGraphNode::PostEditUndo()
```

AST · строки 81–90

```
83 Вызывает UEdGraphNode::PostEditUndo()
84 Вызывает ResetNodeOwner()
86 Если (ParentNode)
88   Вызывает ParentNode->SubNodes.AddUnique(this)
```

<a id="sym-996015"></a>

## UAIGraphNode::PostCopyNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 94 · function

```
void UAIGraphNode::PostCopyNode()
```

Передаёт управление ResetNodeOwner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ResetNodeOwner()
```

<a id="sym-996016"></a>

## UAIGraphNode::ResetNodeOwner

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 99 · function

```
void UAIGraphNode::ResetNodeOwner()
```

AST · строки 99–114

```
101 Если (NodeInstance)
103   Объявляет — UEdGraph* MyGraph = GetGraph();
104   Объявляет — UObject* GraphOwner = MyGraph ? MyGraph->GetOuter() : nullptr;
106   Вызывает NodeInstance->Rename(NULL, GraphOwner, REN_DontCreateRedirectors | REN_DoNotDirty)
107   Вызывает NodeInstance->ClearFlags(RF_Transient)
109   Перебор — for (auto& SubNode : SubNodes)
111     Вызывает SubNode->ResetNodeOwner()
```

<a id="sym-996017"></a>

## UAIGraphNode::GetDescription

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 116 · function

```
FText UAIGraphNode::GetDescription() const
```

AST · строки 116–122

```
118 Объявляет — FString StoredClassName = ClassData.GetClassName();
119 Вызывает StoredClassName.RemoveFromEnd(TEXT("_C"))
121 Возвращает FText::Format(LOCTEXT("NodeClassError", "Class {0} not found, make sure it's saved!"), FText::FromString(StoredClassName))
```

<a id="sym-996018"></a>

## UAIGraphNode::GetTooltipText

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 124 · function

```
FText UAIGraphNode::GetTooltipText() const
```

AST · строки 124–161

```
126 Объявляет — FText TooltipDesc;
128 Если (!NodeInstance)
130   Объявляет — FString StoredClassName = ClassData.GetClassName();
131   Вызывает StoredClassName.RemoveFromEnd(TEXT("_C"))
133   Записывает в TooltipDesc значение FText::Format(LOCTEXT("NodeClassError", "Class {0} not found, make sure it's saved!"), FText::FromString(StoredClassName))
135 Иначе
137   Если (ErrorMessage.Len() > 0)
139     Записывает в TooltipDesc значение FText::FromString(ErrorMessage)
141   Иначе
143     Если (NodeInstance->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint) && !NodeInstance->GetClass()->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
145       Объявляет — FAssetData AssetData(NodeInstance->GetClass()->ClassGeneratedBy);
146       Объявляет — FString Description = AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UBlueprint, BlueprintDescription));
147       Если (!Description.IsEmpty())
149         Вызывает Description.ReplaceInline(TEXT("\\n"), TEXT("\n"))
150         Записывает в TooltipDesc значение FText::FromString(MoveTemp(Description))
153     Иначе
155       Записывает в TooltipDesc значение NodeInstance->GetClass()->GetToolTipText()
160 Возвращает TooltipDesc
```

<a id="sym-996019"></a>

## UAIGraphNode::GetInputPin

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 163 · function

```
UEdGraphPin * UAIGraphNode::GetInputPin(int32 InputIndex) const
```

AST · строки 163–183

```
165 Вызывает check(InputIndex >= 0)
167 Цикл — for (int32 PinIndex = 0, FoundInputs = 0; PinIndex < Pins.Num(); PinIndex++)
169   Если (Pins[PinIndex]->Direction == EGPD_Input)
171     Если (InputIndex == FoundInputs)
173       Возвращает Pins[PinIndex]
175     Иначе
177       Операция — FoundInputs++
182 Возвращает nullptr
```

<a id="sym-996020"></a>

## UAIGraphNode::GetOutputPin

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 185 · function

```
UEdGraphPin * UAIGraphNode::GetOutputPin(int32 InputIndex) const
```

AST · строки 185–205

```
187 Вызывает check(InputIndex >= 0)
189 Цикл — for (int32 PinIndex = 0, FoundInputs = 0; PinIndex < Pins.Num(); PinIndex++)
191   Если (Pins[PinIndex]->Direction == EGPD_Output)
193     Если (InputIndex == FoundInputs)
195       Возвращает Pins[PinIndex]
197     Иначе
199       Операция — FoundInputs++
204 Возвращает nullptr
```

<a id="sym-996021"></a>

## UAIGraphNode::AutowireNewNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 207 · function

```
void UAIGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 207–224

```
209 Вызывает Super::AutowireNewNode(FromPin)
211 Если (FromPin != nullptr)
213   Объявляет — UEdGraphPin* OutputPin = GetOutputPin();
215   Если (GetSchema()->TryCreateConnection(FromPin, GetInputPin()))
217     Вызывает FromPin->GetOwningNode()->NodeConnectionListChanged()
219   Иначе
219     Если (OutputPin != nullptr && GetSchema()->TryCreateConnection(OutputPin, FromPin))
221       Вызывает NodeConnectionListChanged()
```

<a id="sym-996022"></a>

## UAIGraphNode::GetAIGraph

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 226 · function

```
UAIGraph * UAIGraphNode::GetAIGraph()
```

AST · строки 226–229

```
228 Возвращает CastChecked<UAIGraph>(GetGraph())
```

<a id="sym-996023"></a>

## UAIGraphNode::IsSubNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 231 · function

```
bool UAIGraphNode::IsSubNode() const
```

AST · строки 231–234

```
233 Возвращает bIsSubNode || (ParentNode != nullptr)
```

<a id="sym-996024"></a>

## UAIGraphNode::NodeConnectionListChanged

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 236 · function

```
void UAIGraphNode::NodeConnectionListChanged()
```

AST · строки 236–241

```
238 Вызывает Super::NodeConnectionListChanged()
240 Вызывает GetAIGraph()->UpdateAsset()
```

<a id="sym-996025"></a>

## UAIGraphNode::CanCreateUnderSpecifiedSchema

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 243 · function

```
bool UAIGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * DesiredSchema) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 243–247

```
246 Возвращает false
```

<a id="sym-996026"></a>

## UAIGraphNode::GetPropertyNameAndValueForDiff

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 249 · function

```
FString UAIGraphNode::GetPropertyNameAndValueForDiff(const FProperty * Prop,const uint8 * PropertyAddr) const
```

Возвращает результат BlueprintNodeHelpers::DescribeProperty с аргументами Prop, PropertyAddr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает BlueprintNodeHelpers::DescribeProperty(Prop, PropertyAddr)
```

<a id="sym-996027"></a>

## UAIGraphNode::FindDiffs

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 254 · function

```
void UAIGraphNode::FindDiffs(UEdGraphNode * OtherNode,FDiffResults & Results)
```

AST · строки 254–272

```
256 Вызывает Super::FindDiffs(OtherNode, Results)
258 Если (UAIGraphNode* OtherGraphNode = Cast<UAIGraphNode>(OtherNode))
260   Если (NodeInstance && OtherGraphNode->NodeInstance)
262     Объявляет — FDiffSingleResult Diff;
263     Записывает в Diff.Diff значение EDiffType::NODE_PROPERTY
264     Записывает в Diff.Node1 значение this
265     Записывает в Diff.Node2 значение OtherNode
266     Записывает в Diff.ToolTip значение LOCTEXT("DIF_NodeInstancePropertyToolTip", "A property of the node instance has changed")
267     Записывает в Diff.Category значение EDiffType::MODIFICATION
269     Вызывает DiffProperties(NodeInstance->GetClass(), OtherGraphNode->NodeInstance->GetClass(), NodeInstance, OtherGraphNode->NodeInstance, Results, Diff)
```

<a id="sym-996028"></a>

## UAIGraphNode::AddSubNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 274 · function

```
void UAIGraphNode::AddSubNode(UAIGraphNode * SubNode,class UEdGraph * ParentGraph)
```

AST · строки 274–299

```
276 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
277 Вызывает ParentGraph->Modify()
278 Вызывает Modify()
280 Вызывает SubNode->SetFlags(RF_Transactional)
283 Вызывает SubNode->Rename(nullptr, ParentGraph, REN_NonTransactional)
284 Записывает в SubNode->ParentNode значение this
286 Вызывает SubNode->CreateNewGuid()
287 Вызывает SubNode->PostPlacedNewNode()
288 Вызывает SubNode->AllocateDefaultPins()
289 Вызывает SubNode->AutowireNewNode(nullptr)
291 Записывает в SubNode->NodePosX значение 0
292 Записывает в SubNode->NodePosY значение 0
294 Вызывает SubNodes.Add(SubNode)
295 Вызывает OnSubNodeAdded(SubNode)
297 Вызывает ParentGraph->NotifyGraphChanged()
298 Вызывает GetAIGraph()->UpdateAsset()
```

<a id="sym-996029"></a>

## UAIGraphNode::OnSubNodeAdded

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 301 · function

```
void UAIGraphNode::OnSubNodeAdded(UAIGraphNode * SubNode)
```

AST · строки 301–304

```
302 Пустое тело функции.
```

<a id="sym-996030"></a>

## UAIGraphNode::RemoveSubNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 306 · function

```
void UAIGraphNode::RemoveSubNode(UAIGraphNode * SubNode)
```

AST · строки 306–312

```
308 Вызывает Modify()
309 Вызывает SubNodes.RemoveSingle(SubNode)
311 Вызывает OnSubNodeRemoved(SubNode)
```

<a id="sym-996031"></a>

## UAIGraphNode::RemoveAllSubNodes

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 314 · function

```
void UAIGraphNode::RemoveAllSubNodes()
```

Передаёт управление SubNodes.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает SubNodes.Reset()
```

<a id="sym-996032"></a>

## UAIGraphNode::OnSubNodeRemoved

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 319 · function

```
void UAIGraphNode::OnSubNodeRemoved(UAIGraphNode * SubNode)
```

AST · строки 319–322

```
320 Пустое тело функции.
```

<a id="sym-996033"></a>

## UAIGraphNode::FindSubNodeDropIndex

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 324 · function

```
int32 UAIGraphNode::FindSubNodeDropIndex(UAIGraphNode * SubNode) const
```

AST · строки 324–328

```
326 Объявляет — const int32 InsertIndex = SubNodes.IndexOfByKey(SubNode);
327 Возвращает InsertIndex
```

<a id="sym-996034"></a>

## UAIGraphNode::InsertSubNodeAt

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 330 · function

```
void UAIGraphNode::InsertSubNodeAt(UAIGraphNode * SubNode,int32 DropIndex)
```

AST · строки 330–340

```
332 Если (DropIndex > -1)
334   Вызывает SubNodes.Insert(SubNode, DropIndex)
336 Иначе
338   Вызывает SubNodes.Add(SubNode)
```

<a id="sym-996035"></a>

## UAIGraphNode::DestroyNode

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 342 · function

```
void UAIGraphNode::DestroyNode()
```

AST · строки 342–350

```
344 Если (ParentNode)
346   Вызывает ParentNode->RemoveSubNode(this)
349 Вызывает UEdGraphNode::DestroyNode()
```

<a id="sym-996036"></a>

## UAIGraphNode::UsesBlueprint

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 352 · function

```
bool UAIGraphNode::UsesBlueprint() const
```

AST · строки 352–355

```
354 Возвращает NodeInstance && NodeInstance->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint)
```

<a id="sym-996037"></a>

## UAIGraphNode::RefreshNodeClass

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 357 · function

```
bool UAIGraphNode::RefreshNodeClass()
```

AST · строки 357–374

```
359 Объявляет — bool bUpdated = false;
360 Если (NodeInstance == nullptr)
362   Если (FGraphNodeClassHelper::IsClassKnown(ClassData))
364     Вызывает PostPlacedNewNode()
365     Записывает в bUpdated значение (NodeInstance != nullptr)
367   Иначе
369     Вызывает FGraphNodeClassHelper::AddUnknownClass(ClassData)
373 Возвращает bUpdated
```

<a id="sym-996038"></a>

## UAIGraphNode::UpdateNodeClassData

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 376 · function

```
void UAIGraphNode::UpdateNodeClassData()
```

AST · строки 376–383

```
378 Если (NodeInstance)
380   Вызывает UpdateNodeClassDataFrom(NodeInstance->GetClass(), ClassData)
381   Вызывает UpdateErrorMessage()
```

<a id="sym-996039"></a>

## UAIGraphNode::UpdateErrorMessage

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 385 · function

```
void UAIGraphNode::UpdateErrorMessage()
```

AST · строки 385–388

```
387 Записывает в ErrorMessage значение ClassData.GetDeprecatedMessage()
```

<a id="sym-996040"></a>

## UAIGraphNode::UpdateNodeClassDataFrom

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 390 · function

```
void UAIGraphNode::UpdateNodeClassDataFrom(UClass * InstanceClass,FGraphNodeClassData & UpdatedData)
```

AST · строки 390–407

```
392 Если (InstanceClass)
394   Если (UBlueprint* BPOwner = Cast<UBlueprint>(InstanceClass->ClassGeneratedBy))
396     Записывает в UpdatedData значение FGraphNodeClassData(BPOwner->GetName(), BPOwner->GetOutermost()->GetName(), InstanceClass->GetName(), InstanceClass)
398   Иначе
398     Если (UBlueprintGeneratedClass* BPGC = Cast<UBlueprintGeneratedClass>(InstanceClass))
400       Записывает в UpdatedData значение FGraphNodeClassData(BPGC->GetClassPathName(), BPGC)
402     Иначе
404       Записывает в UpdatedData значение FGraphNodeClassData(InstanceClass, FGraphNodeClassHelper::GetDeprecationMessage(InstanceClass))
```

<a id="sym-996041"></a>

## UAIGraphNode::HasErrors

Source/Editor/AIGraph/Private/AIGraphNode.cpp, строка 409 · function

```
bool UAIGraphNode::HasErrors() const
```

AST · строки 409–412

```
411 Возвращает ErrorMessage.Len() > 0 || NodeInstance == nullptr
```

<a id="sym-996042"></a>

## FAISchemaAction_AddComment::PerformAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 29 · function

```
UEdGraphNode * FAISchemaAction_AddComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 29–56

```
31 Объявляет — UEdGraphNode_Comment* const CommentTemplate = NewObject<UEdGraphNode_Comment>();
33 Объявляет — FVector2f SpawnLocation = Location;
34 Объявляет — FSlateRect Bounds;
36 Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(ParentGraph);
37 Если (GraphEditorPtr.IsValid())
40   Если (GraphEditorPtr->GetBoundsForSelectedNodes(/*out*/ Bounds, 50.0f))
42     Вызывает CommentTemplate->SetBounds(Bounds)
43     Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
44     Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
46   Иначе
49     Записывает в SpawnLocation значение GraphEditorPtr->GetPasteLocation2f()
53 Объявляет — UEdGraphNode* const NewNode = FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UEdGraphNode_Comment>(ParentGraph, CommentTemplate, SpawnLocation, bSelectNewNode);
55 Возвращает NewNode
```

<a id="sym-996043"></a>

## FAISchemaAction_NewNode::PerformAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 60 · function

```
UEdGraphNode * FAISchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 60–111

```
62 Объявляет — UEdGraphNode* ResultNode = NULL;
65 Если (NodeTemplate != NULL)
67   Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddNode", "Add Node"));
68   Вызывает ParentGraph->Modify()
69   Если (FromPin)
71     Вызывает FromPin->Modify()
74   Вызывает NodeTemplate->SetFlags(RF_Transactional)
77   Вызывает NodeTemplate->Rename(NULL, ParentGraph, REN_NonTransactional)
78   Вызывает ParentGraph->AddNode(NodeTemplate, true)
80   Вызывает NodeTemplate->CreateNewGuid()
81   Вызывает NodeTemplate->PostPlacedNewNode()
85   Объявляет — int32 XLocation = static_cast<int32>(Location.X);
86   Если (FromPin && FromPin->Direction == EGPD_Input)
88     Объявляет — UEdGraphNode* PinNode = FromPin->GetOwningNode();
89     Объявляет — const float XDelta = FMath::Abs(PinNode->NodePosX - Location.X);
91     Если (XDelta < NodeDistance)
95       Записывает в XLocation значение PinNode->NodePosX - NodeDistance
99   Записывает в NodeTemplate->NodePosX значение XLocation
100   Записывает в NodeTemplate->NodePosY значение static_cast<int32>(Location.Y)
101   Вызывает NodeTemplate->SnapToGrid(GetDefault<UEditorStyleSettings>()->GridSnapSize)
104   Вызывает NodeTemplate->AllocateDefaultPins()
105   Вызывает NodeTemplate->AutowireNewNode(FromPin)
107   Записывает в ResultNode значение NodeTemplate
110 Возвращает ResultNode
```

<a id="sym-996044"></a>

## FAISchemaAction_NewNode::PerformAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 113 · function

```
UEdGraphNode * FAISchemaAction_NewNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 113–132

```
115 Объявляет — UEdGraphNode* ResultNode = NULL;
116 Если (FromPins.Num() > 0)
118   Записывает в ResultNode значение PerformAction(ParentGraph, FromPins[0], Location)
121   Цикл — for (int32 Index = 1; Index < FromPins.Num(); ++Index)
123     Вызывает ResultNode->AutowireNewNode(FromPins[Index])
126 Иначе
128   Записывает в ResultNode значение PerformAction(ParentGraph, NULL, Location, bSelectNewNode)
131 Возвращает ResultNode
```

<a id="sym-996045"></a>

## FAISchemaAction_NewNode::AddReferencedObjects

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 134 · function

```
void FAISchemaAction_NewNode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 134–140

```
136 Вызывает FEdGraphSchemaAction::AddReferencedObjects(Collector)
139 Вызывает Collector.AddReferencedObject(NodeTemplate)
```

<a id="sym-996046"></a>

## FAISchemaAction_NewSubNode::PerformAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 142 · function

```
UEdGraphNode * FAISchemaAction_NewSubNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 142–146

```
144 Вызывает ParentNode->AddSubNode(NodeTemplate, ParentGraph)
145 Возвращает NULL
```

<a id="sym-996047"></a>

## FAISchemaAction_NewSubNode::PerformAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 148 · function

```
UEdGraphNode * FAISchemaAction_NewSubNode::PerformAction(class UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

Возвращает результат PerformAction с аргументами ParentGraph, NULL, Location, bSelectNewNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает PerformAction(ParentGraph, NULL, Location, bSelectNewNode)
```

<a id="sym-996048"></a>

## FAISchemaAction_NewSubNode::AddReferencedObjects

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 153 · function

```
void FAISchemaAction_NewSubNode::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 153–160

```
155 Вызывает FEdGraphSchemaAction::AddReferencedObjects(Collector)
158 Вызывает Collector.AddReferencedObject(NodeTemplate)
159 Вызывает Collector.AddReferencedObject(ParentNode)
```

<a id="sym-996049"></a>

## UAIGraphSchema::UAIGraphSchema

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 164 · function

```
UAIGraphSchema::UAIGraphSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 164–166

```
164 Инициализирует — : Super(ObjectInitializer)
165 Пустое тело функции.
```

<a id="sym-996050"></a>

## UAIGraphSchema::AddNewNodeAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 168 · function

```
TSharedPtr<FAISchemaAction_NewNode> UAIGraphSchema::AddNewNodeAction(FGraphActionListBuilderBase & ContextMenuBuilder,const FText & Category,const FText & MenuDesc,const FText & Tooltip)
```

AST · строки 168–174

```
170 Объявляет — TSharedPtr<FAISchemaAction_NewNode> NewAction = TSharedPtr<FAISchemaAction_NewNode>(new FAISchemaAction_NewNode(Category, MenuDesc, Tooltip, 0));
171 Вызывает ContextMenuBuilder.AddAction(NewAction)
173 Возвращает NewAction
```

<a id="sym-996051"></a>

## UAIGraphSchema::AddNewSubNodeAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 176 · function

```
TSharedPtr<FAISchemaAction_NewSubNode> UAIGraphSchema::AddNewSubNodeAction(FGraphActionListBuilderBase & ContextMenuBuilder,const FText & Category,const FText & MenuDesc,const FText & Tooltip)
```

AST · строки 176–181

```
178 Объявляет — TSharedPtr<FAISchemaAction_NewSubNode> NewAction = TSharedPtr<FAISchemaAction_NewSubNode>(new FAISchemaAction_NewSubNode(Category, MenuDesc, Tooltip, 0));
179 Вызывает ContextMenuBuilder.AddAction(NewAction)
180 Возвращает NewAction
```

<a id="sym-996052"></a>

## UAIGraphSchema::GetSubNodeClasses

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 183 · function

```
void UAIGraphSchema::GetSubNodeClasses(int32 SubNodeFlags,TArray<FGraphNodeClassData> & ClassData,UClass * & GraphNodeClass) const
```

AST · строки 183–186

```
184 Пустое тело функции.
```

<a id="sym-996053"></a>

## UAIGraphSchema::GetGraphNodeContextActions

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 188 · function

```
void UAIGraphSchema::GetGraphNodeContextActions(FGraphContextMenuBuilder & ContextMenuBuilder,int32 SubNodeFlags) const
```

AST · строки 188–209

```
190 Объявляет — UEdGraph* Graph = (UEdGraph*)ContextMenuBuilder.CurrentGraph;
191 Объявляет — UClass* GraphNodeClass = nullptr;
192 Объявляет — TArray<FGraphNodeClassData> NodeClasses;
193 Вызывает GetSubNodeClasses(SubNodeFlags, NodeClasses, GraphNodeClass)
195 Если (GraphNodeClass)
197   Перебор — for (const auto& NodeClass : NodeClasses)
199     Объявляет — const FText NodeTypeName = FText::FromString(FName::NameToDisplayString(NodeClass.ToString(), false));
201     Объявляет — UAIGraphNode* OpNode = NewObject<UAIGraphNode>(Graph, GraphNodeClass);
202     Записывает в OpNode->ClassData значение NodeClass
204     Объявляет — TSharedPtr<FAISchemaAction_NewSubNode> AddOpAction = UAIGraphSchema::AddNewSubNodeAction(ContextMenuBuilder, NodeClass.GetCategory(), NodeTypeName, NodeClass.GetTooltip());
205     Записывает в AddOpAction->ParentNode значение Cast<UAIGraphNode>(ContextMenuBuilder.SelectedObjects[0])
206     Записывает в AddOpAction->NodeTemplate значение OpNode
```

<a id="sym-996054"></a>

## UAIGraphSchema::GetContextMenuActions

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 211 · function

```
void UAIGraphSchema::GetContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 211–227

```
213 Если (Context->Node)
216   Объявляет — FToolMenuSection& Section = Menu->AddSection("BehaviorTreeGraphSchemaNodeActions", LOCTEXT("ClassActionsMenuHeader", "Node Actions"));
217   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
218   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
219   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
220   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
222   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
226 Вызывает Super::GetContextMenuActions(Menu, Context)
```

<a id="sym-996055"></a>

## UAIGraphSchema::BreakNodeLinks

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 229 · function

```
void UAIGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 229–234

```
231 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_BreakNodeLinks", "Break Node Links"));
233 Вызывает Super::BreakNodeLinks(TargetNode)
```

<a id="sym-996056"></a>

## UAIGraphSchema::BreakPinLinks

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 236 · function

```
void UAIGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotification) const
```

AST · строки 236–241

```
238 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_BreakPinLinks", "Break Pin Links"));
240 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotification)
```

<a id="sym-996057"></a>

## UAIGraphSchema::BreakSinglePinLink

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 243 · function

```
void UAIGraphSchema::BreakSinglePinLink(UEdGraphPin * SourcePin,UEdGraphPin * TargetPin) const
```

AST · строки 243–248

```
245 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_BreakSinglePinLink", "Break Pin Link"));
247 Вызывает Super::BreakSinglePinLink(SourcePin, TargetPin)
```

<a id="sym-996058"></a>

## UAIGraphSchema::GetPinTypeColor

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 250 · function

```
FLinearColor UAIGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 250–253

```
252 Возвращает FColor::White
```

<a id="sym-996059"></a>

## UAIGraphSchema::ShouldHidePinDefaultValue

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 255 · function

```
bool UAIGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

AST · строки 255–259

```
257 Вызывает check(Pin != NULL)
258 Возвращает Pin->bDefaultValueIsIgnored
```

<a id="sym-996060"></a>

## UAIGraphSchema::CreateConnectionDrawingPolicy

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 261 · function

```
class:FConnectionDrawingPolicy * UAIGraphSchema::CreateConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float InZoomFactor,const FSlateRect & InClippingRect,class FSlateWindowElementList & InDrawElements,class UEdGraph * InGraphObj) const
```

AST · строки 261–264

```
263 Возвращает new FAIGraphConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, InZoomFactor, InClippingRect, InDrawElements, InGraphObj)
```

<a id="sym-996061"></a>

## UAIGraphSchema::GetCreateCommentAction

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 266 · function

```
TSharedPtr<FEdGraphSchemaAction> UAIGraphSchema::GetCreateCommentAction() const
```

AST · строки 266–269

```
268 Возвращает TSharedPtr<FEdGraphSchemaAction>(static_cast<FEdGraphSchemaAction*>(new FAISchemaAction_AddComment))
```

<a id="sym-996062"></a>

## UAIGraphSchema::GetNodeSelectionCount

Source/Editor/AIGraph/Private/AIGraphSchema.cpp, строка 271 · function

```
int32 UAIGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

AST · строки 271–283

```
273 Если (Graph)
275   Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(Graph);
276   Если (GraphEditorPtr.IsValid())
278     Возвращает GraphEditorPtr->GetNumberOfSelectedNodes()
282 Возвращает 0
```

<a id="sym-996063"></a>

## FGraphNodeClassData::FGraphNodeClassData

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 24 · function

```
FGraphNodeClassData::FGraphNodeClassData(UClass * InClass,const FString & InDeprecatedMessage)
```

AST · строки 24–36

```
24 Инициализирует — : bIsHidden(0), bHideParent(0), Class(InClass), DeprecatedMessage(InDeprecatedMessage)
30 Записывает в Category значение GetCategory()
32 Если (InClass)
34   Записывает в ClassName значение InClass->GetName()
```

<a id="sym-996064"></a>

## FGraphNodeClassData::FGraphNodeClassData

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 38 · function

```
FGraphNodeClassData::FGraphNodeClassData(const FTopLevelAssetPath & InGeneratedClassPath,UClass * InClass)
```

AST · строки 38–47

```
38 Инициализирует — : bIsHidden(0), bHideParent(0), Class(InClass), AssetName(InGeneratedClassPath.GetAssetName().ToString()), GeneratedClassPackage(InGeneratedClassPath.GetPackageName().ToString()), ClassName(InGeneratedClassPath.GetAssetName().ToString())
46 Записывает в Category значение GetCategory()
```

<a id="sym-996065"></a>

## FGraphNodeClassData::FGraphNodeClassData

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 49 · function

```
FGraphNodeClassData::FGraphNodeClassData(const FString & InAssetName,const FString & InGeneratedClassPackage,const FString & InClassName,UClass * InClass)
```

AST · строки 49–58

```
49 Инициализирует — : bIsHidden(0), bHideParent(0), Class(InClass), AssetName(InAssetName), GeneratedClassPackage(InGeneratedClassPackage), ClassName(InClassName)
57 Записывает в Category значение GetCategory()
```

<a id="sym-996066"></a>

## FGraphNodeClassData::ToString

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 60 · function

```
FString FGraphNodeClassData::ToString() const
```

AST · строки 60–88

```
62 Объявляет — FString ShortName = GetDisplayName();
63 Если (!ShortName.IsEmpty())
65   Возвращает ShortName
68 Объявляет — UClass* MyClass = Class.Get();
69 Если (MyClass)
71   Объявляет — FString ClassDesc = MyClass->GetName();
73   Если (MyClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
75     Возвращает ClassDesc.LeftChop(2)
78   Объявляет — const int32 ShortNameIdx = ClassDesc.Find(TEXT("_"), ESearchCase::CaseSensitive);
79   Если (ShortNameIdx != INDEX_NONE)
81     Вызывает ClassDesc.MidInline(ShortNameIdx + 1, MAX_int32, EAllowShrinking::No)
84   Возвращает ClassDesc
87 Возвращает AssetName
```

<a id="sym-996067"></a>

## FGraphNodeClassData::GetClassName

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 90 · function

```
FString FGraphNodeClassData::GetClassName() const
```

AST · строки 90–93

```
92 Возвращает Class.IsValid() ? Class->GetName() : ClassName
```

<a id="sym-996068"></a>

## FGraphNodeClassData::GetDisplayName

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 95 · function

```
FString FGraphNodeClassData::GetDisplayName() const
```

AST · строки 95–98

```
97 Возвращает Class.IsValid() ? Class->GetMetaData(TEXT("DisplayName")) : FString()
```

<a id="sym-996069"></a>

## FGraphNodeClassData::GetTooltip

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 100 · function

```
FText FGraphNodeClassData::GetTooltip() const
```

AST · строки 100–103

```
102 Возвращает Class.IsValid() ? Class->GetToolTipText() : FText::GetEmpty()
```

<a id="sym-996070"></a>

## FGraphNodeClassData::GetCategory

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 105 · function

```
FText FGraphNodeClassData::GetCategory() const
```

AST · строки 105–108

```
107 Возвращает Class.IsValid() ? FObjectEditorUtils::GetCategoryText(Class.Get()) : Category
```

<a id="sym-996071"></a>

## FGraphNodeClassData::IsAbstract

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 110 · function

```
bool FGraphNodeClassData::IsAbstract() const
```

AST · строки 110–113

```
112 Возвращает Class.IsValid() ? Class.Get()->HasAnyClassFlags(CLASS_Abstract) : false
```

<a id="sym-996072"></a>

## FGraphNodeClassData::GetClass

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 115 · function

```
UClass * FGraphNodeClassData::GetClass(bool bSilent)
```

AST · строки 115–147

```
117 Объявляет — UClass* RetClass = Class.Get();
118 Если (RetClass == NULL && GeneratedClassPackage.Len())
120   Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadPackage", "Loading Package..."), true)
122   Объявляет — UPackage* Package = LoadPackage(NULL, *GeneratedClassPackage, LOAD_NoRedirects);
123   Если (Package)
125     Вызывает Package->FullyLoad()
127     Записывает в RetClass значение FindObject<UClass>(Package, *ClassName)
129     Вызывает GWarn->EndSlowTask()
130     Записывает в Class значение RetClass
132   Иначе
134     Вызывает GWarn->EndSlowTask()
136     Если (!bSilent)
138       Объявляет — FMessageLog EditorErrors("EditorErrors");
139       Вызывает EditorErrors.Error(LOCTEXT("PackageLoadFail", "Package Load Failed"))
140       Вызывает EditorErrors.Info(FText::FromString(GeneratedClassPackage))
141       Вызывает EditorErrors.Notify(LOCTEXT("PackageLoadFail", "Package Load Failed"))
146 Возвращает RetClass
```

<a id="sym-996073"></a>

## FGraphNodeClassHelper::FGraphNodeClassHelper

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 154 · function

```
FGraphNodeClassHelper::FGraphNodeClassHelper(UClass * InRootClass)
```

AST · строки 154–172

```
156 Записывает в RootNodeClass значение InRootClass
159 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
160 Вызывает AssetRegistryModule.Get().OnFilesLoaded().AddRaw(this, &FGraphNodeClassHelper::InvalidateCache)
161 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddRaw(this, &FGraphNodeClassHelper::OnAssetAdded)
162 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddRaw(this, &FGraphNodeClassHelper::OnAssetRemoved)
165 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw(this, &FGraphNodeClassHelper::OnReloadComplete)
168 Вызывает GEditor->OnBlueprintCompiled().AddRaw(this, &FGraphNodeClassHelper::InvalidateCache)
169 Вызывает GEditor->OnClassPackageLoadedOrUnloaded().AddRaw(this, &FGraphNodeClassHelper::InvalidateCache)
171 Вызывает UpdateAvailableBlueprintClasses()
```

<a id="sym-996074"></a>

## FGraphNodeClassHelper::~FGraphNodeClassHelper

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 174 · function

```
FGraphNodeClassHelper::~FGraphNodeClassHelper()
```

AST · строки 174–198

```
177 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
179   Объявляет — IAssetRegistry* AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).TryGet();
180   Если (AssetRegistry)
182     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
183     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
184     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
188   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
191   Если (UObjectInitialized())
194     Вызывает GEditor->OnBlueprintCompiled().RemoveAll(this)
195     Вызывает GEditor->OnClassPackageLoadedOrUnloaded().RemoveAll(this)
```

<a id="sym-996075"></a>

## FGraphNodeClassNode::AddUniqueSubNode

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 200 · function

```
void FGraphNodeClassNode::AddUniqueSubNode(TSharedPtr<FGraphNodeClassNode> SubNode)
```

AST · строки 200–211

```
202 Цикл — for (int32 Idx = 0; Idx < SubNodes.Num(); Idx++)
204   Если (SubNode->Data.GetClassName() == SubNodes[Idx]->Data.GetClassName())
206     Завершает вызов без значения
210 Вызывает SubNodes.Add(SubNode)
```

<a id="sym-996076"></a>

## FGraphNodeClassHelper::GatherClasses

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 213 · function

```
void FGraphNodeClassHelper::GatherClasses(const UClass * BaseClass,TArray<FGraphNodeClassData> & AvailableClasses)
```

AST · строки 213–223

```
215 Объявляет — const FString BaseClassName = BaseClass->GetName();
216 Если (!RootNode.IsValid())
218   Вызывает BuildClassGraph()
221 Объявляет — TSharedPtr<FGraphNodeClassNode> BaseNode = FindBaseClassNode(RootNode, BaseClassName);
222 Вызывает FindAllSubClasses(BaseNode, AvailableClasses)
```

<a id="sym-996077"></a>

## FGraphNodeClassHelper::GetDeprecationMessage

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 225 · function

```
FString FGraphNodeClassHelper::GetDeprecationMessage(const UClass * Class)
```

AST · строки 225–240

```
227 Объявляет — static FName MetaDeprecated = TEXT("DeprecatedNode");
228 Объявляет — static FName MetaDeprecatedMessage = TEXT("DeprecationMessage");
229 Объявляет — FString DefDeprecatedMessage("Please remove it!");
230 Объявляет — FString DeprecatedPrefix("DEPRECATED");
231 Объявляет — FString DeprecatedMessage;
233 Если (Class && Class->HasAnyClassFlags(CLASS_Native) && Class->HasMetaData(MetaDeprecated))
235   Записывает в DeprecatedMessage значение DeprecatedPrefix + TEXT(": ")
236   Обновляет DeprecatedMessage операцией += с Class->HasMetaData(MetaDeprecatedMessage) ? Class->GetMetaData(MetaDeprecatedMessage) : DefDeprecatedMessage
239 Возвращает DeprecatedMessage
```

<a id="sym-996078"></a>

## FGraphNodeClassHelper::IsClassKnown

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 242 · function

```
bool FGraphNodeClassHelper::IsClassKnown(const FGraphNodeClassData & ClassData)
```

AST · строки 242–245

```
244 Возвращает !ClassData.IsBlueprint() || !UnknownPackages.Contains(*ClassData.GetPackageName())
```

<a id="sym-996079"></a>

## FGraphNodeClassHelper::AddUnknownClass

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 247 · function

```
void FGraphNodeClassHelper::AddUnknownClass(const FGraphNodeClassData & ClassData)
```

AST · строки 247–253

```
249 Если (ClassData.IsBlueprint())
251   Вызывает UnknownPackages.AddUnique(*ClassData.GetPackageName())
```

<a id="sym-996080"></a>

## FGraphNodeClassHelper::IsHidingParentClass

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 255 · function

```
bool FGraphNodeClassHelper::IsHidingParentClass(UClass * Class)
```

AST · строки 255–259

```
257 Объявляет — static FName MetaHideParent = TEXT("HideParentNode");
258 Возвращает Class && Class->HasAnyClassFlags(CLASS_Native) && Class->HasMetaData(MetaHideParent)
```

<a id="sym-996081"></a>

## FGraphNodeClassHelper::IsHidingClass

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 261 · function

```
bool FGraphNodeClassHelper::IsHidingClass(UClass * Class)
```

AST · строки 261–269

```
263 Объявляет — static FName MetaHideInEditor = TEXT("HiddenNode");
265 Возвращает Class && ((Class->HasAnyClassFlags(CLASS_Native) && Class->HasMetaData(MetaHideInEditor)) || ForcedHiddenClasses.Contains(Class))
```

<a id="sym-996082"></a>

## FGraphNodeClassHelper::IsPackageSaved

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 271 · function

```
bool FGraphNodeClassHelper::IsPackageSaved(FName PackageName)
```

AST · строки 271–275

```
273 Объявляет — const bool bFound = FPackageName::SearchForPackageOnDisk(PackageName.ToString());
274 Возвращает bFound
```

<a id="sym-996083"></a>

## FGraphNodeClassHelper::OnAssetAdded

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 277 · function

```
void FGraphNodeClassHelper::OnAssetAdded(const struct FAssetData & AssetData)
```

AST · строки 277–316

```
279 Если (AssetData.IsInstanceOf<UBlueprint>())
281   Объявляет — TSharedPtr<FGraphNodeClassNode> Node = CreateClassDataNode(AssetData);
283   Объявляет — TSharedPtr<FGraphNodeClassNode> ParentNode;
284   Если (Node.IsValid())
286     Записывает в ParentNode значение FindBaseClassNode(RootNode, Node->ParentClassName)
288     Если (!IsPackageSaved(AssetData.PackageName))
290       Вызывает UnknownPackages.AddUnique(AssetData.PackageName)
292     Иначе
294       Объявляет — const int32 PrevListCount = UnknownPackages.Num();
295       Вызывает UnknownPackages.RemoveSingleSwap(AssetData.PackageName)
297       Если (UnknownPackages.Num() != PrevListCount)
299         Вызывает OnPackageListUpdated.Broadcast()
304   Если (ParentNode.IsValid())
306     Вызывает ParentNode->AddUniqueSubNode(Node)
307     Записывает в Node->ParentNode значение ParentNode
310   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
311   Если (!AssetRegistryModule.Get().IsLoadingAssets())
313     Вызывает UpdateAvailableBlueprintClasses()
```

<a id="sym-996084"></a>

## FGraphNodeClassHelper::OnAssetRemoved

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 318 · function

```
void FGraphNodeClassHelper::OnAssetRemoved(const struct FAssetData & AssetData)
```

AST · строки 318–338

```
320 Объявляет — FString AssetClassName;
321 Если (AssetData.GetTagValue(FBlueprintTags::GeneratedClassPath, AssetClassName))
323   Вызывает ConstructorHelpers::StripObjectClass(AssetClassName)
324   Записывает в AssetClassName значение FPackageName::ObjectPathToObjectName(AssetClassName)
326   Объявляет — TSharedPtr<FGraphNodeClassNode> Node = FindBaseClassNode(RootNode, AssetClassName);
327   Если (Node.IsValid() && Node->ParentNode.IsValid())
329     Вызывает Node->ParentNode->SubNodes.RemoveSingleSwap(Node)
333 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
334 Если (!AssetRegistryModule.Get().IsLoadingAssets())
336   Вызывает UpdateAvailableBlueprintClasses()
```

<a id="sym-996085"></a>

## FGraphNodeClassHelper::InvalidateCache

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 340 · function

```
void FGraphNodeClassHelper::InvalidateCache()
```

AST · строки 340–345

```
342 Вызывает RootNode.Reset()
344 Вызывает UpdateAvailableBlueprintClasses()
```

<a id="sym-996086"></a>

## FGraphNodeClassHelper::OnReloadComplete

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 347 · function

```
void FGraphNodeClassHelper::OnReloadComplete(EReloadCompleteReason Reason)
```

Передаёт управление InvalidateCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает InvalidateCache()
```

<a id="sym-996087"></a>

## FGraphNodeClassHelper::CreateClassDataNode

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 352 · function

```
TSharedPtr<FGraphNodeClassNode> FGraphNodeClassHelper::CreateClassDataNode(const struct FAssetData & AssetData)
```

AST · строки 352–370

```
354 Объявляет — TSharedPtr<FGraphNodeClassNode> Node;
356 Объявляет — FString AssetParentClassName;
357 Если (AssetData.GetTagValue(FBlueprintTags::ParentClassPath, AssetParentClassName))
359   Объявляет — UObject* Outer2(NULL);
360   Вызывает ResolveName(Outer2, AssetParentClassName, false, false)
362   Записывает в Node значение MakeShareable(new FGraphNodeClassNode)
363   Записывает в Node->ParentClassName значение AssetParentClassName
365   Объявляет — FGraphNodeClassData NewData(AssetData.AssetName.ToString(), AssetData.PackageName.ToString(), AssetData.AssetName.ToString() + TEXT("_C"), nullptr);
366   Записывает в Node->Data значение NewData
369 Возвращает Node
```

<a id="sym-996088"></a>

## FGraphNodeClassHelper::FindBaseClassNode

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 372 · function

```
TSharedPtr<FGraphNodeClassNode> FGraphNodeClassHelper::FindBaseClassNode(TSharedPtr<FGraphNodeClassNode> Node,const FString & ClassName)
```

AST · строки 372–393

```
374 Объявляет — TSharedPtr<FGraphNodeClassNode> RetNode;
375 Если (Node.IsValid())
377   Если (Node->Data.GetClassName() == ClassName)
379     Возвращает Node
382   Цикл — for (int32 i = 0; i < Node->SubNodes.Num(); i++)
384     Записывает в RetNode значение FindBaseClassNode(Node->SubNodes[i], ClassName)
385     Если (RetNode.IsValid())
387       Выходит из ближайшего цикла или switch — break;
392 Возвращает RetNode
```

<a id="sym-996089"></a>

## FGraphNodeClassHelper::FindAllSubClasses

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 395 · function

```
void FGraphNodeClassHelper::FindAllSubClasses(TSharedPtr<FGraphNodeClassNode> Node,TArray<FGraphNodeClassData> & AvailableClasses)
```

AST · строки 395–409

```
397 Если (Node.IsValid())
399   Если (!Node->Data.IsAbstract() && !Node->Data.IsDeprecated() && !Node->Data.bIsHidden)
401     Вызывает AvailableClasses.Add(Node->Data)
404   Цикл — for (int32 i = 0; i < Node->SubNodes.Num(); i++)
406     Вызывает FindAllSubClasses(Node->SubNodes[i], AvailableClasses)
```

<a id="sym-996090"></a>

## FGraphNodeClassHelper::BuildClassGraph

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 411 · function

```
void FGraphNodeClassHelper::BuildClassGraph()
```

AST · строки 411–477

```
413 Объявляет — TArray<TSharedPtr<FGraphNodeClassNode> > NodeList;
414 Объявляет — TArray<UClass*> HideParentList;
415 Вызывает RootNode.Reset()
418 Цикл — for (TObjectIterator<UClass> It; It; ++It)
420   Объявляет — UClass* TestClass = *It;
421   Если (TestClass->HasAnyClassFlags(CLASS_Native) && TestClass->IsChildOf(RootNodeClass))
423     Объявляет — TSharedPtr<FGraphNodeClassNode> NewNode = MakeShareable(new FGraphNodeClassNode);
424     Записывает в NewNode->ParentClassName значение TestClass->GetSuperClass()->GetName()
426     Объявляет — FString DeprecatedMessage = GetDeprecationMessage(TestClass);
427     Объявляет — FGraphNodeClassData NewData(TestClass, DeprecatedMessage);
429     Записывает в NewData.bHideParent значение IsHidingParentClass(TestClass)
430     Если (NewData.bHideParent)
432       Вызывает HideParentList.Add(TestClass->GetSuperClass())
435     Записывает в NewData.bIsHidden значение IsHidingClass(TestClass)
437     Записывает в NewNode->Data значение NewData
439     Если (TestClass == RootNodeClass)
441       Записывает в RootNode значение NewNode
444     Вызывает NodeList.Add(NewNode)
449 Цикл — for (int32 i = 0; i < NodeList.Num(); i++)
451   Объявляет — TSharedPtr<FGraphNodeClassNode> TestNode = NodeList[i];
452   Если (HideParentList.Contains(TestNode->Data.GetClass()))
454     Записывает в TestNode->Data.bIsHidden значение true
459 Если (bGatherBlueprints)
461   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
462   Объявляет — TArray<FAssetData> BlueprintList;
464   Объявляет — FARFilter Filter;
465   Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
466   Вызывает AssetRegistryModule.Get().GetAssets(Filter, BlueprintList, false)
468   Цикл — for (int32 i = 0; i < BlueprintList.Num(); i++)
470     Объявляет — TSharedPtr<FGraphNodeClassNode> NewNode = CreateClassDataNode(BlueprintList[i]);
471     Вызывает NodeList.Add(NewNode)
476 Вызывает AddClassGraphChildren(RootNode, NodeList)
```

<a id="sym-996091"></a>

## FGraphNodeClassHelper::AddClassGraphChildren

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 479 · function

```
void FGraphNodeClassHelper::AddClassGraphChildren(TSharedPtr<FGraphNodeClassNode> Node,TArray<TSharedPtr<FGraphNodeClassNode>> & NodeList)
```

AST · строки 479–500

```
481 Если (!Node.IsValid())
483   Завершает вызов без значения
486 Объявляет — const FString NodeClassName = Node->Data.GetClassName();
487 Цикл — for (int32 i = NodeList.Num() - 1; i >= 0; i--)
489   Если (NodeList[i]->ParentClassName == NodeClassName)
491     Объявляет — TSharedPtr<FGraphNodeClassNode> MatchingNode = NodeList[i];
492     Вызывает NodeList.RemoveAt(i)
494     Записывает в MatchingNode->ParentNode значение Node
495     Вызывает Node->SubNodes.Add(MatchingNode)
497     Вызывает AddClassGraphChildren(MatchingNode, NodeList)
```

<a id="sym-996092"></a>

## FGraphNodeClassHelper::GetObservedBlueprintClassCount

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 502 · function

```
int32 FGraphNodeClassHelper::GetObservedBlueprintClassCount(UClass * BaseNativeClass)
```

Возвращает результат BlueprintClassCount.FindRef с аргументами BaseNativeClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает BlueprintClassCount.FindRef(BaseNativeClass)
```

<a id="sym-996093"></a>

## FGraphNodeClassHelper::AddObservedBlueprintClasses

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 507 · function

```
void FGraphNodeClassHelper::AddObservedBlueprintClasses(UClass * BaseNativeClass)
```

Передаёт управление BlueprintClassCount.Add с аргументами BaseNativeClass, 0. Сам вызов записан как отдельная инструкция.

AST · строки 507–510

```
509 Вызывает BlueprintClassCount.Add(BaseNativeClass, 0)
```

<a id="sym-996094"></a>

## FGraphNodeClassHelper::UpdateAvailableBlueprintClasses

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 512 · function

```
void FGraphNodeClassHelper::UpdateAvailableBlueprintClasses()
```

AST · строки 512–534

```
514 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetRegistry")))
516   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
517   Объявляет — const bool bSearchSubClasses = true;
519   Объявляет — TArray<FTopLevelAssetPath> ClassNames;
520   Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
522   Цикл — for (TMap<UClass*, int32>::TIterator It(BlueprintClassCount); It; ++It)
524     Вызывает ClassNames.Reset()
525     Вызывает ClassNames.Add(It.Key()->GetClassPathName())
527     Вызывает DerivedClassNames.Empty(DerivedClassNames.Num())
528     Вызывает AssetRegistry.GetDerivedClassNames(ClassNames, TSet<FTopLevelAssetPath>(), DerivedClassNames)
530     Объявляет — int32& Count = It.Value();
531     Записывает в Count значение DerivedClassNames.Num()
```

<a id="sym-996095"></a>

## FGraphNodeClassHelper::AddForcedHiddenClass

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 536 · function

```
void FGraphNodeClassHelper::AddForcedHiddenClass(UClass * Class)
```

AST · строки 536–542

```
538 Если (Class)
540   Вызывает ForcedHiddenClasses.Add(Class)
```

<a id="sym-996096"></a>

## FGraphNodeClassHelper::SetForcedHiddenClasses

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 544 · function

```
void FGraphNodeClassHelper::SetForcedHiddenClasses(const TSet<UClass * > & Classes)
```

Выполняет присваивание ForcedHiddenClasses из Classes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в ForcedHiddenClasses значение Classes
```

<a id="sym-996097"></a>

## FGraphNodeClassHelper::SetGatherBlueprints

Source/Editor/AIGraph/Private/AIGraphTypes.cpp, строка 549 · function

```
void FGraphNodeClassHelper::SetGatherBlueprints(const bool bGather)
```

Выполняет присваивание bGatherBlueprints из bGather. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в bGatherBlueprints значение bGather
```

<a id="sym-996098"></a>

## UK2Node_AIMoveTo::UK2Node_AIMoveTo

Source/Editor/AIGraph/Private/K2Node_AIMoveTo.cpp, строка 17 · function

```
UK2Node_AIMoveTo::UK2Node_AIMoveTo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UAIBlueprintHelperLibrary, CreateMoveToProxyObject)
21 Записывает в ProxyFactoryClass значение UAIBlueprintHelperLibrary::StaticClass()
22 Записывает в ProxyClass значение UAIAsyncTaskBlueprintProxy::StaticClass()
```

<a id="sym-996099"></a>

## UK2Node_AIMoveTo::GetMenuCategory

Source/Editor/AIGraph/Private/K2Node_AIMoveTo.cpp, строка 25 · function

```
FText UK2Node_AIMoveTo::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::AI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::AI)
```

<a id="sym-996100"></a>

## UK2Node_AIMoveTo::GetTooltipText

Source/Editor/AIGraph/Private/K2Node_AIMoveTo.cpp, строка 30 · function

```
FText UK2Node_AIMoveTo::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AIMoveTo_Tooltip", "Simple order for Pawn with AIController to move to a specific location.\n\n" "Inherits bAllowStrafe setting from AIController.\n\n" "Only performs strafe when Target Actor is provided.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–35

```
32 Возвращает LOCTEXT("AIMoveTo_Tooltip", "Simple order for Pawn with AIController to move to a specific location.\n\n" "Inherits bAllowStrafe setting from AIController.\n\n" "Only performs strafe when Target Actor is provided.")
```

<a id="sym-996101"></a>

## UK2Node_AIMoveTo::GetNodeTitle

Source/Editor/AIGraph/Private/K2Node_AIMoveTo.cpp, строка 37 · function

```
FText UK2Node_AIMoveTo::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "AIMoveTo", "AI MoveTo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает LOCTEXT("AIMoveTo", "AI MoveTo")
```

<a id="sym-996102"></a>

## SGraphEditorActionMenuAI::~SGraphEditorActionMenuAI

Source/Editor/AIGraph/Private/SGraphEditorActionMenuAI.cpp, строка 20 · function

```
SGraphEditorActionMenuAI::~SGraphEditorActionMenuAI()
```

Передаёт управление OnClosedCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает OnClosedCallback.ExecuteIfBound()
```

<a id="sym-996103"></a>

## SGraphEditorActionMenuAI::Construct

Source/Editor/AIGraph/Private/SGraphEditorActionMenuAI.cpp, строка 25 · function

```
void SGraphEditorActionMenuAI::Construct(const FArguments & InArgs)
```

AST · строки 25–51

```
27 Записывает в this->GraphObj значение InArgs._GraphObj
28 Записывает в this->GraphNode значение InArgs._GraphNode
29 Записывает в this->DraggedFromPins значение InArgs._DraggedFromPins
30 Записывает в this->NewNodePosition значение InArgs._NewNodePosition
31 Записывает в this->OnClosedCallback значение InArgs._OnClosedCallback
32 Записывает в this->AutoExpandActionMenu значение InArgs._AutoExpandActionMenu
33 Записывает в this->SubNodeFlags значение InArgs._SubNodeFlags
36 Вызывает SBorder::Construct( SBorder::FArguments() .BorderImage( FAppStyle::GetBrush("Menu.Background") ) .Padding(5.f) [ // Achieving fixed width by nesting items within a fixed width box. SNew(SBox) .WidthOverride(400.f) [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SGraphEditorActionMenuAI::OnActionSelected) .OnCollectAllActions(this, &SGraphEditorActionMenuAI::CollectAllActions) .AutoExpandActionMenu(AutoExpandActionMenu) ] ] )
```

<a id="sym-996104"></a>

## SGraphEditorActionMenuAI::CollectAllActions

Source/Editor/AIGraph/Private/SGraphEditorActionMenuAI.cpp, строка 53 · function

```
void SGraphEditorActionMenuAI::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 53–76

```
56 Объявляет — FGraphContextMenuBuilder ContextMenuBuilder(GraphObj);
57 Если (GraphNode != NULL)
59   Вызывает ContextMenuBuilder.SelectedObjects.Add(GraphNode)
61 Если (DraggedFromPins.Num() > 0)
63   Записывает в ContextMenuBuilder.FromPin значение DraggedFromPins[0]
67 Объявляет — const UAIGraphSchema* MySchema = Cast<const UAIGraphSchema>(GraphObj->GetSchema());
68 Если (MySchema)
70   Вызывает MySchema->GetGraphNodeContextActions(ContextMenuBuilder, SubNodeFlags)
75 Вызывает OutAllActions.Append(ContextMenuBuilder)
```

<a id="sym-996105"></a>

## SGraphEditorActionMenuAI::GetFilterTextBox

Source/Editor/AIGraph/Private/SGraphEditorActionMenuAI.cpp, строка 78 · function

```
TSharedRef<SEditableTextBox> SGraphEditorActionMenuAI::GetFilterTextBox()
```

Возвращает результат GraphActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GraphActionMenu->GetFilterTextBox()
```

<a id="sym-996106"></a>

## SGraphEditorActionMenuAI::OnActionSelected

Source/Editor/AIGraph/Private/SGraphEditorActionMenuAI.cpp, строка 83 · function

```
void SGraphEditorActionMenuAI::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

AST · строки 83–108

```
85 Если (InSelectionType == ESelectInfo::OnMouseClick || InSelectionType == ESelectInfo::OnKeyPress || SelectedAction.Num() == 0)
87   Объявляет — bool bDoDismissMenus = false;
89   Если (GraphObj)
91     Цикл — for ( int32 ActionIndex = 0; ActionIndex < SelectedAction.Num(); ActionIndex++ )
93       Объявляет — TSharedPtr<FEdGraphSchemaAction> CurrentAction = SelectedAction[ActionIndex];
95       Если ( CurrentAction.IsValid() )
97         Вызывает CurrentAction->PerformAction(GraphObj, DraggedFromPins, UE::Slate::CastToVector2f(NewNodePosition))
98         Записывает в bDoDismissMenus значение true
103   Если (bDoDismissMenus)
105     Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-996107"></a>

## FDragAIGraphNode::New

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 13 · function

```
TSharedRef<FDragAIGraphNode> FDragAIGraphNode::New(const TSharedRef<SGraphPanel> & InGraphPanel,const TSharedRef<SGraphNode> & InDraggedNode)
```

AST · строки 13–23

```
15 Объявляет — TSharedRef<FDragAIGraphNode> Operation = MakeShareable(new FDragAIGraphNode);
16 Записывает в Operation->StartTime значение FPlatformTime::Seconds()
17 Записывает в Operation->GraphPanel значение InGraphPanel
18 Вызывает Operation->DraggedNodes.Add(InDraggedNode)
20 Записывает в Operation->DecoratorAdjust значение FSlateApplication::Get().GetCursorSize()
21 Вызывает Operation->Construct()
22 Возвращает Operation
```

<a id="sym-996108"></a>

## FDragAIGraphNode::New

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 25 · function

```
TSharedRef<FDragAIGraphNode> FDragAIGraphNode::New(const TSharedRef<SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphNode>> & InDraggedNodes)
```

AST · строки 25–34

```
27 Объявляет — TSharedRef<FDragAIGraphNode> Operation = MakeShareable(new FDragAIGraphNode);
28 Записывает в Operation->StartTime значение FPlatformTime::Seconds()
29 Записывает в Operation->GraphPanel значение InGraphPanel
30 Записывает в Operation->DraggedNodes значение InDraggedNodes
31 Записывает в Operation->DecoratorAdjust значение FSlateApplication::Get().GetCursorSize()
32 Вызывает Operation->Construct()
33 Возвращает Operation
```

<a id="sym-996109"></a>

## FDragAIGraphNode::GetDropTargetNode

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 36 · function

```
UAIGraphNode * FDragAIGraphNode::GetDropTargetNode() const
```

AST · строки 36–39

```
38 Возвращает Cast<UAIGraphNode>(GetHoveredNode())
```

<a id="sym-996110"></a>

## SGraphPinAI::Construct

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 41 · function

```
void SGraphPinAI::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 41–60

```
43 Вызывает this->SetCursor(EMouseCursor::Default)
45 Записывает в bShowLabel значение true
47 Записывает в GraphPinObj значение InPin
48 Вызывает check(GraphPinObj != NULL)
50 Объявляет — const UEdGraphSchema* Schema = GraphPinObj->GetSchema();
51 Вызывает check(Schema)
53 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(this, &SGraphPinAI::GetPinBorder) .BorderBackgroundColor(this, &SGraphPinAI::GetPinColor) .OnMouseButtonDown(this, &SGraphPinAI::OnPinMouseDown) .Cursor(this, &SGraphPinAI::GetPinCursor) .Padding(FMargin(10.0f)) )
```

<a id="sym-996111"></a>

## SGraphPinAI::GetDefaultValueWidget

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 62 · function

```
TSharedRef<SWidget> SGraphPinAI::GetDefaultValueWidget()
```

Возвращает результат SNew с аргументами STextBlock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает SNew(STextBlock)
```

<a id="sym-996112"></a>

## SGraphPinAI::GetPinBorder

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 67 · function

```
const FSlateBrush * SGraphPinAI::GetPinBorder() const
```

AST · строки 67–70

```
69 Возвращает FAppStyle::GetBrush(TEXT("Graph.StateNode.Body"))
```

<a id="sym-996113"></a>

## SGraphPinAI::GetPinColor

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 72 · function

```
FSlateColor SGraphPinAI::GetPinColor() const
```

AST · строки 72–75

```
74 Возвращает FSlateColor(IsHovered() ? FLinearColor::Yellow : FLinearColor::Black)
```

<a id="sym-996114"></a>

## SGraphNodeAI::Construct

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 77 · function

```
void SGraphNodeAI::Construct(const FArguments & InArgs,UAIGraphNode * InNode)
```

AST · строки 77–85

```
79 Вызывает SetCursor(EMouseCursor::CardinalCross)
81 Записывает в GraphNode значение InNode
82 Вызывает UpdateGraphNode()
84 Записывает в bDragMarkerVisible значение false
```

<a id="sym-996115"></a>

## SGraphNodeAI::AddSubNode

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 87 · function

```
void SGraphNodeAI::AddSubNode(TSharedPtr<SGraphNode> SubNodeWidget)
```

Передаёт управление SubNodes.Add с аргументами SubNodeWidget. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает SubNodes.Add(SubNodeWidget)
```

<a id="sym-996116"></a>

## SGraphNodeAI::GetTitle

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 92 · function

```
FText SGraphNodeAI::GetTitle() const
```

AST · строки 92–95

```
94 Возвращает GraphNode ? GraphNode->GetNodeTitle(ENodeTitleType::FullTitle) : FText::GetEmpty()
```

<a id="sym-996117"></a>

## SGraphNodeAI::GetDescription

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 97 · function

```
FText SGraphNodeAI::GetDescription() const
```

AST · строки 97–101

```
99 Объявляет — UAIGraphNode* MyNode = CastChecked<UAIGraphNode>(GraphNode);
100 Возвращает MyNode ? MyNode->GetDescription() : FText::GetEmpty()
```

<a id="sym-996118"></a>

## SGraphNodeAI::GetDescriptionVisibility

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 103 · function

```
EVisibility SGraphNodeAI::GetDescriptionVisibility() const
```

AST · строки 103–108

```
106 Объявляет — TSharedPtr<SGraphPanel> MyOwnerPanel = GetOwnerPanel();
107 Возвращает (!MyOwnerPanel.IsValid() || MyOwnerPanel->GetCurrentLOD() > EGraphRenderingLOD::LowDetail) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-996119"></a>

## SGraphNodeAI::AddPin

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 110 · function

```
void SGraphNodeAI::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 110–143

```
112 Вызывает PinToAdd->SetOwner(SharedThis(this))
114 Объявляет — const UEdGraphPin* PinObj = PinToAdd->GetPinObj();
115 Объявляет — const bool bAdvancedParameter = PinObj && PinObj->bAdvancedView;
116 Если (bAdvancedParameter)
118   Вызывает PinToAdd->SetVisibility(TAttribute<EVisibility>(PinToAdd, &SGraphPin::IsPinVisibleAsAdvanced))
121 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
123   Операция — LeftNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) [ PinToAdd ]
130   Вызывает InputPins.Add(PinToAdd)
132 Иначе
134   Операция — RightNodeBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.0f) [ PinToAdd ]
141   Вызывает OutputPins.Add(PinToAdd)
```

<a id="sym-996120"></a>

## SGraphNodeAI::OnMouseMove

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 145 · function

```
FReply SGraphNodeAI::OnMouseMove(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 145–165

```
147 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && !(GEditor->bIsSimulatingInEditor || GEditor->PlayWorld))
150   Объявляет — UAIGraphNode* TestNode = Cast<UAIGraphNode>(GraphNode);
151   Если (TestNode && TestNode->IsSubNode())
153     Объявляет — const TSharedRef<SGraphPanel>& Panel = GetOwnerPanel().ToSharedRef();
154     Объявляет — const TSharedRef<SGraphNode>& Node = SharedThis(this);
155     Возвращает FReply::Handled().BeginDragDrop(FDragAIGraphNode::New(Panel, Node))
159 Если (!MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && bDragMarkerVisible)
161   Вызывает SetDragMarker(false)
164 Возвращает FReply::Unhandled()
```

<a id="sym-996121"></a>

## SGraphNodeAI::OnMouseDown

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 167 · function

```
FReply SGraphNodeAI::OnMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 167–184

```
169 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
171   Объявляет — UAIGraphNode* TestNode = Cast<UAIGraphNode>(GraphNode);
172   Если (TestNode && TestNode->IsSubNode())
176     Вызывает FSlateApplication::Get().SetUserFocus(MouseEvent.GetUserIndex(), AsShared(), EFocusCause::Mouse)
178     Вызывает GetOwnerPanel()->SelectionManager.ClickedOnNode(GraphNode, MouseEvent)
179     Возвращает FReply::Handled()
183 Возвращает FReply::Unhandled()
```

<a id="sym-996122"></a>

## SGraphNodeAI::GetSubNodeUnderCursor

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 186 · function

```
TSharedPtr<SGraphNode> SGraphNodeAI::GetSubNodeUnderCursor(const FGeometry & WidgetGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 186–213

```
188 Объявляет — TSharedPtr<SGraphNode> ResultNode;
191 Объявляет — TSet< TSharedRef<SWidget> > SubWidgetsSet;
192 Цикл — for (int32 i = 0; i < SubNodes.Num(); i++)
194   Вызывает SubWidgetsSet.Add(SubNodes[i].ToSharedRef())
197 Объявляет — TMap<TSharedRef<SWidget>, FArrangedWidget> Result;
198 Вызывает FindChildGeometries(WidgetGeometry, SubWidgetsSet, Result)
200 Если (Result.Num() > 0)
202   Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
203   Вызывает Result.GenerateValueArray(ArrangedChildren.GetInternalArray())
205   Объявляет — const int32 HoveredIndex = SWidget::FindChildUnderMouse(ArrangedChildren, MouseEvent);
206   Если (HoveredIndex != INDEX_NONE)
208     Записывает в ResultNode значение StaticCastSharedRef<SGraphNode>(ArrangedChildren[HoveredIndex].Widget)
212 Возвращает ResultNode
```

<a id="sym-996123"></a>

## SGraphNodeAI::SetDragMarker

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 215 · function

```
void SGraphNodeAI::SetDragMarker(bool bEnabled)
```

Выполняет присваивание bDragMarkerVisible из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в bDragMarkerVisible значение bEnabled
```

<a id="sym-996124"></a>

## SGraphNodeAI::GetDragOverMarkerVisibility

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 220 · function

```
EVisibility SGraphNodeAI::GetDragOverMarkerVisibility() const
```

Выбирает возвращаемое выражение по условию bDragMarkerVisible. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 220–223

```
222 Возвращает bDragMarkerVisible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-996125"></a>

## SGraphNodeAI::OnDragEnter

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 225 · function

```
void SGraphNodeAI::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 225–243

```
228 Объявляет — TSharedPtr<FDragNode> DragConnectionOp = DragDropEvent.GetOperationAs<FDragNode>();
229 Если (DragConnectionOp.IsValid())
232   Объявляет — TSharedPtr<SGraphNode> SubNode = GetSubNodeUnderCursor(MyGeometry, DragDropEvent);
233   Вызывает DragConnectionOp->SetHoveredNode(SubNode.IsValid() ? SubNode : SharedThis(this))
235   Объявляет — UAIGraphNode* TestNode = Cast<UAIGraphNode>(GraphNode);
236   Если (DragConnectionOp->IsValidOperation() && TestNode && TestNode->IsSubNode())
238     Вызывает SetDragMarker(true)
242 Вызывает SGraphNode::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-996126"></a>

## SGraphNodeAI::OnDragOver

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 245 · function

```
FReply SGraphNodeAI::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 245–256

```
248 Объявляет — TSharedPtr<FDragNode> DragConnectionOp = DragDropEvent.GetOperationAs<FDragNode>();
249 Если (DragConnectionOp.IsValid())
252   Объявляет — TSharedPtr<SGraphNode> SubNode = GetSubNodeUnderCursor(MyGeometry, DragDropEvent);
253   Вызывает DragConnectionOp->SetHoveredNode(SubNode.IsValid() ? SubNode : SharedThis(this))
255 Возвращает SGraphNode::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-996127"></a>

## SGraphNodeAI::OnDragLeave

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 258 · function

```
void SGraphNodeAI::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 258–269

```
260 Объявляет — TSharedPtr<FDragNode> DragConnectionOp = DragDropEvent.GetOperationAs<FDragNode>();
261 Если (DragConnectionOp.IsValid())
264   Вызывает DragConnectionOp->SetHoveredNode(TSharedPtr<SGraphNode>(NULL))
267 Вызывает SetDragMarker(false)
268 Вызывает SGraphNode::OnDragLeave(DragDropEvent)
```

<a id="sym-996128"></a>

## SGraphNodeAI::OnDrop

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 271 · function

```
FReply SGraphNodeAI::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 271–341

```
273 Вызывает SetDragMarker(false)
275 Объявляет — TSharedPtr<FDragAIGraphNode> DragNodeOp = DragDropEvent.GetOperationAs<FDragAIGraphNode>();
276 Если (DragNodeOp.IsValid())
278   Если (!DragNodeOp->IsValidOperation())
280     Возвращает FReply::Handled()
283   Объявляет — const float DragTime = float(FPlatformTime::Seconds() - DragNodeOp->StartTime);
284   Если (DragTime < 0.25f)
286     Возвращает FReply::Handled()
289   Объявляет — UAIGraphNode* MyNode = Cast<UAIGraphNode>(GraphNode);
290   Если (MyNode == nullptr || MyNode->IsSubNode())
292     Возвращает FReply::Unhandled()
295   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "GraphEd_DragDropNode", "Drag&Drop Node"));
296   Объявляет — bool bReorderOperation = true;
298   Объявляет — const TArray< TSharedRef<SGraphNode> >& DraggedNodes = DragNodeOp->GetNodes();
299   Цикл — for (int32 Idx = 0; Idx < DraggedNodes.Num(); Idx++)
301     Объявляет — UAIGraphNode* DraggedNode = Cast<UAIGraphNode>(DraggedNodes[Idx]->GetNodeObj());
302     Если (DraggedNode && DraggedNode->ParentNode)
304       Если (DraggedNode->ParentNode != GraphNode)
306         Записывает в bReorderOperation значение false
309       Вызывает DraggedNode->ParentNode->RemoveSubNode(DraggedNode)
313   Объявляет — UAIGraphNode* DropTargetNode = DragNodeOp->GetDropTargetNode();
314   Объявляет — const int32 InsertIndex = MyNode->FindSubNodeDropIndex(DropTargetNode);
316   Цикл — for (int32 Idx = 0; Idx < DraggedNodes.Num(); Idx++)
318     Объявляет — UAIGraphNode* DraggedTestNode = Cast<UAIGraphNode>(DraggedNodes[Idx]->GetNodeObj());
319     Вызывает DraggedTestNode->Modify()
320     Записывает в DraggedTestNode->ParentNode значение MyNode
322     Вызывает MyNode->Modify()
323     Вызывает MyNode->InsertSubNodeAt(DraggedTestNode, InsertIndex)
326   Если (bReorderOperation)
328     Вызывает UpdateGraphNode()
330   Иначе
332     Объявляет — UAIGraph* MyGraph = MyNode->GetAIGraph();
333     Если (MyGraph)
335       Вызывает MyGraph->OnSubNodeDropped()
340 Возвращает SGraphNode::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-996129"></a>

## SGraphNodeAI::GetComplexTooltip

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 343 · function

```
TSharedPtr<SToolTip> SGraphNodeAI::GetComplexTooltip()
```

AST · строки 343–346

```
345 Возвращает NULL
```

<a id="sym-996130"></a>

## SGraphNodeAI::GetPreviewCornerText

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 348 · function

```
FText SGraphNodeAI::GetPreviewCornerText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает FText::GetEmpty()
```

<a id="sym-996131"></a>

## SGraphNodeAI::GetNameIcon

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 353 · function

```
const FSlateBrush * SGraphNodeAI::GetNameIcon() const
```

AST · строки 353–356

```
355 Возвращает FAppStyle::GetBrush(TEXT("Graph.StateNode.Icon"))
```

<a id="sym-996132"></a>

## SGraphNodeAI::SetOwner

Source/Editor/AIGraph/Private/SGraphNodeAI.cpp, строка 358 · function

```
void SGraphNodeAI::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

AST · строки 358–370

```
360 Вызывает SGraphNode::SetOwner(OwnerPanel)
362 Перебор — for (auto& ChildWidget : SubNodes)
364   Если (ChildWidget.IsValid())
366     Вызывает ChildWidget->SetOwner(OwnerPanel)
367     Вызывает OwnerPanel->AttachGraphEvents(ChildWidget)
```

<a id="sym-996133"></a>

## FAIGraphConnectionDrawingPolicy::FAIGraphConnectionDrawingPolicy

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 33 · prototype

```
UE_API FAIGraphConnectionDrawingPolicy::FAIGraphConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj)
```

[Разбор связанной реализации](symbols-0996.md#sym-995970)

<a id="sym-996134"></a>

## FAIGraphConnectionDrawingPolicy::DetermineWiringStyle

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 36 · prototype

```
UE_API void FAIGraphConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0996.md#sym-995971)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-996135"></a>

## FAIGraphConnectionDrawingPolicy::Draw

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 37 · prototype

```
UE_API void FAIGraphConnectionDrawingPolicy::Draw(TMap<TSharedRef<SWidget>,FArrangedWidget> & PinGeometries,FArrangedChildren & ArrangedNodes)
```

[Разбор связанной реализации](symbols-0996.md#sym-995972)

<a id="sym-996136"></a>

## FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 38 · prototype

```
UE_API void FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FGeometry & StartGeom,const FGeometry & EndGeom,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0996.md#sym-995976)

<a id="sym-996137"></a>

## FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 39 · prototype

```
UE_API void FAIGraphConnectionDrawingPolicy::DrawSplineWithArrow(const FVector2f & StartPoint,const FVector2f & EndPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0996.md#sym-995974)

<a id="sym-996138"></a>

## FAIGraphConnectionDrawingPolicy::DrawPreviewConnector

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 40 · prototype

```
UE_API void FAIGraphConnectionDrawingPolicy::DrawPreviewConnector(const FGeometry & PinGeometry,const FVector2f & StartPoint,const FVector2f & EndPoint,UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0996.md#sym-995973)

<a id="sym-996139"></a>

## FAIGraphConnectionDrawingPolicy::ComputeSplineTangent

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 41 · prototype

```
UE_API FVector2f FAIGraphConnectionDrawingPolicy::ComputeSplineTangent(const FVector2f & Start,const FVector2f & End) const
```

[Разбор связанной реализации](symbols-0996.md#sym-995977)

<a id="sym-996140"></a>

## FAIGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow

Source/Editor/AIGraph/Public/AIGraphConnectionDrawingPolicy.h, строка 45 · prototype

```
UE_API void FAIGraphConnectionDrawingPolicy::Internal_DrawLineWithArrow(const UE::Slate::FDeprecateVector2DParameter & StartAnchorPoint,const UE::Slate::FDeprecateVector2DParameter & EndAnchorPoint,const FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0996.md#sym-995975)

<a id="sym-996141"></a>

## FAIGraphEditor::FAIGraphEditor

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 14 · prototype

```
UE_API FAIGraphEditor::FAIGraphEditor()
```

[Разбор связанной реализации](symbols-0996.md#sym-995978)

<a id="sym-996142"></a>

## FAIGraphEditor::~FAIGraphEditor

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 15 · prototype

```
UE_API FAIGraphEditor::~FAIGraphEditor()
```

[Разбор связанной реализации](symbols-0996.md#sym-995979)

<a id="sym-996143"></a>

## FAIGraphEditor::GetSelectedNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 17 · prototype

```
UE_API FGraphPanelSelectionSet FAIGraphEditor::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995981)

<a id="sym-996144"></a>

## FAIGraphEditor::OnSelectedNodesChanged

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 18 · prototype

```
UE_API void FAIGraphEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0996.md#sym-995982)

<a id="sym-996145"></a>

## FAIGraphEditor::PostUndo

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 21 · prototype

```
UE_API void FAIGraphEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0996.md#sym-995983)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-996146"></a>

## FAIGraphEditor::PostRedo

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 22 · prototype

```
UE_API void FAIGraphEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0996.md#sym-995984)

<a id="sym-996147"></a>

## FAIGraphEditor::CreateCommandList

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 25 · prototype

```
UE_API void FAIGraphEditor::CreateCommandList()
```

[Разбор связанной реализации](symbols-0996.md#sym-995980)

<a id="sym-996148"></a>

## FAIGraphEditor::SelectAllNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 28 · prototype

```
UE_API void FAIGraphEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995985)

Комментарий исходника

```
Delegates for graph editor commands
```

<a id="sym-996149"></a>

## FAIGraphEditor::CanSelectAllNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 29 · prototype

```
UE_API bool FAIGraphEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995986)

<a id="sym-996150"></a>

## FAIGraphEditor::DeleteSelectedNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 30 · prototype

```
UE_API void FAIGraphEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995987)

<a id="sym-996151"></a>

## FAIGraphEditor::CanDeleteNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 31 · prototype

```
UE_API bool FAIGraphEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995988)

<a id="sym-996152"></a>

## FAIGraphEditor::DeleteSelectedDuplicatableNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 32 · prototype

```
UE_API void FAIGraphEditor::DeleteSelectedDuplicatableNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995989)

<a id="sym-996153"></a>

## FAIGraphEditor::CutSelectedNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 33 · prototype

```
UE_API void FAIGraphEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995990)

<a id="sym-996154"></a>

## FAIGraphEditor::CanCutNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 34 · prototype

```
UE_API bool FAIGraphEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995991)

<a id="sym-996155"></a>

## FAIGraphEditor::CopySelectedNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 35 · prototype

```
UE_API void FAIGraphEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995992)

<a id="sym-996156"></a>

## FAIGraphEditor::CanCopyNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 36 · prototype

```
UE_API bool FAIGraphEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995993)

<a id="sym-996157"></a>

## FAIGraphEditor::PasteNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 37 · prototype

```
UE_API void FAIGraphEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995994)

<a id="sym-996158"></a>

## FAIGraphEditor::PasteNodesHere

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 38 · prototype

```
UE_API void FAIGraphEditor::PasteNodesHere(const FVector2D & Location)
```

[Разбор связанной реализации](symbols-0996.md#sym-995995)

<a id="sym-996159"></a>

## FAIGraphEditor::CanPasteNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 39 · prototype

```
UE_API bool FAIGraphEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995997)

<a id="sym-996160"></a>

## FAIGraphEditor::DuplicateNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 40 · prototype

```
UE_API void FAIGraphEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0996.md#sym-995998)

<a id="sym-996161"></a>

## FAIGraphEditor::CanDuplicateNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 41 · prototype

```
UE_API bool FAIGraphEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0996.md#sym-995999)

<a id="sym-996162"></a>

## FAIGraphEditor::CanCreateComment

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 43 · prototype

```
UE_API bool FAIGraphEditor::CanCreateComment() const
```

[Разбор связанной реализации](symbols-0996.md#sym-996000)

<a id="sym-996163"></a>

## FAIGraphEditor::OnCreateComment

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 44 · prototype

```
UE_API void FAIGraphEditor::OnCreateComment()
```

[Разбор связанной реализации](symbols-0997.md#sym-996001)

<a id="sym-996164"></a>

## FAIGraphEditor::OnClassListUpdated

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 47 · prototype

```
UE_API void FAIGraphEditor::OnClassListUpdated()
```

[Разбор связанной реализации](symbols-0997.md#sym-996002)

<a id="sym-996165"></a>

## FAIGraphEditor::FixupPastedNodes

Source/Editor/AIGraph/Public/AIGraphEditor.h, строка 50 · prototype

```
UE_API void FAIGraphEditor::FixupPastedNodes(const TSet<UEdGraphNode * > & NewPastedGraphNodes,const TMap<FGuid,FGuid> & NewToOldNodeMapping)
```

[Разбор связанной реализации](symbols-0996.md#sym-995996)

<a id="sym-996166"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/AIGraph/Public/AIGraphModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAIGraph,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-996167"></a>

## FAIGraphModule::StartupModule

Source/Editor/AIGraph/Public/AIGraphModule.h, строка 15 · prototype

```
void FAIGraphModule::StartupModule()
```

[Разбор связанной реализации](symbols-0997.md#sym-996005)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-996168"></a>

## FAIGraphModule::ShutdownModule

Source/Editor/AIGraph/Public/AIGraphModule.h, строка 16 · prototype

```
void FAIGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0997.md#sym-996006)

<a id="sym-996169"></a>

## UK2Node_AIMoveTo::GetTooltipText

Source/Editor/AIGraph/Public/K2Node_AIMoveTo.h, строка 24 · prototype

```
UE_API FText UK2Node_AIMoveTo::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996100)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-996170"></a>

## UK2Node_AIMoveTo::GetNodeTitle

Source/Editor/AIGraph/Public/K2Node_AIMoveTo.h, строка 25 · prototype

```
UE_API FText UK2Node_AIMoveTo::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996101)

<a id="sym-996171"></a>

## UK2Node_AIMoveTo::GetMenuCategory

Source/Editor/AIGraph/Public/K2Node_AIMoveTo.h, строка 29 · prototype

```
UE_API FText UK2Node_AIMoveTo::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996099)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-996172"></a>

## SGraphEditorActionMenuAI::SLATE_BEGIN_ARGS

Source/Editor/AIGraph/Public/SGraphEditorActionMenuAI.h, строка 31 · function

```
SGraphEditorActionMenuAI::SLATE_BEGIN_ARGS(SGraphEditorActionMenuAI)
```

AST · строки 31–37

```
32 Инициализирует — : _GraphObj( static_cast<UEdGraph*>(NULL) ) ,_GraphNode(NULL) , _NewNodePosition( FVector2D::ZeroVector ) , _AutoExpandActionMenu( false ) , _SubNodeFlags(0)
37 Пустое тело функции.
```

<a id="sym-996173"></a>

## SGraphEditorActionMenuAI::SLATE_ARGUMENT

Source/Editor/AIGraph/Public/SGraphEditorActionMenuAI.h, строка 39 · prototype

```
SGraphEditorActionMenuAI::SLATE_ARGUMENT(UEdGraph *,GraphObj)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-996174"></a>

## SGraphEditorActionMenuAI::~SGraphEditorActionMenuAI

Source/Editor/AIGraph/Public/SGraphEditorActionMenuAI.h, строка 50 · prototype

```
UE_API SGraphEditorActionMenuAI::~SGraphEditorActionMenuAI()
```

[Разбор связанной реализации](symbols-0997.md#sym-996102)

<a id="sym-996175"></a>

## SGraphEditorActionMenuAI::GetFilterTextBox

Source/Editor/AIGraph/Public/SGraphEditorActionMenuAI.h, строка 52 · prototype

```
UE_API TSharedRef<SEditableTextBox> SGraphEditorActionMenuAI::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0997.md#sym-996105)

<a id="sym-996176"></a>

## SGraphEditorActionMenuAI::OnActionSelected

Source/Editor/AIGraph/Public/SGraphEditorActionMenuAI.h, строка 65 · prototype

```
UE_API void SGraphEditorActionMenuAI::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0997.md#sym-996106)

<a id="sym-996177"></a>

## SGraphEditorActionMenuAI::CollectAllActions

Source/Editor/AIGraph/Public/SGraphEditorActionMenuAI.h, строка 68 · prototype

```
UE_API void SGraphEditorActionMenuAI::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0997.md#sym-996104)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-996178"></a>

## FDragAIGraphNode::DRAG_DROP_OPERATOR_TYPE

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 25 · prototype

```
FDragAIGraphNode::DRAG_DROP_OPERATOR_TYPE(FDragAIGraphNode,FDragNode)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-996179"></a>

## FDragAIGraphNode::New

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 28 · prototype

```
TSharedRef<FDragAIGraphNode> FDragAIGraphNode::New(const TSharedRef<SGraphPanel> & InGraphPanel,const TArray<TSharedRef<SGraphNode>> & InDraggedNodes)
```

[Разбор связанной реализации](symbols-0997.md#sym-996108)

<a id="sym-996180"></a>

## FDragAIGraphNode::GetDropTargetNode

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 30 · prototype

```
UAIGraphNode * FDragAIGraphNode::GetDropTargetNode() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996109)

<a id="sym-996181"></a>

## SGraphNodeAI::SLATE_BEGIN_ARGS

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 41 · function

```
SGraphNodeAI::SLATE_BEGIN_ARGS(SGraphNodeAI)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-996182"></a>

## SGraphNodeAI::SLATE_END_ARGS

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 42 · prototype

```
SGraphNodeAI::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-996183"></a>

## SGraphNodeAI::GetComplexTooltip

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 47 · prototype

```
UE_API TSharedPtr<SToolTip> SGraphNodeAI::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-0997.md#sym-996129)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-996184"></a>

## SGraphNodeAI::OnDragEnter

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 48 · prototype

```
UE_API void SGraphNodeAI::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996125)

<a id="sym-996185"></a>

## SGraphNodeAI::OnDragOver

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 49 · prototype

```
UE_API FReply SGraphNodeAI::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996126)

<a id="sym-996186"></a>

## SGraphNodeAI::OnDrop

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 50 · prototype

```
UE_API FReply SGraphNodeAI::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996128)

<a id="sym-996187"></a>

## SGraphNodeAI::OnDragLeave

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 51 · prototype

```
UE_API void SGraphNodeAI::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996127)

<a id="sym-996188"></a>

## SGraphNodeAI::OnMouseMove

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 52 · prototype

```
UE_API FReply SGraphNodeAI::OnMouseMove(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996120)

<a id="sym-996189"></a>

## SGraphNodeAI::SetOwner

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 53 · prototype

```
UE_API void SGraphNodeAI::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

[Разбор связанной реализации](symbols-0997.md#sym-996132)

<a id="sym-996190"></a>

## SGraphNodeAI::AddPin

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 54 · prototype

```
UE_API void SGraphNodeAI::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0997.md#sym-996119)

<a id="sym-996191"></a>

## SGraphNodeAI::OnMouseDown

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 58 · prototype

```
UE_API FReply SGraphNodeAI::OnMouseDown(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996121)

Комментарий исходника

```
handle mouse down on the node
```

<a id="sym-996192"></a>

## SGraphNodeAI::AddSubNode

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 61 · prototype

```
UE_API void SGraphNodeAI::AddSubNode(TSharedPtr<SGraphNode> SubNodeWidget)
```

[Разбор связанной реализации](symbols-0997.md#sym-996115)

Комментарий исходника

```
adds subnode widget inside current node
```

<a id="sym-996193"></a>

## SGraphNodeAI::GetSubNodeUnderCursor

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 64 · prototype

```
UE_API TSharedPtr<SGraphNode> SGraphNodeAI::GetSubNodeUnderCursor(const FGeometry & WidgetGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996122)

Комментарий исходника

```
gets decorator or service node if one is found under mouse cursor
```

<a id="sym-996194"></a>

## SGraphNodeAI::GetDragOverMarkerVisibility

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 67 · prototype

```
UE_API EVisibility SGraphNodeAI::GetDragOverMarkerVisibility() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996124)

Комментарий исходника

```
gets drag over marker visibility
```

<a id="sym-996195"></a>

## SGraphNodeAI::SetDragMarker

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 70 · prototype

```
UE_API void SGraphNodeAI::SetDragMarker(bool bEnabled)
```

[Разбор связанной реализации](symbols-0997.md#sym-996123)

Комментарий исходника

```
sets drag marker visible or collapsed on this node
```

<a id="sym-996196"></a>

## SGraphNodeAI::GetTitle

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 77 · prototype

```
UE_API FText SGraphNodeAI::GetTitle() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996116)

<a id="sym-996197"></a>

## SGraphNodeAI::GetDescription

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 78 · prototype

```
UE_API FText SGraphNodeAI::GetDescription() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996117)

<a id="sym-996198"></a>

## SGraphNodeAI::GetDescriptionVisibility

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 79 · prototype

```
UE_API EVisibility SGraphNodeAI::GetDescriptionVisibility() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996118)

<a id="sym-996199"></a>

## SGraphNodeAI::GetPreviewCornerText

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 81 · prototype

```
UE_API FText SGraphNodeAI::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996130)

<a id="sym-996200"></a>

## SGraphNodeAI::GetNameIcon

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 82 · prototype

```
UE_API const FSlateBrush * SGraphNodeAI::GetNameIcon() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996131)

<a id="sym-996201"></a>

## SGraphPinAI::SLATE_BEGIN_ARGS

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 88 · function

```
SGraphPinAI::SLATE_BEGIN_ARGS(SGraphPinAI)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-996202"></a>

## SGraphPinAI::SLATE_END_ARGS

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 89 · prototype

```
SGraphPinAI::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-996203"></a>

## SGraphPinAI::GetPinColor

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 94 · prototype

```
UE_API FSlateColor SGraphPinAI::GetPinColor() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996113)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-996204"></a>

## SGraphPinAI::GetDefaultValueWidget

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 95 · prototype

```
UE_API TSharedRef<SWidget> SGraphPinAI::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0997.md#sym-996111)

<a id="sym-996205"></a>

## SGraphPinAI::GetPinBorder

Source/Editor/AIGraph/Public/SGraphNodeAI.h, строка 98 · prototype

```
UE_API const FSlateBrush * SGraphPinAI::GetPinBorder() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996112)

<a id="sym-996206"></a>

## operator !=

Source/Editor/ActionableMessage/Private/ActionableMessageSubsystem.cpp, строка 7 · function

```
bool operator !=(const FActionableMessage & LHS,const FActionableMessage & RHS)
```

AST · строки 7–11

```
9 Возвращает !LHS.Message.EqualTo(RHS.Message) || !LHS.ActionMessage.EqualTo(RHS.ActionMessage) || !LHS.Tooltip.EqualTo(RHS.Tooltip) || (!FMemory::Memcmp(&LHS.ActionCallback, &RHS.ActionCallback, sizeof (LHS.ActionCallback)))
```

<a id="sym-996207"></a>

## UActionableMessageSubsystem::SetActionableMessage

Source/Editor/ActionableMessage/Private/ActionableMessageSubsystem.cpp, строка 13 · function

```
void UActionableMessageSubsystem::SetActionableMessage(FName InProvider,const FActionableMessage & InActionableMessage)
```

AST · строки 13–28

```
15 Объявляет — const TSharedPtr<FActionableMessage>* ValuePtr = ProviderActionableMessageMap.Find(InProvider);
17 Если (ValuePtr == nullptr)
19   Вызывает ProviderActionableMessageMap.Emplace(InProvider, MakeShared<FActionableMessage>(InActionableMessage))
20   Операция — ++StateID
22 Иначе
22   Если (**ValuePtr != InActionableMessage)
24     Записывает в **ValuePtr значение InActionableMessage
25     Операция — ++StateID
```

<a id="sym-996208"></a>

## UActionableMessageSubsystem::ClearActionableMessage

Source/Editor/ActionableMessage/Private/ActionableMessageSubsystem.cpp, строка 30 · function

```
void UActionableMessageSubsystem::ClearActionableMessage(FName InProvider)
```

AST · строки 30–36

```
32 Если (ProviderActionableMessageMap.Remove(InProvider) > 0)
34   Операция — ++StateID
```

<a id="sym-996209"></a>

## SActionableMessageEntry::Construct

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 25 · function

```
void SActionableMessageEntry::Construct(const FArguments & InArgs)
```

AST · строки 25–103

```
27 Записывает в ActionableMessage значение InArgs._ActionableMessage
29 Операция — ChildSlot [ SNew(SHorizontalBox) .ToolTipText_Lambda([this]() { return ActionableMessage.IsValid() ? ActionableMessage->Tooltip : FText::GetEmpty(); }) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ActionableMessage.Warning")) .DesiredSizeOverride(FVector2D(16, 16)) ] + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1) [ SNew(STextBlock) .Text_Lambda([this]() { return ActionableMessage.IsValid() ? ActionableMessage->Message : FText::GetEmpty(); }) .ColorAndOpacity(FStyleColors::Foreground) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .Visibility_Lambda([this]() { if (!ActionableMessage.IsValid() || ActionableMessage->ActionMessage.IsEmpty()) { return EVisibility::Collapsed; } return EVisibility::Visible; }) .ButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .ContentPadding(FMargin(-4.f, 2.f)) .OnClicked_Lambda([this]() { if (ActionableMessage.IsValid() && (ActionableMessage->ActionCallback != nullptr)) { ActionableMessage->ActionCallback(); } return FReply::Handled(); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ActionableMessage.Update")) .DesiredSizeOverride(FVector2D(12, 12)) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(STextBlock) .Text_Lambda([this]() { return ActionableMessage.IsValid() ? ActionableMessage->ActionMessage : FText::GetEmpty(); }) .ColorAndOpacity(FStyleColors::White) ] ] ] ]
```

<a id="sym-996210"></a>

## SActionableMessageEntry::Construct::__anonebb94d2a0102

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 32 · function

```
SActionableMessageEntry::Construct::__anonebb94d2a0102()
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — [this]
32 Возвращает ActionableMessage.IsValid() ? ActionableMessage->Tooltip : FText::GetEmpty()
```

<a id="sym-996211"></a>

## SActionableMessageEntry::Construct::__anonebb94d2a0202

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 50 · function

```
SActionableMessageEntry::Construct::__anonebb94d2a0202()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Возвращает ActionableMessage.IsValid() ? ActionableMessage->Message : FText::GetEmpty()
```

<a id="sym-996212"></a>

## SActionableMessageEntry::Construct::__anonebb94d2a0302

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 60 · function

```
SActionableMessageEntry::Construct::__anonebb94d2a0302()
```

Лямбда AST · строки 60–67

```
59 Захват лямбды — [this]
61 Если (!ActionableMessage.IsValid() || ActionableMessage->ActionMessage.IsEmpty())
63   Возвращает EVisibility::Collapsed
66 Возвращает EVisibility::Visible
```

<a id="sym-996213"></a>

## SActionableMessageEntry::Construct::__anonebb94d2a0402

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 71 · function

```
SActionableMessageEntry::Construct::__anonebb94d2a0402()
```

Лямбда AST · строки 71–78

```
70 Захват лямбды — [this]
72 Если (ActionableMessage.IsValid() && (ActionableMessage->ActionCallback != nullptr))
74   Вызывает ActionableMessage->ActionCallback()
77 Возвращает FReply::Handled()
```

<a id="sym-996214"></a>

## SActionableMessageEntry::Construct::__anonebb94d2a0502

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 97 · function

```
SActionableMessageEntry::Construct::__anonebb94d2a0502()
```

Лямбда AST · строки 97–97

```
97 Захват лямбды — [this]
97 Возвращает ActionableMessage.IsValid() ? ActionableMessage->ActionMessage : FText::GetEmpty()
```

<a id="sym-996215"></a>

## SActionableMessageEntry::SetActionableMessage

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 105 · function

```
void SActionableMessageEntry::SetActionableMessage(TSharedPtr<FActionableMessage> InActionableMessage)
```

Выполняет присваивание ActionableMessage из InActionableMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в ActionableMessage значение InActionableMessage
```

<a id="sym-996216"></a>

## SActionableMessageViewportWidget::Construct

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 110 · function

```
void SActionableMessageViewportWidget::Construct(const FArguments & InArgs)
```

AST · строки 110–233

```
112 Объявляет — constexpr float IconSize = 16.f;
113 Объявляет — constexpr float DefaultPadding = 4.f;
115 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SButton) .ButtonStyle(&FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .IsEnabled(true) .ToolTipText_Lambda([this]() { if (!IsExpanded()) { return LOCTEXT("ActionableMessages.CollapsedWarning", "Your project has warnings that need to be resolved. Click for details."); } return FText(); }) .OnClicked_Lambda([this]() { bExpanded = !bExpanded; return FReply::Handled(); }) .ContentPadding(FMargin(DefaultPadding)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.f, 0.f, DefaultPadding, 0.f)) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("ActionableMessage.Warning")) .DesiredSizeOverride(FVector2D(IconSize, IconSize)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SAssignNew(TextBlock, STextBlock) .Text_Lambda([this]() { if (IsExpanded()) { if (ActionableMessages.Num() == 1) { return LOCTEXT("ActionableMessages.Warning", "Warning"); } return FText::Format(LOCTEXT("ActionableMessages.Number", "{0} Warnings"), ActionableMessages.Num()); } return FText::FromString(FString::FromInt(ActionableMessages.Num())); }) .ColorAndOpacity(FStyleColors::Foreground) .Font_Lambda([this] () { if (IsExpanded()) { return FAppStyle::GetFontStyle(TEXT("BoldFont")); } return FAppStyle::GetFontStyle(TEXT("NormalFont")); }) ] + SHorizontalBox::Slot() .FillWidth(1) [ SNew(SSpacer) .Size_Lambda([this]() { FVector2d Size(0.f, 0.f); if (IsExpanded() && ActionableMessageList.IsValid() && TextBlock.IsValid()) { Size.X = ActionableMessageList->GetDesiredSize().X - TextBlock->GetDesiredSize().X - IconSize - 4.f * DefaultPadding - 2.f; } return Size; }) ] + SHorizontalBox::Slot() .Padding(FMargin(DefaultPadding, 0.f, 0.f, 0.f)) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SImage) .Image_Lambda([this]() { return IsExpanded() ? FAppStyle::GetBrush("ContentBrowser.SortDown") : FAppStyle::GetBrush("Symbols.LeftArrow"); }) .Visibility_Lambda([this]() { return ActionableMessages.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] + SVerticalBox::Slot() .Padding(0.f, 0.f, 0.f, DefaultPadding) .AutoHeight() [ SNew(SSeparator) .Thickness(1.f) .Visibility_Lambda([this]() {return IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed;}) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ActionableMessageList, SListView<TSharedPtr<FActionableMessage>>) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("ActionableMessage.ListView")) .ListItemsSource(&ActionableMessages) .OnGenerateRow(this, &SActionableMessageViewportWidget::OnGenerateRow) .Visibility_Lambda([this]() { return IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ]
```

<a id="sym-996217"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0602

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 126 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0602()
```

Лямбда AST · строки 126–133

```
125 Захват лямбды — [this]
127 Если (!IsExpanded())
129   Возвращает LOCTEXT("ActionableMessages.CollapsedWarning", "Your project has warnings that need to be resolved. Click for details.")
132 Возвращает FText()
```

<a id="sym-996218"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0702

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 135 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0702()
```

Лямбда AST · строки 135–138

```
134 Захват лямбды — [this]
136 Записывает в bExpanded значение !bExpanded
137 Возвращает FReply::Handled()
```

<a id="sym-996219"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0802

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 159 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0802()
```

Лямбда AST · строки 159–171

```
158 Захват лямбды — [this]
160 Если (IsExpanded())
162   Если (ActionableMessages.Num() == 1)
164     Возвращает LOCTEXT("ActionableMessages.Warning", "Warning")
167   Возвращает FText::Format(LOCTEXT("ActionableMessages.Number", "{0} Warnings"), ActionableMessages.Num())
170 Возвращает FText::FromString(FString::FromInt(ActionableMessages.Num()))
```

<a id="sym-996220"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0902

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 174 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0902()
```

Лямбда AST · строки 174–181

```
173 Захват лямбды — [this]
175 Если (IsExpanded())
177   Возвращает FAppStyle::GetFontStyle(TEXT("BoldFont"))
180 Возвращает FAppStyle::GetFontStyle(TEXT("NormalFont"))
```

<a id="sym-996221"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0a02

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 188 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0a02()
```

Лямбда AST · строки 188–197

```
187 Захват лямбды — [this]
189 Объявляет — FVector2d Size(0.f, 0.f);
191 Если (IsExpanded() && ActionableMessageList.IsValid() && TextBlock.IsValid())
193   Записывает в Size.X значение ActionableMessageList->GetDesiredSize().X - TextBlock->GetDesiredSize().X - IconSize - 4.f * DefaultPadding - 2.f
196 Возвращает Size
```

<a id="sym-996222"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0b02

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 206 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0b02()
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [this]
206 Возвращает IsExpanded() ? FAppStyle::GetBrush("ContentBrowser.SortDown") : FAppStyle::GetBrush("Symbols.LeftArrow")
```

<a id="sym-996223"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0c02

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 207 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0c02()
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [this]
207 Возвращает ActionableMessages.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-996224"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0d02

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 218 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0d02()
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [this]
218 Возвращает IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-996225"></a>

## SActionableMessageViewportWidget::Construct::__anonebb94d2a0e02

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 228 · function

```
SActionableMessageViewportWidget::Construct::__anonebb94d2a0e02()
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [this]
229 Возвращает IsExpanded() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-996226"></a>

## SActionableMessageViewportWidget::GetVisibility

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 235 · function

```
EVisibility SActionableMessageViewportWidget::GetVisibility()
```

AST · строки 235–285

```
237 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
239   Объявляет — const UActionableMessageSubsystem* ActionableMessageSubsystem = World->GetSubsystem<UActionableMessageSubsystem>();
241   Если (ActionableMessageSubsystem == nullptr)
243     Возвращает EVisibility::Collapsed
246   Объявляет — TWeakObjectPtr<const UObject> DataSourceID(ActionableMessageSubsystem);
247   Объявляет — const uint32 SubsystemStateID = ActionableMessageSubsystem->GetStateID();
249   Если (CachedStateID == SubsystemStateID && CachedDataSourceID == DataSourceID)
251     Возвращает ActionableMessages.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
254   Объявляет — const TMap<FName, TSharedPtr<FActionableMessage>>& ActionableMessageSource = ActionableMessageSubsystem->GetActionableMessages();
256   Вызывает ActionableMessages.Empty()
257   Записывает в bForceExpand значение false
259   Вызывает Algo::Transform(ActionableMessageSource, ActionableMessages, [](const TPair<FName, TSharedPtr<FActionableMessage>>& ActionableMessagePair) { return ActionableMessagePair.Value; })
264   Перебор — for (TSharedPtr<FActionableMessage> ActionableMessage : ActionableMessages)
266     Если (ActionableMessage->bForceExpand)
268       Записывает в bForceExpand значение true
269       Выходит из ближайшего цикла или switch — break;
273   Записывает в CachedStateID значение SubsystemStateID
274   Записывает в CachedDataSourceID значение DataSourceID
276   Если (ActionableMessageList.IsValid())
278     Вызывает ActionableMessageList->RebuildList()
281   Возвращает ActionableMessages.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
284 Возвращает EVisibility::Collapsed
```

<a id="sym-996227"></a>

## SActionableMessageViewportWidget::GetVisibility::__anonebb94d2a0f02

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 260 · function

```
SActionableMessageViewportWidget::GetVisibility::__anonebb94d2a0f02(const TPair<FName, TSharedPtr<FActionableMessage>>& ActionableMessagePair)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — []
261 Возвращает ActionableMessagePair.Value
```

<a id="sym-996228"></a>

## SActionableMessageViewportWidget::OnGenerateRow

Source/Editor/ActionableMessage/Private/SActionableMessageViewportWidget.cpp, строка 287 · function

```
TSharedRef<ITableRow> SActionableMessageViewportWidget::OnGenerateRow(TSharedPtr<FActionableMessage> InActionableMessage,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 287–298

```
289 Вызывает check(InActionableMessage.IsValid())
291 Возвращает SNew(STableRow<TSharedPtr<FActionableMessage>>, OwnerTable) .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ActionableMessage.ListViewRow")) .Padding(FMargin(4.f, 0.f, 4.f, 4.f)) [ SNew(SActionableMessageEntry) .ActionableMessage(InActionableMessage) ]
```

<a id="sym-996229"></a>

## operator !=

Source/Editor/ActionableMessage/Public/ActionableMessageSubsystem.h, строка 40 · prototype

```
bool operator !=(const FActionableMessage & LHS,const FActionableMessage & RHS)
```

[Разбор связанной реализации](symbols-0997.md#sym-996206)

<a id="sym-996230"></a>

## UActionableMessageSubsystem::GetActionableMessages

Source/Editor/ActionableMessage/Public/ActionableMessageSubsystem.h, строка 55 · function

```
const TMap<FName,TSharedPtr<FActionableMessage>> & UActionableMessageSubsystem::GetActionableMessages() const
```

Границы Ctags · строки 55–55

```
55 Возвращает ProviderActionableMessageMap
```

<a id="sym-996231"></a>

## UActionableMessageSubsystem::SetActionableMessage

Source/Editor/ActionableMessage/Public/ActionableMessageSubsystem.h, строка 62 · prototype

```
UE_API void UActionableMessageSubsystem::SetActionableMessage(FName InProvider,const FActionableMessage & InActionableMessage)
```

[Разбор связанной реализации](symbols-0997.md#sym-996207)

Комментарий исходника

```
Pushes a unique actionable message.  
@param InProvider The name of the entry.
@param InActionableMessage The content of the actionable message.
```

<a id="sym-996232"></a>

## UActionableMessageSubsystem::ClearActionableMessage

Source/Editor/ActionableMessage/Public/ActionableMessageSubsystem.h, строка 68 · prototype

```
UE_API void UActionableMessageSubsystem::ClearActionableMessage(FName InProvider)
```

[Разбор связанной реализации](symbols-0997.md#sym-996208)

Комментарий исходника

```
Removes an entry from the current actionable messages. 
@param InProvider The name of the entry to remove.
```

<a id="sym-996233"></a>

## UActionableMessageSubsystem::GetStateID

Source/Editor/ActionableMessage/Public/ActionableMessageSubsystem.h, строка 74 · function

```
uint32 UActionableMessageSubsystem::GetStateID() const
```

AST · строки 74–74

```
74 Возвращает StateID
```

<a id="sym-996234"></a>

## SActionableMessageEntry::SLATE_BEGIN_ARGS

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 17 · function

```
SActionableMessageEntry::SLATE_BEGIN_ARGS(SActionableMessageEntry)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-996235"></a>

## SActionableMessageEntry::SLATE_ARGUMENT

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 18 · prototype

```
SActionableMessageEntry::SLATE_ARGUMENT(TSharedPtr<FActionableMessage>,ActionableMessage)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-996236"></a>

## SActionableMessageEntry::SetActionableMessage

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 22 · prototype

```
UE_API void SActionableMessageEntry::SetActionableMessage(TSharedPtr<FActionableMessage> InActionableMessage)
```

[Разбор связанной реализации](symbols-0997.md#sym-996215)

<a id="sym-996237"></a>

## SActionableMessageViewportWidget::SLATE_BEGIN_ARGS

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 32 · function

```
SActionableMessageViewportWidget::SLATE_BEGIN_ARGS(SActionableMessageViewportWidget)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-996238"></a>

## SActionableMessageViewportWidget::SLATE_END_ARGS

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 33 · prototype

```
SActionableMessageViewportWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-996239"></a>

## SActionableMessageViewportWidget::GetVisibility

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 36 · prototype

```
UE_API EVisibility SActionableMessageViewportWidget::GetVisibility()
```

[Разбор связанной реализации](symbols-0997.md#sym-996226)

<a id="sym-996240"></a>

## SActionableMessageViewportWidget::OnGenerateRow

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 38 · prototype

```
UE_API TSharedRef<ITableRow> SActionableMessageViewportWidget::OnGenerateRow(TSharedPtr<FActionableMessage> InActionableMessage,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0997.md#sym-996228)

<a id="sym-996241"></a>

## SActionableMessageViewportWidget::IsExpanded

Source/Editor/ActionableMessage/Public/SActionableMessageViewportWidget.h, строка 41 · function

```
bool SActionableMessageViewportWidget::IsExpanded() const
```

AST · строки 41–41

```
41 Возвращает bExpanded || bForceExpand
```

<a id="sym-996242"></a>

## IMPLEMENT_MODULE

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FActorPickerModeModule,ActorPickerMode)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-996243"></a>

## FActorPickerModeModule::StartupModule

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 14 · function

```
void FActorPickerModeModule::StartupModule()
```

AST · строки 14–24

```
17 Вызывает FModuleManager::Get().LoadModuleChecked("LevelEditor")
18 Вызывает FEditorModeRegistry::Get().RegisterMode<FEdModeActorPicker>(FBuiltinEditorModes::EM_ActorPicker)
20 Если (FSlateApplication::IsInitialized())
22   Записывает в OnApplicationDeactivatedHandle значение FSlateApplication::Get().OnApplicationActivationStateChanged().Add(TDelegate<void(const bool)>::CreateRaw(this, &FActorPickerModeModule::OnApplicationDeactivated))
```

<a id="sym-996244"></a>

## FActorPickerModeModule::ShutdownModule

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 26 · function

```
void FActorPickerModeModule::ShutdownModule()
```

AST · строки 26–35

```
28 Если (FSlateApplication::IsInitialized())
30   Вызывает FSlateApplication::Get().OnApplicationActivationStateChanged().Remove(OnApplicationDeactivatedHandle)
31   Вызывает OnApplicationDeactivatedHandle.Reset()
34 Вызывает FEditorModeRegistry::Get().UnregisterMode(FBuiltinEditorModes::EM_ActorPicker)
```

<a id="sym-996245"></a>

## FActorPickerModeModule::BeginActorPickingMode

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 37 · function

```
void FActorPickerModeModule::BeginActorPickingMode(FOnGetAllowedClasses InOnGetAllowedClasses,FOnShouldFilterActor InOnShouldFilterActor,FOnActorSelected InOnActorSelected) const
```

AST · строки 37–53

```
39 Если (FEditorModeTools* ModeTools = GetLevelEditorModeManager())
42   Вызывает ModeTools->ActivateMode(FBuiltinEditorModes::EM_ActorPicker)
45   Объявляет — FEdModeActorPicker* Mode = ModeTools->GetActiveModeTyped<FEdModeActorPicker>(FBuiltinEditorModes::EM_ActorPicker);
46   Если (ensure(Mode))
48     Записывает в Mode->OnActorSelected значение InOnActorSelected
49     Записывает в Mode->OnGetAllowedClasses значение InOnGetAllowedClasses
50     Записывает в Mode->OnShouldFilterActor значение InOnShouldFilterActor
```

<a id="sym-996246"></a>

## FActorPickerModeModule::OnApplicationDeactivated

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 55 · function

```
void FActorPickerModeModule::OnApplicationDeactivated(const bool IsActive) const
```

AST · строки 55–61

```
57 Если (!IsActive)
59   Вызывает EndActorPickingMode()
```

<a id="sym-996247"></a>

## FActorPickerModeModule::EndActorPickingMode

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 63 · function

```
void FActorPickerModeModule::EndActorPickingMode() const
```

AST · строки 63–69

```
65 Если (FEditorModeTools* ModeTools = GetLevelEditorModeManager())
67   Вызывает ModeTools->DeactivateMode(FBuiltinEditorModes::EM_ActorPicker)
```

<a id="sym-996248"></a>

## FActorPickerModeModule::IsInActorPickingMode

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 71 · function

```
bool FActorPickerModeModule::IsInActorPickingMode() const
```

AST · строки 71–78

```
73 Если (FEditorModeTools* ModeTools = GetLevelEditorModeManager())
75   Возвращает ModeTools->IsModeActive(FBuiltinEditorModes::EM_ActorPicker)
77 Возвращает false
```

<a id="sym-996249"></a>

## FActorPickerModeModule::GetLevelEditorModeManager

Source/Editor/ActorPickerMode/Private/ActorPickerMode.cpp, строка 80 · function

```
FEditorModeTools * FActorPickerModeModule::GetLevelEditorModeManager()
```

AST · строки 80–90

```
82 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
83 Объявляет — TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor();
84 Если (FirstLevelEditor.IsValid())
86   Возвращает &FirstLevelEditor->GetEditorModeManager()
89 Возвращает nullptr
```

<a id="sym-996250"></a>

## UActorPickerViewportInteraction::UActorPickerViewportInteraction

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 9 · function

```
UActorPickerViewportInteraction::UActorPickerViewportInteraction()
```

AST · строки 9–13

```
11 Записывает в InteractionName значение TEXT("Actor Picker Interaction")
12 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-996251"></a>

## UActorPickerViewportInteraction::BuildBehaviors

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 15 · function

```
void UActorPickerViewportInteraction::BuildBehaviors()
```

AST · строки 15–35

```
17 Вызывает Super::BuildBehaviors()
19 Объявляет — using namespace UE::Editor::ViewportInteractions;
21 Если (UViewportClickBehavior* ClickBehavior = ClickBehaviorWeak.Get())
23   Вызывает ClickBehavior->SetBindings({ EKeys::LeftMouseButton })
28   Вызывает ClickBehavior->SetDefaultPriority(FInputCapturePriority(CLICK_PRIORITY).MakeHigher(VIEWPORT_INTERACTION_PARTIAL_STEP))
31 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
32 Вызывает HoverBehavior->Initialize(this)
33 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority::DEFAULT_TOOL_PRIORITY)
34 Вызывает RegisterInputBehavior(HoverBehavior)
```

<a id="sym-996252"></a>

## UActorPickerViewportInteraction::OnClickDown

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 37 · function

```
void UActorPickerViewportInteraction::OnClickDown(const FInputDeviceRay & InClickPos)
```

AST · строки 37–43

```
39 Если (!OnUpdateHover(InClickPos))
41   Вызывает SetMouseCursorOverride(EMouseCursor::Default)
```

<a id="sym-996253"></a>

## UActorPickerViewportInteraction::BeginHoverSequenceHitTest

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 45 · function

```
FInputRayHit UActorPickerViewportInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 45–52

```
47 Если (GetHitProxy(PressPos))
49   Возвращает FInputRayHit(0.0)
51 Возвращает FInputRayHit()
```

<a id="sym-996254"></a>

## UActorPickerViewportInteraction::OnBeginHover

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 54 · function

```
void UActorPickerViewportInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnUpdateHover с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает OnUpdateHover(DevicePos)
```

<a id="sym-996255"></a>

## UActorPickerViewportInteraction::OnUpdateHover

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 59 · function

```
bool UActorPickerViewportInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 59–68

```
61 Если (const TSharedPtr<FEdModeActorPicker> Mode = WeakMode.Pin())
63   Вызывает Mode->UpdateHoveredActor(GetHitProxy(DevicePos))
64   Вызывает SetMouseCursorOverride(Mode->PickState == EPickState::OverActor ? EMouseCursor::EyeDropper : EMouseCursor::SlashedCircle)
65   Возвращает true
67 Возвращает false
```

<a id="sym-996256"></a>

## UActorPickerViewportInteraction::OnEndHover

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 70 · function

```
void UActorPickerViewportInteraction::OnEndHover()
```

Передаёт управление ClearMouseCursorOverride без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает ClearMouseCursorOverride()
```

<a id="sym-996257"></a>

## UActorPickerViewportInteraction::SetMode

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 75 · function

```
void UActorPickerViewportInteraction::SetMode(const TSharedPtr<FEdModeActorPicker> & InMode)
```

Выполняет присваивание WeakMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в WeakMode значение InMode
```

<a id="sym-996258"></a>

## UActorPickerViewportInteraction::ProcessClick_Internal

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.cpp, строка 80 · function

```
void UActorPickerViewportInteraction::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

AST · строки 80–87

```
82 Если (const TSharedPtr<FEdModeActorPicker> Mode = WeakMode.Pin())
84   Вызывает ClearMouseCursorOverride()
85   Вызывает Mode->OnTrySelectActor(InHitProxy)
```

<a id="sym-996259"></a>

## UActorPickerViewportInteraction::UActorPickerViewportInteraction

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 17 · prototype

```
UActorPickerViewportInteraction::UActorPickerViewportInteraction()
```

[Разбор связанной реализации](symbols-0997.md#sym-996250)

<a id="sym-996260"></a>

## UActorPickerViewportInteraction::OnClickDown

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 19 · prototype

```
void UActorPickerViewportInteraction::OnClickDown(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-0997.md#sym-996252)

<a id="sym-996261"></a>

## UActorPickerViewportInteraction::BeginHoverSequenceHitTest

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 21 · prototype

```
FInputRayHit UActorPickerViewportInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0997.md#sym-996253)

<a id="sym-996262"></a>

## UActorPickerViewportInteraction::OnBeginHover

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 22 · prototype

```
void UActorPickerViewportInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0997.md#sym-996254)

<a id="sym-996263"></a>

## UActorPickerViewportInteraction::OnUpdateHover

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 23 · prototype

```
bool UActorPickerViewportInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0997.md#sym-996255)

<a id="sym-996264"></a>

## UActorPickerViewportInteraction::OnEndHover

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 24 · prototype

```
void UActorPickerViewportInteraction::OnEndHover()
```

[Разбор связанной реализации](symbols-0997.md#sym-996256)

<a id="sym-996265"></a>

## UActorPickerViewportInteraction::SetMode

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 26 · prototype

```
void UActorPickerViewportInteraction::SetMode(const TSharedPtr<FEdModeActorPicker> & InMode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996257)

<a id="sym-996266"></a>

## UActorPickerViewportInteraction::BuildBehaviors

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 29 · prototype

```
void UActorPickerViewportInteraction::BuildBehaviors()
```

[Разбор связанной реализации](symbols-0997.md#sym-996251)

<a id="sym-996267"></a>

## UActorPickerViewportInteraction::ProcessClick_Internal

Source/Editor/ActorPickerMode/Private/ActorPickerViewportInteraction.h, строка 30 · prototype

```
void UActorPickerViewportInteraction::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

[Разбор связанной реализации](symbols-0997.md#sym-996258)

<a id="sym-996268"></a>

## FEdModeActorPicker::FEdModeActorPicker

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 17 · function

```
FEdModeActorPicker::FEdModeActorPicker()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-996269"></a>

## FEdModeActorPicker::Enter

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 21 · function

```
void FEdModeActorPicker::Enter()
```

AST · строки 21–34

```
23 Вызывает FEdMode::Enter()
24 Записывает в PickState значение EPickState::NotOverViewport
25 Вызывает HoveredActor.Reset()
26 Записывает в CursorDecoratorWindow значение SWindow::MakeCursorDecorator()
27 Вызывает FSlateApplication::Get().AddWindow(CursorDecoratorWindow.ToSharedRef(), true)
28 Вызывает CursorDecoratorWindow->SetContent( SNew(SToolTip) .Text(this, &FEdModeActorPicker::GetCursorDecoratorText) )
33 Вызывает GetModeManager()->GetInteractiveToolsContext()->OnBuildViewportInteractions().AddSP(this, &FEdModeActorPicker::OnBuildViewportInteractions)
```

<a id="sym-996270"></a>

## FEdModeActorPicker::Tick

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 36 · function

```
void FEdModeActorPicker::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 36–44

```
38 Если (CursorDecoratorWindow.IsValid())
40   Вызывает CursorDecoratorWindow->MoveWindowTo(FSlateApplication::Get().GetCursorPos() + FSlateApplication::Get().GetCursorSize())
43 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
```

<a id="sym-996271"></a>

## FEdModeActorPicker::MouseEnter

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 46 · function

```
bool FEdModeActorPicker::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 46–52

```
48 Записывает в PickState значение EPickState::OverViewport
49 Вызывает HoveredActor.Reset()
50 Вызывает UpdateWidgetVisibility(WidgetVisibilityState::StoreAndHide, ViewportClient)
51 Возвращает FEdMode::MouseEnter(ViewportClient, Viewport, x, y)
```

<a id="sym-996272"></a>

## FEdModeActorPicker::MouseLeave

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 54 · function

```
bool FEdModeActorPicker::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 54–60

```
56 Записывает в PickState значение EPickState::NotOverViewport
57 Вызывает HoveredActor.Reset()
58 Вызывает UpdateWidgetVisibility(WidgetVisibilityState::Restore)
59 Возвращает FEdMode::MouseLeave(ViewportClient, Viewport)
```

<a id="sym-996273"></a>

## FEdModeActorPicker::MouseMove

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 62 · function

```
bool FEdModeActorPicker::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

AST · строки 62–82

```
64 Если (ViewportInteraction.IsValid())
66   Возвращает false
69 Если (ViewportClient == GCurrentLevelEditingViewportClient)
71   Объявляет — int32 HitX = Viewport->GetMouseX();
72   Объявляет — int32 HitY = Viewport->GetMouseY();
73   Вызывает UpdateHoveredActor(Viewport->GetHitProxy(HitX, HitY))
75 Иначе
77   Записывает в PickState значение EPickState::NotOverViewport
78   Вызывает HoveredActor.Reset()
81 Возвращает true
```

<a id="sym-996274"></a>

## FEdModeActorPicker::LostFocus

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 84 · function

```
bool FEdModeActorPicker::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

AST · строки 84–95

```
86 Если (ViewportClient == GCurrentLevelEditingViewportClient)
88   Вызывает UpdateWidgetVisibility(WidgetVisibilityState::Restore)
90   Вызывает RequestDeletion()
91   Возвращает true
94 Возвращает false
```

<a id="sym-996275"></a>

## FEdModeActorPicker::InputKey

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 97 · function

```
bool FEdModeActorPicker::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 97–123

```
99 Если (ViewportClient == GCurrentLevelEditingViewportClient)
101   Если (Key == EKeys::LeftMouseButton && Event == IE_Pressed && !ViewportInteraction.IsValid())
104     Объявляет — int32 HitX = Viewport->GetMouseX();
105     Объявляет — int32 HitY = Viewport->GetMouseY();
106     Вызывает OnTrySelectActor(Viewport->GetHitProxy(HitX, HitY))
107     Возвращает true
109   Иначе
109     Если (Key == EKeys::Escape && Event == IE_Pressed)
111       Вызывает UpdateWidgetVisibility(WidgetVisibilityState::Restore)
112       Вызывает RequestDeletion()
113       Возвращает true
116 Иначе
118   Вызывает UpdateWidgetVisibility(WidgetVisibilityState::Restore)
119   Вызывает RequestDeletion()
122 Возвращает false
```

<a id="sym-996276"></a>

## FEdModeActorPicker::GetCursor

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 125 · function

```
bool FEdModeActorPicker::GetCursor(EMouseCursor::Type & OutCursor) const
```

AST · строки 125–137

```
127 Если (HoveredActor.IsValid() && PickState == EPickState::OverActor)
129   Записывает в OutCursor значение EMouseCursor::EyeDropper
131 Иначе
133   Записывает в OutCursor значение EMouseCursor::SlashedCircle
136 Возвращает true
```

<a id="sym-996277"></a>

## FEdModeActorPicker::UsesToolkits

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 139 · function

```
bool FEdModeActorPicker::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–142

```
141 Возвращает false
```

<a id="sym-996278"></a>

## FEdModeActorPicker::IsCompatibleWith

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 144 · function

```
bool FEdModeActorPicker::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Результат определяет оператор != для левого операнда OtherModeID и правого операнда FBuiltinEditorModes::EM_None.

AST · строки 144–148

```
147 Возвращает OtherModeID != FBuiltinEditorModes::EM_None
```

<a id="sym-996279"></a>

## FEdModeActorPicker::Exit

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 150 · function

```
void FEdModeActorPicker::Exit()
```

AST · строки 150–171

```
152 Записывает в OnActorSelected значение FOnActorSelected()
153 Записывает в OnGetAllowedClasses значение FOnGetAllowedClasses()
154 Записывает в OnShouldFilterActor значение FOnShouldFilterActor()
156 Если (CursorDecoratorWindow.IsValid())
158   Вызывает CursorDecoratorWindow->RequestDestroyWindow()
159   Вызывает CursorDecoratorWindow.Reset()
162 Вызывает HoveredActor.Reset()
163 Записывает в PickState значение EPickState::NotOverViewport
165 Вызывает UpdateWidgetVisibility(WidgetVisibilityState::Restore)
167 Вызывает ViewportInteraction.Reset()
168 Вызывает GetModeManager()->GetInteractiveToolsContext()->OnBuildViewportInteractions().RemoveAll(this)
170 Вызывает FEdMode::Exit()
```

<a id="sym-996280"></a>

## FEdModeActorPicker::GetCursorDecoratorText

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 173 · function

```
FText FEdModeActorPicker::GetCursorDecoratorText() const
```

AST · строки 173–209

```
175 Выбор ветви — switch(PickState)
177   Ветка default
178   Ветка EPickState::NotOverViewport
179     Возвращает LOCTEXT("PickActor_NotOverViewport", "Pick an actor by clicking on it in the active level viewport")
180   Ветка EPickState::OverViewport
181     Возвращает LOCTEXT("PickActor_NotOverActor", "Pick an actor by clicking on it")
182   Ветка EPickState::OverIncompatibleActor
184     Если (HoveredActor.IsValid())
186       Объявляет — FFormatNamedArguments Arguments;
187       Вызывает Arguments.Add(TEXT("Actor"), FText::FromString(HoveredActor.Get()->GetActorNameOrLabel()))
188       Возвращает FText::Format(LOCTEXT("PickActor_OverIncompatibleActor", "{Actor} is incompatible"), Arguments)
190     Иначе
192       Возвращает LOCTEXT("PickActor_NotOverActor", "Pick an actor by clicking on it")
195   Ветка EPickState::OverActor
197     Если (HoveredActor.IsValid())
199       Объявляет — FFormatNamedArguments Arguments;
200       Вызывает Arguments.Add(TEXT("Actor"), FText::FromString(HoveredActor.Get()->GetActorNameOrLabel()))
201       Возвращает FText::Format(LOCTEXT("PickActor_OverActor", "Pick {Actor}"), Arguments)
203     Иначе
205       Возвращает LOCTEXT("PickActor_NotOverActor", "Pick an actor by clicking on it")
```

<a id="sym-996281"></a>

## FEdModeActorPicker::UpdateHoveredActor

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 211 · function

```
void FEdModeActorPicker::UpdateHoveredActor(const HHitProxy * HitProxy)
```

AST · строки 211–232

```
213 Если (HitProxy && HitProxy->IsA(HActor::StaticGetType()))
215   Объявляет — const HActor* ActorHit = static_cast<const HActor*>(HitProxy);
216   Если (ActorHit->Actor)
218     Объявляет — AActor* Actor = ActorHit->Actor;
219     Если (Actor->IsSelectionChild())
221       Записывает в Actor значение Actor->GetRootSelectionParent()
223     Записывает в HoveredActor значение Actor
224     Записывает в PickState значение IsActorValid(Actor) ? EPickState::OverActor : EPickState::OverIncompatibleActor
226     Завершает вызов без значения
230 Вызывает HoveredActor.Reset()
231 Записывает в PickState значение EPickState::OverViewport
```

<a id="sym-996282"></a>

## FEdModeActorPicker::OnTrySelectActor

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 234 · function

```
void FEdModeActorPicker::OnTrySelectActor(const HHitProxy * HitProxy)
```

AST · строки 234–243

```
236 Вызывает UpdateHoveredActor(HitProxy)
237 Если (HoveredActor.IsValid() && PickState == EPickState::OverActor)
239   Вызывает OnActorSelected.ExecuteIfBound(HoveredActor.Get())
240   Вызывает UpdateWidgetVisibility(WidgetVisibilityState::Restore)
241   Вызывает RequestDeletion()
```

<a id="sym-996283"></a>

## FEdModeActorPicker::IsActorValid

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 245 · function

```
bool FEdModeActorPicker::IsActorValid(const AActor * const Actor) const
```

AST · строки 245–279

```
247 Объявляет — bool bIsValid = false;
249 Если (Actor)
251   Объявляет — bool bHasValidClass = true;
252   Если (OnGetAllowedClasses.IsBound())
254     Записывает в bHasValidClass значение false
256     Объявляет — TArray<const UClass*> AllowedClasses;
257     Вызывает OnGetAllowedClasses.Execute(AllowedClasses)
258     Перебор — for(const UClass* AllowedClass : AllowedClasses)
260       Если ((AllowedClass->IsChildOf(UInterface::StaticClass()) && Actor->GetClass()->ImplementsInterface(AllowedClass)) || Actor->IsA(AllowedClass))
263         Записывает в bHasValidClass значение true
264         Выходит из ближайшего цикла или switch — break;
269   Объявляет — bool bHasValidActor = true;
270   Если (OnShouldFilterActor.IsBound())
272     Записывает в bHasValidActor значение OnShouldFilterActor.Execute(Actor)
275   Записывает в bIsValid значение bHasValidClass && bHasValidActor
278 Возвращает bIsValid
```

<a id="sym-996284"></a>

## FEdModeActorPicker::OnBuildViewportInteractions

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 281 · function

```
void FEdModeActorPicker::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

AST с фрагментами · строки 281–289

```
283 Вызывает UE_LOGF(LogTemp, Log, "Building Actor Picker interactions")
284 Если (UActorPickerViewportInteraction* Interaction = Cast<UActorPickerViewportInteraction>(Source->AddInteraction(UActorPickerViewportInteraction::StaticClass())))
286   Записывает в ViewportInteraction значение Interaction
287   Вызывает Interaction->SetMode(SharedThis(this))
```

<a id="sym-996285"></a>

## FEdModeActorPicker::UpdateWidgetVisibility

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 291 · function

```
void FEdModeActorPicker::UpdateWidgetVisibility(const WidgetVisibilityState InState,FEditorViewportClient * InViewportClient)
```

AST · строки 291–317

```
293 Если (WidgetVisibilityFunction)
296   Вызывает WidgetVisibilityFunction()
297   Вызывает WidgetVisibilityFunction.Reset()
300 Если (InState == WidgetVisibilityState::StoreAndHide && InViewportClient)
303   Объявляет — const bool bPreviousModeWidgets = InViewportClient->EngineShowFlags.ModeWidgets;
304   Записывает в WidgetVisibilityFunction значение [InViewportClient, bPreviousModeWidgets]() { if (InViewportClient) { InViewportClient->EngineShowFlags.SetModeWidgets(bPreviousModeWidgets); InViewportClient->Invalidate(false, false); } }
314   Вызывает InViewportClient->EngineShowFlags.SetModeWidgets(false)
315   Вызывает InViewportClient->Invalidate(false, false)
```

<a id="sym-996286"></a>

## FEdModeActorPicker::UpdateWidgetVisibility::__anonc458a3040102

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.cpp, строка 305 · function

```
FEdModeActorPicker::UpdateWidgetVisibility::__anonc458a3040102()
```

Лямбда AST · строки 305–311

```
304 Захват лямбды — [InViewportClient, bPreviousModeWidgets]
306 Если (InViewportClient)
308   Вызывает InViewportClient->EngineShowFlags.SetModeWidgets(bPreviousModeWidgets)
309   Вызывает InViewportClient->Invalidate(false, false)
```

<a id="sym-996287"></a>

## FEdModeActorPicker::FEdModeActorPicker

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 33 · prototype

```
FEdModeActorPicker::FEdModeActorPicker()
```

[Разбор связанной реализации](symbols-0997.md#sym-996268)

<a id="sym-996288"></a>

## FEdModeActorPicker::Tick

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 36 · prototype

```
void FEdModeActorPicker::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-0997.md#sym-996270)

Комментарий исходника

```
Begin FEdMode interface
```

<a id="sym-996289"></a>

## FEdModeActorPicker::MouseEnter

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 37 · prototype

```
bool FEdModeActorPicker::MouseEnter(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-0997.md#sym-996271)

<a id="sym-996290"></a>

## FEdModeActorPicker::MouseLeave

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 38 · prototype

```
bool FEdModeActorPicker::MouseLeave(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0997.md#sym-996272)

<a id="sym-996291"></a>

## FEdModeActorPicker::MouseMove

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 39 · prototype

```
bool FEdModeActorPicker::MouseMove(FEditorViewportClient * ViewportClient,FViewport * Viewport,int32 x,int32 y)
```

[Разбор связанной реализации](symbols-0997.md#sym-996273)

<a id="sym-996292"></a>

## FEdModeActorPicker::LostFocus

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 40 · prototype

```
bool FEdModeActorPicker::LostFocus(FEditorViewportClient * ViewportClient,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0997.md#sym-996274)

<a id="sym-996293"></a>

## FEdModeActorPicker::InputKey

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 41 · prototype

```
bool FEdModeActorPicker::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-0997.md#sym-996275)

<a id="sym-996294"></a>

## FEdModeActorPicker::GetCursor

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 42 · prototype

```
bool FEdModeActorPicker::GetCursor(EMouseCursor::Type & OutCursor) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996276)

<a id="sym-996295"></a>

## FEdModeActorPicker::UsesToolkits

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 43 · prototype

```
bool FEdModeActorPicker::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996277)

<a id="sym-996296"></a>

## FEdModeActorPicker::IsCompatibleWith

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 44 · prototype

```
bool FEdModeActorPicker::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996278)

<a id="sym-996297"></a>

## FEdModeActorPicker::Enter

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 45 · prototype

```
void FEdModeActorPicker::Enter()
```

[Разбор связанной реализации](symbols-0997.md#sym-996269)

<a id="sym-996298"></a>

## FEdModeActorPicker::Exit

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 46 · prototype

```
void FEdModeActorPicker::Exit()
```

[Разбор связанной реализации](symbols-0997.md#sym-996279)

<a id="sym-996299"></a>

## FEdModeActorPicker::RequiresLegacyViewportInteractions

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 47 · function

```
bool FEdModeActorPicker::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-996300"></a>

## FEdModeActorPicker::GetCursorDecoratorText

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 51 · prototype

```
FText FEdModeActorPicker::GetCursorDecoratorText() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996280)

Комментарий исходника

```
Delegate used to display information about picking near the cursor
```

<a id="sym-996301"></a>

## FEdModeActorPicker::UpdateHoveredActor

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 53 · prototype

```
void FEdModeActorPicker::UpdateHoveredActor(const HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-0997.md#sym-996281)

<a id="sym-996302"></a>

## FEdModeActorPicker::OnTrySelectActor

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 54 · prototype

```
void FEdModeActorPicker::OnTrySelectActor(const HHitProxy * HitProxy)
```

[Разбор связанной реализации](symbols-0997.md#sym-996282)

<a id="sym-996303"></a>

## FEdModeActorPicker::IsActorValid

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 56 · prototype

```
bool FEdModeActorPicker::IsActorValid(const AActor * const Actor) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996283)

<a id="sym-996304"></a>

## FEdModeActorPicker::OnBuildViewportInteractions

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 75 · prototype

```
void FEdModeActorPicker::OnBuildViewportInteractions(UViewportInteractionsBehaviorSource * Source)
```

[Разбор связанной реализации](symbols-0997.md#sym-996284)

<a id="sym-996305"></a>

## FEdModeActorPicker::UpdateWidgetVisibility

Source/Editor/ActorPickerMode/Private/EditorModeActorPicker.h, строка 86 · prototype

```
void FEdModeActorPicker::UpdateWidgetVisibility(const WidgetVisibilityState InState,FEditorViewportClient * InViewportClient=nullptr)
```

[Разбор связанной реализации](symbols-0997.md#sym-996285)

<a id="sym-996306"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnGetAllowedClasses,TArray<const UClass * > &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetAllowedClasses,TArray<const UClass * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-996307"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 14 · prototype

```
DECLARE_DELEGATE_OneParam(FOnActorSelected,AActor *)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnActorSelected,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-996308"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterActor,const AActor *)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterActor,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-996309"></a>

## FActorPickerModeModule::StartupModule

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 24 · prototype

```
UE_API void FActorPickerModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0997.md#sym-996243)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-996310"></a>

## FActorPickerModeModule::ShutdownModule

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 25 · prototype

```
UE_API void FActorPickerModeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0997.md#sym-996244)

<a id="sym-996311"></a>

## FActorPickerModeModule::BeginActorPickingMode

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 34 · prototype

```
UE_API void FActorPickerModeModule::BeginActorPickingMode(FOnGetAllowedClasses InOnGetAllowedClasses,FOnShouldFilterActor InOnShouldFilterActor,FOnActorSelected InOnActorSelected) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996245)

Комментарий исходника

```
Enter actor picking mode (note: will cancel any current actor picking)
@param	InOnGetAllowedClasses	Delegate used to only allow actors using a particular set of classes (empty to accept all actor classes; works alongside InOnShouldFilterActor)
@param	InOnShouldFilterActor	Delegate used to only allow particular actors (empty to accept all actors; works alongside InOnGetAllowedClasses)
@param	InOnActorSelected		Delegate to call when a valid actor is selected
```

<a id="sym-996312"></a>

## FActorPickerModeModule::EndActorPickingMode

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 37 · prototype

```
UE_API void FActorPickerModeModule::EndActorPickingMode() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996247)

Комментарий исходника

```
Exit actor picking mode
```

<a id="sym-996313"></a>

## FActorPickerModeModule::IsInActorPickingMode

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 40 · prototype

```
UE_API bool FActorPickerModeModule::IsInActorPickingMode() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996248)

Комментарий исходника

```
@return Whether or not actor picking mode is currently active
```

<a id="sym-996314"></a>

## FActorPickerModeModule::OnApplicationDeactivated

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 45 · prototype

```
UE_API void FActorPickerModeModule::OnApplicationDeactivated(const bool IsActive) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996246)

Комментарий исходника

```
Handler for when the application is deactivated.
```

<a id="sym-996315"></a>

## FActorPickerModeModule::GetLevelEditorModeManager

Source/Editor/ActorPickerMode/Public/ActorPickerMode.h, строка 47 · prototype

```
UE_API FEditorModeTools * FActorPickerModeModule::GetLevelEditorModeManager()
```

[Разбор связанной реализации](symbols-0997.md#sym-996249)

<a id="sym-996316"></a>

## FAddContentDialogModule::StartupModule

Source/Editor/AddContentDialog/Private/AddContentDialogModule.cpp, строка 22 · function

```
void FAddContentDialogModule::StartupModule()
```

AST · строки 22–29

```
24 Вызывает FModuleManager::LoadModuleChecked<FWidgetCarouselModule>("WidgetCarousel")
25 Вызывает FWidgetCarouselModuleStyle::Initialize()
27 Записывает в ContentSourceProviderManager значение TSharedPtr<FContentSourceProviderManager>(new FContentSourceProviderManager())
28 Вызывает ContentSourceProviderManager->RegisterContentSourceProvider(MakeShareable(new FFeaturePackContentSourceProvider()))
```

<a id="sym-996317"></a>

## FAddContentDialogModule::ShutdownModule

Source/Editor/AddContentDialog/Private/AddContentDialogModule.cpp, строка 31 · function

```
void FAddContentDialogModule::ShutdownModule()
```

Передаёт управление FWidgetCarouselModuleStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FWidgetCarouselModuleStyle::Shutdown()
```

<a id="sym-996318"></a>

## FAddContentDialogModule::GetContentSourceProviderManager

Source/Editor/AddContentDialog/Private/AddContentDialogModule.cpp, строка 36 · function

```
TSharedRef<FContentSourceProviderManager> FAddContentDialogModule::GetContentSourceProviderManager()
```

Возвращает результат ContentSourceProviderManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает ContentSourceProviderManager.ToSharedRef()
```

<a id="sym-996319"></a>

## FAddContentDialogModule::ShowDialog

Source/Editor/AddContentDialog/Private/AddContentDialogModule.cpp, строка 41 · function

```
void FAddContentDialogModule::ShowDialog(TSharedRef<SWindow> ParentWindow)
```

AST · строки 41–49

```
43 Если (AddContentDialog.IsValid() == false)
45   Объявляет — TSharedRef<SWindow> Dialog = SNew(SAddContentDialog);
46   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Dialog, ParentWindow)
47   Записывает в AddContentDialog значение TWeakPtr<SWindow>(Dialog)
```

<a id="sym-996320"></a>

## IMPLEMENT_MODULE

Source/Editor/AddContentDialog/Private/AddContentDialogModule.cpp, строка 56 · prototype

```
IMPLEMENT_MODULE(FAddContentDialogModule,AddContentDialog)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-996321"></a>

## FContentSourceDragDropOp::CreateShared

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.cpp, строка 15 · function

```
TSharedRef<FContentSourceDragDropOp> FContentSourceDragDropOp::CreateShared(TSharedPtr<FContentSourceViewModel> InContentSource)
```

AST · строки 15–21

```
17 Объявляет — TSharedPtr<FContentSourceDragDropOp> DragDropOp = MakeShareable(new FContentSourceDragDropOp(InContentSource));
18 Записывает в DragDropOp->MouseCursor значение EMouseCursor::GrabHandClosed
19 Вызывает DragDropOp->Construct()
20 Возвращает DragDropOp.ToSharedRef()
```

<a id="sym-996322"></a>

## FContentSourceDragDropOp::FContentSourceDragDropOp

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.cpp, строка 23 · function

```
FContentSourceDragDropOp::FContentSourceDragDropOp(TSharedPtr<FContentSourceViewModel> InContentSource)
```

Выполняет присваивание ContentSource из InContentSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в ContentSource значение InContentSource
```

<a id="sym-996323"></a>

## FContentSourceDragDropOp::GetDefaultDecorator

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.cpp, строка 28 · function

```
TSharedPtr<SWidget> FContentSourceDragDropOp::GetDefaultDecorator() const
```

AST · строки 28–32

```
30 Возвращает SNew(SImage) .Image(ContentSource->GetIconBrush().Get())
```

<a id="sym-996324"></a>

## FContentSourceDragDropOp::GetContentSource

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.cpp, строка 34 · function

```
TSharedPtr<FContentSourceViewModel> FContentSourceDragDropOp::GetContentSource()
```

AST · строки 34–37

```
36 Возвращает ContentSource
```

<a id="sym-996325"></a>

## FContentSourceDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.h, строка 17 · prototype

```
FContentSourceDragDropOp::DRAG_DROP_OPERATOR_TYPE(FContentSourceDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-996326"></a>

## FContentSourceDragDropOp::GetDefaultDecorator

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.h, строка 23 · prototype

```
TSharedPtr<SWidget> FContentSourceDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996323)

<a id="sym-996327"></a>

## FContentSourceDragDropOp::GetContentSource

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.h, строка 26 · prototype

```
TSharedPtr<FContentSourceViewModel> FContentSourceDragDropOp::GetContentSource()
```

[Разбор связанной реализации](symbols-0997.md#sym-996324)

Комментарий исходника

```
Gets the view model for the content source being dragged and dropped.
```

<a id="sym-996328"></a>

## FContentSourceDragDropOp::FContentSourceDragDropOp

Source/Editor/AddContentDialog/Private/ContentSourceDragDropOp.h, строка 29 · prototype

```
FContentSourceDragDropOp::FContentSourceDragDropOp(TSharedPtr<FContentSourceViewModel> InContentSource)
```

[Разбор связанной реализации](symbols-0997.md#sym-996322)

<a id="sym-996329"></a>

## FContentSourceProviderManager::RegisterContentSourceProvider

Source/Editor/AddContentDialog/Private/ContentSourceProviderManager.cpp, строка 9 · function

```
void FContentSourceProviderManager::RegisterContentSourceProvider(TSharedRef<IContentSourceProvider> ContentSourceProvider)
```

Передаёт управление ContentSourceProviders.Add с аргументами ContentSourceProvider. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает ContentSourceProviders.Add(ContentSourceProvider)
```

<a id="sym-996330"></a>

## FContentSourceProviderManager::GetContentSourceProviders

Source/Editor/AddContentDialog/Private/ContentSourceProviderManager.cpp, строка 14 · function

```
const TArray<TSharedRef<IContentSourceProvider>> * FContentSourceProviderManager::GetContentSourceProviders()
```

Применяет унарный оператор & к ContentSourceProviders и возвращает результат.

AST · строки 14–17

```
16 Возвращает &ContentSourceProviders
```

<a id="sym-996331"></a>

## FContentSourceProviderManager::RegisterContentSourceProvider

Source/Editor/AddContentDialog/Private/ContentSourceProviderManager.h, строка 15 · prototype

```
void FContentSourceProviderManager::RegisterContentSourceProvider(TSharedRef<IContentSourceProvider> ContentSourceProvider)
```

[Разбор связанной реализации](symbols-0997.md#sym-996329)

Комментарий исходника

```
Registers a content source provider.
```

<a id="sym-996332"></a>

## FContentSourceProviderManager::GetContentSourceProviders

Source/Editor/AddContentDialog/Private/ContentSourceProviderManager.h, строка 18 · prototype

```
const TArray<TSharedRef<IContentSourceProvider>> * FContentSourceProviderManager::GetContentSourceProviders()
```

[Разбор связанной реализации](symbols-0997.md#sym-996330)

Комментарий исходника

```
Gets and array of the currently registered content source providers.
```

<a id="sym-996333"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 47 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFeaturePack,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-996334"></a>

## TryValidateTranslatedValue

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 49 · function

```
bool TryValidateTranslatedValue(TSharedPtr<FJsonValue> TranslatedValue,TSharedPtr<FString> & ErrorMessage)
```

AST · строки 49–77

```
51 Если (TranslatedValue.IsValid() == false)
53   Записывает в ErrorMessage значение MakeShareable(new FString("Invalid translated value"))
54   Возвращает false
57 Объявляет — const TSharedPtr<FJsonObject>* TranslatedObject;
58 Если (TranslatedValue->TryGetObject(TranslatedObject) == false)
60   Записывает в ErrorMessage значение MakeShareable(new FString("Invalid translated value"))
61   Возвращает false
64 Если ((*TranslatedObject)->HasTypedField<EJson::String>(TEXT("Language")) == false)
66   Записывает в ErrorMessage значение MakeShareable(new FString("Translated value missing 'Language' field"))
67   Возвращает false
70 Если ((*TranslatedObject)->HasTypedField<EJson::String>(TEXT("Text")) == false)
72   Записывает в ErrorMessage значение MakeShareable(new FString("Translated value missing 'Text' field"))
73   Возвращает false
76 Возвращает true
```

<a id="sym-996335"></a>

## TryValidateManifestObject

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 79 · function

```
bool TryValidateManifestObject(TSharedPtr<FJsonObject> ManifestObject,TSharedPtr<FString> & ErrorMessage)
```

AST · строки 79–169

```
81 Если (ManifestObject.IsValid() == false)
83   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing"))
84   Возвращает false
87 Если (ManifestObject->HasTypedField<EJson::Array>(TEXT("Name")) == false)
89   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing 'Names' field"))
90   Возвращает false
93 Перебор — for (TSharedPtr<FJsonValue> NameValue : ManifestObject->GetArrayField(TEXT("Name")))
95   Если (TryValidateTranslatedValue(NameValue, ErrorMessage) == false)
97     Записывает в ErrorMessage значение MakeShareable(new FString(FString::Printf(TEXT("Manifest object 'Names' field error: %s"), **ErrorMessage)))
101 Если (ManifestObject->HasTypedField<EJson::Array>(TEXT("Description")) == false)
103   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing 'Description' field"))
104   Возвращает false
107 Перебор — for (TSharedPtr<FJsonValue> DescriptionValue : ManifestObject->GetArrayField(TEXT("Description")))
109   Если (TryValidateTranslatedValue(DescriptionValue, ErrorMessage) == false)
111     Записывает в ErrorMessage значение MakeShareable(new FString(FString::Printf(TEXT("Manifest object 'Description' field error: %s"), **ErrorMessage)))
115 Если (ManifestObject->HasTypedField<EJson::Array>(TEXT("AssetTypes")) == false)
117   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing 'AssetTypes' field"))
118   Возвращает false
121 Перебор — for (TSharedPtr<FJsonValue> AssetTypesValue : ManifestObject->GetArrayField(TEXT("AssetTypes")))
123   Если (TryValidateTranslatedValue(AssetTypesValue, ErrorMessage) == false)
125     Записывает в ErrorMessage значение MakeShareable(new FString(FString::Printf(TEXT("Manifest object 'AssetTypes' field error: %s"), **ErrorMessage)))
129 Если (ManifestObject->HasTypedField<EJson::String>(TEXT("ClassTypes")) == false)
131   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing 'ClassTypes' field"))
132   Возвращает false
135 Если (ManifestObject->HasTypedField<EJson::Array>(TEXT("Category")) == false && ManifestObject->HasTypedField<EJson::String>(TEXT("Category")) == false)
137   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing 'Category' field"))
138   Возвращает false
141 Если (ManifestObject->HasTypedField<EJson::String>(TEXT("Thumbnail")) == false)
143   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing 'Thumbnail' field"))
144   Возвращает false
147 Если (ManifestObject->HasTypedField<EJson::Array>(TEXT("Screenshots")) == false)
149   Записывает в ErrorMessage значение MakeShareable(new FString("Manifest object missing 'Screenshots' field"))
150   Возвращает false
154 Если (ManifestObject->HasTypedField<EJson::Object>(TEXT("AdditionalFiles")) == true)
156   Объявляет — TSharedPtr<FJsonObject> AdditionalFileObject = ManifestObject->GetObjectField(TEXT("AdditionalFiles"));
157   Если (AdditionalFileObject->HasTypedField<EJson::String>(TEXT("DestinationFilesFolder")) == false )
159     Записывает в ErrorMessage значение MakeShareable(new FString("Manifest has an AdditionalFiles object but no DestinationFilesFolder"))
160     Возвращает false
162   Если (AdditionalFileObject->HasTypedField<EJson::Array>(TEXT("AdditionalFilesList")) == false)
164     Записывает в ErrorMessage значение MakeShareable(new FString("Manifest has an AdditionalFiles object but no AdditionalFilesList"))
165     Возвращает false
168 Возвращает true
```

<a id="sym-996336"></a>

## FFeaturePackContentSource::FFeaturePackContentSource

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 171 · function

```
FFeaturePackContentSource::FFeaturePackContentSource(FString InFeaturePackPath)
```

AST · строки 171–226

```
173 Записывает в FeaturePackPath значение InFeaturePackPath
174 Записывает в bPackValid значение false
176 Объявляет — FString ManifestString;
177 Записывает в Categories значение { EContentSourceCategory::Unknown }
178 Если ( InFeaturePackPath.EndsWith(TEXT(".upack") ) == true )
180   Записывает в bContentsInPakFile значение true
181   Записывает в MountPoint значение FPaths::GameFeatureRootPrefix()
183   Объявляет — const FString PakFileName = TEXT("PakFile");
184   Объявляет — FPakPlatformFile* PakPlatformFile = static_cast<FPakPlatformFile*>(FPlatformFileManager::Get().FindPlatformFile(*PakFileName));
185   Если (!PakPlatformFile)
188     Записывает в PakPlatformFile значение static_cast<FPakPlatformFile*>(FPlatformFileManager::Get().GetPlatformFile(*PakFileName))
189     Вызывает PakPlatformFile->Initialize(&FPlatformFileManager::Get().GetPlatformFile(), TEXT(""))
191   Вызывает PakPlatformFile->Mount(*InFeaturePackPath, 0, *MountPoint)
194   Объявляет — TArray<uint8> ManifestBuffer;
195   Если (LoadPakFileToBuffer(*PakPlatformFile, FPaths::Combine(*MountPoint, TEXT("manifest.json")), ManifestBuffer) == false)
197     Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Cannot find manifest."), *FeaturePackPath))
198     Завершает вызов без значения
201   Вызывает FFileHelper::BufferToString(ManifestString, ManifestBuffer.GetData(), ManifestBuffer.Num())
203   Если (ParseManifestString(ManifestString) == true)
205     Вызывает LoadFeaturePackImageDataFromPackFile(*PakPlatformFile)
207   Вызывает PakPlatformFile->Unmount(*InFeaturePackPath)
209 Иначе
211   Записывает в bContentsInPakFile значение false
212   Объявляет — FString TemplatesFolder = TEXT("FeaturePack");
213   Объявляет — FString ThisTemplateRoot = FPaths::GetPath(FeaturePackPath);
214   Если ( ThisTemplateRoot.EndsWith(TemplatesFolder) == true )
216     Объявляет — int32 Index = ThisTemplateRoot.Find(TemplatesFolder);
217     Вызывает ThisTemplateRoot.LeftInline(Index)
219   Записывает в MountPoint значение ThisTemplateRoot
220   Вызывает FFileHelper::LoadFileToString( ManifestString, *FeaturePackPath)
221   Если (ParseManifestString(ManifestString) == true)
223     Вызывает LoadFeaturePackImageData()
```

<a id="sym-996337"></a>

## FFeaturePackContentSource::FFeaturePackContentSource

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 228 · function

```
FFeaturePackContentSource::FFeaturePackContentSource()
```

Выполняет присваивание bPackValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–231

```
230 Записывает в bPackValid значение false
```

<a id="sym-996338"></a>

## FFeaturePackContentSource::LoadPakFileToBuffer

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 233 · function

```
bool FFeaturePackContentSource::LoadPakFileToBuffer(FPakPlatformFile & PakPlatformFile,FString Path,TArray<uint8> & Buffer)
```

AST · строки 233–243

```
235 Объявляет — bool bResult = false;
236 Объявляет — TSharedPtr<IFileHandle> FileHandle(PakPlatformFile.OpenRead(*Path));
237 Если ( FileHandle.IsValid())
239   Вызывает Buffer.AddUninitialized(FileHandle->Size())
240   Записывает в bResult значение FileHandle->Read(Buffer.GetData(), FileHandle->Size())
242 Возвращает bResult
```

<a id="sym-996339"></a>

## FFeaturePackContentSource::GetLocalizedNames

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 245 · function

```
const TArray<FLocalizedText> & FFeaturePackContentSource::GetLocalizedNames() const
```

Границы Ctags · строки 245–248

```
247 Возвращает LocalizedNames
```

<a id="sym-996340"></a>

## FFeaturePackContentSource::GetLocalizedDescriptions

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 250 · function

```
const TArray<FLocalizedText> & FFeaturePackContentSource::GetLocalizedDescriptions() const
```

Границы Ctags · строки 250–253

```
252 Возвращает LocalizedDescriptions
```

<a id="sym-996341"></a>

## FFeaturePackContentSource::GetLocalizedAssetTypes

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 255 · function

```
const TArray<FLocalizedText> & FFeaturePackContentSource::GetLocalizedAssetTypes() const
```

Границы Ctags · строки 255–258

```
257 Возвращает LocalizedAssetTypesList
```

<a id="sym-996342"></a>

## FFeaturePackContentSource::GetClassTypesUsed

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 261 · function

```
const FString & FFeaturePackContentSource::GetClassTypesUsed() const
```

Границы Ctags · строки 261–264

```
263 Возвращает ClassTypes
```

<a id="sym-996343"></a>

## FFeaturePackContentSource::GetCategories

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 266 · function

```
const TArray<EContentSourceCategory> & FFeaturePackContentSource::GetCategories() const
```

Границы Ctags · строки 266–269

```
268 Возвращает Categories
```

<a id="sym-996344"></a>

## FFeaturePackContentSource::GetIconData

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 271 · function

```
TSharedPtr<FImageData> FFeaturePackContentSource::GetIconData() const
```

AST · строки 271–274

```
273 Возвращает IconData
```

<a id="sym-996345"></a>

## FFeaturePackContentSource::GetScreenshotData

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 276 · function

```
const TArray<TSharedPtr<FImageData>> & FFeaturePackContentSource::GetScreenshotData() const
```

Границы Ctags · строки 276–279

```
278 Возвращает ScreenshotData
```

<a id="sym-996346"></a>

## FFeaturePackContentSource::InstallToProject

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 281 · function

```
bool FFeaturePackContentSource::InstallToProject(FString InstallPath)
```

AST · строки 281–341

```
283 Объявляет — bool bResult = false;
284 Если ( IsDataValid() == false )
286   Вызывает UE_LOGF(LogFeaturePack, Warning, "Trying to install invalid pack %ls", *InstallPath)
288 Иначе
292   Объявляет — TArray<FString> FilesCopied;
293   Вызывает InsertAdditionalResources(AdditionalFeaturePacks,EFeaturePackDetailLevel::High, FPaths::ProjectDir(),FilesCopied)
295   Если (AdditionalFilesForPack.AdditionalFilesList.Num() != 0)
297     Объявляет — bool bHasSourceFiles = false;
298     Вызывает CopyAdditionalFilesToFolder( FPaths::ProjectDir(), FilesCopied, bHasSourceFiles/*,AdditionalFilesFolder*/)
301   Если ( bContentsInPakFile == true)
303     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
304     Объявляет — TArray<FString> AssetPaths;
305     Вызывает AssetPaths.Add(FeaturePackPath)
306     Объявляет — TArray<UObject*> ImportedObjects = AssetToolsModule.Get().ImportAssets(AssetPaths, InstallPath);
308     Если (ImportedObjects.Num() == 0)
310       Вызывает UE_LOGF(LogFeaturePack, Warning, "No objects imported installing pack %ls", *InstallPath)
312     Иначе
315       Объявляет — TArray<UPackage*> ToSave;
316       Перебор — for (UObject* ImportedObject : ImportedObjects)
318         Вызывает ToSave.AddUnique(ImportedObject->GetOutermost())
320       Вызывает FEditorFileUtils::PromptForCheckoutAndSave(ToSave, /*bCheckDirty=*/ false, /*bPromptToSave=*/ false)
322       Записывает в bResult значение true
327   Если (GetFocusAssetName().IsEmpty() == false)
329     Объявляет — UObject* FocusAsset = LoadObject<UObject>(nullptr, *GetFocusAssetName());
330     Если (FocusAsset)
332       Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
333       Объявляет — TArray<UObject*> SyncObjects;
334       Вызывает SyncObjects.Add(FocusAsset)
335       Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(SyncObjects)
340 Возвращает bResult
```

<a id="sym-996347"></a>

## FFeaturePackContentSource::~FFeaturePackContentSource

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 343 · function

```
FFeaturePackContentSource::~FFeaturePackContentSource()
```

AST · строки 343–345

```
344 Пустое тело функции.
```

<a id="sym-996348"></a>

## FFeaturePackContentSource::IsDataValid

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 347 · function

```
bool FFeaturePackContentSource::IsDataValid() const
```

AST · строки 347–355

```
349 Если ( bPackValid == false )
351   Возвращает false
354 Возвращает true
```

<a id="sym-996349"></a>

## FFeaturePackContentSource::GetFocusAssetName

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 357 · function

```
const FString & FFeaturePackContentSource::GetFocusAssetName() const
```

Границы Ctags · строки 357–360

```
359 Возвращает FocusAssetIdent
```

<a id="sym-996350"></a>

## FFeaturePackContentSource::GetSortKey

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 362 · function

```
const FString & FFeaturePackContentSource::GetSortKey() const
```

Границы Ctags · строки 362–365

```
364 Возвращает SortKey
```

<a id="sym-996351"></a>

## FFeaturePackContentSource::GetIdent

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 367 · function

```
const FString & FFeaturePackContentSource::GetIdent() const
```

Границы Ctags · строки 367–370

```
369 Возвращает Identity
```

<a id="sym-996352"></a>

## FFeaturePackContentSource::ChooseLocalizedText

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 372 · function

```
FLocalizedText FFeaturePackContentSource::ChooseLocalizedText(TArray<FLocalizedText> Choices,FString LanguageCode)
```

AST · строки 372–387

```
374 Объявляет — FLocalizedText Default;
375 Перебор — for (const FLocalizedText& Choice : Choices)
377   Если (Choice.GetTwoLetterLanguage() == LanguageCode)
379     Возвращает Choice
381   Иначе
381     Если (Choice.GetTwoLetterLanguage() == TEXT("en"))
383       Записывает в Default значение Choice
386 Возвращает Default
```

<a id="sym-996353"></a>

## FFeaturePackContentSource::ChooseLocalizedTextArray

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 389 · function

```
FLocalizedTextArray FFeaturePackContentSource::ChooseLocalizedTextArray(TArray<FLocalizedTextArray> Choices,FString LanguageCode)
```

AST · строки 389–404

```
391 Объявляет — FLocalizedTextArray Default;
392 Перебор — for (const FLocalizedTextArray& Choice : Choices)
394   Если (Choice.GetTwoLetterLanguage() == LanguageCode)
396     Возвращает Choice
398   Иначе
398     Если (Choice.GetTwoLetterLanguage() == TEXT("en"))
400       Записывает в Default значение Choice
403 Возвращает Default
```

<a id="sym-996354"></a>

## FFeaturePackContentSource::GetAdditionalFilesForPack

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 406 · function

```
bool FFeaturePackContentSource::GetAdditionalFilesForPack(TArray<FString> & FileList,bool & bContainsSource)
```

AST · строки 406–442

```
408 Объявляет — bool bParsedFiles = false;
409 Если (bPackValid == false)
411   Вызывает RecordAndLogError(FString::Printf(TEXT("Cannot extract files from invalid Pack %s"), *FeaturePackPath))
413 Иначе
416   Если ( AdditionalFilesForPack.AdditionalFilesList.Num() != 0 )
418     Вызывает BuildListOfAdditionalFiles(AdditionalFilesForPack.AdditionalFilesList,FileList,bContainsSource)
420   Иначе
420     Если ( bContentsInPakFile == true)
423       Объявляет — FPakPlatformFile PakPlatformFile;
424       Вызывает PakPlatformFile.Initialize(&FPlatformFileManager::Get().GetPlatformFile(), TEXT(""))
425       Вызывает PakPlatformFile.Mount(*FeaturePackPath, 0, *MountPoint)
428       Объявляет — TArray<uint8> ManifestBuffer;
429       Если (LoadPakFileToBuffer(PakPlatformFile, FPaths::Combine(*MountPoint, TEXT("Config/Config.ini")), ManifestBuffer) == false)
431         Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Cannot find Config.ini"), *FeaturePackPath))
433       Иначе
435         Объявляет — FString ConfigFileString;
436         Вызывает FFileHelper::BufferToString(ConfigFileString, ManifestBuffer.GetData(), ManifestBuffer.Num())
437         Записывает в bParsedFiles значение ExtractListOfAdditionalFiles(ConfigFileString, FileList, bContainsSource)
441 Возвращает bParsedFiles
```

<a id="sym-996355"></a>

## FFeaturePackContentSource::ExtractListOfAdditionalFiles

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 444 · function

```
bool FFeaturePackContentSource::ExtractListOfAdditionalFiles(const FString & InConfigFileAsString,TArray<FString> & InFileList,bool & bContainsSource)
```

AST · строки 444–468

```
446 Объявляет — FConfigFile PackConfig;
447 Вызывает PackConfig.ProcessInputFileContents(InConfigFileAsString, TEXT("Uknown, see FFeaturePackContentSource::ExtractListOfAdditionalFiles"))
448 Объявляет — const FConfigSection* AdditionalFilesSection = PackConfig.FindSection("AdditionalFilesToAdd");
450 Записывает в bContainsSource значение false
451 Объявляет — bool bParsedAdditionFiles = false;
452 Если (AdditionalFilesSection)
454   Объявляет — TArray<FString> AdditionalFilesMap;
456   Записывает в bParsedAdditionFiles значение true
457   Перебор — for (auto& FilePair : *AdditionalFilesSection)
459     Если (FilePair.Key.ToString().Contains("Files"))
461       Вызывает AdditionalFilesMap.Add(FilePair.Value.GetValue())
464   Вызывает BuildListOfAdditionalFiles(AdditionalFilesMap,InFileList,bContainsSource)
467 Возвращает bParsedAdditionFiles
```

<a id="sym-996356"></a>

## FFeaturePackContentSource::BuildListOfAdditionalFiles

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 470 · function

```
void FFeaturePackContentSource::BuildListOfAdditionalFiles(TArray<FString> & AdditionalFileSourceList,TArray<FString> & FileList,bool & bContainsSourceFiles)
```

AST · строки 470–505

```
472 Перебор — for (const FString& FileSource : AdditionalFileSourceList)
474   Объявляет — FString Filename = FPaths::GetCleanFilename(FileSource);
475   Объявляет — FString Directory = FPaths::RootDir() / FPaths::GetPath(FileSource);
476   Вызывает FPaths::MakeStandardFilename(Directory)
477   Вызывает FPakFile::MakeDirectoryFromPath(Directory)
479   Если (Filename.Contains(TEXT("*")))
481     Объявляет — TArray<FString> FoundFiles;
482     Вызывает IFileManager::Get().FindFilesRecursive(FoundFiles, *Directory, *Filename, true, false)
483     Вызывает FileList.Append(FoundFiles)
484     Если (!bContainsSourceFiles)
486       Перебор — for (const FString& FoundFile : FoundFiles)
488         Если (FoundFile.StartsWith(TEXT("Source/")) || FoundFile.Contains(TEXT("/Source/")))
490           Записывает в bContainsSourceFiles значение true
491           Выходит из ближайшего цикла или switch — break;
496   Иначе
498     Вызывает FileList.Add(Directory / Filename)
499     Если (!bContainsSourceFiles && (FileList.Last().StartsWith(TEXT("Source/")) || FileList.Last().Contains(TEXT("/Source/"))))
501       Записывает в bContainsSourceFiles значение true
```

<a id="sym-996357"></a>

## FFeaturePackContentSource::ImportPendingPacks

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 507 · function

```
void FFeaturePackContentSource::ImportPendingPacks()
```

AST · строки 507–519

```
509 Объявляет — bool bAddPacks;
510 Если (GConfig->GetBool(TEXT("StartupActions"), TEXT("bAddPacks"), bAddPacks, GGameIni) == true)
512   Если (bAddPacks == true)
514     Вызывает ParseAndImportPacks()
515     Вызывает GConfig->SetBool(TEXT("StartupActions"), TEXT("bAddPacks"), false, GGameIni)
516     Вызывает GConfig->Flush(true, GGameIni)
```

<a id="sym-996358"></a>

## FFeaturePackContentSource::ParseAndImportPacks

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 521 · function

```
void FFeaturePackContentSource::ParseAndImportPacks()
```

AST · строки 521–586

```
523 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
525 Объявляет — TArray<FString> PacksToAdd;
526 Вызывает GConfig->GetArray(TEXT("StartupActions"), TEXT("InsertPack"), PacksToAdd, GGameIni)
527 Объявляет — int32 PacksInserted = 0;
528 Цикл — for (int32 iPackEntry = 0; iPackEntry < PacksToAdd.Num(); iPackEntry++)
530   Объявляет — FPackData EachPackData;
531   Объявляет — TArray<FString> PackEntries;
532   Вызывает PacksToAdd[iPackEntry].ParseIntoArray(PackEntries, TEXT(","), true)
533   Объявляет — FString PackSource;
534   Объявляет — FString PackName;
536   Цикл — for (int32 iEntry = 0; iEntry < PackEntries.Num(); iEntry++)
538     Объявляет — FString EachString = PackEntries[iEntry];
540     Записывает в EachString значение EachString.Replace(TEXT("("), TEXT(""))
541     Записывает в EachString значение EachString.Replace(TEXT(")"), TEXT(""))
542     Если (EachString.StartsWith(TEXT("PackSource=")) == true)
544       Записывает в EachString значение EachString.Replace(TEXT("PackSource="), TEXT(""))
545       Записывает в EachString значение EachString.TrimQuotes()
546       Записывает в EachPackData.PackSource значение EachString
548     Если (EachString.StartsWith(TEXT("PackName=")) == true)
550       Записывает в EachString значение EachString.Replace(TEXT("PackName="), TEXT(""))
551       Записывает в EachString значение EachString.TrimQuotes()
552       Записывает в EachPackData.PackName значение EachString
557   Если ((EachPackData.PackSource.IsEmpty() == false) && (EachPackData.PackName.IsEmpty() == false))
559     Объявляет — TArray<FString> EachImport;
560     Объявляет — FString FullPath = FPaths::FeaturePackDir() + EachPackData.PackSource;
561     Вызывает EachImport.Add(FullPath)
562     Записывает в EachPackData.ImportedObjects значение AssetToolsModule.Get().ImportAssets(EachImport, TEXT("/Game"), nullptr, false)
564     Если (EachPackData.ImportedObjects.Num() == 0)
566       Вызывает UE_LOGF(LogFeaturePack, Warning, "No objects imported installing pack %ls", *EachPackData.PackSource)
568     Иначе
571       Объявляет — TArray<UPackage*> ToSave;
572       Перебор — for (UObject* ImportedObject : EachPackData.ImportedObjects)
574         Вызывает ToSave.AddUnique(ImportedObject->GetOutermost())
578       Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
580       Вызывает FEditorFileUtils::PromptForCheckoutAndSave(ToSave, /*bCheckDirty=*/ false, /*bPromptToSave=*/ false)
581       Операция — PacksInserted++
585 Вызывает UE_LOGF(LogFeaturePack, Log, "Inserted %d feature packs", PacksInserted)
```

<a id="sym-996359"></a>

## FFeaturePackContentSource::RecordAndLogError

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 588 · function

```
void FFeaturePackContentSource::RecordAndLogError(const FString & ErrorString)
```

AST · строки 588–592

```
590 Вызывает UE_LOGF(LogFeaturePack, Error, "%ls", *ErrorString)
591 Вызывает ParseErrors.Add(ErrorString)
```

<a id="sym-996360"></a>

## FFeaturePackContentSource::CopyAdditionalFilesToFolder

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 594 · function

```
void FFeaturePackContentSource::CopyAdditionalFilesToFolder(const FString & DestinationFolder,TArray<FString> & FilesCopied,bool & bHasSourceFiles,FString InGameFolder)
```

AST · строки 594–654

```
598 Объявляет — TStaticArray<TPair<FString, bool>, 3> FolderIdents;
599 Записывает в FolderIdents[0] значение { TEXT("__ExternalActors__/"), true }
600 Записывает в FolderIdents[1] значение { TEXT("__ExternalObjects__/"), true }
601 Записывает в FolderIdents[2] значение { TEXT("Content/"), false }
603 Объявляет — TArray<FString> FilesToAdd;
604 Вызывает GetAdditionalFilesForPack(FilesToAdd, bHasSourceFiles)
605 Цикл — for (int32 iFile = 0; iFile < FilesToAdd.Num(); ++iFile)
607   Объявляет — FString EachFile = FilesToAdd[iFile];
609   Объявляет — int32 BaseFolderNameIndex = INDEX_NONE;
610   Объявляет — int32 BaseFolderNameLength = 0;
611   Объявляет — bool bAppendContentFolderToBaseFolderName = false;
613   Перебор — for (const TPair<FString, bool>& FolderIdentPair : FolderIdents)
615     Если (int32 FolderNameIndex = EachFile.Find(FolderIdentPair.Key); FolderNameIndex != INDEX_NONE)
617       Записывает в BaseFolderNameIndex значение FolderNameIndex
618       Записывает в BaseFolderNameLength значение FolderIdentPair.Key.Len()
619       Записывает в bAppendContentFolderToBaseFolderName значение FolderIdentPair.Value
620       Выходит из ближайшего цикла или switch — break;
624   Если (BaseFolderNameIndex != INDEX_NONE)
626     Объявляет — FString ContentFile = EachFile.RightChop(BaseFolderNameIndex);
627     Объявляет — FString GameFolder = InGameFolder;
628     Если (( GameFolder.IsEmpty() == false) && ( GameFolder.StartsWith(TEXT("/")) == false ))
630       Вызывает GameFolder.InsertAt(0,TEXT("/"))
632     Вызывает FPaths::NormalizeFilename(ContentFile)
633     Если ( GameFolder.IsEmpty() == false)
635       Вызывает ContentFile.InsertAt(BaseFolderNameLength - 1, GameFolder)
638     Если (bAppendContentFolderToBaseFolderName)
640       Записывает в ContentFile значение TEXT("Content/") + ContentFile
643     Объявляет — FString FinalDestination = DestinationFolder / ContentFile;
644     Если (IFileManager::Get().Copy(*FinalDestination, *EachFile) == COPY_OK)
646       Вызывает FilesCopied.Add(FinalDestination)
648     Иначе
650       Вызывает UE_LOGF(LogFeaturePack, Warning, "Failed to copy %ls to %ls", *EachFile, *FinalDestination)
```

<a id="sym-996361"></a>

## FFeaturePackContentSource::InsertAdditionalFeaturePacks

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 656 · function

```
void FFeaturePackContentSource::InsertAdditionalFeaturePacks()
```

AST · строки 656–678

```
659 Объявляет — EFeaturePackDetailLevel RequiredLevel = EFeaturePackDetailLevel::High;
660 Цикл — for (int32 iExtraPack = 0; iExtraPack < AdditionalFeaturePacks.Num(); iExtraPack++)
662   Объявляет — FString DestinationFolder = FPaths::ProjectDir();
663   Объявляет — FString FullPath = FPaths::FeaturePackDir() + AdditionalFeaturePacks[iExtraPack].GetFeaturePackNameForLevel(RequiredLevel);
664   Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*FullPath))
666     Объявляет — FString InsertPath = DestinationFolder + *AdditionalFeaturePacks[iExtraPack].MountName;
668     Объявляет — TUniquePtr<FFeaturePackContentSource> NewContentSource = MakeUnique<FFeaturePackContentSource>(FullPath);
669     Если (NewContentSource->IsDataValid() == true)
671       Объявляет — bool bHasSourceFiles = false;
672       Объявляет — TArray<FString> FilesCopied;
673       Объявляет — FString GameFolder = AdditionalFeaturePacks[iExtraPack].MountName;
674       Вызывает NewContentSource->CopyAdditionalFilesToFolder(DestinationFolder, FilesCopied, bHasSourceFiles, GameFolder)
```

<a id="sym-996362"></a>

## FFeaturePackContentSource::InsertAdditionalResources

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 680 · function

```
bool FFeaturePackContentSource::InsertAdditionalResources(TArray<FFeaturePackLevelSet> InAdditionalFeaturePacks,EFeaturePackDetailLevel RequiredLevel,const FString & InDestinationFolder,TArray<FString> & InFilesCopied)
```

AST · строки 680–742

```
683 Объявляет — IAddContentDialogModule& AddContentDialogModule = FModuleManager::LoadModuleChecked<IAddContentDialogModule>("AddContentDialog");
684 Объявляет — TMap<FString, FFeaturePackContentSource*> PackMap;
685 Перебор — for (const TSharedRef<IContentSourceProvider>& ContentSourceProvider : *AddContentDialogModule.GetContentSourceProviderManager()->GetContentSourceProviders())
687   Объявляет — const TArray<TSharedRef<IContentSource>> ProviderSources = ContentSourceProvider->GetContentSources();
688   Перебор — for (const TSharedRef<IContentSource>& EachSourceProvider : ProviderSources)
690     Объявляет — FFeaturePackContentSource* Source = (FFeaturePackContentSource*) &EachSourceProvider.Get();
691     Объявляет — FStringView ID = EachSourceProvider->GetIdent();
692     Если (!ID.IsEmpty())
694       Вызывает PackMap.Add(FString(ID), Source)
699 Объявляет — int32 PacksInserted = 0;
700 Цикл — for (int32 iExtraPack = 0; iExtraPack < InAdditionalFeaturePacks.Num(); iExtraPack++)
703   Объявляет — FString PackName = InAdditionalFeaturePacks[iExtraPack].GetFeaturePackNameForLevel(RequiredLevel);
705   Объявляет — FFeaturePackContentSource* Insertable = PackMap.FindRef(PackName.Replace(TEXT(".upack"),TEXT("")));
706   Объявляет — TArray<FString> FilesCopied;
707   Если ( Insertable != nullptr )
709     Объявляет — bool bHasSourceFiles = false;
710     Вызывает Insertable->CopyAdditionalFilesToFolder(InDestinationFolder, FilesCopied, bHasSourceFiles, InAdditionalFeaturePacks[iExtraPack].MountName)
711     Операция — PacksInserted++
713   Иначе
715     Объявляет — FString FullPath = FPaths::FeaturePackDir() + InAdditionalFeaturePacks[iExtraPack].GetFeaturePackNameForLevel(RequiredLevel);
717     Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*FullPath))
719       Объявляет — FString InsertPath = InDestinationFolder + *InAdditionalFeaturePacks[iExtraPack].MountName;
721       Объявляет — TUniquePtr<FFeaturePackContentSource> NewContentSource = MakeUnique<FFeaturePackContentSource>(FullPath);
722       Если (NewContentSource->IsDataValid() == true)
724         Объявляет — bool bHasSourceFiles = false;
725         Вызывает NewContentSource->CopyAdditionalFilesToFolder(InDestinationFolder, FilesCopied, bHasSourceFiles, InAdditionalFeaturePacks[iExtraPack].MountName)
726         Операция — PacksInserted++
728       Иначе
730         Вызывает UE_LOGF(LogFeaturePack, Warning, "Unable to install feature pack: '%ls'", *FullPath)
733     Иначе
735       Вызывает UE_LOGF(LogFeaturePack, Warning, "Unable to find feature pack: '%ls'", *FullPath)
739   Вызывает InFilesCopied.Append(FilesCopied)
741 Возвращает PacksInserted == InAdditionalFeaturePacks.Num()
```

<a id="sym-996363"></a>

## FFeaturePackContentSource::ParseManifestString

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 744 · function

```
bool FFeaturePackContentSource::ParseManifestString(const FString & ManifestString)
```

AST · строки 744–892

```
747 Объявляет — TSharedPtr<FJsonObject> ManifestObject;
748 Объявляет — TSharedRef<TJsonReader<>> ManifestReader = TJsonReaderFactory<>::Create(ManifestString);
749 Вызывает FJsonSerializer::Deserialize(ManifestReader, ManifestObject)
751 Если (ManifestReader->GetErrorMessage().IsEmpty() == false)
753   Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Failed to parse manifest: %s"), *FeaturePackPath, *ManifestReader->GetErrorMessage()))
754   Записывает в Categories значение { EContentSourceCategory::Unknown }
755   Возвращает false
758 Если (ManifestObject->HasTypedField<EJson::String>(TEXT("Version")) == true)
760   Записывает в VersionNumber значение ManifestObject->GetStringField(TEXT("Version"))
762 Если (ManifestObject->HasTypedField<EJson::String>(TEXT("Ident")) == true)
764   Записывает в Identity значение ManifestObject->GetStringField(TEXT("Ident"))
767 Объявляет — TSharedPtr<FString> ManifestObjectErrorMessage;
768 Если (TryValidateManifestObject(ManifestObject, ManifestObjectErrorMessage) == false)
770   Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Manifest object error: %s"), *FeaturePackPath, **ManifestObjectErrorMessage))
771   Записывает в Categories значение { EContentSourceCategory::Unknown }
772   Возвращает false
775 Перебор — for (TSharedPtr<FJsonValue> NameValue : ManifestObject->GetArrayField(TEXT("Name")))
777   Объявляет — TSharedPtr<FJsonObject> LocalizedNameObject = NameValue->AsObject();
778   Вызывает LocalizedNames.Add(FLocalizedText( LocalizedNameObject->GetStringField(TEXT("Language")), FText::FromString(LocalizedNameObject->GetStringField(TEXT("Text")))))
783 Перебор — for (TSharedPtr<FJsonValue> DescriptionValue : ManifestObject->GetArrayField(TEXT("Description")))
785   Объявляет — TSharedPtr<FJsonObject> LocalizedDescriptionObject = DescriptionValue->AsObject();
786   Вызывает LocalizedDescriptions.Add(FLocalizedText( LocalizedDescriptionObject->GetStringField(TEXT("Language")), FText::FromString(LocalizedDescriptionObject->GetStringField(TEXT("Text")))))
792 Перебор — for (TSharedPtr<FJsonValue> AssetTypesValue : ManifestObject->GetArrayField(TEXT("AssetTypes")))
794   Объявляет — TSharedPtr<FJsonObject> LocalizedAssetTypesObject = AssetTypesValue->AsObject();
795   Вызывает LocalizedAssetTypesList.Add(FLocalizedText( LocalizedAssetTypesObject->GetStringField(TEXT("Language")), FText::FromString(LocalizedAssetTypesObject->GetStringField(TEXT("Text")))))
801 Если (ManifestObject->HasField(TEXT("SearchTags")) == true)
803   Перебор — for (TSharedPtr<FJsonValue> AssetTypesValue : ManifestObject->GetArrayField(TEXT("SearchTags")))
805     Объявляет — TSharedPtr<FJsonObject> LocalizedAssetTypesObject = AssetTypesValue->AsObject();
806     Вызывает LocalizedSearchTags.Add(FLocalizedTextArray( LocalizedAssetTypesObject->GetStringField(TEXT("Language")), LocalizedAssetTypesObject->GetStringField(TEXT("Text"))))
813 Записывает в ClassTypes значение ManifestObject->GetStringField(TEXT("ClassTypes"))
816 Если (ManifestObject->HasTypedField<EJson::String>(TEXT("FocusAsset")) == true)
818   Записывает в FocusAssetIdent значение ManifestObject->GetStringField(TEXT("FocusAsset"))
822 Записывает в SortKey значение FeaturePackPath
823 Вызывает ManifestObject->TryGetStringField(TEXT("SortKey"), SortKey)
825 Объявляет — TArray<FString> CategoryStrings;
826 Если (!ManifestObject->TryGetStringArrayField(TEXT("Category"), CategoryStrings))
828   Объявляет — FString CategoryString = ManifestObject->GetStringField(TEXT("Category"));
829   Если (!CategoryString.IsEmpty())
831     Вызывает CategoryStrings.Add(CategoryString)
835 Объявляет — UEnum* Enum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/AddContentDialog.EContentSourceCategory"));
836 Перебор — for (const FString& CategoryString : CategoryStrings)
838   Объявляет — int32 EnumValue = Enum->GetValueByName(FName(*CategoryString));
839   Если (EnumValue != INDEX_NONE)
841     Вызывает Categories.Add((EContentSourceCategory) EnumValue)
846 Записывает в IconFilename значение ManifestObject->GetStringField(TEXT("Thumbnail"))
849 Записывает в ScreenshotFilenameArray значение ManifestObject->GetArrayField(TEXT("Screenshots"))
852 Если (ManifestObject->HasTypedField<EJson::Object>(TEXT("AdditionalFiles")) == true)
854   Объявляет — TSharedPtr<FJsonObject> AdditionalFileObject = ManifestObject->GetObjectField(TEXT("AdditionalFiles"));
855   Если ( AdditionalFileObject->HasTypedField<EJson::String>(TEXT("DestinationFilesFolder")) == true )
857     Записывает в AdditionalFilesForPack.DestinationFilesFolder значение AdditionalFileObject->GetStringField(TEXT("DestinationFilesFolder"))
858     Если (AdditionalFileObject->HasTypedField<EJson::Array>(TEXT("AdditionalFilesList")) == true)
860       Перебор — for (TSharedPtr<FJsonValue> FileEntryValue : AdditionalFileObject->GetArrayField(TEXT("AdditionalFilesList")))
862         Объявляет — const FString FileSpecString = FileEntryValue->AsString();
863         Вызывает AdditionalFilesForPack.AdditionalFilesList.AddUnique(FileSpecString)
870 Если (ManifestObject->HasTypedField<EJson::Array>(TEXT("AdditionalFeaturePacks")) == true)
872   Объявляет — UEnum* DetailEnum = FindObjectChecked<UEnum>(nullptr, TEXT("/Script/AddContentDialog.EFeaturePackDetailLevel"));
873   Перебор — for (TSharedPtr<FJsonValue> AdditionalFeaturePackValue : ManifestObject->GetArrayField(TEXT("AdditionalFeaturePacks")))
875     Объявляет — TSharedPtr<FJsonObject> EachAdditionalPack = AdditionalFeaturePackValue->AsObject();
876     Объявляет — FString MountName = EachAdditionalPack->GetStringField(TEXT("MountName"));
878     Объявляет — TArray<EFeaturePackDetailLevel> Levels;
879     Перебор — for (TSharedPtr<FJsonValue> DetailValue : EachAdditionalPack->GetArrayField(TEXT("DetailLevels")))
881       Объявляет — const FString DetailString = DetailValue->AsString();
882       Объявляет — int32 eValue = DetailEnum->GetValueByName(FName(*DetailString));
883       Объявляет — EFeaturePackDetailLevel EachLevel = eValue != INDEX_NONE ? (EFeaturePackDetailLevel)eValue : EFeaturePackDetailLevel::Standard;
884       Вызывает Levels.AddUnique(EachLevel)
886     Вызывает AdditionalFeaturePacks.Add(FFeaturePackLevelSet(MountName,Levels))
890 Записывает в bPackValid значение true
891 Возвращает true
```

<a id="sym-996364"></a>

## FFeaturePackContentSource::LoadFeaturePackImageData

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 894 · function

```
bool FFeaturePackContentSource::LoadFeaturePackImageData()
```

AST · строки 894–921

```
896 Объявляет — TSharedPtr<TArray<uint8>> IconImageData = MakeShareable(new TArray<uint8>());
897 Объявляет — FString ThumbnailFile = FPaths::Combine(*MountPoint, TEXT("Media"), *IconFilename);
898 Если (FFileHelper::LoadFileToArray( *IconImageData.Get(),*ThumbnailFile ) == true)
900   Записывает в IconData значение MakeShareable(new FImageData(IconFilename, IconImageData))
902 Иначе
904   Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Cannot find thumbnail %s."), *FeaturePackPath, *ThumbnailFile))
908 Перебор — for (const TSharedPtr<FJsonValue>& ScreenshotFilename : ScreenshotFilenameArray)
910   Объявляет — TSharedPtr<TArray<uint8>> SingleScreenshotData = MakeShareable(new TArray<uint8>);
911   Если (FFileHelper::LoadFileToArray(*SingleScreenshotData.Get(), *FPaths::Combine(*MountPoint, TEXT("Media"), *ScreenshotFilename->AsString()) ))
913     Вызывает ScreenshotData.Add(MakeShareable(new FImageData(ScreenshotFilename->AsString(), SingleScreenshotData)))
915   Иначе
917     Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Cannot find screenshot %s."), *FeaturePackPath, *ScreenshotFilename->AsString()))
920 Возвращает true
```

<a id="sym-996365"></a>

## FFeaturePackContentSource::LoadFeaturePackImageDataFromPackFile

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSource.cpp, строка 923 · function

```
bool FFeaturePackContentSource::LoadFeaturePackImageDataFromPackFile(FPakPlatformFile & PakPlatformFile)
```

AST · строки 923–953

```
925 Объявляет — bool bAllImagesValid = true;
926 Объявляет — TSharedPtr<TArray<uint8>> IconImageData = MakeShareable(new TArray<uint8>());
927 Объявляет — FString ThumbnailFile = FPaths::Combine(*MountPoint, TEXT("Media"), *IconFilename);
928 Если (LoadPakFileToBuffer(PakPlatformFile, ThumbnailFile, *IconImageData) == true)
930   Записывает в IconData значение MakeShareable(new FImageData(IconFilename, IconImageData))
932 Иначе
934   Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Cannot find thumbnail %s."), *FeaturePackPath, *ThumbnailFile))
935   Записывает в bAllImagesValid значение false
939 Перебор — for (const TSharedPtr<FJsonValue>& ScreenshotFilename : ScreenshotFilenameArray)
941   Объявляет — TSharedPtr<TArray<uint8>> SingleScreenshotData = MakeShareable(new TArray<uint8>);
942   Если (LoadPakFileToBuffer(PakPlatformFile, FPaths::Combine(*MountPoint, TEXT("Media"), *ScreenshotFilename->AsString()), *SingleScreenshotData))
944     Вызывает ScreenshotData.Add(MakeShareable(new FImageData(ScreenshotFilename->AsString(), SingleScreenshotData)))
946   Иначе
948     Вызывает RecordAndLogError(FString::Printf(TEXT("Error in Feature pack %s. Cannot find screenshot %s."), *FeaturePackPath, *ScreenshotFilename->AsString()))
949     Записывает в bAllImagesValid значение false
952 Возвращает bAllImagesValid
```

<a id="sym-996366"></a>

## FFillArrayDirectoryVisitor::Visit

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 22 · function

```
bool FFillArrayDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 22–33

```
24 Если (bIsDirectory)
26   Вызывает Directories.Add(FilenameOrDirectory)
28 Иначе
30   Вызывает Files.Add(FilenameOrDirectory)
32 Возвращает true
```

<a id="sym-996367"></a>

## FFeaturePackContentSourceProvider::FFeaturePackContentSourceProvider

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 39 · function

```
FFeaturePackContentSourceProvider::FFeaturePackContentSourceProvider()
```

AST · строки 39–46

```
41 Записывает в FeaturePackPath значение FPaths::FeaturePackDir()
42 Записывает в EnterpriseFeaturePackPath значение FPaths::EnterpriseFeaturePackDir()
43 Записывает в TemplatePath значение FPaths::RootDir() + TEXT("Templates/")
44 Записывает в EnterpriseTemplatePath значение FPaths::EnterpriseDir() + TEXT("Templates/")
45 Вызывает StartUpDirectoryWatcher()
```

<a id="sym-996368"></a>

## FFeaturePackContentSourceProvider::GetContentSources

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 48 · function

```
const TArray<TSharedRef<IContentSource>> & FFeaturePackContentSourceProvider::GetContentSources() const
```

Границы Ctags · строки 48–58

```
50 Если (!bAreContentSourcesUpToDate)
53   Объявляет — FFeaturePackContentSourceProvider* MutableThis = const_cast<FFeaturePackContentSourceProvider*>(this);
54   Вызывает MutableThis->RefreshFeaturePacks()
57 Возвращает ContentSources
```

<a id="sym-996369"></a>

## FFeaturePackContentSourceProvider::SetContentSourcesChanged

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 60 · function

```
void FFeaturePackContentSourceProvider::SetContentSourcesChanged(FOnContentSourcesChanged OnContentSourcesChangedIn)
```

Выполняет присваивание OnContentSourcesChanged из OnContentSourcesChangedIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в OnContentSourcesChanged значение OnContentSourcesChangedIn
```

<a id="sym-996370"></a>

## FFeaturePackContentSourceProvider::StartUpDirectoryWatcher

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 65 · function

```
void FFeaturePackContentSourceProvider::StartUpDirectoryWatcher()
```

AST · строки 65–83

```
67 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
68 Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
69 Если (DirectoryWatcher)
72   Вызывает IFileManager::Get().MakeDirectory(*FeaturePackPath)
73   Записывает в DirectoryChangedDelegate значение IDirectoryWatcher::FDirectoryChanged::CreateRaw(this, &FFeaturePackContentSourceProvider::OnFeaturePackDirectoryChanged)
74   Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(FeaturePackPath, DirectoryChangedDelegate, DirectoryChangedDelegateHandle)
76   Если (IFileManager::Get().DirectoryExists(*FPaths::EnterpriseDir()))
79     Вызывает IFileManager::Get().MakeDirectory(*EnterpriseFeaturePackPath)
80     Вызывает DirectoryWatcher->RegisterDirectoryChangedCallback_Handle(EnterpriseFeaturePackPath, DirectoryChangedDelegate, DirectoryChangedDelegateHandle)
```

<a id="sym-996371"></a>

## FFeaturePackContentSourceProvider::ShutDownDirectoryWatcher

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 85 · function

```
void FFeaturePackContentSourceProvider::ShutDownDirectoryWatcher()
```

AST · строки 85–94

```
87 Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::LoadModuleChecked<FDirectoryWatcherModule>( TEXT( "DirectoryWatcher" ) );
88 Объявляет — IDirectoryWatcher* DirectoryWatcher = DirectoryWatcherModule.Get();
89 Если ( DirectoryWatcher )
91   Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(FeaturePackPath, DirectoryChangedDelegateHandle)
92   Вызывает DirectoryWatcher->UnregisterDirectoryChangedCallback_Handle(EnterpriseFeaturePackPath, DirectoryChangedDelegateHandle)
```

<a id="sym-996372"></a>

## FFeaturePackContentSourceProvider::OnFeaturePackDirectoryChanged

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 96 · function

```
void FFeaturePackContentSourceProvider::OnFeaturePackDirectoryChanged(const TArray<FFileChangeData> & FileChanges)
```

Выполняет присваивание bAreContentSourcesUpToDate из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в bAreContentSourcesUpToDate значение false
```

<a id="sym-996373"></a>

## FFeaturePackCompareSortKey::operator ()

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 104 · function

```
bool FFeaturePackCompareSortKey::operator ()(TSharedRef<IContentSource> const & A,TSharedRef<IContentSource> const & B) const
```

AST · строки 104–104

```
104 Возвращает A->GetSortKey() < B->GetSortKey()
```

<a id="sym-996374"></a>

## FFeaturePackContentSourceProvider::RefreshFeaturePacks

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 107 · function

```
void FFeaturePackContentSourceProvider::RefreshFeaturePacks()
```

AST · строки 107–156

```
109 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FFeaturePackContentSourceProvider::RefreshFeaturePacks)
111 Вызывает ContentSources.Empty()
114 Объявляет — IPlatformFile &PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
115 Объявляет — FFillArrayDirectoryVisitor DirectoryVisitor;
116 Вызывает PlatformFile.IterateDirectory(*FeaturePackPath, DirectoryVisitor)
117 Вызывает PlatformFile.IterateDirectory(*EnterpriseFeaturePackPath, DirectoryVisitor)
118 Перебор — for ( auto FeaturePackFile : DirectoryVisitor.Files )
120   Если ( FeaturePackFile.EndsWith(TEXT(".upack")) == true)
122     Объявляет — TUniquePtr<FFeaturePackContentSource> NewContentSource = MakeUnique<FFeaturePackContentSource>(FeaturePackFile);
123     Если (NewContentSource->IsDataValid())
125       Вызывает ContentSources.Add(MakeShareable(NewContentSource.Release()))
131 Объявляет — FFillArrayDirectoryVisitor TemplateDirectoryVisitor;
132 Вызывает PlatformFile.IterateDirectoryRecursively(*TemplatePath, TemplateDirectoryVisitor)
133 Вызывает PlatformFile.IterateDirectoryRecursively(*EnterpriseTemplatePath, TemplateDirectoryVisitor)
134 Перебор — for (auto TemplatePackFile: TemplateDirectoryVisitor.Files)
136   Объявляет — FString ThisPackRoot = FPaths::GetPath(TemplatePackFile);
137   Если (ThisPackRoot.EndsWith(TEXT("FeaturePack")) == true)
139     Если (TemplatePackFile.EndsWith(TEXT("manifest.json")) == true)
141       Объявляет — TUniquePtr<FFeaturePackContentSource> NewContentSource = MakeUnique<FFeaturePackContentSource>(TemplatePackFile);
142       Если (NewContentSource->IsDataValid())
144         Вызывает ContentSources.Add(MakeShareable(NewContentSource.Release()))
150 Вызывает ContentSources.Sort(FFeaturePackCompareSortKey())
151 Записывает в bAreContentSourcesUpToDate значение true
154 Вызывает check(IsInGameThread())
155 Вызывает OnContentSourcesChanged.ExecuteIfBound()
```

<a id="sym-996375"></a>

## FFeaturePackContentSourceProvider::~FFeaturePackContentSourceProvider

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.cpp, строка 158 · function

```
FFeaturePackContentSourceProvider::~FFeaturePackContentSourceProvider()
```

Передаёт управление ShutDownDirectoryWatcher без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает ShutDownDirectoryWatcher()
```

<a id="sym-996376"></a>

## FFeaturePackContentSourceProvider::FFeaturePackContentSourceProvider

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 18 · prototype

```
FFeaturePackContentSourceProvider::FFeaturePackContentSourceProvider()
```

[Разбор связанной реализации](symbols-0997.md#sym-996367)

<a id="sym-996377"></a>

## FFeaturePackContentSourceProvider::GetContentSources

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 19 · prototype

```
const TArray<TSharedRef<IContentSource>> & FFeaturePackContentSourceProvider::GetContentSources() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996368)

<a id="sym-996378"></a>

## FFeaturePackContentSourceProvider::SetContentSourcesChanged

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 20 · prototype

```
void FFeaturePackContentSourceProvider::SetContentSourcesChanged(FOnContentSourcesChanged OnContentSourcesChangedIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996369)

<a id="sym-996379"></a>

## FFeaturePackContentSourceProvider::~FFeaturePackContentSourceProvider

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 22 · prototype

```
FFeaturePackContentSourceProvider::~FFeaturePackContentSourceProvider()
```

[Разбор связанной реализации](symbols-0997.md#sym-996375)

<a id="sym-996380"></a>

## FFeaturePackContentSourceProvider::StartUpDirectoryWatcher

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 26 · prototype

```
void FFeaturePackContentSourceProvider::StartUpDirectoryWatcher()
```

[Разбор связанной реализации](symbols-0997.md#sym-996370)

Комментарий исходника

```
Starts the directory watcher for the feature pack directory.
```

<a id="sym-996381"></a>

## FFeaturePackContentSourceProvider::ShutDownDirectoryWatcher

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 29 · prototype

```
void FFeaturePackContentSourceProvider::ShutDownDirectoryWatcher()
```

[Разбор связанной реализации](symbols-0997.md#sym-996371)

Комментарий исходника

```
Shuts down the directory watcher for the feature pack directory.
```

<a id="sym-996382"></a>

## FFeaturePackContentSourceProvider::OnFeaturePackDirectoryChanged

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 32 · prototype

```
void FFeaturePackContentSourceProvider::OnFeaturePackDirectoryChanged(const TArray<FFileChangeData> & FileChanges)
```

[Разбор связанной реализации](symbols-0997.md#sym-996372)

Комментарий исходника

```
Delegate to handle whenever the feature pack directory changes on disk.
```

<a id="sym-996383"></a>

## FFeaturePackContentSourceProvider::RefreshFeaturePacks

Source/Editor/AddContentDialog/Private/ContentSourceProviders/FeaturePack/FeaturePackContentSourceProvider.h, строка 35 · prototype

```
void FFeaturePackContentSourceProvider::RefreshFeaturePacks()
```

[Разбор связанной реализации](symbols-0997.md#sym-996374)

Комментарий исходника

```
Rebuilds the feature pack array and calls the change notification delegate.
```

<a id="sym-996384"></a>

## FImageData::FImageData

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 30 · function

```
FImageData::FImageData(FString InName,TSharedPtr<TArray<uint8>> InData)
```

AST · строки 30–34

```
32 Записывает в Name значение InName
33 Записывает в Data значение InData
```

<a id="sym-996385"></a>

## FImageData::GetName

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 37 · function

```
const FString FImageData::GetName() const
```

AST · строки 37–40

```
39 Возвращает Name
```

<a id="sym-996386"></a>

## FImageData::GetData

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 43 · function

```
const TSharedPtr<TArray<uint8>> & FImageData::GetData() const
```

Границы Ctags · строки 43–46

```
45 Возвращает Data
```

<a id="sym-996387"></a>

## FLocalizedText::FLocalizedText

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 57 · function

```
FLocalizedText::FLocalizedText()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-996388"></a>

## FLocalizedText::FLocalizedText

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 64 · function

```
FLocalizedText::FLocalizedText(FString InTwoLetterLanguage,FText InText)
```

AST · строки 64–68

```
66 Записывает в TwoLetterLanguage значение InTwoLetterLanguage
67 Записывает в Text значение InText
```

<a id="sym-996389"></a>

## FLocalizedText::GetTwoLetterLanguage

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 71 · function

```
const FString & FLocalizedText::GetTwoLetterLanguage() const
```

Границы Ctags · строки 71–74

```
73 Возвращает TwoLetterLanguage
```

<a id="sym-996390"></a>

## FLocalizedText::GetText

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 77 · function

```
FText FLocalizedText::GetText() const
```

AST · строки 77–80

```
79 Возвращает Text
```

<a id="sym-996391"></a>

## IContentSource::~IContentSource

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 91 · prototype

```
IContentSource::~IContentSource()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-996392"></a>

## IContentSource::GetLocalizedNames

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 94 · prototype

```
const TArray<FLocalizedText> & IContentSource::GetLocalizedNames() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996393"></a>

## IContentSource::GetLocalizedDescriptions

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 97 · prototype

```
const TArray<FLocalizedText> & IContentSource::GetLocalizedDescriptions() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996394"></a>

## IContentSource::GetCategories

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 100 · prototype

```
const TArray<EContentSourceCategory> & IContentSource::GetCategories() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996395"></a>

## IContentSource::GetIconData

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 103 · prototype

```
TSharedPtr<FImageData> IContentSource::GetIconData() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996396"></a>

## IContentSource::GetScreenshotData

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 106 · prototype

```
const TArray<TSharedPtr<FImageData>> & IContentSource::GetScreenshotData() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996397"></a>

## IContentSource::GetLocalizedAssetTypes

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 109 · prototype

```
const TArray<FLocalizedText> & IContentSource::GetLocalizedAssetTypes() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996398"></a>

## IContentSource::GetClassTypesUsed

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 112 · prototype

```
const FString & IContentSource::GetClassTypesUsed() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996399"></a>

## IContentSource::GetSortKey

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 115 · prototype

```
const FString & IContentSource::GetSortKey() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996400"></a>

## IContentSource::InstallToProject

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 120 · prototype

```
bool IContentSource::InstallToProject(FString InstallPath)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996401"></a>

## IContentSource::IsDataValid

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 123 · prototype

```
bool IContentSource::IsDataValid() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996402"></a>

## IContentSource::GetIdent

Source/Editor/AddContentDialog/Private/IContentSource.h, строка 126 · prototype

```
const FString & IContentSource::GetIdent() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996403"></a>

## IContentSourceProvider::DECLARE_DELEGATE

Source/Editor/AddContentDialog/Private/IContentSourceProvider.h, строка 12 · prototype

```
IContentSourceProvider::DECLARE_DELEGATE(FOnContentSourcesChanged)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentSourcesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-996404"></a>

## IContentSourceProvider::GetContentSources

Source/Editor/AddContentDialog/Private/IContentSourceProvider.h, строка 16 · prototype

```
const TArray<TSharedRef<IContentSource>> & IContentSourceProvider::GetContentSources() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996405"></a>

## IContentSourceProvider::SetContentSourcesChanged

Source/Editor/AddContentDialog/Private/IContentSourceProvider.h, строка 19 · prototype

```
void IContentSourceProvider::SetContentSourcesChanged(FOnContentSourcesChanged OnContentSourcesChangedIn)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996406"></a>

## IContentSourceProvider::~IContentSourceProvider

Source/Editor/AddContentDialog/Private/IContentSourceProvider.h, строка 21 · prototype

```
IContentSourceProvider::~IContentSourceProvider()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-996407"></a>

## SAddContentDialog::Construct

Source/Editor/AddContentDialog/Private/SAddContentDialog.cpp, строка 15 · function

```
void SAddContentDialog::Construct(const FArguments & InArgs)
```

AST · строки 15–32

```
18 Вызывает SWindow::Construct(SWindow::FArguments() .Title(LOCTEXT("AddContentDialogTitle", "Add Content to the Project")) .SizingRule(ESizingRule::UserSized) .ClientSize(FVector2D(900, 500)) .SupportsMinimize(false) .SupportsMaximize(false) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) .Padding(FMargin(10,0)) [ SNew(SAddContentWidget) ] ])
```

<a id="sym-996408"></a>

## SAddContentDialog::~SAddContentDialog

Source/Editor/AddContentDialog/Private/SAddContentDialog.cpp, строка 34 · function

```
SAddContentDialog::~SAddContentDialog()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-996409"></a>

## SAddContentDialog::SLATE_BEGIN_ARGS

Source/Editor/AddContentDialog/Private/SAddContentDialog.h, строка 12 · function

```
SAddContentDialog::SLATE_BEGIN_ARGS(SWindow)
```

AST · строки 12–13

```
13 Пустое тело функции.
```

<a id="sym-996410"></a>

## SAddContentDialog::~SAddContentDialog

Source/Editor/AddContentDialog/Private/SAddContentDialog.h, строка 17 · prototype

```
SLATE_END_ARGS () SAddContentDialog::~SAddContentDialog()
```

Реализация для этой записи пока не установлена.

<a id="sym-996411"></a>

## SAddContentDialog::Construct

Source/Editor/AddContentDialog/Private/SAddContentDialog.h, строка 19 · prototype

```
void SAddContentDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0997.md#sym-996407)

<a id="sym-996412"></a>

## SGenericThumbnailTile::SLATE_BEGIN_ARGS

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 62 · function

```
SGenericThumbnailTile::SLATE_BEGIN_ARGS(SGenericThumbnailTile)
```

AST · строки 62–66

```
63 Инициализирует — : _ThumbnailSize(102, 102) , _ThumbnailPadding(FMargin(5.0f, 0)) , _IsSelected(false)
66 Пустое тело функции.
```

<a id="sym-996413"></a>

## SGenericThumbnailTile::SLATE_ATTRIBUTE

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 67 · function

```
SGenericThumbnailTile::SLATE_ATTRIBUTE(const FSlateBrush *,Image)
```

Границы Ctags · строки 67–166

```
79 Записывает в Image значение InArgs._Image
80 Записывает в Text значение InArgs._DisplayName
81 Записывает в IsSelected значение InArgs._IsSelected
83 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Thumbnail + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(InArgs._ThumbnailSize.X) .HeightOverride(InArgs._ThumbnailSize.Y) [ SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(Image) .DesiredSizeOverride(InArgs._ImageSize) ] ] ] // Name + SVerticalBox::Slot() [ SNew(SBorder) .Padding(InArgs._ThumbnailPadding) .VAlign(VAlign_Top) .Padding(FMargin(3.0f, 3.0f)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground")) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("ProjectBrowser.ProjectTile.Font")) .AutoWrapText(true) .LineBreakPolicy(FBreakIterator::CreateWordBreakIterator()) .Text(InArgs._DisplayName) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.Foreground")) ] ] ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image_Lambda ( [this]() { const bool bSelected = IsSelected.Get(); const bool bHovered = IsHovered(); if (bSelected && bHovered) { static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder"); return FAppStyle::Get().GetBrush(SelectedHover); } else if (bSelected) { static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder"); return FAppStyle::Get().GetBrush(Selected); } else if (bHovered) { static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder"); return FAppStyle::Get().GetBrush(Hovered); } return FStyleDefaults::GetNoBrush(); } ) ] ] ]
```

<a id="sym-996414"></a>

## SGenericThumbnailTile::SLATE_ATTRIBUTE::__anon79104ff40102

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 140 · function

```
SGenericThumbnailTile::SLATE_ATTRIBUTE::__anon79104ff40102()
```

Лямбда AST · строки 140–161

```
139 Захват лямбды — [this]
141 Объявляет — const bool bSelected = IsSelected.Get();
142 Объявляет — const bool bHovered = IsHovered();
144 Если (bSelected && bHovered)
146   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
147   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
149 Иначе
149   Если (bSelected)
151     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
152     Возвращает FAppStyle::Get().GetBrush(Selected)
154   Иначе
154     Если (bHovered)
156       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
157       Возвращает FAppStyle::Get().GetBrush(Hovered)
160 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-996415"></a>

## SAddContentWidget::Construct

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 175 · function

```
void SAddContentWidget::Construct(const FArguments & InArgs)
```

AST · строки 175–271

```
177 Записывает в ViewModel значение FAddContentWidgetViewModel::CreateShared()
178 Вызывает ViewModel->SetOnCategoriesChanged(FAddContentWidgetViewModel::FOnCategoriesChanged::CreateSP( this, &SAddContentWidget::CategoriesChanged))
180 Вызывает ViewModel->SetOnContentSourcesChanged(FAddContentWidgetViewModel::FOnContentSourcesChanged::CreateSP( this, &SAddContentWidget::ContentSourcesChanged))
182 Вызывает ViewModel->SetOnSelectedContentSourceChanged(FAddContentWidgetViewModel::FOnSelectedContentSourceChanged::CreateSP( this, &SAddContentWidget::SelectedContentSourceChanged))
185 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) // Content Source Tiles + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0, 10, 0, 16)) .HAlign(HAlign_Center) [ SAssignNew(CategoryTabsContainer, SBox) [ CreateCategoryTabs() ] ] // Content Source Filter + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0, 0, 0, 8)) [ SAssignNew(SearchBoxPtr, SSearchBox) .OnTextChanged(this, &SAddContentWidget::SearchTextChanged) ] // Content Source Tile View + SVerticalBox::Slot() [ CreateContentSourceTileView() ] ] // Splitter + SHorizontalBox::Slot() .Padding(FMargin(18, 0, 0, 0)) .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(2.0f) ] // Content Source Details + SHorizontalBox::Slot() [ SAssignNew(ContentSourceDetailContainer, SBox) [ CreateContentSourceDetail(ViewModel->GetSelectedContentSource()) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ] + SVerticalBox::Slot() .AutoHeight() .Padding(0, 16, 0, 16) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .OnClicked(this, &SAddContentWidget::AddButtonClicked) .Text(LOCTEXT("AddToProjectButton", "Add to Project")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ SNew(SButton) .TextStyle(FAppStyle::Get(), "DialogButtonText") .OnClicked(this, &SAddContentWidget::CancelButtonClicked) .Text(LOCTEXT("Cancel", "Cancel")) ] ] ]
```

<a id="sym-996416"></a>

## SAddContentWidget::GetContentSourcesToAdd

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 273 · function

```
const TArray<TSharedPtr<IContentSource>> * SAddContentWidget::GetContentSourcesToAdd()
```

Применяет унарный оператор & к ContentSourcesToAdd и возвращает результат.

AST · строки 273–276

```
275 Возвращает &ContentSourcesToAdd
```

<a id="sym-996417"></a>

## SAddContentWidget::CreateCategoryTabs

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 278 · function

```
TSharedRef<SWidget> SAddContentWidget::CreateCategoryTabs()
```

AST · строки 278–298

```
280 Объявляет — TSharedRef<SSegmentedControl<FCategoryViewModel>> CategoriesWidget = SNew(SSegmentedControl<FCategoryViewModel>) .OnValueChanged(this, &SAddContentWidget::OnSelectedCategoryChanged) .Value(this, &SAddContentWidget::GetSelectedCategory) .TextStyle(FAppStyle::Get(), "DialogButtonText") .MaxSegmentsPerLine(3);
287 Объявляет — const bool bRebuildChildren = false;
288 Объявляет — int32 Index = 0;
289 Перебор — for (const FCategoryViewModel& Category : ViewModel->GetCategories())
291   Вызывает CategoriesWidget->AddSlot(Category, bRebuildChildren) .Text(Category.GetText())
295 Вызывает CategoriesWidget->RebuildChildren()
297 Возвращает CategoriesWidget
```

<a id="sym-996418"></a>

## SAddContentWidget::CreateContentSourceTileView

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 300 · function

```
TSharedRef<SWidget> SAddContentWidget::CreateContentSourceTileView()
```

AST · строки 300–314

```
302 Вызывает SAssignNew(ContentSourceTileView, STileView<TSharedPtr<FContentSourceViewModel>>) .ListItemsSource(ViewModel->GetContentSources()) .OnGenerateTile(this, &SAddContentWidget::CreateContentSourceIconTile) .OnSelectionChanged(this, &SAddContentWidget::ContentSourceTileViewSelectionChanged) .ClearSelectionOnClick(false) .ItemAlignment(EListItemAlignment::LeftAligned) .ItemWidth(102) .ItemHeight(153) .SelectionMode(ESelectionMode::Single)
312 Вызывает ContentSourceTileView->SetSelection(ViewModel->GetSelectedContentSource(), ESelectInfo::Direct)
313 Возвращает ContentSourceTileView.ToSharedRef()
```

<a id="sym-996419"></a>

## SAddContentWidget::CreateContentSourceIconTile

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 316 · function

```
TSharedRef<ITableRow> SAddContentWidget::CreateContentSourceIconTile(TSharedPtr<FContentSourceViewModel> ContentSource,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 316–330

```
318 Объявляет — TWeakPtr<FContentSourceViewModel> ContentSourceWeakPtr = ContentSource;
320 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .Padding(2.0f) [ SNew(SGenericThumbnailTile) .Image(ContentSource->GetIconBrush().Get()) .DisplayName(ContentSource->GetName()) .IsSelected_Lambda([ContentSourceWeakPtr, this] { return ViewModel->GetSelectedContentSource() == ContentSourceWeakPtr; }) ]
```

<a id="sym-996420"></a>

## SAddContentWidget::CreateContentSourceIconTile::__anon79104ff40202

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 328 · function

```
SAddContentWidget::CreateContentSourceIconTile::__anon79104ff40202
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [ContentSourceWeakPtr, this]
328 Возвращает ViewModel->GetSelectedContentSource() == ContentSourceWeakPtr
```

<a id="sym-996421"></a>

## SAddContentWidget::CreateContentSourceDetail

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 332 · function

```
TSharedRef<SWidget> SAddContentWidget::CreateContentSourceDetail(TSharedPtr<FContentSourceViewModel> ContentSource)
```

AST · строки 332–402

```
334 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
335 Если (ContentSource.IsValid())
337   Операция — VerticalBox->AddSlot() [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(FMargin(0, 0, 0, 5)) .HAlign(EHorizontalAlignment::HAlign_Left) [ CreateScreenshotCarousel(ContentSource) ] +SScrollBox::Slot() .Padding(FMargin(10, 0, 0, 5)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Font(FAppStyle::Get().GetFontStyle("HeadingExtraSmall")) .ColorAndOpacity(FStyleColors::ForegroundHover) .Text(ContentSource->GetName()) .AutoWrapText(true) ] + SScrollBox::Slot() .Padding(FMargin(10, 0, 0, 5)) [ SNew(STextBlock) .Text(ContentSource->GetDescription()) .AutoWrapText(true) ] + SScrollBox::Slot() .Padding(FMargin(10, 0, 0, 0)) [ SNew(STextBlock) .Visibility(ContentSource->GetAssetTypes().IsEmpty() == false ? EVisibility::Visible : EVisibility::Collapsed) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("FeaturePackAssetReferences", "Asset Types Used")) ] + SScrollBox::Slot() .Padding(FMargin(10, 0, 0, 5)) [ SNew(STextBlock) .Text(ContentSource->GetAssetTypes()) .Visibility(ContentSource->GetAssetTypes().IsEmpty() == false ? EVisibility::Visible : EVisibility::Collapsed) .AutoWrapText(true) ] + SScrollBox::Slot() .Padding(FMargin(10, 0, 0, 0)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Visibility(ContentSource->GetClassTypes().IsEmpty() == false ? EVisibility::Visible : EVisibility::Collapsed) .Text(LOCTEXT("FeaturePackClassReferences", "Class Types Used")) ] + SScrollBox::Slot() .Padding(FMargin(10, 0, 0, 5)) [ SNew(STextBlock) .Text(FText::FromStringView(ContentSource->GetClassTypes())) .Visibility(ContentSource->GetClassTypes().IsEmpty() == false ? EVisibility::Visible : EVisibility::Collapsed) .AutoWrapText(true) ] ]
401 Возвращает VerticalBox
```

<a id="sym-996422"></a>

## SAddContentWidget::CreateScreenshotCarousel

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 404 · function

```
TSharedRef<SWidget> SAddContentWidget::CreateScreenshotCarousel(TSharedPtr<FContentSourceViewModel> ContentSource)
```

AST · строки 404–411

```
406 Возвращает SNew(SWidgetCarouselWithNavigation<TSharedPtr<FSlateBrush>>) .NavigationBarStyle(FWidgetCarouselModuleStyle::Get(), "CarouselNavigationBar") .NavigationButtonStyle(FWidgetCarouselModuleStyle::Get(), "CarouselNavigationButton") .OnGenerateWidget(this, &SAddContentWidget::CreateScreenshotWidget) .WidgetItemsSource(&ContentSource->GetScreenshotBrushes())
```

<a id="sym-996423"></a>

## SAddContentWidget::SearchTextChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 413 · function

```
void SAddContentWidget::SearchTextChanged(const FText & SearchText)
```

AST · строки 413–417

```
415 Вызывает ViewModel->SetSearchText(SearchText)
416 Вызывает SearchBoxPtr->SetError(ViewModel->GetSearchErrorText())
```

<a id="sym-996424"></a>

## SAddContentWidget::ContentSourceTileViewSelectionChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 419 · function

```
void SAddContentWidget::ContentSourceTileViewSelectionChanged(TSharedPtr<FContentSourceViewModel> SelectedContentSource,ESelectInfo::Type SelectInfo)
```

Передаёт управление ViewModel->SetSelectedContentSource с аргументами  SelectedContentSource . Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает ViewModel->SetSelectedContentSource( SelectedContentSource )
```

<a id="sym-996425"></a>

## SAddContentWidget::AddButtonClicked

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 424 · function

```
FReply SAddContentWidget::AddButtonClicked()
```

AST · строки 424–431

```
426 Если (ViewModel->GetSelectedContentSource().IsValid())
428   Вызывает ViewModel->GetSelectedContentSource()->GetContentSource()->InstallToProject( "/Game" )
430 Возвращает FReply::Handled()
```

<a id="sym-996426"></a>

## SAddContentWidget::CancelButtonClicked

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 433 · function

```
FReply SAddContentWidget::CancelButtonClicked()
```

AST · строки 433–440

```
435 Объявляет — TSharedPtr<SWindow> MyWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
437 Вызывает MyWindow->RequestDestroyWindow()
439 Возвращает FReply::Handled()
```

<a id="sym-996427"></a>

## SAddContentWidget::OnSelectedCategoryChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 442 · function

```
void SAddContentWidget::OnSelectedCategoryChanged(FCategoryViewModel SelectedCategory)
```

Передаёт управление ViewModel->SetSelectedCategory с аргументами SelectedCategory. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает ViewModel->SetSelectedCategory(SelectedCategory)
```

<a id="sym-996428"></a>

## SAddContentWidget::GetSelectedCategory

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 447 · function

```
FCategoryViewModel SAddContentWidget::GetSelectedCategory() const
```

Возвращает результат ViewModel->GetSelectedCategory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает ViewModel->GetSelectedCategory()
```

<a id="sym-996429"></a>

## SAddContentWidget::CreateScreenshotWidget

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 452 · function

```
TSharedRef<SWidget> SAddContentWidget::CreateScreenshotWidget(TSharedPtr<FSlateBrush> ScreenshotBrush)
```

AST · строки 452–456

```
454 Возвращает SNew(SImage) .Image(ScreenshotBrush.Get())
```

<a id="sym-996430"></a>

## SAddContentWidget::CategoriesChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 458 · function

```
void SAddContentWidget::CategoriesChanged()
```

AST · строки 458–461

```
460 Вызывает CategoryTabsContainer->SetContent(CreateCategoryTabs())
```

<a id="sym-996431"></a>

## SAddContentWidget::ContentSourcesChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 463 · function

```
void SAddContentWidget::ContentSourcesChanged()
```

Передаёт управление ContentSourceTileView->RequestListRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает ContentSourceTileView->RequestListRefresh()
```

<a id="sym-996432"></a>

## SAddContentWidget::SelectedContentSourceChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 468 · function

```
void SAddContentWidget::SelectedContentSourceChanged()
```

AST · строки 468–472

```
470 Вызывает ContentSourceTileView->SetSelection(ViewModel->GetSelectedContentSource(), ESelectInfo::Direct)
471 Вызывает ContentSourceDetailContainer->SetContent(CreateContentSourceDetail(ViewModel->GetSelectedContentSource()))
```

<a id="sym-996433"></a>

## SAddContentWidget::~SAddContentWidget

Source/Editor/AddContentDialog/Private/SAddContentWidget.cpp, строка 474 · function

```
SAddContentWidget::~SAddContentWidget()
```

AST · строки 474–476

```
475 Пустое тело функции.
```

<a id="sym-996434"></a>

## SAddContentWidget::DECLARE_DELEGATE

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 36 · prototype

```
SAddContentWidget::DECLARE_DELEGATE(FOnAddListChanged)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-996435"></a>

## SAddContentWidget::SLATE_BEGIN_ARGS

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 38 · function

```
SAddContentWidget::SLATE_BEGIN_ARGS(SAddContentWidget)
```

AST · строки 38–39

```
39 Пустое тело функции.
```

<a id="sym-996436"></a>

## SAddContentWidget::~SAddContentWidget

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 43 · prototype

```
SLATE_END_ARGS () SAddContentWidget::~SAddContentWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-996437"></a>

## SAddContentWidget::Construct

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 45 · prototype

```
void SAddContentWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0997.md#sym-996415)

<a id="sym-996438"></a>

## SAddContentWidget::GetContentSourcesToAdd

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 48 · prototype

```
const TArray<TSharedPtr<IContentSource>> * SAddContentWidget::GetContentSourcesToAdd()
```

[Разбор связанной реализации](symbols-0997.md#sym-996416)

Комментарий исходника

```
Gets the content sources which have been selected by the user for addition to the project
```

<a id="sym-996439"></a>

## SAddContentWidget::CreateCategoryTabs

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 52 · prototype

```
TSharedRef<SWidget> SAddContentWidget::CreateCategoryTabs()
```

[Разбор связанной реализации](symbols-0997.md#sym-996417)

Комментарий исходника

```
Creates a strip of tabs which display and allow selecting categories.
```

<a id="sym-996440"></a>

## SAddContentWidget::CreateContentSourceTileView

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 55 · prototype

```
TSharedRef<SWidget> SAddContentWidget::CreateContentSourceTileView()
```

[Разбор связанной реализации](symbols-0997.md#sym-996418)

Комментарий исходника

```
Creates a tile view which displays the content sources in the selected category.
```

<a id="sym-996441"></a>

## SAddContentWidget::CreateContentSourceIconTile

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 58 · prototype

```
TSharedRef<ITableRow> SAddContentWidget::CreateContentSourceIconTile(TSharedPtr<FContentSourceViewModel> ContentSource,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0997.md#sym-996419)

Комментарий исходника

```
Creates the widget which represents each content source in the content source tile view.
```

<a id="sym-996442"></a>

## SAddContentWidget::CreateContentSourceDetail

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 61 · prototype

```
TSharedRef<SWidget> SAddContentWidget::CreateContentSourceDetail(TSharedPtr<FContentSourceViewModel> ContentSource)
```

[Разбор связанной реализации](symbols-0997.md#sym-996421)

Комментарий исходника

```
Creates a widget representing detailed information about a single content source.
```

<a id="sym-996443"></a>

## SAddContentWidget::CreateScreenshotCarousel

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 64 · prototype

```
TSharedRef<SWidget> SAddContentWidget::CreateScreenshotCarousel(TSharedPtr<FContentSourceViewModel> ContentSource)
```

[Разбор связанной реализации](symbols-0997.md#sym-996422)

Комментарий исходника

```
Creates a widget carousel for displaying the set of screenshots for a specific content source.
```

<a id="sym-996444"></a>

## SAddContentWidget::CreateScreenshotWidget

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 67 · prototype

```
TSharedRef<SWidget> SAddContentWidget::CreateScreenshotWidget(TSharedPtr<FSlateBrush> ScreenshotBrush)
```

[Разбор связанной реализации](symbols-0997.md#sym-996429)

Комментарий исходника

```
Creates the widget the displays a screenshot in the screenshot carousel.
```

<a id="sym-996445"></a>

## SAddContentWidget::SearchTextChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 70 · prototype

```
void SAddContentWidget::SearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0997.md#sym-996423)

Комментарий исходника

```
Handles the text in the search box changing.
```

<a id="sym-996446"></a>

## SAddContentWidget::ContentSourceTileViewSelectionChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 73 · prototype

```
void SAddContentWidget::ContentSourceTileViewSelectionChanged(TSharedPtr<FContentSourceViewModel> SelectedContentSource,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0997.md#sym-996424)

Комментарий исходника

```
Handles the selection in the content source tile view changing
```

<a id="sym-996447"></a>

## SAddContentWidget::AddButtonClicked

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 76 · prototype

```
FReply SAddContentWidget::AddButtonClicked()
```

[Разбор связанной реализации](symbols-0997.md#sym-996425)

Комментарий исходника

```
Handles the add content to project button being clicked.
```

<a id="sym-996448"></a>

## SAddContentWidget::CancelButtonClicked

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 79 · prototype

```
FReply SAddContentWidget::CancelButtonClicked()
```

[Разбор связанной реализации](symbols-0997.md#sym-996426)

Комментарий исходника

```
Handles the close button being clicked.
```

<a id="sym-996449"></a>

## SAddContentWidget::OnSelectedCategoryChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 82 · prototype

```
void SAddContentWidget::OnSelectedCategoryChanged(FCategoryViewModel SelectedCategory)
```

[Разбор связанной реализации](symbols-0997.md#sym-996427)

Комментарий исходника

```
Handles selected category changing in the UI
```

<a id="sym-996450"></a>

## SAddContentWidget::GetSelectedCategory

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 85 · prototype

```
FCategoryViewModel SAddContentWidget::GetSelectedCategory() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996428)

Комментарий исходника

```
Gets the curerently selected category
```

<a id="sym-996451"></a>

## SAddContentWidget::CategoriesChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 88 · prototype

```
void SAddContentWidget::CategoriesChanged()
```

[Разбор связанной реализации](symbols-0997.md#sym-996430)

Комментарий исходника

```
Handles the available categories changing on the view model.
```

<a id="sym-996452"></a>

## SAddContentWidget::ContentSourcesChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 91 · prototype

```
void SAddContentWidget::ContentSourcesChanged()
```

[Разбор связанной реализации](symbols-0997.md#sym-996431)

Комментарий исходника

```
Handles the available content sources changing on the view model.
```

<a id="sym-996453"></a>

## SAddContentWidget::SelectedContentSourceChanged

Source/Editor/AddContentDialog/Private/SAddContentWidget.h, строка 94 · prototype

```
void SAddContentWidget::SelectedContentSourceChanged()
```

[Разбор связанной реализации](symbols-0997.md#sym-996432)

Комментарий исходника

```
Handles the selected content source changing on the view model.
```

<a id="sym-996454"></a>

## FAddContentWidgetViewModel::FAddContentWidgetViewModel

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 17 · function

```
FAddContentWidgetViewModel::FAddContentWidgetViewModel()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-996455"></a>

## FAddContentWidgetViewModel::CreateShared

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 21 · function

```
TSharedRef<FAddContentWidgetViewModel> FAddContentWidgetViewModel::CreateShared()
```

AST · строки 21–26

```
23 Объявляет — TSharedPtr<FAddContentWidgetViewModel> Shared = MakeShareable(new FAddContentWidgetViewModel());
24 Вызывает Shared->Initialize()
25 Возвращает Shared.ToSharedRef()
```

<a id="sym-996456"></a>

## FAddContentWidgetViewModel::Initialize

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 28 · function

```
void FAddContentWidgetViewModel::Initialize()
```

AST · строки 28–43

```
30 Записывает в ContentSourceFilter значение MakeShared<ContentSourceTextFilter>( ContentSourceTextFilter::FItemToStringArray::CreateSP(this, &FAddContentWidgetViewModel::TransformContentSourceToStrings) )
34 Объявляет — IAddContentDialogModule& AddContentDialogModule = FModuleManager::LoadModuleChecked<IAddContentDialogModule>("AddContentDialog");
36 Перебор — for (const TSharedRef<IContentSourceProvider>& ContentSourceProvider : *AddContentDialogModule.GetContentSourceProviderManager()->GetContentSourceProviders())
38   Вызывает ContentSourceProviders.Add(ContentSourceProvider)
39   Вызывает ContentSourceProvider->SetContentSourcesChanged(FOnContentSourcesChanged::CreateSP(this, &FAddContentWidgetViewModel::ContentSourcesChanged))
42 Вызывает BuildContentSourceViewModels()
```

<a id="sym-996457"></a>

## FAddContentWidgetViewModel::GetCategories

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 45 · function

```
const TArray<FCategoryViewModel> & FAddContentWidgetViewModel::GetCategories() const
```

Границы Ctags · строки 45–48

```
47 Возвращает Categories
```

<a id="sym-996458"></a>

## FAddContentWidgetViewModel::SetOnCategoriesChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 50 · function

```
void FAddContentWidgetViewModel::SetOnCategoriesChanged(FOnCategoriesChanged OnCategoriesChangedIn)
```

Выполняет присваивание OnCategoriesChanged из OnCategoriesChangedIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–53

```
52 Записывает в OnCategoriesChanged значение OnCategoriesChangedIn
```

<a id="sym-996459"></a>

## FAddContentWidgetViewModel::GetSelectedCategory

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 55 · function

```
FCategoryViewModel FAddContentWidgetViewModel::GetSelectedCategory()
```

AST · строки 55–58

```
57 Возвращает SelectedCategory
```

<a id="sym-996460"></a>

## FAddContentWidgetViewModel::SetSelectedCategory

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 60 · function

```
void FAddContentWidgetViewModel::SetSelectedCategory(FCategoryViewModel SelectedCategoryIn)
```

AST · строки 60–65

```
62 Записывает в SelectedCategory значение SelectedCategoryIn
63 Вызывает UpdateFilteredContentSourcesAndSelection(true)
64 Вызывает OnSelectedContentSourceChanged.ExecuteIfBound()
```

<a id="sym-996461"></a>

## FAddContentWidgetViewModel::SetSearchText

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 67 · function

```
void FAddContentWidgetViewModel::SetSearchText(FText SearchTextIn)
```

AST · строки 67–72

```
69 Записывает в SearchText значение SearchTextIn
70 Вызывает ContentSourceFilter->SetRawFilterText(SearchTextIn)
71 Вызывает UpdateFilteredContentSourcesAndSelection(true)
```

<a id="sym-996462"></a>

## FAddContentWidgetViewModel::GetSearchErrorText

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 74 · function

```
FText FAddContentWidgetViewModel::GetSearchErrorText() const
```

Возвращает результат ContentSourceFilter->GetFilterErrorText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает ContentSourceFilter->GetFilterErrorText()
```

<a id="sym-996463"></a>

## FAddContentWidgetViewModel::GetContentSources

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 79 · function

```
const TArray<TSharedPtr<FContentSourceViewModel>> * FAddContentWidgetViewModel::GetContentSources()
```

Применяет унарный оператор & к FilteredContentSourceViewModels и возвращает результат.

AST · строки 79–82

```
81 Возвращает &FilteredContentSourceViewModels
```

<a id="sym-996464"></a>

## FAddContentWidgetViewModel::SetOnContentSourcesChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 84 · function

```
void FAddContentWidgetViewModel::SetOnContentSourcesChanged(FOnContentSourcesChanged OnContentSourcesChangedIn)
```

Выполняет присваивание OnContentSourcesChanged из OnContentSourcesChangedIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в OnContentSourcesChanged значение OnContentSourcesChangedIn
```

<a id="sym-996465"></a>

## FAddContentWidgetViewModel::GetSelectedContentSource

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 89 · function

```
TSharedPtr<FContentSourceViewModel> FAddContentWidgetViewModel::GetSelectedContentSource()
```

AST · строки 89–97

```
91 Объявляет — TSharedPtr<FContentSourceViewModel>* SelectedContentSource = CategoryToSelectedContentSourceMap.Find(SelectedCategory);
92 Если (SelectedContentSource != nullptr)
94   Возвращает *SelectedContentSource
96 Возвращает TSharedPtr<FContentSourceViewModel>()
```

<a id="sym-996466"></a>

## FAddContentWidgetViewModel::SetSelectedContentSource

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 99 · function

```
void FAddContentWidgetViewModel::SetSelectedContentSource(TSharedPtr<FContentSourceViewModel> SelectedContentSourceIn)
```

AST · строки 99–108

```
102 Объявляет — TSharedPtr<FContentSourceViewModel> SelectedContentSource = GetSelectedContentSource();
103 Если (SelectedContentSource != SelectedContentSourceIn)
105   Записывает в CategoryToSelectedContentSourceMap.Add(SelectedCategory) значение SelectedContentSourceIn
106   Вызывает OnSelectedContentSourceChanged.ExecuteIfBound()
```

<a id="sym-996467"></a>

## FAddContentWidgetViewModel::SetOnSelectedContentSourceChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 110 · function

```
void FAddContentWidgetViewModel::SetOnSelectedContentSourceChanged(FOnSelectedContentSourceChanged OnSelectedContentSourceChangedIn)
```

Выполняет присваивание OnSelectedContentSourceChanged из OnSelectedContentSourceChangedIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в OnSelectedContentSourceChanged значение OnSelectedContentSourceChangedIn
```

<a id="sym-996468"></a>

## FAddContentWidgetViewModel::BuildContentSourceViewModels

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 115 · function

```
void FAddContentWidgetViewModel::BuildContentSourceViewModels()
```

AST · строки 115–175

```
118 Если (bBuildingContentSourceViewModels)
120   Завершает вызов без значения
123 Объявляет — TGuardValue GuardValue(bBuildingContentSourceViewModels, true);
125 Вызывает Categories.Empty()
126 Вызывает ContentSourceViewModels.Empty()
127 Вызывает FilteredContentSourceViewModels.Empty()
128 Вызывает CategoryToSelectedContentSourceMap.Empty()
131 Объявляет — TArray<EContentSourceCategory> FilteredCategories;
132 Вызывает FilteredCategories.Add(EContentSourceCategory::SharedPack)
133 Вызывает FilteredCategories.Add(EContentSourceCategory::Unknown)
135 Объявляет — TSet<EContentSourceCategory> FoundCategories;
137 Перебор — for (const TSharedPtr<IContentSourceProvider>& ContentSourceProvider : ContentSourceProviders)
139   Перебор — for (const TSharedRef<IContentSource>& ContentSource : ContentSourceProvider->GetContentSources())
142     Объявляет — bool bAnyVisible = false;
143     Перебор — for (EContentSourceCategory ContentCategory : ContentSource->GetCategories())
145       Если (!FilteredCategories.Contains(ContentCategory))
147         Вызывает FoundCategories.Add(ContentCategory)
148         Записывает в bAnyVisible значение true
152     Если (bAnyVisible)
154       Вызывает ContentSourceViewModels.Add(MakeShared<FContentSourceViewModel>(ContentSource))
159 Перебор — for (EContentSourceCategory Found : FoundCategories)
161   Вызывает Categories.Add(FCategoryViewModel(Found))
164 Вызывает Categories.Sort()
168 Цикл — for (int i = Categories.Num() - 1; i >= 0; i--)
170   Записывает в SelectedCategory значение Categories[i]
171   Вызывает UpdateFilteredContentSourcesAndSelection(false)
174 Вызывает OnCategoriesChanged.ExecuteIfBound()
```

<a id="sym-996469"></a>

## FAddContentWidgetViewModel::UpdateFilteredContentSourcesAndSelection

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 177 · function

```
void FAddContentWidgetViewModel::UpdateFilteredContentSourcesAndSelection(bool bAllowEmptySelection)
```

AST · строки 177–198

```
179 Вызывает FilteredContentSourceViewModels.Empty()
180 Перебор — for (const TSharedPtr<FContentSourceViewModel>& ContentSource : ContentSourceViewModels)
182   Если (ContentSource->GetCategories().Contains(SelectedCategory) && ContentSourceFilter->PassesFilter(ContentSource))
184     Вызывает FilteredContentSourceViewModels.Add(ContentSource)
187 Вызывает OnContentSourcesChanged.ExecuteIfBound()
189 Если (FilteredContentSourceViewModels.Contains(GetSelectedContentSource()) == false)
191   Объявляет — TSharedPtr<FContentSourceViewModel> NewSelectedContentSource;
192   Если (bAllowEmptySelection == false && FilteredContentSourceViewModels.Num() > 0)
194     Записывает в NewSelectedContentSource значение FilteredContentSourceViewModels[0]
196   Вызывает SetSelectedContentSource(NewSelectedContentSource)
```

<a id="sym-996470"></a>

## FAddContentWidgetViewModel::TransformContentSourceToStrings

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 200 · function

```
void FAddContentWidgetViewModel::TransformContentSourceToStrings(TSharedPtr<FContentSourceViewModel> Item,OUT TArray<FString> & Array)
```

AST · строки 200–203

```
202 Вызывает Array.Add(Item->GetName().ToString())
```

<a id="sym-996471"></a>

## FAddContentWidgetViewModel::ContentSourcesChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.cpp, строка 205 · function

```
void FAddContentWidgetViewModel::ContentSourcesChanged()
```

Передаёт управление BuildContentSourceViewModels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает BuildContentSourceViewModels()
```

<a id="sym-996472"></a>

## FAddContentWidgetViewModel::DECLARE_DELEGATE

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 22 · prototype

```
FOnCategoriesChanged FAddContentWidgetViewModel::DECLARE_DELEGATE(FOnContentSourcesChanged)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnContentSourcesChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-996473"></a>

## FAddContentWidgetViewModel::DECLARE_DELEGATE

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 23 · prototype

```
FAddContentWidgetViewModel::DECLARE_DELEGATE(FOnSelectedContentSourceChanged)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectedContentSourceChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-996474"></a>

## FAddContentWidgetViewModel::CreateShared

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 28 · prototype

```
TSharedRef<FAddContentWidgetViewModel> FAddContentWidgetViewModel::CreateShared()
```

[Разбор связанной реализации](symbols-0997.md#sym-996455)

Комментарий исходника

```
Creates a shared reference to a new view model.
```

<a id="sym-996475"></a>

## FAddContentWidgetViewModel::GetCategories

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 31 · prototype

```
const TArray<FCategoryViewModel> & FAddContentWidgetViewModel::GetCategories() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996457)

Комментарий исходника

```
Gets the view models for the current set of content source categories.
```

<a id="sym-996476"></a>

## FAddContentWidgetViewModel::SetOnCategoriesChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 34 · prototype

```
void FAddContentWidgetViewModel::SetOnCategoriesChanged(FOnCategoriesChanged OnCategoriesChangedIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996458)

Комментарий исходника

```
Sets the delegate which should be executed when the set of categories changes.
```

<a id="sym-996477"></a>

## FAddContentWidgetViewModel::GetSelectedCategory

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 38 · prototype

```
FCategoryViewModel FAddContentWidgetViewModel::GetSelectedCategory()
```

[Разбор связанной реализации](symbols-0997.md#sym-996459)

Комментарий исходника

```
Gets the view model for the currently selected category.  Only content sources which match
the selected category will be returned by GetContentSources().
```

<a id="sym-996478"></a>

## FAddContentWidgetViewModel::SetSelectedCategory

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 42 · prototype

```
void FAddContentWidgetViewModel::SetSelectedCategory(FCategoryViewModel SelectedCategoryIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996460)

Комментарий исходника

```
Sets the currently selected category view model. Only content sources which match the selected
category will be returned by GetContentSources().
```

<a id="sym-996479"></a>

## FAddContentWidgetViewModel::SetSearchText

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 45 · prototype

```
void FAddContentWidgetViewModel::SetSearchText(FText SearchTextIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996461)

Комментарий исходника

```
Sets search text which should be used to filter the content sources.
```

<a id="sym-996480"></a>

## FAddContentWidgetViewModel::GetSearchErrorText

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 48 · prototype

```
FText FAddContentWidgetViewModel::GetSearchErrorText() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996462)

Комментарий исходника

```
Get any error information that was reported the last time SetSearchText was called.
```

<a id="sym-996481"></a>

## FAddContentWidgetViewModel::GetContentSources

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 52 · prototype

```
const TArray<TSharedPtr<FContentSourceViewModel>> * FAddContentWidgetViewModel::GetContentSources()
```

[Разбор связанной реализации](symbols-0997.md#sym-996463)

Комментарий исходника

```
Gets a filtered array of content sources which match both the selected category and the search
text if it has been set.
```

<a id="sym-996482"></a>

## FAddContentWidgetViewModel::SetOnContentSourcesChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 56 · prototype

```
void FAddContentWidgetViewModel::SetOnContentSourcesChanged(FOnContentSourcesChanged OnContentSourcesChangedIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996464)

Комментарий исходника

```
Sets the delegate which should be executed when the current set of content sources returned by
GetContentSources changes.
```

<a id="sym-996483"></a>

## FAddContentWidgetViewModel::GetSelectedContentSource

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 59 · prototype

```
TSharedPtr<FContentSourceViewModel> FAddContentWidgetViewModel::GetSelectedContentSource()
```

[Разбор связанной реализации](symbols-0997.md#sym-996465)

Комментарий исходника

```
Gets the currently selected content source.
```

<a id="sym-996484"></a>

## FAddContentWidgetViewModel::SetSelectedContentSource

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 62 · prototype

```
void FAddContentWidgetViewModel::SetSelectedContentSource(TSharedPtr<FContentSourceViewModel> SelectedContentSourceIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996466)

Комментарий исходника

```
Sets the currently selected content source.
```

<a id="sym-996485"></a>

## FAddContentWidgetViewModel::SetOnSelectedContentSourceChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 65 · prototype

```
void FAddContentWidgetViewModel::SetOnSelectedContentSourceChanged(FOnSelectedContentSourceChanged OnSelectedContentSourceChangedIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996467)

Комментарий исходника

```
Sets the delegate which should be executed when the selected content source changes.
```

<a id="sym-996486"></a>

## FAddContentWidgetViewModel::FAddContentWidgetViewModel

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 68 · prototype

```
FAddContentWidgetViewModel::FAddContentWidgetViewModel()
```

[Разбор связанной реализации](symbols-0997.md#sym-996454)

<a id="sym-996487"></a>

## FAddContentWidgetViewModel::Initialize

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 69 · prototype

```
void FAddContentWidgetViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0997.md#sym-996456)

<a id="sym-996488"></a>

## FAddContentWidgetViewModel::BuildContentSourceViewModels

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 72 · prototype

```
void FAddContentWidgetViewModel::BuildContentSourceViewModels()
```

[Разбор связанной реализации](symbols-0997.md#sym-996468)

Комментарий исходника

```
Builds view models for all available content sources.
```

<a id="sym-996489"></a>

## FAddContentWidgetViewModel::UpdateFilteredContentSourcesAndSelection

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 76 · prototype

```
void FAddContentWidgetViewModel::UpdateFilteredContentSourcesAndSelection(bool bAllowEmptySelection)
```

[Разбор связанной реализации](symbols-0997.md#sym-996469)

Комментарий исходника

```
Filters the current set of content sources based on the selected category and the search text, and updates the selection.
@param bAllowEmptySelection Determines whether or not to select the first available item after filtering if the selected item is null, or not in the filtered set.
```

<a id="sym-996490"></a>

## FAddContentWidgetViewModel::TransformContentSourceToStrings

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 79 · prototype

```
void FAddContentWidgetViewModel::TransformContentSourceToStrings(TSharedPtr<FContentSourceViewModel> Item,OUT TArray<FString> & Array)
```

[Разбор связанной реализации](symbols-0997.md#sym-996470)

Комментарий исходника

```
Converts a content source item to an array of strings for processing by the TTextFilter.
```

<a id="sym-996491"></a>

## FAddContentWidgetViewModel::ContentSourcesChanged

Source/Editor/AddContentDialog/Private/ViewModels/AddContentWidgetViewModel.h, строка 82 · prototype

```
void FAddContentWidgetViewModel::ContentSourcesChanged()
```

[Разбор связанной реализации](symbols-0997.md#sym-996471)

Комментарий исходника

```
Handles notification from the content source providers when their content source arrays change.
```

<a id="sym-996492"></a>

## FCategoryViewModel::FCategoryViewModel

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.cpp, строка 10 · function

```
FCategoryViewModel::FCategoryViewModel()
```

AST · строки 10–14

```
12 Записывает в Category значение EContentSourceCategory::Unknown
13 Вызывает Initialize()
```

<a id="sym-996493"></a>

## FCategoryViewModel::FCategoryViewModel

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.cpp, строка 16 · function

```
FCategoryViewModel::FCategoryViewModel(EContentSourceCategory InCategory)
```

AST · строки 16–20

```
18 Записывает в Category значение InCategory
19 Вызывает Initialize()
```

<a id="sym-996494"></a>

## FCategoryViewModel::Initialize

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.cpp, строка 22 · function

```
void FCategoryViewModel::Initialize()
```

AST · строки 22–51

```
24 Выбор ветви — switch (Category)
26   Ветка EContentSourceCategory::BlueprintFeature
27     Записывает в Text значение LOCTEXT("BlueprintFeature", "Blueprint")
28     Записывает в SortID значение 0
29     Выходит из ближайшего цикла или switch — break;
30   Ветка EContentSourceCategory::CodeFeature
31     Записывает в Text значение LOCTEXT("CodeFeature", "C++")
32     Записывает в SortID значение 1
33     Выходит из ближайшего цикла или switch — break;
34   Ветка EContentSourceCategory::EnterpriseFeature
35     Записывает в Text значение LOCTEXT("EnterpriseFeature", "Unreal Studio Feature")
36     Записывает в SortID значение 2
37     Выходит из ближайшего цикла или switch — break;
38   Ветка EContentSourceCategory::Content
39     Записывает в Text значение LOCTEXT("ContentPacks", "Content")
40     Записывает в SortID значение 3
41     Выходит из ближайшего цикла или switch — break;
42   Ветка EContentSourceCategory::EnterpriseContent
43     Записывает в Text значение LOCTEXT("EnterpriseContentPacks", "Unreal Studio Content")
44     Записывает в SortID значение 4
45     Выходит из ближайшего цикла или switch — break;
46   Ветка default
47     Записывает в Text значение LOCTEXT("Miscellaneous", "Miscellaneous")
48     Записывает в SortID значение 5
49     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-996495"></a>

## FCategoryViewModel::FCategoryViewModel

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 15 · prototype

```
FCategoryViewModel::FCategoryViewModel()
```

[Разбор связанной реализации](symbols-0997.md#sym-996492)

<a id="sym-996496"></a>

## FCategoryViewModel::FCategoryViewModel

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 17 · prototype

```
FCategoryViewModel::FCategoryViewModel(EContentSourceCategory InCategory)
```

[Разбор связанной реализации](symbols-0997.md#sym-996493)

<a id="sym-996497"></a>

## FCategoryViewModel::GetText

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 20 · function

```
const FText & FCategoryViewModel::GetText() const
```

Границы Ctags · строки 20–20

```
20 Возвращает Text
```

<a id="sym-996498"></a>

## FCategoryViewModel::operator ==

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 22 · function

```
bool FCategoryViewModel::operator ==(const FCategoryViewModel & Other) const
```

Результат определяет оператор == для левого операнда Category и правого операнда Other.Category.

AST · строки 22–25

```
24 Возвращает Category == Other.Category
```

<a id="sym-996499"></a>

## FCategoryViewModel::operator <

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 27 · function

```
bool FCategoryViewModel::operator <(FCategoryViewModel const & Other) const
```

Результат определяет оператор < для левого операнда SortID и правого операнда Other.SortID.

AST · строки 27–30

```
29 Возвращает SortID < Other.SortID
```

<a id="sym-996500"></a>

## FCategoryViewModel::GetTypeHash

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 32 · function

```
uint32 FCategoryViewModel::GetTypeHash() const
```

AST · строки 32–32

```
32 Возвращает (uint32) Category
```

<a id="sym-996501"></a>

## FCategoryViewModel::Initialize

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 35 · prototype

```
void FCategoryViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0997.md#sym-996494)

<a id="sym-996502"></a>

## GetTypeHash

Source/Editor/AddContentDialog/Private/ViewModels/CategoryViewModel.h, строка 43 · function

```
uint32 GetTypeHash(const FCategoryViewModel & CategoryViewModel)
```

Возвращает результат CategoryViewModel.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает CategoryViewModel.GetTypeHash()
```

<a id="sym-996503"></a>

## FContentSourceViewModel::FContentSourceViewModel

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 26 · function

```
FContentSourceViewModel::FContentSourceViewModel(TSharedPtr<IContentSource> ContentSourceIn)
```

AST · строки 26–35

```
28 Записывает в ContentSource значение ContentSourceIn
29 Вызывает SetupBrushes()
31 Перебор — for (EContentSourceCategory Category : ContentSource->GetCategories())
33   Вызывает Categories.Add(FCategoryViewModel(Category))
```

<a id="sym-996504"></a>

## FContentSourceViewModel::GetContentSource

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 37 · function

```
const TSharedPtr<IContentSource> & FContentSourceViewModel::GetContentSource() const
```

Границы Ctags · строки 37–40

```
39 Возвращает ContentSource
```

<a id="sym-996505"></a>

## FContentSourceViewModel::GetName

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 42 · function

```
const FText & FContentSourceViewModel::GetName() const
```

Границы Ctags · строки 42–55

```
44 Объявляет — const FString& CurrentLanguage = FInternationalization::Get().GetCurrentLanguage()->GetName();
45 Если (CachedNameText.Language != CurrentLanguage)
47   Записывает в CachedNameText значение FCachedContentText { CurrentLanguage, ChooseLocalizedText(ContentSource->GetLocalizedNames(), CurrentLanguage) }
54 Возвращает CachedNameText.Text
```

<a id="sym-996506"></a>

## FContentSourceViewModel::GetDescription

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 57 · function

```
const FText & FContentSourceViewModel::GetDescription() const
```

Границы Ctags · строки 57–70

```
59 Объявляет — const FString& CurrentLanguage = FInternationalization::Get().GetCurrentLanguage()->GetName();
60 Если (CachedDescriptionText.Language != CurrentLanguage)
62   Записывает в CachedDescriptionText значение FCachedContentText { CurrentLanguage, ChooseLocalizedText(ContentSource->GetLocalizedDescriptions(), CurrentLanguage) }
69 Возвращает CachedDescriptionText.Text
```

<a id="sym-996507"></a>

## FContentSourceViewModel::GetAssetTypes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 72 · function

```
const FText & FContentSourceViewModel::GetAssetTypes() const
```

Границы Ctags · строки 72–85

```
74 Объявляет — const FString& CurrentLanguage = FInternationalization::Get().GetCurrentLanguage()->GetName();
75 Если (CachedAssetTypeText.Language != CurrentLanguage)
77   Записывает в CachedAssetTypeText значение FCachedContentText { CurrentLanguage, ChooseLocalizedText(ContentSource->GetLocalizedAssetTypes(), CurrentLanguage) }
84 Возвращает CachedAssetTypeText.Text
```

<a id="sym-996508"></a>

## FContentSourceViewModel::GetClassTypes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 87 · function

```
FStringView FContentSourceViewModel::GetClassTypes() const
```

Возвращает результат ContentSource->GetClassTypesUsed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает ContentSource->GetClassTypesUsed()
```

<a id="sym-996509"></a>

## FContentSourceViewModel::GetCategories

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 92 · function

```
const TArray<FCategoryViewModel> & FContentSourceViewModel::GetCategories() const
```

Границы Ctags · строки 92–95

```
94 Возвращает Categories
```

<a id="sym-996510"></a>

## FContentSourceViewModel::GetIconBrush

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 97 · function

```
const TSharedPtr<FSlateBrush> & FContentSourceViewModel::GetIconBrush() const
```

Границы Ctags · строки 97–100

```
99 Возвращает IconBrush
```

<a id="sym-996511"></a>

## FContentSourceViewModel::GetScreenshotBrushes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 102 · function

```
const TArray<TSharedPtr<FSlateBrush>> & FContentSourceViewModel::GetScreenshotBrushes() const
```

Границы Ctags · строки 102–105

```
104 Возвращает ScreenshotBrushes
```

<a id="sym-996512"></a>

## FContentSourceViewModel::SetupBrushes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 107 · function

```
void FContentSourceViewModel::SetupBrushes()
```

AST · строки 107–123

```
109 Если (ContentSource->GetIconData().IsValid())
111   Объявляет — const FString IconBrushName = GetName().ToString() + "_" + ContentSource->GetIconData()->GetName();
112   Записывает в IconBrush значение CreateBrushFromRawData(IconBrushName, *ContentSource->GetIconData()->GetData())
115 Перебор — for (const TSharedPtr<FImageData>& ScreenshotData : ContentSource->GetScreenshotData())
117   Если (ScreenshotData.IsValid() == true)
119     Объявляет — const FString ScreenshotBrushName = GetName().ToString() + "_" + ScreenshotData->GetName();
120     Вызывает ScreenshotBrushes.Add(CreateBrushFromRawData(ScreenshotBrushName, *ScreenshotData->GetData()))
```

<a id="sym-996513"></a>

## FContentSourceViewModel::CreateBrushFromRawData

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 125 · function

```
TSharedPtr<FSlateDynamicImageBrush> FContentSourceViewModel::CreateBrushFromRawData(const FString & ResourceNamePrefix,const TArray<uint8> & RawData) const
```

AST · строки 125–155

```
127 Объявляет — TSharedPtr< FSlateDynamicImageBrush > Brush;
129 Объявляет — uint32 BytesPerPixel = 4;
130 Объявляет — int32 Width = 0;
131 Объявляет — int32 Height = 0;
133 Объявляет — bool bSucceeded = false;
134 Объявляет — TArray<uint8> DecodedImage;
135 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
136 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::PNG);
137 Если (ImageWrapper.IsValid() && (RawData.Num() > 0) && ImageWrapper->SetCompressed(RawData.GetData(), RawData.Num()))
139   Записывает в Width значение ImageWrapper->GetWidth()
140   Записывает в Height значение ImageWrapper->GetHeight()
142   Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, DecodedImage))
144     Записывает в bSucceeded значение true
148 Если (bSucceeded)
150   Объявляет — FString UniqueResourceName = ResourceNamePrefix + "_" + FString::FromInt(ImageID++);
151   Записывает в Brush значение FSlateDynamicImageBrush::CreateWithImageData(FName(*UniqueResourceName), FVector2D((float)ImageWrapper->GetWidth(), (float)ImageWrapper->GetHeight()), DecodedImage)
154 Возвращает Brush
```

<a id="sym-996514"></a>

## FContentSourceViewModel::ChooseLocalizedText

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 157 · function

```
FText FContentSourceViewModel::ChooseLocalizedText(const TArray<FLocalizedText> & Choices,const FString & InCurrentLanguage) const
```

AST · строки 157–195

```
159 Объявляет — auto FindLocalizedTextForCulture = [&Choices](const FString& InCulture) { return Choices.FindByPredicate([&InCulture](const FLocalizedText& LocalizedText) { return InCulture == LocalizedText.GetTwoLetterLanguage(); }); };
169 Объявляет — const TArray<FString> PrioritizedCultureNames = FInternationalization::Get().GetPrioritizedCultureNames(InCurrentLanguage);
170 Перебор — for (const FString& CultureName : PrioritizedCultureNames)
172   Если (const FLocalizedText* LocalizedTextForCulture = FindLocalizedTextForCulture(CultureName))
174     Возвращает LocalizedTextForCulture->GetText()
180 Если (InCurrentLanguage != TEXT("en"))
182   Если (const FLocalizedText* LocalizedTextForEnglish = FindLocalizedTextForCulture(TEXT("en")))
184     Возвращает LocalizedTextForEnglish->GetText()
189 Если (Choices.Num() > 0)
191   Возвращает Choices[0].GetText()
194 Возвращает FText()
```

<a id="sym-996515"></a>

## FContentSourceViewModel::ChooseLocalizedText::__anon07ee38bf0102

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 160 · function

```
FContentSourceViewModel::ChooseLocalizedText::__anon07ee38bf0102(const FString& InCulture)
```

Лямбда AST · строки 160–165

```
159 Захват лямбды — [&Choices]
161 Возвращает Choices.FindByPredicate([&InCulture](const FLocalizedText& LocalizedText) { return InCulture == LocalizedText.GetTwoLetterLanguage(); })
```

<a id="sym-996516"></a>

## FContentSourceViewModel::ChooseLocalizedText::__anon07ee38bf0102::__anon07ee38bf0202

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.cpp, строка 162 · function

```
FContentSourceViewModel::ChooseLocalizedText::__anon07ee38bf0102::__anon07ee38bf0202(const FLocalizedText& LocalizedText)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [&InCulture]
163 Возвращает InCulture == LocalizedText.GetTwoLetterLanguage()
```

<a id="sym-996517"></a>

## FContentSourceViewModel::FContentSourceViewModel

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 23 · prototype

```
FContentSourceViewModel::FContentSourceViewModel(TSharedPtr<IContentSource> ContentSourceIn)
```

[Разбор связанной реализации](symbols-0997.md#sym-996503)

Комментарий исходника

```
Creates a view model for a supplied content source.
```

<a id="sym-996518"></a>

## FContentSourceViewModel::GetContentSource

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 26 · prototype

```
const TSharedPtr<IContentSource> & FContentSourceViewModel::GetContentSource() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996504)

Комментарий исходника

```
Gets the content source represented by this view model.
```

<a id="sym-996519"></a>

## FContentSourceViewModel::GetName

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 29 · prototype

```
const FText & FContentSourceViewModel::GetName() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996505)

Комментарий исходника

```
Gets the display name for this content source.
```

<a id="sym-996520"></a>

## FContentSourceViewModel::GetDescription

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 32 · prototype

```
const FText & FContentSourceViewModel::GetDescription() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996506)

Комментарий исходника

```
Gets the description of this content source.
```

<a id="sym-996521"></a>

## FContentSourceViewModel::GetAssetTypes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 35 · prototype

```
const FText & FContentSourceViewModel::GetAssetTypes() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996507)

Комментарий исходника

```
Gets the asset types used in this content source.
```

<a id="sym-996522"></a>

## FContentSourceViewModel::GetClassTypes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 38 · prototype

```
FStringView FContentSourceViewModel::GetClassTypes() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996508)

Комментарий исходника

```
Gets the class types used in this content source.
```

<a id="sym-996523"></a>

## FContentSourceViewModel::GetCategories

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 41 · prototype

```
const TArray<FCategoryViewModel> & FContentSourceViewModel::GetCategories() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996509)

Комментарий исходника

```
Gets the view models for the categories for this content source.
```

<a id="sym-996524"></a>

## FContentSourceViewModel::GetIconBrush

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 44 · prototype

```
const TSharedPtr<FSlateBrush> & FContentSourceViewModel::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996510)

Комментарий исходника

```
Gets the brush which should be used to draw the icon representation of this content source.
```

<a id="sym-996525"></a>

## FContentSourceViewModel::GetScreenshotBrushes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 47 · prototype

```
const TArray<TSharedPtr<FSlateBrush>> & FContentSourceViewModel::GetScreenshotBrushes() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996511)

Комментарий исходника

```
Gets an array or brushes which should be used to display screenshots for this content source.
```

<a id="sym-996526"></a>

## FContentSourceViewModel::SetupBrushes

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 51 · prototype

```
void FContentSourceViewModel::SetupBrushes()
```

[Разбор связанной реализации](symbols-0997.md#sym-996512)

Комментарий исходника

```
Sets up brushes from the images data supplied by the IContentSource.
```

<a id="sym-996527"></a>

## FContentSourceViewModel::CreateBrushFromRawData

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 54 · prototype

```
TSharedPtr<FSlateDynamicImageBrush> FContentSourceViewModel::CreateBrushFromRawData(const FString & ResourceNamePrefix,const TArray<uint8> & RawData) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996513)

Комментарий исходника

```
Creates a slate brush from raw binary PNG formatted image data and the supplied prefix.
```

<a id="sym-996528"></a>

## FContentSourceViewModel::ChooseLocalizedText

Source/Editor/AddContentDialog/Private/ViewModels/ContentSourceViewModel.h, строка 57 · prototype

```
FText FContentSourceViewModel::ChooseLocalizedText(const TArray<FLocalizedText> & Choices,const FString & InCurrentLanguage) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996514)

Комментарий исходника

```
Selects the text from an array which matches the given language.
```

<a id="sym-996529"></a>

## FLocalizedTextArray::FLocalizedTextArray

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 37 · function

```
FLocalizedTextArray::FLocalizedTextArray()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-996530"></a>

## FLocalizedTextArray::FLocalizedTextArray

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 44 · function

```
FLocalizedTextArray::FLocalizedTextArray(FString InTwoLetterLanguage,FString InText)
```

AST · строки 44–53

```
46 Записывает в TwoLetterLanguage значение InTwoLetterLanguage
47 Объявляет — TArray<FString> AsArray;
48 Вызывает InText.ParseIntoArray(AsArray,TEXT(","))
49 Цикл — for (int32 iString = 0; iString < AsArray.Num() ; iString++)
51   Вызывает Tags.Add(FText::FromString(AsArray[iString]))
```

<a id="sym-996531"></a>

## FLocalizedTextArray::GetTwoLetterLanguage

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 56 · function

```
const FString & FLocalizedTextArray::GetTwoLetterLanguage() const
```

Границы Ctags · строки 56–59

```
58 Возвращает TwoLetterLanguage
```

<a id="sym-996532"></a>

## FLocalizedTextArray::GetTags

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 62 · function

```
const TArray<FText> & FLocalizedTextArray::GetTags() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Tags
```

<a id="sym-996533"></a>

## FFeaturePackLevelSet::FFeaturePackLevelSet

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 87 · function

```
FFeaturePackLevelSet::FFeaturePackLevelSet()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-996534"></a>

## FFeaturePackLevelSet::FFeaturePackLevelSet

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 92 · function

```
FFeaturePackLevelSet::FFeaturePackLevelSet(FString InMountName,TArray<EFeaturePackDetailLevel> InDetailLevels)
```

AST · строки 92–96

```
94 Записывает в MountName значение InMountName
95 Записывает в DetailLevels значение InDetailLevels
```

<a id="sym-996535"></a>

## FFeaturePackLevelSet::GetFeaturePackNameForLevel

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 106 · function

```
FString FFeaturePackLevelSet::GetFeaturePackNameForLevel(EFeaturePackDetailLevel InLevel,bool bLevelRequired=false)
```

AST · строки 106–123

```
108 Вызывает check(DetailLevels.Num()>0)
109 Объявляет — int32 Index = DetailLevels.Find(InLevel);
110 Объявляет — FString DetailString;
111 Если ( Index != INDEX_NONE)
113   Вызывает UEnum::GetValueAsString(TEXT("/Script/AddContentDialog.EFeaturePackDetailLevel"), InLevel, DetailString)
115 Иначе
117   Вызывает check(bLevelRequired==false)
119   Вызывает UEnum::GetValueAsString(TEXT("/Script/AddContentDialog.EFeaturePackDetailLevel"), DetailLevels[0], DetailString)
121 Объявляет — FString NameString = MountName+DetailString + TEXT(".upack");
122 Возвращает NameString
```

<a id="sym-996536"></a>

## FFeatureAdditionalFiles::FFeatureAdditionalFiles

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 132 · function

```
FFeatureAdditionalFiles::FFeatureAdditionalFiles()
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-996537"></a>

## FFeaturePackContentSource::FFeaturePackContentSource

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 150 · prototype

```
UE_API FFeaturePackContentSource::FFeaturePackContentSource()
```

[Разбор связанной реализации](symbols-0997.md#sym-996337)

<a id="sym-996538"></a>

## FFeaturePackContentSource::FFeaturePackContentSource

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 151 · prototype

```
UE_API FFeaturePackContentSource::FFeaturePackContentSource(FString InFeaturePackPath)
```

[Разбор связанной реализации](symbols-0997.md#sym-996336)

<a id="sym-996539"></a>

## FFeaturePackContentSource::~FFeaturePackContentSource

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 153 · prototype

```
UE_API FFeaturePackContentSource::~FFeaturePackContentSource()
```

[Разбор связанной реализации](symbols-0997.md#sym-996347)

<a id="sym-996540"></a>

## FFeaturePackContentSource::GetLocalizedNames

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 155 · prototype

```
UE_API const TArray<FLocalizedText> & FFeaturePackContentSource::GetLocalizedNames() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996339)

<a id="sym-996541"></a>

## FFeaturePackContentSource::GetLocalizedDescriptions

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 156 · prototype

```
UE_API const TArray<FLocalizedText> & FFeaturePackContentSource::GetLocalizedDescriptions() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996340)

<a id="sym-996542"></a>

## FFeaturePackContentSource::GetCategories

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 158 · prototype

```
UE_API const TArray<EContentSourceCategory> & FFeaturePackContentSource::GetCategories() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996343)

<a id="sym-996543"></a>

## FFeaturePackContentSource::GetLocalizedAssetTypes

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 159 · prototype

```
UE_API const TArray<FLocalizedText> & FFeaturePackContentSource::GetLocalizedAssetTypes() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996341)

<a id="sym-996544"></a>

## FFeaturePackContentSource::GetSortKey

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 160 · prototype

```
UE_API const FString & FFeaturePackContentSource::GetSortKey() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996350)

<a id="sym-996545"></a>

## FFeaturePackContentSource::GetClassTypesUsed

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 161 · prototype

```
UE_API const FString & FFeaturePackContentSource::GetClassTypesUsed() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996342)

<a id="sym-996546"></a>

## FFeaturePackContentSource::GetIdent

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 162 · prototype

```
UE_API const FString & FFeaturePackContentSource::GetIdent() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996351)

<a id="sym-996547"></a>

## FFeaturePackContentSource::GetIconData

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 163 · prototype

```
UE_API TSharedPtr<FImageData> FFeaturePackContentSource::GetIconData() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996344)

<a id="sym-996548"></a>

## FFeaturePackContentSource::GetScreenshotData

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 164 · prototype

```
UE_API const TArray<TSharedPtr<FImageData>> & FFeaturePackContentSource::GetScreenshotData() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996345)

<a id="sym-996549"></a>

## FFeaturePackContentSource::GetFocusAssetName

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 165 · prototype

```
UE_API const FString & FFeaturePackContentSource::GetFocusAssetName() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996349)

<a id="sym-996550"></a>

## FFeaturePackContentSource::InstallToProject

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 167 · prototype

```
UE_API bool FFeaturePackContentSource::InstallToProject(FString InstallPath)
```

[Разбор связанной реализации](symbols-0997.md#sym-996346)

<a id="sym-996551"></a>

## FFeaturePackContentSource::InsertAdditionalFeaturePacks

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 169 · prototype

```
UE_API void FFeaturePackContentSource::InsertAdditionalFeaturePacks()
```

[Разбор связанной реализации](symbols-0997.md#sym-996361)

<a id="sym-996552"></a>

## FFeaturePackContentSource::InsertAdditionalResources

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 170 · prototype

```
UE_API bool FFeaturePackContentSource::InsertAdditionalResources(TArray<FFeaturePackLevelSet> InAdditionalFeaturePacks,EFeaturePackDetailLevel RequiredLevel,const FString & InDestinationFolder,TArray<FString> & InFilesCopied)
```

[Разбор связанной реализации](symbols-0997.md#sym-996362)

<a id="sym-996553"></a>

## FFeaturePackContentSource::IsDataValid

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 172 · prototype

```
UE_API bool FFeaturePackContentSource::IsDataValid() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996348)

<a id="sym-996554"></a>

## FFeaturePackContentSource::CopyAdditionalFilesToFolder

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 182 · prototype

```
UE_API void FFeaturePackContentSource::CopyAdditionalFilesToFolder(const FString & DestinationFolder,TArray<FString> & FilesCopied,bool & bHasSourceFiles,FString InGameFolder=FString ())
```

[Разбор связанной реализации](symbols-0997.md#sym-996360)

Комментарий исходника

```
Copies the list of files specified in 'AdditionFilesToInclude' section in the config.ini of the feature pack.

@param DestinationFolder	Destination folder for the files
@param FilesCopied		List of files copied
@param bContainsSource 	Set to true if the file list contains any source files
@returns true if config file was read and parsed successfully
```

<a id="sym-996555"></a>

## FFeaturePackContentSource::GetAdditionalFilesForPack

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 191 · prototype

```
UE_API bool FFeaturePackContentSource::GetAdditionalFilesForPack(TArray<FString> & FileList,bool & bContainsSource)
```

[Разбор связанной реализации](symbols-0997.md#sym-996354)

Комментарий исходника

```
Returns a list of additional files (including the path) as specified in the config file if one exists in the pack file.

@param FileList		  array to receive list of files
@param bContainsSource did the file list contain any source files
@returns true if config file was read and parsed successfully
```

<a id="sym-996556"></a>

## FFeaturePackContentSource::ImportPendingPacks

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 193 · prototype

```
UE_API void FFeaturePackContentSource::ImportPendingPacks()
```

[Разбор связанной реализации](symbols-0997.md#sym-996357)

<a id="sym-996557"></a>

## FFeaturePackContentSource::BuildListOfAdditionalFiles

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 198 · prototype

```
UE_API void FFeaturePackContentSource::BuildListOfAdditionalFiles(TArray<FString> & AdditionalFileSourceList,TArray<FString> & FileList,bool & bContainsSourceFiles)
```

[Разбор связанной реализации](symbols-0997.md#sym-996356)

<a id="sym-996558"></a>

## FFeaturePackContentSource::ParseAndImportPacks

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 201 · prototype

```
UE_API void FFeaturePackContentSource::ParseAndImportPacks()
```

[Разбор связанной реализации](symbols-0997.md#sym-996358)

<a id="sym-996559"></a>

## FFeaturePackContentSource::LoadPakFileToBuffer

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 202 · prototype

```
UE_API bool FFeaturePackContentSource::LoadPakFileToBuffer(FPakPlatformFile & PakPlatformFile,FString Path,TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0997.md#sym-996338)

<a id="sym-996560"></a>

## FFeaturePackContentSource::ExtractListOfAdditionalFiles

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 212 · prototype

```
UE_API bool FFeaturePackContentSource::ExtractListOfAdditionalFiles(const FString & ConfigFile,TArray<FString> & FileList,bool & bContainsSource)
```

[Разбор связанной реализации](symbols-0997.md#sym-996355)

Комментарий исходника

```
Extract the list of additional files defined in config file to an array

@param ConfigFile	  config file as a string
@param FileList		  array to receive list of files
@param bContainsSource did the file list contain any source files
```

<a id="sym-996561"></a>

## FFeaturePackContentSource::RecordAndLogError

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 214 · prototype

```
UE_API void FFeaturePackContentSource::RecordAndLogError(const FString & ErrorString)
```

[Разбор связанной реализации](symbols-0997.md#sym-996359)

<a id="sym-996562"></a>

## FFeaturePackContentSource::LoadFeaturePackImageData

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 217 · prototype

```
UE_API bool FFeaturePackContentSource::LoadFeaturePackImageData()
```

[Разбор связанной реализации](symbols-0997.md#sym-996364)

Комментарий исходника

```
Load the images for the icon and screen shots directly from disk
```

<a id="sym-996563"></a>

## FFeaturePackContentSource::LoadFeaturePackImageDataFromPackFile

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 220 · prototype

```
UE_API bool FFeaturePackContentSource::LoadFeaturePackImageDataFromPackFile(FPakPlatformFile & PakPlatformFile)
```

[Разбор связанной реализации](symbols-0997.md#sym-996365)

Комментарий исходника

```
extract the images for the icon and screen shots from a pak file
```

<a id="sym-996564"></a>

## FFeaturePackContentSource::ParseManifestString

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 223 · prototype

```
UE_API bool FFeaturePackContentSource::ParseManifestString(const FString & ManifestString)
```

[Разбор связанной реализации](symbols-0997.md#sym-996363)

Комментарий исходника

```
Parse the manifest string describing this pack file
```

<a id="sym-996565"></a>

## FFeaturePackContentSource::ChooseLocalizedTextArray

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 226 · prototype

```
UE_API FLocalizedTextArray FFeaturePackContentSource::ChooseLocalizedTextArray(TArray<FLocalizedTextArray> Choices,FString LanguageCode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996353)

Комментарий исходника

```
Selects an FLocalizedText from an array which matches either the supplied language code, or the default language code.
```

<a id="sym-996566"></a>

## FFeaturePackContentSource::ChooseLocalizedText

Source/Editor/AddContentDialog/Public/FeaturePackContentSource.h, строка 227 · prototype

```
UE_API FLocalizedText FFeaturePackContentSource::ChooseLocalizedText(TArray<FLocalizedText> Choices,FString LanguageCode)
```

[Разбор связанной реализации](symbols-0997.md#sym-996352)

<a id="sym-996567"></a>

## IAddContentDialogModule::GetContentSourceProviderManager

Source/Editor/AddContentDialog/Public/IAddContentDialogModule.h, строка 17 · prototype

```
TSharedRef<FContentSourceProviderManager> IAddContentDialogModule::GetContentSourceProviderManager()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996568"></a>

## IAddContentDialogModule::ShowDialog

Source/Editor/AddContentDialog/Public/IAddContentDialogModule.h, строка 20 · prototype

```
void IAddContentDialogModule::ShowDialog(TSharedRef<SWindow> ParentWindow)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-996569"></a>

## FAdvancedPreviewScene::FAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 41 · function

```
FAdvancedPreviewScene::FAdvancedPreviewScene(ConstructionValues CVS,float InFloorOffset)
```

AST · строки 41–123

```
42 Инициализирует — : FPreviewScene(CVS)
44 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
45 Вызывает check(DefaultSettings)
47 Записывает в RefreshDelegate значение DefaultSettings->OnAssetViewerSettingsChanged().AddRaw(this, &FAdvancedPreviewScene::OnAssetViewerSettingsRefresh)
49 Объявляет — const int32 SettingsProfileIndex = GetDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex;
50 Записывает в CurrentProfileIndex значение DefaultSettings->Profiles.IsValidIndex(SettingsProfileIndex) ? SettingsProfileIndex : 0
51 Вызывает ensureMsgf(DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex), TEXT("Invalid default settings pointer or current profile index"))
52 Объявляет — FPreviewSceneProfile& Profile = DefaultSettings->Profiles[CurrentProfileIndex];
53 Вызывает Profile.LoadProfileObjects()
55 Объявляет — const FTransform Transform(FRotator(0, 0, 0), FVector(0, 0, 0), FVector(1));
58 Вызывает SetSkyCubemap(Profile.EnvironmentCubeMap.Get())
59 Вызывает SetSkyBrightness(Profile.SkyLightIntensity)
62 Объявляет — const FTransform SphereTransform(FRotator(0, 0, 0), FVector(0, 0, 0), FVector(2000));
63 Записывает в SkyComponent значение NewObject<UStaticMeshComponent>(GetTransientPackage())
66 Объявляет — UStaticMesh* SkySphere = LoadObject<UStaticMesh>(NULL, TEXT("/Engine/EditorMeshes/AssetViewer/Sphere_inversenormals.Sphere_inversenormals"), NULL, LOAD_None, NULL);
67 Вызывает check(SkySphere)
68 Вызывает SkyComponent->SetStaticMesh(SkySphere)
69 Вызывает SkyComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
70 Записывает в SkyComponent->CastShadow значение false
71 Записывает в SkyComponent->bCastDynamicShadow значение false
73 Объявляет — UMaterial* SkyMaterial = LoadObject<UMaterial>(NULL, TEXT("/Engine/EditorMaterials/AssetViewer/M_SkyBox.M_SkyBox"), NULL, LOAD_None, NULL);
74 Вызывает check(SkyMaterial)
76 Записывает в InstancedSkyMaterial значение NewObject<UMaterialInstanceConstant>(GetTransientPackage())
77 Записывает в InstancedSkyMaterial->Parent значение SkyMaterial
79 Объявляет — UTextureCube* DefaultTexture = LoadObject<UTextureCube>(NULL, TEXT("/Engine/MapTemplates/Sky/SunsetAmbientCubemap.SunsetAmbientCubemap"));
81 Вызывает InstancedSkyMaterial->SetTextureParameterValueEditorOnly(FName("SkyBox"), ( Profile.EnvironmentCubeMap.Get() != nullptr ) ? Profile.EnvironmentCubeMap.Get() : DefaultTexture )
82 Вызывает InstancedSkyMaterial->SetScalarParameterValueEditorOnly(FName("CubemapRotation"), Profile.LightingRigRotation / 360.0f)
83 Вызывает InstancedSkyMaterial->SetScalarParameterValueEditorOnly(FName("Intensity"), Profile.SkyLightIntensity)
84 Вызывает InstancedSkyMaterial->PostLoad()
85 Вызывает SkyComponent->SetMaterial(0, InstancedSkyMaterial)
86 Вызывает AddComponent(SkyComponent, SphereTransform)
88 Записывает в PostProcessComponent значение NewObject<UPostProcessComponent>()
89 Записывает в PostProcessComponent->Settings значение Profile.PostProcessingSettings
90 Записывает в PostProcessComponent->bUnbound значение true
91 Вызывает AddComponent(PostProcessComponent, Transform)
93 Записывает в FloorMeshComponent значение NewObject<UStaticMeshComponent>(GetTransientPackage())
94 Записывает в FloorMeshComponent->bSelectable значение false
95 Объявляет — UStaticMesh* FloorMesh = Profile.GetEnvironmentFloorMesh();
96 Вызывает SetFloorMesh(FloorMesh)
98 Объявляет — UMaterialInterface* FloorMaterial = Profile.GetEnvironmentFloorMaterial();
99 Вызывает SetFloorMaterial(FloorMaterial)
101 Объявляет — FTransform FloorTransform(Profile.EnvironmentFloorRotation, FVector(0, 0, -(InFloorOffset)), Profile.EnvironmentFloorScale);
102 Вызывает AddComponent(FloorMeshComponent, FloorTransform)
104 Вызывает SetLightDirection(Profile.DirectionalLightRotation)
106 Записывает в bRotateLighting значение Profile.bRotateLightingRig
107 Записывает в CurrentRotationSpeed значение Profile.RotationSpeed
108 Записывает в bSkyChanged значение false
110 Вызывает BindCommands()
113 Если (GIsEditor && GEditor != nullptr && GWorld != nullptr && GWorld->Scene != nullptr)
115   Вызывает PreviewWorld->ShaderPlatformChanged(GWorld->Scene->GetShaderPlatform())
118 Записывает в PreviousRotation значение Profile.LightingRigRotation
119 Записывает в UILightingRigRotationDelta значение 0.0f
122 Вызывает UpdateScene(Profile)
```

<a id="sym-996570"></a>

## FAdvancedPreviewScene::~FAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 125 · function

```
FAdvancedPreviewScene::~FAdvancedPreviewScene()
```

AST · строки 125–135

```
127 Если (UObjectInitialized())
129   Записывает в DefaultSettings значение UAssetViewerSettings::Get()
130   Если (DefaultSettings)
132     Вызывает DefaultSettings->OnAssetViewerSettingsChanged().Remove(RefreshDelegate)
```

<a id="sym-996571"></a>

## FAdvancedPreviewScene::UpdateScene

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 137 · function

```
void FAdvancedPreviewScene::UpdateScene(FPreviewSceneProfile & Profile,bool bUpdateSkyLight,bool bUpdateEnvironment,bool bUpdatePostProcessing,bool bUpdateDirectionalLight)
```

AST · строки 137–235

```
139 Если (bUpdateSkyLight && SkyLight)
142   Если (!FMath::IsNearlyEqual(SkyLight->Intensity, Profile.SkyLightIntensity, 0.05f))
144     Объявляет — static const FName IntensityName("Intensity");
145     Вызывает SetSkyBrightness(Profile.SkyLightIntensity)
147     Вызывает InstancedSkyMaterial->SetScalarParameterValueEditorOnly(IntensityName, Profile.SkyLightIntensity)
148     Записывает в bSkyChanged значение true
152 Если (bUpdateEnvironment)
154   Если (SkyLight)
156     Объявляет — static const FName SkyBoxName("SkyBox");
157     Объявляет — static const FName CubeMapRotationName("CubemapRotation");
159     Объявляет — UTextureCube* EnvironmentTexture = Profile.EnvironmentCubeMap.LoadSynchronous();
160     Объявляет — UTexture* Texture = EnvironmentTexture;
161     Вызывает InstancedSkyMaterial->GetTextureParameterValue(SkyBoxName, Texture)
163     Если (Texture != EnvironmentTexture)
165       Вызывает InstancedSkyMaterial->SetTextureParameterValueEditorOnly(SkyBoxName, EnvironmentTexture)
166       Вызывает SetSkyCubemap(EnvironmentTexture)
167       Записывает в bSkyChanged значение true
170     Объявляет — static const float OneOver360 = 1.0f / 360.0f;
171     Объявляет — float Rotation = Profile.LightingRigRotation;
172     Вызывает InstancedSkyMaterial->GetScalarParameterValue(CubeMapRotationName, Rotation)
173     Объявляет — const bool bLightRighRotationChanged = !FMath::IsNearlyEqual(Rotation, Profile.LightingRigRotation, 0.05f);
176     Объявляет — FRotator LightDir = GetLightDirection();
177     Объявляет — const bool bLightDirChanged = LightDir != Profile.DirectionalLightRotation;
179     Если (bLightRighRotationChanged || bLightDirChanged)
181       Вызывает InstancedSkyMaterial->SetScalarParameterValueEditorOnly(CubeMapRotationName, Profile.LightingRigRotation * OneOver360)
185       Обновляет LightDir.Yaw операцией += с UILightingRigRotationDelta
186       Записывает в UILightingRigRotationDelta значение 0
187       Вызывает SetLightDirection(LightDir)
188       Записывает в DefaultSettings->Profiles[CurrentProfileIndex].DirectionalLightRotation значение LightDir
190       Записывает в SkyLight->SourceCubemapAngle значение Profile.LightingRigRotation
191       Записывает в bSkyChanged значение true
195   Если (FloorMeshComponent)
197     Объявляет — UStaticMesh* FloorMesh = Profile.GetEnvironmentFloorMesh();
198     Вызывает SetFloorMesh(FloorMesh)
199     Вызывает FloorMeshComponent->SetRelativeScale3D(Profile.EnvironmentFloorScale)
200     Вызывает FloorMeshComponent->SetRelativeRotation(Profile.EnvironmentFloorRotation)
201     Объявляет — UMaterialInterface* FloorMaterial = Profile.GetEnvironmentFloorMaterial();
202     Цикл — for (int32 Index = 0; Index < FloorMeshComponent->GetNumMaterials(); Index++)
204       Вызывает FloorMeshComponent->SetMaterial(Index, FloorMaterial)
209 Если (bUpdatePostProcessing)
211   Записывает в PostProcessComponent->Settings значение Profile.PostProcessingSettings
212   Записывает в PostProcessComponent->bEnabled значение Profile.bPostProcessingEnabled
213   Записывает в bPostProcessing значение Profile.bPostProcessingEnabled
216 Если (bUpdateDirectionalLight && DirectionalLight)
218   Если (!FMath::IsNearlyEqual(DirectionalLight->Intensity, Profile.DirectionalLightIntensity, 0.05f))
220     Вызывает DirectionalLight->SetIntensity(Profile.DirectionalLightIntensity)
222   Вызывает DirectionalLight->SetLightColor(Profile.DirectionalLightColor)
225 Вызывает SkyComponent->SetVisibility(Profile.bShowEnvironment, true)
227 Если (SkyLight)
229   Вызывает SkyLight->SetVisibility(Profile.bUseSkyLighting, true)
231 Вызывает FloorMeshComponent->SetVisibility(Profile.bShowFloor, true)
233 Записывает в bRotateLighting значение Profile.bRotateLightingRig
234 Записывает в CurrentRotationSpeed значение Profile.RotationSpeed
```

<a id="sym-996572"></a>

## FAdvancedPreviewScene::GetBackgroundColor

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 237 · function

```
FLinearColor FAdvancedPreviewScene::GetBackgroundColor() const
```

AST · строки 237–241

```
239 Объявляет — FLinearColor Color = DefaultSettings->Profiles[CurrentProfileIndex].EnvironmentColor;
240 Возвращает Color * DefaultSettings->Profiles[CurrentProfileIndex].EnvironmentIntensity
```

<a id="sym-996573"></a>

## FAdvancedPreviewScene::GetFloorOffset

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 243 · function

```
float FAdvancedPreviewScene::GetFloorOffset() const
```

AST · строки 243–246

```
245 Возвращает -(float)FloorMeshComponent->GetRelativeLocation().Z
```

<a id="sym-996574"></a>

## FAdvancedPreviewScene::SetFloorOffset

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 248 · function

```
void FAdvancedPreviewScene::SetFloorOffset(const float InFloorOffset)
```

AST · строки 248–251

```
250 Вызывает FloorMeshComponent->SetRelativeLocation(FVector(0, 0, -(InFloorOffset)))
```

<a id="sym-996575"></a>

## FAdvancedPreviewScene::SetProfileIndex

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 253 · function

```
void FAdvancedPreviewScene::SetProfileIndex(const int32 InProfileIndex)
```

AST · строки 253–268

```
255 Если (CurrentProfileIndex == InProfileIndex)
257   Завершает вызов без значения
260 Записывает в CurrentProfileIndex значение InProfileIndex
261 Вызывает DefaultSettings->Profiles[CurrentProfileIndex].LoadProfileObjects()
262 Вызывает SetLightDirection(DefaultSettings->Profiles[CurrentProfileIndex].DirectionalLightRotation)
263 Записывает в PreviousRotation значение DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
264 Записывает в UILightingRigRotationDelta значение 0.0f
266 Вызывает UpdateScene(DefaultSettings->Profiles[CurrentProfileIndex])
267 Вызывает DefaultSettings->OnAssetViewerSettingsChanged().Broadcast(NAME_None)
```

<a id="sym-996576"></a>

## FAdvancedPreviewScene::GetCurrentProfile

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 270 · function

```
FPreviewSceneProfile * FAdvancedPreviewScene::GetCurrentProfile() const
```

AST · строки 270–277

```
272 Если (DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex))
274   Возвращает &DefaultSettings->Profiles[CurrentProfileIndex]
276 Возвращает nullptr
```

<a id="sym-996577"></a>

## FAdvancedPreviewScene::Tick

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 279 · function

```
void FAdvancedPreviewScene::Tick(float DeltaTime)
```

AST · строки 279–324

```
281 Вызывает checkf(DefaultSettings && DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex), TEXT("Invalid default settings pointer or current profile index"))
282 Вызывает UpdateCaptureContents()
284 Объявляет — FPreviewSceneProfile& Profile = DefaultSettings->Profiles[CurrentProfileIndex];
285 Если (Profile.bRotateLightingRig)
287   Записывает в CurrentRotationSpeed значение Profile.RotationSpeed
288   Записывает в Profile.LightingRigRotation значение FMath::Fmod(FMath::Max(FMath::Min(Profile.LightingRigRotation + (CurrentRotationSpeed * DeltaTime), 360.0f), 0.0f), 360.0f)
290   Объявляет — FRotator LightDir = GetLightDirection();
291   Обновляет LightDir.Yaw операцией += с DeltaTime * -CurrentRotationSpeed
292   Вызывает SetLightDirection(LightDir)
293   Записывает в DefaultSettings->Profiles[CurrentProfileIndex].DirectionalLightRotation значение LightDir
296 Если (!FMath::IsNearlyEqual(PreviousRotation, Profile.LightingRigRotation, 0.05f))
298   Записывает в SkyLight->SourceCubemapAngle значение Profile.LightingRigRotation
299   Вызывает SkyLight->SetCaptureIsDirty()
300   Вызывает SkyLight->MarkRenderStateDirty()
301   Вызывает SkyLight->UpdateSkyCaptureContents(PreviewWorld)
303   Вызывает InstancedSkyMaterial->SetScalarParameterValueEditorOnly(FName("CubemapRotation"), Profile.LightingRigRotation / 360.0f)
304   Вызывает InstancedSkyMaterial->PostEditChange()
306   Объявляет — const bool bInsideTick = true;
307   Вызывает UReflectionCaptureComponent::UpdateReflectionCaptureContents(PreviewWorld, nullptr, false, false, bInsideTick)
308   Вызывает PreviewWorld->UpdateAllSkyCaptures()
310   Записывает в PreviousRotation значение Profile.LightingRigRotation
311   Записывает в UILightingRigRotationDelta значение 0.0f
315 Если (bSkyChanged)
317   Вызывает SkyLight->SetCaptureIsDirty()
318   Вызывает SkyLight->MarkRenderStateDirty()
319   Вызывает SkyLight->UpdateSkyCaptureContents(PreviewWorld)
321   Вызывает InstancedSkyMaterial->PostEditChange()
322   Записывает в bSkyChanged значение false
```

<a id="sym-996578"></a>

## FAdvancedPreviewScene::GetStatId

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 326 · function

```
TStatId FAdvancedPreviewScene::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает TStatId()
```

<a id="sym-996579"></a>

## FAdvancedPreviewScene::HandleViewportInput

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 331 · function

```
const bool FAdvancedPreviewScene::HandleViewportInput(FViewport * InViewport,FInputDeviceId DeviceId,FKey Key,float Delta,float DeltaTime,int32 NumSamples,bool bGamepad)
```

AST · строки 331–366

```
333 Объявляет — bool bResult = false;
334 Объявляет — const bool bMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton) || InViewport->KeyState(EKeys::MiddleMouseButton) || InViewport->KeyState(EKeys::RightMouseButton);
336 Объявляет — const bool bSkyMove = InViewport->KeyState(EKeys::K);
337 Объявляет — const bool bLightMoveDown = InViewport->KeyState(EKeys::L);
340 Объявляет — const float DragX = (Key == EKeys::MouseX) ? Delta : 0.f;
341 Объявляет — const float DragY = (Key == EKeys::MouseY) ? Delta : 0.f;
344 Объявляет — bool bUsesViewportInteractions = UsesViewportInteractions(static_cast<FEditorViewportClient*>(InViewport->GetClient()));
346 Если (!bUsesViewportInteractions)
349   Если (bSkyMove && bMouseButtonDown)
351     Объявляет — static constexpr float SkyRotationSpeed = 0.22f;
352     Объявляет — float SkyRotation = GetSkyRotation();
353     Обновляет SkyRotation операцией += с -DragX * SkyRotationSpeed
354     Вызывает SetSkyRotation(SkyRotation)
355     Записывает в bResult значение true
358   Если (bLightMoveDown && (!FMath::IsNearlyZero(DragX) || !FMath::IsNearlyZero(DragY)))
361     Записывает в DefaultSettings->Profiles[CurrentProfileIndex].DirectionalLightRotation значение GetLightDirection()
365 Возвращает bResult
```

<a id="sym-996580"></a>

## FAdvancedPreviewScene::HandleInputKey

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 368 · function

```
const bool FAdvancedPreviewScene::HandleInputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 368–380

```
370 Если (EventArgs.Event == IE_Pressed)
372   Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
373   Если (UICommandList->ProcessCommandBindings(EventArgs.Key, KeyState, (EventArgs.Event == IE_Repeat)))
375     Возвращает true
379 Возвращает false
```

<a id="sym-996581"></a>

## FAdvancedPreviewScene::GetFloorVisibility

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 382 · function

```
bool FAdvancedPreviewScene::GetFloorVisibility() const
```

AST · строки 382–389

```
384 Если (FloorMeshComponent)
386   Возвращает FloorMeshComponent->GetVisibleFlag()
388 Возвращает false
```

<a id="sym-996582"></a>

## FAdvancedPreviewScene::SetFloorVisibility

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 391 · function

```
void FAdvancedPreviewScene::SetFloorVisibility(const bool bVisible,const bool bDirect)
```

AST · строки 391–409

```
394 Если (!bDirect)
396   Объявляет — FName PropertyName("bShowFloor");
398   Объявляет — FProperty* FloorProperty = FindFProperty<FProperty>(FPreviewSceneProfile::StaticStruct(), PropertyName);
399   Записывает в DefaultSettings->Profiles[CurrentProfileIndex].bShowFloor значение bVisible
401   Объявляет — FPropertyChangedEvent PropertyEvent(FloorProperty);
402   Вызывает DefaultSettings->PostEditChangeProperty(PropertyEvent)
404 Иначе
407   Вызывает FloorMeshComponent->SetVisibility(bVisible ? DefaultSettings->Profiles[CurrentProfileIndex].bShowFloor : bVisible)
```

<a id="sym-996583"></a>

## FAdvancedPreviewScene::SetEnvironmentVisibility

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 411 · function

```
void FAdvancedPreviewScene::SetEnvironmentVisibility(const bool bVisible,const bool bDirect)
```

AST · строки 411–427

```
414 Если (!bDirect)
416   Объявляет — FProperty* EnvironmentProperty = FindFProperty<FProperty>(FPreviewSceneProfile::StaticStruct(), GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bShowEnvironment));
417   Записывает в DefaultSettings->Profiles[CurrentProfileIndex].bShowEnvironment значение bVisible
419   Объявляет — FPropertyChangedEvent PropertyEvent(EnvironmentProperty);
420   Вызывает DefaultSettings->PostEditChangeProperty(PropertyEvent)
422 Иначе
425   Вызывает SkyComponent->SetVisibility(bVisible ? DefaultSettings->Profiles[CurrentProfileIndex].bShowEnvironment : bVisible)
```

<a id="sym-996584"></a>

## FAdvancedPreviewScene::GetSkyRotation

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 429 · function

```
const float FAdvancedPreviewScene::GetSkyRotation() const
```

AST · строки 429–433

```
431 Вызывает checkf(DefaultSettings && DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex), TEXT("Invalid default settings pointer or current profile index"))
432 Возвращает DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
```

<a id="sym-996585"></a>

## FAdvancedPreviewScene::SetSkyRotation

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 435 · function

```
void FAdvancedPreviewScene::SetSkyRotation(const float SkyRotation)
```

AST · строки 435–446

```
437 Вызывает checkf(DefaultSettings && DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex), TEXT("Invalid default settings pointer or current profile index"))
439 Объявляет — float ClampedSkyRotation = FMath::Fmod(SkyRotation, 360.0f);
441 Если (ClampedSkyRotation < 0.0f)
443   Обновляет ClampedSkyRotation операцией += с 360.0f
445 Записывает в DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation значение ClampedSkyRotation
```

<a id="sym-996586"></a>

## FAdvancedPreviewScene::IsUsingPostProcessing

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 448 · function

```
const bool FAdvancedPreviewScene::IsUsingPostProcessing() const
```

AST · строки 448–451

```
450 Возвращает bPostProcessing
```

<a id="sym-996587"></a>

## FAdvancedPreviewScene::GetCurrentProfileIndex

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 453 · function

```
const int32 FAdvancedPreviewScene::GetCurrentProfileIndex() const
```

AST · строки 453–456

```
455 Возвращает CurrentProfileIndex
```

<a id="sym-996588"></a>

## FAdvancedPreviewScene::GetFloorMeshComponent

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 458 · function

```
const UStaticMeshComponent * FAdvancedPreviewScene::GetFloorMeshComponent() const
```

AST · строки 458–462

```
460 Вызывает checkf(FloorMeshComponent != nullptr, TEXT("Invalid floor mesh component pointer"))
461 Возвращает FloorMeshComponent
```

<a id="sym-996589"></a>

## FAdvancedPreviewScene::BindCommands

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 464 · function

```
void FAdvancedPreviewScene::BindCommands()
```

AST · строки 464–495

```
466 Записывает в UICommandList значение CreateCommandList()
468 Объявляет — const FAdvancedPreviewSceneCommands& Commands = FAdvancedPreviewSceneCommands::Get();
470 Вызывает UICommandList->MapAction(Commands.ToggleFloor, FExecuteAction::CreateRaw(this, &FAdvancedPreviewScene::HandleToggleFloor), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FAdvancedPreviewScene::IsFloorEnabled) )
476 Вызывает UICommandList->MapAction(Commands.ToggleEnvironment, FExecuteAction::CreateRaw(this, &FAdvancedPreviewScene::HandleToggleEnvironment), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FAdvancedPreviewScene::IsEnvironmentEnabled) )
482 Вызывает UICommandList->MapAction(Commands.TogglePostProcessing, FExecuteAction::CreateRaw(this, &FAdvancedPreviewScene::HandleTogglePostProcessing), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FAdvancedPreviewScene::IsPostProcessingEnabled) )
488 Вызывает UICommandList->MapAction(Commands.NextProfile, FExecuteAction::CreateRaw(this, &FAdvancedPreviewScene::NavigateProfile, ENavigationDirection::Forward) )
492 Вызывает UICommandList->MapAction(Commands.PreviousProfile, FExecuteAction::CreateRaw(this, &FAdvancedPreviewScene::NavigateProfile, ENavigationDirection::Backward) )
```

<a id="sym-996590"></a>

## FAdvancedPreviewScene::CreateCommandList

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 497 · function

```
TSharedRef<FUICommandList> FAdvancedPreviewScene::CreateCommandList()
```

AST · строки 497–500

```
499 Возвращает MakeShared<FUICommandList>()
```

<a id="sym-996591"></a>

## FAdvancedPreviewScene::HandleToggleEnvironment

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 502 · function

```
void FAdvancedPreviewScene::HandleToggleEnvironment()
```

Передаёт управление SetEnvironmentVisibility с аргументами !DefaultSettings->Profiles[CurrentProfileIndex].bShowEnvironment. Сам вызов записан как отдельная инструкция.

AST · строки 502–505

```
504 Вызывает SetEnvironmentVisibility(!DefaultSettings->Profiles[CurrentProfileIndex].bShowEnvironment)
```

<a id="sym-996592"></a>

## FAdvancedPreviewScene::IsEnvironmentEnabled

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 507 · function

```
bool FAdvancedPreviewScene::IsEnvironmentEnabled() const
```

AST · строки 507–510

```
509 Возвращает DefaultSettings->Profiles[CurrentProfileIndex].bShowEnvironment
```

<a id="sym-996593"></a>

## FAdvancedPreviewScene::HandleToggleFloor

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 512 · function

```
void FAdvancedPreviewScene::HandleToggleFloor()
```

Передаёт управление SetFloorVisibility с аргументами !DefaultSettings->Profiles[CurrentProfileIndex].bShowFloor. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает SetFloorVisibility(!DefaultSettings->Profiles[CurrentProfileIndex].bShowFloor)
```

<a id="sym-996594"></a>

## FAdvancedPreviewScene::IsFloorEnabled

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 517 · function

```
bool FAdvancedPreviewScene::IsFloorEnabled() const
```

AST · строки 517–520

```
519 Возвращает DefaultSettings->Profiles[CurrentProfileIndex].bShowFloor
```

<a id="sym-996595"></a>

## FAdvancedPreviewScene::HandleToggleGrid

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 522 · function

```
void FAdvancedPreviewScene::HandleToggleGrid()
```

AST · строки 522–525

```
523 Пустое тело функции.
```

<a id="sym-996596"></a>

## FAdvancedPreviewScene::IsGridEnabled

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 527 · function

```
bool FAdvancedPreviewScene::IsGridEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 527–531

```
530 Возвращает false
```

<a id="sym-996597"></a>

## FAdvancedPreviewScene::HandleTogglePostProcessing

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 533 · function

```
void FAdvancedPreviewScene::HandleTogglePostProcessing()
```

AST · строки 533–544

```
535 Объявляет — FPreviewSceneProfile& Profile = DefaultSettings->Profiles[CurrentProfileIndex];
536 Записывает в Profile.bPostProcessingEnabled значение !Profile.bPostProcessingEnabled
537 Записывает в PostProcessComponent->bEnabled значение Profile.bPostProcessingEnabled
538 Записывает в bPostProcessing значение Profile.bPostProcessingEnabled
540 Объявляет — FName PropertyName("bPostProcessingEnabled");
541 Объявляет — FProperty* PostProcessingProperty = FindFProperty<FProperty>(FPreviewSceneProfile::StaticStruct(), PropertyName);
542 Объявляет — FPropertyChangedEvent PropertyEvent(PostProcessingProperty);
543 Вызывает DefaultSettings->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-996598"></a>

## FAdvancedPreviewScene::IsPostProcessingEnabled

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 546 · function

```
bool FAdvancedPreviewScene::IsPostProcessingEnabled() const
```

AST · строки 546–549

```
548 Возвращает DefaultSettings->Profiles[CurrentProfileIndex].bPostProcessingEnabled
```

<a id="sym-996599"></a>

## FAdvancedPreviewScene::SetFloorMesh

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 551 · function

```
void FAdvancedPreviewScene::SetFloorMesh(UStaticMesh * InFloorMesh)
```

AST · строки 551–557

```
553 Если (FloorMeshComponent)
555   Вызывает FloorMeshComponent->SetStaticMesh(InFloorMesh)
```

<a id="sym-996600"></a>

## FAdvancedPreviewScene::SetFloorMaterial

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 559 · function

```
void FAdvancedPreviewScene::SetFloorMaterial(UMaterialInterface * InFloorMaterial,int32 InIndex)
```

AST · строки 559–575

```
561 Если (FloorMeshComponent)
563   Если (InIndex == INDEX_NONE)
565     Цикл — for (int32 Index = 0; Index < FloorMeshComponent->GetNumMaterials(); Index++)
567       Вызывает FloorMeshComponent->SetMaterial(Index, InFloorMaterial)
570   Иначе
572     Вызывает FloorMeshComponent->SetMaterial(InIndex, InFloorMaterial)
```

<a id="sym-996601"></a>

## FAdvancedPreviewScene::SetFloorMeshRotation

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 577 · function

```
void FAdvancedPreviewScene::SetFloorMeshRotation(const FRotator & InRotation)
```

AST · строки 577–583

```
579 Если (FloorMeshComponent)
581   Вызывает FloorMeshComponent->SetRelativeRotation(InRotation)
```

<a id="sym-996602"></a>

## FAdvancedPreviewScene::SetFloorMeshScale

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 585 · function

```
void FAdvancedPreviewScene::SetFloorMeshScale(const FVector & InScale)
```

AST · строки 585–591

```
587 Если (FloorMeshComponent)
589   Вызывает FloorMeshComponent->SetRelativeScale3D(InScale)
```

<a id="sym-996603"></a>

## FAdvancedPreviewScene::OnAssetViewerSettingsRefresh

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 593 · function

```
void FAdvancedPreviewScene::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

AST · строки 593–634

```
596 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName))
598   Записывает в CurrentProfileIndex значение GetDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex
599   Записывает в CurrentProfileIndex значение DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex) ? CurrentProfileIndex : 0
600   Записывает в PreviousRotation значение DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
601   Записывает в UILightingRigRotationDelta значение 0.0f
603   Вызывает UpdateScene(DefaultSettings->Profiles[CurrentProfileIndex])
605   Вызывает OnProfileChangedDelegate.Broadcast(DefaultSettings->Profiles[CurrentProfileIndex], InPropertyName)
607 Иначе
607   Если (DefaultSettings->Profiles.IsValidIndex(CurrentProfileIndex))
609     Объявляет — const bool bNameNone = InPropertyName == NAME_None;
611     Объявляет — static const TSet<FName> EnvironmentPropertiesName { GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, EnvironmentCubeMap), GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, EnvironmentFloorMesh), GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, EnvironmentFloorRotation), GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, EnvironmentFloorScale), GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, EnvironmentFloorMaterial), GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, LightingRigRotation), GET_MEMBER_NAME_CHECKED(UAssetViewerSettings, Profiles) };
622     Объявляет — const bool bUpdateEnvironment = EnvironmentPropertiesName.Contains(InPropertyName);
623     Объявляет — const bool bUpdateSkyLight = bUpdateEnvironment || (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, SkyLightIntensity) || InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bUseSkyLighting) || (InPropertyName == GET_MEMBER_NAME_CHECKED(UAssetViewerSettings, Profiles)));
624     Объявляет — const bool bUpdateDirectionalLight = (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, DirectionalLightIntensity)) || (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, DirectionalLightColor));
625     Объявляет — const bool bUpdatePostProcessing = (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, PostProcessingSettings)) || (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bPostProcessingEnabled));
627     Обновляет UILightingRigRotationDelta операцией += с PreviousRotation - DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
628     Записывает в PreviousRotation значение DefaultSettings->Profiles[CurrentProfileIndex].LightingRigRotation
630     Вызывает UpdateScene(DefaultSettings->Profiles[CurrentProfileIndex], bUpdateSkyLight || bNameNone, bUpdateEnvironment || bNameNone, bUpdatePostProcessing || bNameNone, bUpdateDirectionalLight || bNameNone)
632     Вызывает OnProfileChangedDelegate.Broadcast(DefaultSettings->Profiles[CurrentProfileIndex], InPropertyName)
```

<a id="sym-996604"></a>

## FAdvancedPreviewScene::UsesViewportInteractions

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 636 · function

```
bool FAdvancedPreviewScene::UsesViewportInteractions(const FEditorViewportClient * InViewportClient) const
```

AST · строки 636–655

```
638 Если (!ensure(InViewportClient))
640   Возвращает false
643 Объявляет — FEditorModeTools* ModeTools = InViewportClient->GetModeTools();
644 Если (!ModeTools)
646   Возвращает false
649 Если (const UModeManagerInteractiveToolsContext* ITFContext = ModeTools->GetInteractiveToolsContext())
651   Возвращает ITFContext->UsesViewportInteractions()
654 Возвращает false
```

<a id="sym-996605"></a>

## FAdvancedPreviewScene::NavigateProfile

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 657 · function

```
void FAdvancedPreviewScene::NavigateProfile(ENavigationDirection InDirection)
```

AST · строки 657–675

```
659 Объявляет — const bool bMoveForward = InDirection == ENavigationDirection::Forward;
660 Объявляет — int32 NewProfileIndex = bMoveForward ? CurrentProfileIndex + 1 : CurrentProfileIndex - 1;
661 Если (!DefaultSettings->Profiles.IsValidIndex(NewProfileIndex))
663   Записывает в NewProfileIndex значение bMoveForward ? 0 : DefaultSettings->Profiles.Num() - 1
666 Записывает в GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex значение NewProfileIndex
667 Вызывает SetProfileIndex(NewProfileIndex)
668 Вызывает OnProfileChangedDelegate.Broadcast(DefaultSettings->Profiles[NewProfileIndex], /** Proprety */NAME_None)
671 Объявляет — FSlateNotificationManager& NotificationManager = FSlateNotificationManager::Get();
672 Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("NavigateAdvancedPreviewSceneProfile", "Applying scene profile: {0}"), FText::FromString(DefaultSettings->Profiles[NewProfileIndex].ProfileName)));
673 Записывает в Info.ExpireDuration значение 4.f
674 Вызывает NotificationManager.AddNotification(Info)
```

<a id="sym-996606"></a>

## FAdvancedPreviewScene::AddPreviewSceneInteractions

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewScene.cpp, строка 677 · function

```
void FAdvancedPreviewScene::AddPreviewSceneInteractions(UViewportInteractionsBehaviorSource * InBehaviorSource)
```

AST · строки 677–684

```
679 Если (InBehaviorSource)
681   Вызывает InBehaviorSource->AddInteraction<UViewportSkyRotationInteraction>()
682   Вызывает InBehaviorSource->AddInteraction<UViewportLightRotationInteraction>()
```

<a id="sym-996607"></a>

## FAdvancedPreviewSceneCommands::RegisterCommands

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneCommands.cpp, строка 11 · function

```
void FAdvancedPreviewSceneCommands::RegisterCommands()
```

AST · строки 11–21

```
13 Вызывает UI_COMMAND(ToggleEnvironment, "Toggle Environment", "Toggles Environment visibility", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::I))
14 Вызывает UI_COMMAND(ToggleFloor, "Toggle Floor", "Toggles floor visibility", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::O))
15 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UI_COMMAND(ToggleGrid, "Toggle Grid", "Toggles grid visibility", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::G));
17 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UI_COMMAND(TogglePostProcessing, "Toggle Post Processing", "Toggles whether Post Processing is enabled", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::P));
19 Вызывает UI_COMMAND(NextProfile, "Next profile", "Navigate to the following profile", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::Down))
20 Вызывает UI_COMMAND(PreviousProfile, "Previous profile", "Navigate to the preceding profile", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt | EModifierKey::Shift, EKeys::Up))
```

<a id="sym-996608"></a>

## UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneMenus.cpp, строка 16 · function

```
void UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings(FName InAssetViewerProfileSubmenuName,const FSettingsOptions & InSettingsOptions)
```

AST · строки 16–55

```
18 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InAssetViewerProfileSubmenuName);
19 Если (!Submenu)
21   Завершает вызов без значения
24 Объявляет — FToolMenuSection& Section = Submenu->FindOrAddSection( "PreviewSceneSettings", LOCTEXT("PreviewProfileSceneSettingsSectionLabel", "Preview Scene Options") );
29 Если (InSettingsOptions.bShowToggleEnvironment)
31   Вызывает Section.AddMenuEntry( FAdvancedPreviewSceneCommands::Get().ToggleEnvironment, LOCTEXT("ToggleEnvironmentLabel", "Background"), LOCTEXT("ToggleEnvironmentTooltip", "Set the visibility of the preview scene's background.") )
38 Если (InSettingsOptions.bShowToggleFloor)
40   Вызывает Section.AddMenuEntry( FAdvancedPreviewSceneCommands::Get().ToggleFloor, LOCTEXT("ToggleFloorLabel", "Floor"), LOCTEXT("ToggleFloorTooltip", "Set the visibility of the preview scene's floor.") )
47 Если (InSettingsOptions.bShowTogglePostProcessing)
49   Вызывает Section.AddMenuEntry( FAdvancedPreviewSceneCommands::Get().TogglePostProcessing, LOCTEXT("TogglePostProcessingLabel", "Post Processing"), LOCTEXT("TogglePostProcessingTooltip", "Set whether the preview scene includes post processing.") )
```

<a id="sym-996609"></a>

## UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneMenus.cpp, строка 62 · function

```
void UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(const TSharedPtr<FAdvancedPreviewScene> & Scene,const TSharedPtr<FEditorViewportClient> & Client)
```

AST · строки 62–71

```
64 Вызывает Scene->OnProfileChanged().AddStatic(&DefaultOnSettingsChangedHandler, Client.ToWeakPtr())
66 Если (FPreviewSceneProfile* Profile = Scene->GetCurrentProfile())
69   Вызывает DefaultOnSettingsChangedHandler(*Profile, NAME_None, Client)
```

<a id="sym-996610"></a>

## UE::AdvancedPreviewScene::DefaultOnSettingsChangedHandler

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneMenus.cpp, строка 73 · function

```
void UE::AdvancedPreviewScene::DefaultOnSettingsChangedHandler(const FPreviewSceneProfile & Profile,FName PropertyName,TWeakPtr<FEditorViewportClient> Client)
```

AST · строки 73–86

```
75 Если (TSharedPtr<FEditorViewportClient> ViewportClient = Client.Pin())
77   Вызывает Profile.SetShowFlags(ViewportClient->EngineShowFlags)
79   Если (Profile.bRotateLightingRig && !ViewportClient->IsRealtime())
81     Вызывает ViewportClient->SetRealtime(true)
84   Вызывает ViewportClient->Invalidate()
```

<a id="sym-996611"></a>

## FAdvancedPreviewSceneModule::StartupModule

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneModule.cpp, строка 12 · function

```
void FAdvancedPreviewSceneModule::StartupModule()
```

Передаёт управление FAdvancedPreviewSceneCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает FAdvancedPreviewSceneCommands::Register()
```

<a id="sym-996612"></a>

## FAdvancedPreviewSceneModule::ShutdownModule

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneModule.cpp, строка 17 · function

```
void FAdvancedPreviewSceneModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-996613"></a>

## FAdvancedPreviewSceneModule::CreateAdvancedPreviewSceneSettingsWidget

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneModule.cpp, строка 21 · function

```
TSharedRef<SWidget> FAdvancedPreviewSceneModule::CreateAdvancedPreviewSceneSettingsWidget(const TSharedRef<FAdvancedPreviewScene> & InPreviewScene,UObject * InAdditionalSettings,const TArray<FDetailCustomizationInfo> & InDetailCustomizations,const TArray<FPropertyTypeCustomizationInfo> & InPropertyTypeCustomizations,const TArray<FDetailDelegates> & InDelegates)
```

AST · строки 21–29

```
23 Возвращает SNew(SAdvancedPreviewDetailsTab, InPreviewScene) .AdditionalSettings(InAdditionalSettings) .DetailCustomizations(InDetailCustomizations) .PropertyTypeCustomizations(InPropertyTypeCustomizations) .Delegates(InDelegates)
```

<a id="sym-996614"></a>

## IMPLEMENT_MODULE

Source/Editor/AdvancedPreviewScene/Private/AdvancedPreviewSceneModule.cpp, строка 31 · prototype

```
IMPLEMENT_MODULE(FAdvancedPreviewSceneModule,AdvancedPreviewScene)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-996615"></a>

## USharedProfiles::GetVersion

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 15 · function

```
EProfileConfigVersion USharedProfiles::GetVersion() const
```

AST · строки 15–18

```
17 Возвращает Version
```

<a id="sym-996616"></a>

## USharedProfiles::SetVersionToLatest

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 20 · function

```
void USharedProfiles::SetVersionToLatest()
```

Выполняет присваивание Version из EProfileConfigVersion::LatestVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в Version значение EProfileConfigVersion::LatestVersion
```

<a id="sym-996617"></a>

## FPreviewSceneProfile::GetEnvironmentFloorMesh

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 25 · function

```
UStaticMesh * FPreviewSceneProfile::GetEnvironmentFloorMesh() const
```

AST · строки 25–34

```
27 Если (!EnvironmentFloorMesh && !EnvironmentFloorMeshPath.IsEmpty())
29   Объявляет — FPreviewSceneProfile* MutableThis = const_cast<FPreviewSceneProfile*>(this);
30   Записывает в MutableThis->EnvironmentFloorMesh значение LoadObject<UStaticMesh>(nullptr, *EnvironmentFloorMeshPath)
33 Возвращает EnvironmentFloorMesh.Get()
```

<a id="sym-996618"></a>

## FPreviewSceneProfile::GetEnvironmentFloorMaterial

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 36 · function

```
UMaterialInterface * FPreviewSceneProfile::GetEnvironmentFloorMaterial() const
```

AST · строки 36–45

```
38 Если (!EnvironmentFloorMaterial && !EnvironmentFloorMaterialPath.IsEmpty())
40   Объявляет — FPreviewSceneProfile* MutableThis = const_cast<FPreviewSceneProfile*>(this);
41   Записывает в MutableThis->EnvironmentFloorMaterial значение LoadObject<UMaterialInterface>(nullptr, *EnvironmentFloorMaterialPath)
44 Возвращает EnvironmentFloorMaterial.Get()
```

<a id="sym-996619"></a>

## FPreviewSceneProfile::LoadProfileObjects

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 47 · function

```
void FPreviewSceneProfile::LoadProfileObjects()
```

AST · строки 47–52

```
49 Вызывает LoadEnvironmentMap()
50 Вызывает GetEnvironmentFloorMaterial()
51 Вызывает GetEnvironmentFloorMesh()
```

<a id="sym-996620"></a>

## FPreviewSceneProfile::PostEditChangeProperty

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 54 · function

```
void FPreviewSceneProfile::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

AST · строки 54–60

```
57 Записывает в EnvironmentCubeMapPath значение EnvironmentCubeMap.ToString()
58 Записывает в EnvironmentFloorMeshPath значение EnvironmentFloorMesh.ToString()
59 Записывает в EnvironmentFloorMaterialPath значение EnvironmentFloorMaterial.ToString()
```

<a id="sym-996621"></a>

## UDefaultEditorProfiles::GetProfile

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 62 · function

```
const FPreviewSceneProfile * UDefaultEditorProfiles::GetProfile(const FString & ProfileName)
```

AST · строки 62–73

```
64 Перебор — for (const FPreviewSceneProfile& Profile : Profiles)
66   Если (Profile.ProfileName == ProfileName)
68     Возвращает &Profile
72 Возвращает nullptr
```

<a id="sym-996622"></a>

## UAssetViewerSettings::UAssetViewerSettings

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 75 · function

```
UAssetViewerSettings::UAssetViewerSettings()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-996623"></a>

## UAssetViewerSettings::~UAssetViewerSettings

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 79 · function

```
UAssetViewerSettings::~UAssetViewerSettings()
```

AST · строки 79–85

```
81 Если (GEditor)
83   Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-996624"></a>

## UAssetViewerSettings::Get

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 87 · function

```
UAssetViewerSettings * UAssetViewerSettings::Get()
```

AST · строки 87–111

```
90 Объявляет — UAssetViewerSettings* DefaultSettings = GetMutableDefault<UAssetViewerSettings>();
93 Объявляет — static bool bInitialized = false;
94 Если (!bInitialized)
96   Вызывает DefaultSettings->SetFlags(RF_Transactional)
98   Перебор — for (FPreviewSceneProfile& Profile : DefaultSettings->Profiles)
100     Вызывает Profile.LoadProfileObjects()
102   Записывает в bInitialized значение true
104   Если (GEditor)
106     Вызывает GEditor->RegisterForUndo(DefaultSettings)
110 Возвращает DefaultSettings
```

<a id="sym-996625"></a>

## UAssetViewerSettings::GetCurrentUserProjectProfile

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 113 · function

```
FPreviewSceneProfile & UAssetViewerSettings::GetCurrentUserProjectProfile()
```

Границы Ctags · строки 113–116

```
115 Возвращает Get()->Profiles[GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex]
```

<a id="sym-996626"></a>

## UAssetViewerSettings::Save

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 118 · function

```
void UAssetViewerSettings::Save(bool bWarnIfFail)
```

AST · строки 118–146

```
120 Объявляет — ULocalProfiles* LocalProfilesObject = GetMutableDefault<ULocalProfiles>();
121 Объявляет — USharedProfiles* SharedProfilesObject = GetMutableDefault<USharedProfiles>();
123 Объявляет — TArray<FPreviewSceneProfile>& LocalProfiles = GetMutableDefault<ULocalProfiles>()->Profiles;
124 Объявляет — TArray<FPreviewSceneProfile>& SharedProfiles = GetMutableDefault<USharedProfiles>()->Profiles;
126 Вызывает LocalProfiles.Empty()
127 Вызывает SharedProfiles.Empty()
130 Перебор — for (FPreviewSceneProfile& Profile : Profiles)
132   Если (Profile.bSharedProfile)
134     Вызывает SharedProfiles.Add(Profile)
136   Иначе
138     Вызывает LocalProfiles.Add(Profile)
142 Вызывает LocalProfilesObject->SaveConfig()
144 Вызывает SharedProfilesObject->SaveConfig()
145 Вызывает SharedProfilesObject->TryUpdateDefaultConfigFile(FString(), bWarnIfFail)
```

<a id="sym-996627"></a>

## UAssetViewerSettings::PostEditChangeProperty

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 148 · function

```
void UAssetViewerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 148–167

```
150 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
152 Объявляет — FName PropertyName = InPropertyChangedEvent.GetPropertyName();
154 Объявляет — const int32 ProfileIndex = GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex;
155 Если (Profiles.IsValidIndex(ProfileIndex))
157   Вызывает Profiles[ProfileIndex].PostEditChangeProperty(InPropertyChangedEvent)
160 Если (NumProfiles != Profiles.Num())
162   Вызывает OnAssetViewerProfileAddRemovedEvent.Broadcast()
163   Записывает в NumProfiles значение Profiles.Num()
166 Вызывает OnAssetViewerSettingsChangedEvent.Broadcast(PropertyName)
```

<a id="sym-996628"></a>

## UAssetViewerSettings::PostEditChangeChainProperty

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 169 · function

```
void UAssetViewerSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & InPropertyChangedEvent)
```

AST · строки 169–198

```
171 Вызывает Super::PostEditChangeChainProperty(InPropertyChangedEvent)
173 Объявляет — FName PropertyName = NAME_None;
176 Если (FEditPropertyChain::TDoubleLinkedListNode* ProfileNode = InPropertyChangedEvent.PropertyChain.GetActiveMemberNode())
178   Записывает в ProfileNode значение ProfileNode->GetNextNode()
179   Если (ProfileNode)
181     Записывает в PropertyName значение ProfileNode->GetValue()->GetFName()
185 Объявляет — const int32 ProfileIndex = GetMutableDefault<UEditorPerProjectUserSettings>()->AssetViewerProfileIndex;
186 Если (Profiles.IsValidIndex(ProfileIndex))
188   Вызывает Profiles[ProfileIndex].PostEditChangeProperty(InPropertyChangedEvent)
191 Если (NumProfiles != Profiles.Num())
193   Вызывает OnAssetViewerProfileAddRemovedEvent.Broadcast()
194   Записывает в NumProfiles значение Profiles.Num()
197 Вызывает OnAssetViewerSettingsChangedEvent.Broadcast(PropertyName)
```

<a id="sym-996629"></a>

## UAssetViewerSettings::PostInitProperties

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 200 · function

```
void UAssetViewerSettings::PostInitProperties()
```

AST · строки 200–262

```
202 Вызывает Super::PostInitProperties()
204 Вызывает Profiles.Empty()
206 Объявляет — USharedProfiles* SharedProfilesDefault = GetMutableDefault<USharedProfiles>();
207 Объявляет — TArray<FPreviewSceneProfile>& SharedProfiles = SharedProfilesDefault->Profiles;
208 Перебор — for (FPreviewSceneProfile& Profile : SharedProfiles)
211   Если (SharedProfilesDefault->GetVersion() < EProfileConfigVersion::ApplyNewGridMaterial)
214     Если (Profile.EnvironmentFloorMaterialPath.IsEmpty() && Profile.bIsEngineDefaultProfile)
217       Записывает в Profile.EnvironmentFloorMaterialPath значение TEXT("/Engine/EngineMaterials/M_Grid.M_Grid")
221   Вызывает Profiles.Add(Profile)
224 Вызывает SharedProfilesDefault->SetVersionToLatest()
226 Объявляет — TArray<FPreviewSceneProfile>& LocalProfiles = GetMutableDefault<ULocalProfiles>()->Profiles;
227 Перебор — for (FPreviewSceneProfile& Profile : LocalProfiles)
229   Вызывает Profiles.Add(Profile)
232 Объявляет — TArray<FPreviewSceneProfile>& DefaultEditorProfiles = GetMutableDefault<UDefaultEditorProfiles>()->Profiles;
233 Перебор — for (FPreviewSceneProfile& ProfileToAdd : DefaultEditorProfiles)
238   Если (!Profiles.ContainsByPredicate([&ProfileToAdd](const FPreviewSceneProfile& Profile) { return Profile.ProfileName == ProfileToAdd.ProfileName; }))
243     Вызывает Profiles.Add(ProfileToAdd)
248 Если (!ensure(!Profiles.IsEmpty()))
251   Вызывает Profiles.AddDefaulted(1)
252   Записывает в Profiles[0].ProfileName значение TEXT("Profile_0")
255 Записывает в NumProfiles значение Profiles.Num()
257 Объявляет — UEditorPerProjectUserSettings* ProjectSettings = GetMutableDefault<UEditorPerProjectUserSettings>();
258 Если (!Profiles.IsValidIndex(ProjectSettings->AssetViewerProfileIndex))
260   Записывает в ProjectSettings->AssetViewerProfileIndex значение 0
```

<a id="sym-996630"></a>

## UAssetViewerSettings::PostInitProperties::__anon82a8596e0102

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 239 · function

```
UAssetViewerSettings::PostInitProperties::__anon82a8596e0102(const FPreviewSceneProfile& Profile)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [&ProfileToAdd]
240 Возвращает Profile.ProfileName == ProfileToAdd.ProfileName
```

<a id="sym-996631"></a>

## UAssetViewerSettings::PostUndo

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 264 · function

```
void UAssetViewerSettings::PostUndo(bool bSuccess)
```

AST · строки 264–270

```
266 Если (bSuccess)
268   Вызывает OnAssetViewerSettingsPostUndoEvent.Broadcast()
```

<a id="sym-996632"></a>

## UAssetViewerSettings::PostRedo

Source/Editor/AdvancedPreviewScene/Private/AssetViewerSettings.cpp, строка 272 · function

```
void UAssetViewerSettings::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает PostUndo(bSuccess)
```

<a id="sym-996633"></a>

## FPreviewProfileController::FPreviewProfileController

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 8 · function

```
FPreviewProfileController::FPreviewProfileController()
```

AST · строки 8–35

```
10 Записывает в PerProjectSettings значение GetMutableDefault<UEditorPerProjectUserSettings>()
11 Если (PerProjectSettings)
13   Записывает в AssetViewerSettings значение UAssetViewerSettings::Get()
14   Если (AssetViewerSettings)
16     Записывает в AssetViewerSettingsProfileAddRemoveHandle значение AssetViewerSettings->OnAssetViewerProfileAddRemoved().AddLambda([this]() { UpdateAssetViewerProfiles(); OnPreviewProfileListChanged().Broadcast(); })
22     Записывает в AssetViewerSettingsChangedHandle значение AssetViewerSettings->OnAssetViewerSettingsChanged().AddLambda([this](const FName& InPropertyName) { FString CurrProfileName = AssetViewerProfileNames[CurrentProfileIndex]; UpdateAssetViewerProfiles(); if (CurrProfileName != AssetViewerProfileNames[CurrentProfileIndex]) { OnPreviewProfileChanged().Broadcast(); } })
32     Вызывает UpdateAssetViewerProfiles()
```

<a id="sym-996634"></a>

## FPreviewProfileController::FPreviewProfileController::__anonf40d69420102

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 17 · function

```
FPreviewProfileController::FPreviewProfileController::__anonf40d69420102()
```

Лямбда AST · строки 17–20

```
16 Захват лямбды — [this]
18 Вызывает UpdateAssetViewerProfiles()
19 Вызывает OnPreviewProfileListChanged().Broadcast()
```

<a id="sym-996635"></a>

## FPreviewProfileController::FPreviewProfileController::__anonf40d69420202

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 23 · function

```
FPreviewProfileController::FPreviewProfileController::__anonf40d69420202(const FName& InPropertyName)
```

Лямбда AST · строки 23–30

```
22 Захват лямбды — [this]
24 Объявляет — FString CurrProfileName = AssetViewerProfileNames[CurrentProfileIndex];
25 Вызывает UpdateAssetViewerProfiles()
26 Если (CurrProfileName != AssetViewerProfileNames[CurrentProfileIndex])
28   Вызывает OnPreviewProfileChanged().Broadcast()
```

<a id="sym-996636"></a>

## FPreviewProfileController::~FPreviewProfileController

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 37 · function

```
FPreviewProfileController::~FPreviewProfileController()
```

AST · строки 37–44

```
39 Если (IsValid(AssetViewerSettings))
41   Вызывает AssetViewerSettings->OnAssetViewerProfileAddRemoved().Remove(AssetViewerSettingsProfileAddRemoveHandle)
42   Вызывает AssetViewerSettings->OnAssetViewerSettingsChanged().Remove(AssetViewerSettingsChangedHandle)
```

<a id="sym-996637"></a>

## FPreviewProfileController::UpdateAssetViewerProfiles

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 46 · function

```
void FPreviewProfileController::UpdateAssetViewerProfiles()
```

AST · строки 46–62

```
48 Вызывает AssetViewerProfileNames.Empty()
50 Если (AssetViewerSettings && PerProjectSettings)
53   Перебор — for (const FPreviewSceneProfile& Profile : AssetViewerSettings->Profiles)
55     Вызывает AssetViewerProfileNames.Add(Profile.ProfileName)
58   Записывает в CurrentProfileIndex значение PerProjectSettings->AssetViewerProfileIndex
60   Вызывает EnsureProfilesStateCoherence()
```

<a id="sym-996638"></a>

## FPreviewProfileController::GetPreviewProfiles

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 64 · function

```
TArray<FString> FPreviewProfileController::GetPreviewProfiles(int32 & OutCurrentProfileIndex) const
```

AST · строки 64–72

```
66 Если (PerProjectSettings && AssetViewerSettings)
68   Вызывает EnsureProfilesStateCoherence()
69   Записывает в OutCurrentProfileIndex значение CurrentProfileIndex
71 Возвращает AssetViewerProfileNames
```

<a id="sym-996639"></a>

## FPreviewProfileController::SetActiveProfile

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 74 · function

```
bool FPreviewProfileController::SetActiveProfile(const FString & ProfileName)
```

AST · строки 74–93

```
76 Если (IsValid(PerProjectSettings) && IsValid(AssetViewerSettings))
78   Вызывает EnsureProfilesStateCoherence()
80   Объявляет — int32 Index = AssetViewerProfileNames.IndexOfByKey(ProfileName);
81   Если (Index != INDEX_NONE && Index != PerProjectSettings->AssetViewerProfileIndex)
84     Записывает в PerProjectSettings->AssetViewerProfileIndex значение Index
85     Записывает в CurrentProfileIndex значение Index
88     Вызывает AssetViewerSettings->OnAssetViewerSettingsChanged().Broadcast(GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName))
89     Возвращает true
92 Возвращает false
```

<a id="sym-996640"></a>

## FPreviewProfileController::GetActiveProfile

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 95 · function

```
FString FPreviewProfileController::GetActiveProfile() const
```

AST · строки 95–103

```
97 Если (PerProjectSettings && AssetViewerSettings)
99   Вызывает EnsureProfilesStateCoherence()
100   Возвращает AssetViewerProfileNames[PerProjectSettings->AssetViewerProfileIndex]
102 Возвращает FString()
```

<a id="sym-996641"></a>

## FPreviewProfileController::HasAnyUserProfiles

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 105 · function

```
bool FPreviewProfileController::HasAnyUserProfiles() const
```

AST · строки 105–119

```
107 Если (AssetViewerSettings)
109   Перебор — for (const FPreviewSceneProfile& Profile : AssetViewerSettings->Profiles)
111     Если (!Profile.bIsEngineDefaultProfile)
113       Возвращает true
118 Возвращает false
```

<a id="sym-996642"></a>

## FPreviewProfileController::EnsureProfilesStateCoherence

Source/Editor/AdvancedPreviewScene/Private/PreviewProfileController.cpp, строка 121 · function

```
void FPreviewProfileController::EnsureProfilesStateCoherence() const
```

AST · строки 121–127

```
123 Вызывает ensureMsgf(AssetViewerProfileNames.Num() == AssetViewerSettings->Profiles.Num(), TEXT("List of profiles is out of sync with the list of corresponding profile names."))
124 Вызывает ensureMsgf(AssetViewerProfileNames.Num() > 0, TEXT("The list of profiles is expected to always have at least one default profile"))
125 Вызывает ensureMsgf(AssetViewerSettings->Profiles.IsValidIndex(PerProjectSettings->AssetViewerProfileIndex), TEXT("The active asset viewer profile is invalid."))
126 Вызывает ensureMsgf(CurrentProfileIndex == PerProjectSettings->AssetViewerProfileIndex, TEXT("The cached selected profile index is out of sync."))
```

<a id="sym-996643"></a>

## SAdvancedPreviewDetailsTab::SAdvancedPreviewDetailsTab

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 22 · function

```
SAdvancedPreviewDetailsTab::SAdvancedPreviewDetailsTab()
```

AST · строки 22–36

```
24 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
25 Если (DefaultSettings)
27   Записывает в RefreshDelegate значение DefaultSettings->OnAssetViewerSettingsChanged().AddRaw(this, &SAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh)
29   Записывает в AddRemoveProfileDelegate значение DefaultSettings->OnAssetViewerProfileAddRemoved().AddLambda([this]() { this->Refresh(); })
31   Записывает в PostUndoDelegate значение DefaultSettings->OnAssetViewerSettingsPostUndo().AddRaw(this, &SAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo)
34 Записывает в PerProjectSettings значение GetMutableDefault<UEditorPerProjectUserSettings>()
```

<a id="sym-996644"></a>

## SAdvancedPreviewDetailsTab::SAdvancedPreviewDetailsTab::__anon647192d30102

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 29 · function

```
SAdvancedPreviewDetailsTab::SAdvancedPreviewDetailsTab::__anon647192d30102()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [this]
29 Вызывает this->Refresh()
```

<a id="sym-996645"></a>

## SAdvancedPreviewDetailsTab::~SAdvancedPreviewDetailsTab

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 38 · function

```
SAdvancedPreviewDetailsTab::~SAdvancedPreviewDetailsTab()
```

AST · строки 38–48

```
40 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
41 Если (DefaultSettings)
43   Вызывает DefaultSettings->OnAssetViewerSettingsChanged().Remove(RefreshDelegate)
44   Вызывает DefaultSettings->OnAssetViewerProfileAddRemoved().Remove(AddRemoveProfileDelegate)
45   Вызывает DefaultSettings->OnAssetViewerSettingsPostUndo().Remove(PostUndoDelegate)
46   Вызывает DefaultSettings->Save()
```

<a id="sym-996646"></a>

## SAdvancedPreviewDetailsTab::Construct

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 50 · function

```
void SAdvancedPreviewDetailsTab::Construct(const FArguments & InArgs,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

AST · строки 50–141

```
52 Записывает в PreviewScenePtr значение InPreviewScene
53 Записывает в DefaultSettings значение UAssetViewerSettings::Get()
54 Записывает в AdditionalSettings значение InArgs._AdditionalSettings
55 Записывает в ProfileIndex значение DefaultSettings->Profiles.IsValidIndex(PerProjectSettings->AssetViewerProfileIndex) ? PerProjectSettings->AssetViewerProfileIndex : 0
56 Записывает в DetailCustomizations значение InArgs._DetailCustomizations
57 Записывает в PropertyTypeCustomizations значение InArgs._PropertyTypeCustomizations
58 Записывает в Delegates значение InArgs._Delegates
60 Вызывает CreateSettingsView()
62 Операция — this->ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(2.0f, 1.0f, 2.0f, 1.0f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f) [ SAssignNew(ProfileComboBox, STextComboBox) .ToolTipText(LOCTEXT("SceneProfileComboBoxToolTip", "Allows for switching between scene environment and lighting profiles.")) .OptionsSource(&ProfileNames) .OnSelectionChanged(this, &SAdvancedPreviewDetailsTab::ComboBoxSelectionChanged) .IsEnabled_Lambda([this]() -> bool { return !ProfileNames.IsEmpty(); }) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SAdvancedPreviewDetailsTab::AddProfileButtonClick) .Text(LOCTEXT("AddProfileButton", "Add Profile")) .ToolTipText(LOCTEXT("SceneProfileAddProfile", "Adds a new profile.")) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SAdvancedPreviewDetailsTab::CloneProfileButtonClick) .Text(LOCTEXT("CloneProfileButton", "Clone Profile")) .ToolTipText(LOCTEXT("SceneProfileCloneProfile", "Clones this profile into a new profile.")) ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick) .Text_Lambda([this]() { if (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile) { return LOCTEXT("ResetProfileButton", "Reset Profile"); } return LOCTEXT("RemoveProfileButton", "Remove Profile"); }) .ToolTipText_Lambda([this]() { if (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile) { return LOCTEXT("SceneProfileResetProfile", "Resets this engine profile to default settings. Cannot delete engine profiles."); } return LOCTEXT("SceneProfileRemoveProfile", "Removes the currently selected profile."); }) .IsEnabled_Lambda([this]()->bool { return ProfileNames.Num() > 1; }) ] ] + SVerticalBox::Slot() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SettingsView->AsShared() ] ] ]
139 Вызывает UpdateProfileNames()
140 Вызывает UpdateSettingsView()
```

<a id="sym-996647"></a>

## SAdvancedPreviewDetailsTab::Construct::__anon647192d30202

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 78 · function

```
bool SAdvancedPreviewDetailsTab::Construct::__anon647192d30202()
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this]
79 Возвращает !ProfileNames.IsEmpty()
```

<a id="sym-996648"></a>

## SAdvancedPreviewDetailsTab::Construct::__anon647192d30302

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 107 · function

```
SAdvancedPreviewDetailsTab::Construct::__anon647192d30302()
```

Лямбда AST · строки 107–113

```
106 Захват лямбды — [this]
108 Если (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile)
110   Возвращает LOCTEXT("ResetProfileButton", "Reset Profile")
112 Возвращает LOCTEXT("RemoveProfileButton", "Remove Profile")
```

<a id="sym-996649"></a>

## SAdvancedPreviewDetailsTab::Construct::__anon647192d30402

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 115 · function

```
SAdvancedPreviewDetailsTab::Construct::__anon647192d30402()
```

Лямбда AST · строки 115–121

```
114 Захват лямбды — [this]
116 Если (DefaultSettings->Profiles[ProfileIndex].bIsEngineDefaultProfile)
118   Возвращает LOCTEXT("SceneProfileResetProfile", "Resets this engine profile to default settings. Cannot delete engine profiles.")
120 Возвращает LOCTEXT("SceneProfileRemoveProfile", "Removes the currently selected profile.")
```

<a id="sym-996650"></a>

## SAdvancedPreviewDetailsTab::Construct::__anon647192d30502

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 123 · function

```
bool SAdvancedPreviewDetailsTab::Construct::__anon647192d30502()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this]
124 Возвращает ProfileNames.Num() > 1
```

<a id="sym-996651"></a>

## SAdvancedPreviewDetailsTab::ComboBoxSelectionChanged

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 143 · function

```
void SAdvancedPreviewDetailsTab::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 143–168

```
145 Объявляет — int32 NewSelectionIndex;
147 Если (ProfileNames.Find(NewSelection, NewSelectionIndex))
149   Если (const TSharedPtr<FAdvancedPreviewScene> PreviewScene = PreviewScenePtr.Pin())
152     Если (NewSelectionIndex == ProfileIndex && ProfileIndex == PerProjectSettings->AssetViewerProfileIndex && PreviewScene->GetCurrentProfileIndex() == ProfileIndex)
156       Завершает вызов без значения
159     Записывает в ProfileIndex значение NewSelectionIndex
160     Записывает в PerProjectSettings->AssetViewerProfileIndex значение ProfileIndex
161     Вызывает UpdateSettingsView()
162     Если (SelectInfo == ESelectInfo::Type::OnMouseClick)
164       Вызывает PreviewScene->SetProfileIndex(ProfileIndex)
```

<a id="sym-996652"></a>

## SAdvancedPreviewDetailsTab::UpdateSettingsView

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 170 · function

```
void SAdvancedPreviewDetailsTab::UpdateSettingsView()
```

AST · строки 170–180

```
172 Объявляет — TArray<UObject*> Objects;
173 Если (AdditionalSettings)
175   Вызывает Objects.Add(AdditionalSettings)
177 Вызывает Objects.Add(DefaultSettings)
179 Вызывает SettingsView->SetObjects(Objects, true)
```

<a id="sym-996653"></a>

## SAdvancedPreviewDetailsTab::UpdateProfileNames

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 182 · function

```
void SAdvancedPreviewDetailsTab::UpdateProfileNames()
```

AST · строки 182–202

```
184 Вызывает checkf(DefaultSettings->Profiles.Num(), TEXT("There should always be at least one profile available"))
185 Вызывает ProfileNames.Empty()
186 Перебор — for (FPreviewSceneProfile& Profile : DefaultSettings->Profiles)
188   Объявляет — FString Suffix = TEXT("");
189   Если (Profile.bSharedProfile)
191     Записывает в Suffix значение TEXT(" (Shared)")
193   Если (Profile.bIsEngineDefaultProfile)
195     Записывает в Suffix значение TEXT(" (Engine Default)")
197   Вызывает ProfileNames.Add(TSharedPtr<FString>(new FString(Profile.ProfileName + Suffix)))
200 Вызывает ProfileComboBox->RefreshOptions()
201 Вызывает ProfileComboBox->SetSelectedItem(ProfileNames[ProfileIndex])
```

<a id="sym-996654"></a>

## SAdvancedPreviewDetailsTab::AddProfileButtonClick

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 204 · function

```
FReply SAdvancedPreviewDetailsTab::AddProfileButtonClick()
```

AST · строки 204–249

```
206 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddSceneProfile", "Adding Preview Scene Profile"));
207 Вызывает DefaultSettings->Modify()
210 Записывает в ProfileIndex значение DefaultSettings->Profiles.AddDefaulted()
211 Объявляет — FPreviewSceneProfile& NewProfile = DefaultSettings->Profiles.Last();
212 Вызывает NewProfile.LoadProfileObjects()
215 Объявляет — bool bFoundValidName = false;
216 Объявляет — int32 ProfileAppendNum = FMath::Max(0, DefaultSettings->Profiles.Num() - 1);
217 Объявляет — FString NewProfileName;
218 Цикл с условием — while (!bFoundValidName)
220   Записывает в NewProfileName значение FString::Printf(TEXT("Profile_%i"), ProfileAppendNum)
222   Объявляет — bool bValidName = true;
223   Перебор — for (const FPreviewSceneProfile& Profile : DefaultSettings->Profiles)
225     Если (Profile.ProfileName == NewProfileName)
227       Записывает в bValidName значение false
228       Выходит из ближайшего цикла или switch — break;
232   Если (!bValidName)
234     Операция — ++ProfileAppendNum
237   Записывает в bFoundValidName значение bValidName
240 Записывает в NewProfile.ProfileName значение NewProfileName
241 Записывает в PerProjectSettings->AssetViewerProfileIndex значение ProfileIndex
242 Вызывает DefaultSettings->PostEditChange()
245 Вызывает Refresh()
246 Вызывает ProfileComboBox->SetSelectedItem(ProfileNames.Last())
248 Возвращает FReply::Handled()
```

<a id="sym-996655"></a>

## SAdvancedPreviewDetailsTab::CloneProfileButtonClick

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 251 · function

```
FReply SAdvancedPreviewDetailsTab::CloneProfileButtonClick()
```

AST · строки 251–299

```
253 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CloneSceneProfile", "Cloning Preview Scene Profile"));
254 Вызывает DefaultSettings->Modify()
257 Объявляет — const int32 CurrentProfileIndex = DefaultSettings->Profiles.IsValidIndex(ProfileIndex) ? ProfileIndex : 0;
258 Объявляет — FPreviewSceneProfile CurrentProfile = DefaultSettings->Profiles[CurrentProfileIndex];
259 Записывает в CurrentProfile.bIsEngineDefaultProfile значение false
260 Записывает в CurrentProfile.bSharedProfile значение false
261 Записывает в ProfileIndex значение DefaultSettings->Profiles.Add(CurrentProfile)
262 Объявляет — FPreviewSceneProfile& NewProfile = DefaultSettings->Profiles.Last();
265 Объявляет — bool bFoundValidName = false;
266 Объявляет — int32 ProfileAppendNum = FMath::Max(0, DefaultSettings->Profiles.Num() - 1);
267 Объявляет — FString NewProfileName;
268 Цикл с условием — while (!bFoundValidName)
270   Записывает в NewProfileName значение FString::Printf(TEXT("Profile_%i"), ProfileAppendNum)
272   Объявляет — bool bValidName = true;
273   Перебор — for (const FPreviewSceneProfile& Profile : DefaultSettings->Profiles)
275     Если (Profile.ProfileName == NewProfileName)
277       Записывает в bValidName значение false
278       Выходит из ближайшего цикла или switch — break;
282   Если (!bValidName)
284     Операция — ++ProfileAppendNum
287   Записывает в bFoundValidName значение bValidName
290 Записывает в NewProfile.ProfileName значение NewProfileName
291 Записывает в PerProjectSettings->AssetViewerProfileIndex значение ProfileIndex
292 Вызывает DefaultSettings->PostEditChange()
295 Вызывает Refresh()
296 Вызывает ProfileComboBox->SetSelectedItem(ProfileNames.Last())
298 Возвращает FReply::Handled()
```

<a id="sym-996656"></a>

## SAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 301 · function

```
FReply SAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick()
```

AST · строки 301–345

```
303 Объявляет — const FPreviewSceneProfile& CurrentProfile = DefaultSettings->Profiles[ProfileIndex];
305 Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNo, CurrentProfile.bIsEngineDefaultProfile ? FText::Format(LOCTEXT("ResetSceneProfileDialogMessage", "Do you want to reset this profile ?\n{0}"), FText::FromString(CurrentProfile.ProfileName)) : FText::Format(LOCTEXT("RemoveSceneProfileDialogMessage", "Do you want to remove this profile ?\n{0}"), FText::FromString(CurrentProfile.ProfileName)) );
312 Если (Result == EAppReturnType::No || Result == EAppReturnType::Cancel)
314   Возвращает FReply::Handled()
317 Объявляет — const FScopedTransaction Transaction( CurrentProfile.bIsEngineDefaultProfile ? FText::Format(LOCTEXT("ResetSceneProfile", "Reset Preview Scene Profile ({0})"), FText::FromString(CurrentProfile.ProfileName)) : FText::Format(LOCTEXT("RemoveSceneProfile", "Remove Preview Scene Profile ({0})"), FText::FromString(CurrentProfile.ProfileName)) );
322 Вызывает DefaultSettings->Modify()
324 Если (CurrentProfile.bIsEngineDefaultProfile)
326   Если (const FPreviewSceneProfile* DefaultEditorProfile = GetMutableDefault<UDefaultEditorProfiles>()->GetProfile(CurrentProfile.ProfileName))
329     Записывает в DefaultSettings->Profiles[ProfileIndex] значение *DefaultEditorProfile
330     Вызывает DefaultSettings->Profiles[ProfileIndex].LoadProfileObjects()
331     Вызывает DefaultSettings->PostEditChange()
332     Возвращает FReply::Handled()
340 Вызывает DefaultSettings->Profiles.RemoveAt(ProfileIndex)
341 Записывает в ProfileIndex значение DefaultSettings->Profiles.IsValidIndex(ProfileIndex - 1 ) ? ProfileIndex - 1 : 0
342 Записывает в PerProjectSettings->AssetViewerProfileIndex значение ProfileIndex
343 Вызывает DefaultSettings->PostEditChange()
344 Возвращает FReply::Handled()
```

<a id="sym-996657"></a>

## SAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 347 · function

```
void SAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

AST · строки 347–362

```
349 Если (!PreviewScenePtr.IsValid())
353   Завершает вызов без значения
356 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, ProfileName) || InPropertyName == GET_MEMBER_NAME_CHECKED(FPreviewSceneProfile, bSharedProfile) || ProfileIndex != PreviewScenePtr.Pin()->GetCurrentProfileIndex())
360   Вызывает Refresh()
```

<a id="sym-996658"></a>

## SAdvancedPreviewDetailsTab::CreateSettingsView

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 364 · function

```
void SAdvancedPreviewDetailsTab::CreateSettingsView()
```

AST · строки 364–394

```
367 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
369 Объявляет — FDetailsViewArgs DetailsViewArgs;
370 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
371 Записывает в DetailsViewArgs.bHideSelectionTip значение true
372 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Automatic
373 Записывает в DetailsViewArgs.bShowOptions значение false
374 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
376 Записывает в SettingsView значение EditModule.CreateDetailView(DetailsViewArgs)
378 Перебор — for (const FAdvancedPreviewSceneModule::FDetailCustomizationInfo& DetailCustomizationInfo : DetailCustomizations)
380   Вызывает SettingsView->RegisterInstancedCustomPropertyLayout(DetailCustomizationInfo.Struct, DetailCustomizationInfo.OnGetDetailCustomizationInstance)
383 Перебор — for (const FAdvancedPreviewSceneModule::FPropertyTypeCustomizationInfo& PropertyTypeCustomizationInfo : PropertyTypeCustomizations)
385   Вызывает SettingsView->RegisterInstancedCustomPropertyTypeLayout(PropertyTypeCustomizationInfo.StructName, PropertyTypeCustomizationInfo.OnGetPropertyTypeCustomizationInstance)
388 Перебор — for (FAdvancedPreviewSceneModule::FDetailDelegates& DetailDelegate : Delegates)
390   Вызывает DetailDelegate.OnPreviewSceneChangedDelegate.AddSP(this, &SAdvancedPreviewDetailsTab::OnPreviewSceneChanged)
393 Вызывает UpdateSettingsView()
```

<a id="sym-996659"></a>

## SAdvancedPreviewDetailsTab::Refresh

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 396 · function

```
void SAdvancedPreviewDetailsTab::Refresh()
```

AST · строки 396–403

```
398 Записывает в PerProjectSettings->AssetViewerProfileIndex значение DefaultSettings->Profiles.IsValidIndex(PerProjectSettings->AssetViewerProfileIndex) ? PerProjectSettings->AssetViewerProfileIndex : 0
399 Записывает в ProfileIndex значение PerProjectSettings->AssetViewerProfileIndex
400 Вызывает UpdateProfileNames()
401 Вызывает PreviewScenePtr.Pin()->SetProfileIndex(ProfileIndex)
402 Вызывает UpdateSettingsView()
```

<a id="sym-996660"></a>

## SAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 405 · function

```
void SAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo()
```

AST · строки 405–409

```
407 Вызывает Refresh()
408 Вызывает PreviewScenePtr.Pin()->UpdateScene(DefaultSettings->Profiles[ProfileIndex])
```

<a id="sym-996661"></a>

## SAdvancedPreviewDetailsTab::OnPreviewSceneChanged

Source/Editor/AdvancedPreviewScene/Private/SAdvancedPreviewDetailsTab.cpp, строка 411 · function

```
void SAdvancedPreviewDetailsTab::OnPreviewSceneChanged(TSharedRef<FAdvancedPreviewScene> PreviewScene)
```

AST · строки 411–415

```
413 Записывает в PreviewScenePtr значение PreviewScene
414 Вызывает Refresh()
```

<a id="sym-996662"></a>

## UViewportLightRotationInteraction::UViewportLightRotationInteraction

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportLightRotationInteraction.cpp, строка 15 · function

```
UViewportLightRotationInteraction::UViewportLightRotationInteraction()
```

AST · строки 15–27

```
17 Объявляет — using namespace UE::Editor::ViewportInteractions;
19 Записывает в InteractionName значение TEXT("LightRotation")
21 Вызывает ViewportClickDragBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::RightMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::MiddleMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::L) })
```

<a id="sym-996663"></a>

## UViewportLightRotationInteraction::Render

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportLightRotationInteraction.cpp, строка 29 · function

```
void UViewportLightRotationInteraction::Render(IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 29–87

```
31 Если (!IsActive())
33   Завершает вызов без значения
36 Объявляет — const FAdvancedPreviewScene* PreviewScene = GetAdvancedPreviewScene();
37 Если (!PreviewScene || !PreviewScene->DirectionalLight)
39   Завершает вызов без значения
42 Объявляет — FPrimitiveDrawInterface* PDI = InRenderAPI->GetPrimitiveDrawInterface();
43 Объявляет — const FSceneView* View = InRenderAPI->GetSceneView();
44 Если (!PDI || !View)
46   Завершает вызов без значения
49 Объявляет — const ULightComponent* Light = PreviewScene->DirectionalLight;
51 Объявляет — const FLinearColor ArrowColor = Light->LightColor;
53 Объявляет — FTransform LightLocalToWorld = Light->GetComponentToWorld();
54 Если (Light->IsA<UDirectionalLightComponent>())
56   Вызывает LightLocalToWorld.SetTranslation(FVector::ZeroVector)
59 Вызывает LightLocalToWorld.SetScale3D(FVector(1.0f))
62 Объявляет — FVector MouseWorldPos, MouseWorldDir;
63 Вызывает View->DeprojectFVector2D(ScreenPosition, MouseWorldPos, MouseWorldDir)
66 Записывает в MouseWorldPos значение FMath::ClosestPointOnLine(MouseWorldPos, MouseWorldPos + MouseWorldDir * WORLD_MAX, FVector::ZeroVector)
69 Объявляет — static constexpr float MinMouseRadius = 100.0f;
70 Объявляет — static constexpr float MinArrowLength = 10.0f;
71 Объявляет — static constexpr float ArrowLengthToSizeRatio = 0.1f;
72 Объявляет — static constexpr float MouseLengthToArrowLengthRatio = 0.2f;
73 Объявляет — static constexpr float ArrowLengthToThicknessRatio = 0.05f;
74 Объявляет — static constexpr float MinArrowThickness = 2.0f;
76 Объявляет — const FVector LightToMousePos = MouseWorldPos - LightLocalToWorld.GetTranslation();
77 Объявляет — const float LightToMouseRadius = FMath::Max<FVector::FReal>(LightToMousePos.Size(), MinMouseRadius);
79 Объявляет — const float ArrowLength = FMath::Max(MinArrowLength, LightToMouseRadius * MouseLengthToArrowLengthRatio);
80 Объявляет — const float ArrowSize = ArrowLengthToSizeRatio * ArrowLength;
81 Объявляет — const float ArrowThickness = FMath::Max(ArrowLengthToThicknessRatio * ArrowLength, MinArrowThickness);
83 Объявляет — const FVector ArrowOrigin = LightLocalToWorld.TransformPosition(FVector(-LightToMouseRadius - 0.5f * ArrowLength, 0.0f, 0.0f));
84 Объявляет — const FQuatRotationTranslationMatrix ArrowToWorld(LightLocalToWorld.GetRotation(), ArrowOrigin);
86 Вызывает DrawDirectionalArrow(PDI, ArrowToWorld, ArrowColor, ArrowLength, ArrowSize, SDPG_World, ArrowThickness)
```

<a id="sym-996664"></a>

## UViewportLightRotationInteraction::CanBeActivated

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportLightRotationInteraction.cpp, строка 89 · function

```
bool UViewportLightRotationInteraction::CanBeActivated() const
```

AST · строки 89–96

```
91 Если (Super::CanBeActivated())
93   Возвращает GetAdvancedPreviewScene() != nullptr
95 Возвращает false
```

<a id="sym-996665"></a>

## UViewportLightRotationInteraction::OnDrag

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportLightRotationInteraction.cpp, строка 98 · function

```
void UViewportLightRotationInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 98–103

```
101 Записывает в ScreenPosition значение InDrag.Ray.ScreenPosition
102 Вызывает Super::OnDrag(InDrag)
```

<a id="sym-996666"></a>

## UViewportLightRotationInteraction::OnDragDelta

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportLightRotationInteraction.cpp, строка 105 · function

```
void UViewportLightRotationInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 105–125

```
107 Если (FAdvancedPreviewScene* PreviewScene = GetAdvancedPreviewScene())
109   Объявляет — static constexpr float LightRotSpeed = 0.22f;
110   Объявляет — FRotator LightDir = PreviewScene->GetLightDirection();
111   Обновляет LightDir.Yaw операцией += с -InMouseDeltaX * LightRotSpeed
112   Обновляет LightDir.Pitch операцией += с -InMouseDeltaY * LightRotSpeed
113   Вызывает PreviewScene->SetLightDirection(LightDir)
116   Если (UAssetViewerSettings* Settings = UAssetViewerSettings::Get())
118     Объявляет — const int32 ProfileIndex = PreviewScene->GetCurrentProfileIndex();
119     Если (Settings->Profiles.IsValidIndex(ProfileIndex))
121       Записывает в Settings->Profiles[ProfileIndex].DirectionalLightRotation значение LightDir
```

<a id="sym-996667"></a>

## UViewportLightRotationInteraction::GetAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportLightRotationInteraction.cpp, строка 127 · function

```
FAdvancedPreviewScene * UViewportLightRotationInteraction::GetAdvancedPreviewScene() const
```

AST · строки 127–134

```
129 Если (FEditorViewportClient* ViewportClient = GetEditorViewportClient())
131   Возвращает static_cast<FAdvancedPreviewScene*>(ViewportClient->GetPreviewScene())
133 Возвращает nullptr
```

<a id="sym-996668"></a>

## UViewportSkyRotationInteraction::UViewportSkyRotationInteraction

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportSkyRotationInteraction.cpp, строка 9 · function

```
UViewportSkyRotationInteraction::UViewportSkyRotationInteraction()
```

AST · строки 9–21

```
11 Объявляет — using namespace UE::Editor::ViewportInteractions;
13 Записывает в InteractionName значение TEXT("SkyRotation")
15 Вызывает ViewportClickDragBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::RightMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::MiddleMouseButton).TriggersStart().RequiredToStart(false).RequiredToContinue(false), FButtonBinding(EKeys::K) })
```

<a id="sym-996669"></a>

## UViewportSkyRotationInteraction::CanBeActivated

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportSkyRotationInteraction.cpp, строка 23 · function

```
bool UViewportSkyRotationInteraction::CanBeActivated() const
```

AST · строки 23–30

```
25 Если (Super::CanBeActivated())
27   Возвращает GetAdvancedPreviewScene() != nullptr
29 Возвращает false
```

<a id="sym-996670"></a>

## UViewportSkyRotationInteraction::OnDragDelta

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportSkyRotationInteraction.cpp, строка 32 · function

```
void UViewportSkyRotationInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

AST · строки 32–41

```
34 Если (FAdvancedPreviewScene* PreviewScene = GetAdvancedPreviewScene())
36   Объявляет — static constexpr float SkyRotationSpeed = 0.22f;
37   Объявляет — float SkyRotation = PreviewScene->GetSkyRotation();
38   Обновляет SkyRotation операцией += с -InMouseDeltaX * SkyRotationSpeed
39   Вызывает PreviewScene->SetSkyRotation(SkyRotation)
```

<a id="sym-996671"></a>

## UViewportSkyRotationInteraction::GetAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Private/ViewportInteractions/ViewportSkyRotationInteraction.cpp, строка 43 · function

```
FAdvancedPreviewScene * UViewportSkyRotationInteraction::GetAdvancedPreviewScene() const
```

AST · строки 43–50

```
45 Если (FEditorViewportClient* ViewportClient = GetEditorViewportClient())
47   Возвращает static_cast<FAdvancedPreviewScene*>(ViewportClient->GetPreviewScene())
49 Возвращает nullptr
```

<a id="sym-996672"></a>

## FAdvancedPreviewScene::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 34 · prototype

```
FAdvancedPreviewScene::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnProfileChanged,const FPreviewSceneProfile &,FName)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProfileChanged,const FPreviewSceneProfile &,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-996673"></a>

## FAdvancedPreviewScene::FAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 36 · prototype

```
UE_API FAdvancedPreviewScene::FAdvancedPreviewScene(ConstructionValues CVS,float InFloorOffset=0.0f)
```

[Разбор связанной реализации](symbols-0997.md#sym-996569)

<a id="sym-996674"></a>

## FAdvancedPreviewScene::~FAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 37 · prototype

```
UE_API FAdvancedPreviewScene::~FAdvancedPreviewScene()
```

[Разбор связанной реализации](symbols-0997.md#sym-996570)

<a id="sym-996675"></a>

## FAdvancedPreviewScene::UpdateScene

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 39 · prototype

```
UE_API void FAdvancedPreviewScene::UpdateScene(FPreviewSceneProfile & Profile,bool bUpdateSkyLight=true,bool bUpdateEnvironment=true,bool bUpdatePostProcessing=true,bool bUpdateDirectionalLight=true)
```

[Разбор связанной реализации](symbols-0997.md#sym-996571)

<a id="sym-996676"></a>

## FAdvancedPreviewScene::GetBackgroundColor

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 42 · prototype

```
UE_API FLinearColor FAdvancedPreviewScene::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996572)

Комментарий исходника

```
Begin FPreviewScene
```

<a id="sym-996677"></a>

## FAdvancedPreviewScene::Tick

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 46 · prototype

```
UE_API void FAdvancedPreviewScene::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0997.md#sym-996577)

Комментарий исходника

```
Begin FTickableEditorObject
```

<a id="sym-996678"></a>

## FAdvancedPreviewScene::GetTickableTickType

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 47 · function

```
ETickableTickType FAdvancedPreviewScene::GetTickableTickType() const
```

AST · строки 47–47

```
47 Возвращает ETickableTickType::Always
```

<a id="sym-996679"></a>

## FAdvancedPreviewScene::GetStatId

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 48 · prototype

```
UE_API TStatId FAdvancedPreviewScene::GetStatId() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996578)

<a id="sym-996680"></a>

## FAdvancedPreviewScene::OnProfileChanged

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 51 · function

```
FOnProfileChanged & FAdvancedPreviewScene::OnProfileChanged()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnProfileChangedDelegate
```

<a id="sym-996681"></a>

## FAdvancedPreviewScene::HandleViewportInput

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 53 · prototype

```
UE_API const bool FAdvancedPreviewScene::HandleViewportInput(FViewport * InViewport,FInputDeviceId DeviceId,FKey Key,float Delta,float DeltaTime,int32 NumSamples,bool bGamepad)
```

[Разбор связанной реализации](symbols-0997.md#sym-996579)

<a id="sym-996682"></a>

## FAdvancedPreviewScene::HandleInputKey

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 54 · prototype

```
UE_API const bool FAdvancedPreviewScene::HandleInputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0997.md#sym-996580)

<a id="sym-996683"></a>

## FAdvancedPreviewScene::SetSkyRotation

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 56 · prototype

```
UE_API void FAdvancedPreviewScene::SetSkyRotation(const float SkyRotation)
```

[Разбор связанной реализации](symbols-0997.md#sym-996585)

<a id="sym-996684"></a>

## FAdvancedPreviewScene::GetFloorVisibility

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 58 · prototype

```
UE_API bool FAdvancedPreviewScene::GetFloorVisibility() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996581)

Комментарий исходника

```
Sets the visiblity state for the floor/environment by storing it in the scene profile and refreshing the scene, in case bDirect is true it sets the visibility directly and leaves the profile untouched.
```

<a id="sym-996685"></a>

## FAdvancedPreviewScene::SetFloorVisibility

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 59 · prototype

```
UE_API void FAdvancedPreviewScene::SetFloorVisibility(const bool bVisible,const bool bDirect=false)
```

[Разбор связанной реализации](symbols-0997.md#sym-996582)

<a id="sym-996686"></a>

## FAdvancedPreviewScene::SetEnvironmentVisibility

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 60 · prototype

```
UE_API void FAdvancedPreviewScene::SetEnvironmentVisibility(const bool bVisible,const bool bDirect=false)
```

[Разбор связанной реализации](symbols-0997.md#sym-996583)

<a id="sym-996687"></a>

## FAdvancedPreviewScene::GetFloorOffset

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 61 · prototype

```
UE_API float FAdvancedPreviewScene::GetFloorOffset() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996573)

<a id="sym-996688"></a>

## FAdvancedPreviewScene::SetFloorOffset

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 62 · prototype

```
UE_API void FAdvancedPreviewScene::SetFloorOffset(const float InFloorOffset)
```

[Разбор связанной реализации](symbols-0997.md#sym-996574)

<a id="sym-996689"></a>

## FAdvancedPreviewScene::SetProfileIndex

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 63 · prototype

```
UE_API void FAdvancedPreviewScene::SetProfileIndex(const int32 InProfileIndex)
```

[Разбор связанной реализации](symbols-0997.md#sym-996575)

<a id="sym-996690"></a>

## FAdvancedPreviewScene::GetCurrentProfile

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 64 · prototype

```
UE_API FPreviewSceneProfile * FAdvancedPreviewScene::GetCurrentProfile() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996576)

<a id="sym-996691"></a>

## FAdvancedPreviewScene::GetFloorMeshComponent

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 66 · prototype

```
UE_API const UStaticMeshComponent * FAdvancedPreviewScene::GetFloorMeshComponent() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996588)

<a id="sym-996692"></a>

## FAdvancedPreviewScene::GetSkyRotation

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 67 · prototype

```
UE_API const float FAdvancedPreviewScene::GetSkyRotation() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996584)

<a id="sym-996693"></a>

## FAdvancedPreviewScene::GetCurrentProfileIndex

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 68 · prototype

```
UE_API const int32 FAdvancedPreviewScene::GetCurrentProfileIndex() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996587)

<a id="sym-996694"></a>

## FAdvancedPreviewScene::IsUsingPostProcessing

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 69 · prototype

```
UE_API const bool FAdvancedPreviewScene::IsUsingPostProcessing() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996586)

<a id="sym-996695"></a>

## FAdvancedPreviewScene::GetCommandList

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 71 · function

```
TSharedPtr<FUICommandList> FAdvancedPreviewScene::GetCommandList() const
```

AST · строки 71–71

```
71 Возвращает UICommandList
```

<a id="sym-996696"></a>

## FAdvancedPreviewScene::HandleToggleEnvironment

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 74 · prototype

```
UE_API void FAdvancedPreviewScene::HandleToggleEnvironment()
```

[Разбор связанной реализации](symbols-0997.md#sym-996591)

Комментарий исходника

```
Toggle the sky sphere on and off
```

<a id="sym-996697"></a>

## FAdvancedPreviewScene::IsEnvironmentEnabled

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 77 · prototype

```
UE_API bool FAdvancedPreviewScene::IsEnvironmentEnabled() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996592)

Комментарий исходника

```
Whether the sky sphere is on.
```

<a id="sym-996698"></a>

## FAdvancedPreviewScene::HandleToggleFloor

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 80 · prototype

```
UE_API void FAdvancedPreviewScene::HandleToggleFloor()
```

[Разбор связанной реализации](symbols-0997.md#sym-996593)

Комментарий исходника

```
Toggle the floor mesh on and off
```

<a id="sym-996699"></a>

## FAdvancedPreviewScene::IsFloorEnabled

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 83 · prototype

```
UE_API bool FAdvancedPreviewScene::IsFloorEnabled() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996594)

Комментарий исходника

```
Whether the floor is on
```

<a id="sym-996700"></a>

## FAdvancedPreviewScene::HandleToggleGrid

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 87 · prototype

```
UE_API void FAdvancedPreviewScene::HandleToggleGrid()
```

[Разбор связанной реализации](symbols-0997.md#sym-996595)

Комментарий исходника

```
Toggle the grid on and off.
```

<a id="sym-996701"></a>

## FAdvancedPreviewScene::IsGridEnabled

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 91 · prototype

```
UE_API bool FAdvancedPreviewScene::IsGridEnabled() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996596)

Комментарий исходника

```
Whether the grid is enabled.
```

<a id="sym-996702"></a>

## FAdvancedPreviewScene::HandleTogglePostProcessing

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 94 · prototype

```
UE_API void FAdvancedPreviewScene::HandleTogglePostProcessing()
```

[Разбор связанной реализации](symbols-0997.md#sym-996597)

Комментарий исходника

```
Toggle post processing on and off
```

<a id="sym-996703"></a>

## FAdvancedPreviewScene::IsPostProcessingEnabled

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 97 · prototype

```
UE_API bool FAdvancedPreviewScene::IsPostProcessingEnabled() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996598)

Комментарий исходника

```
Whether post processing is enabled
```

<a id="sym-996704"></a>

## FAdvancedPreviewScene::SetFloorMesh

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 100 · prototype

```
UE_API void FAdvancedPreviewScene::SetFloorMesh(UStaticMesh * InFloorMesh)
```

[Разбор связанной реализации](symbols-0997.md#sym-996599)

Комментарий исходника

```
Sets the mesh for the floor
```

<a id="sym-996705"></a>

## FAdvancedPreviewScene::SetFloorMaterial

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 103 · prototype

```
UE_API void FAdvancedPreviewScene::SetFloorMaterial(UMaterialInterface * InFloorMaterial,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0997.md#sym-996600)

Комментарий исходника

```
Sets the floor material on a specific slot, or -1 for all slots
```

<a id="sym-996706"></a>

## FAdvancedPreviewScene::SetFloorMeshRotation

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 106 · prototype

```
UE_API void FAdvancedPreviewScene::SetFloorMeshRotation(const FRotator & InRotation)
```

[Разбор связанной реализации](symbols-0997.md#sym-996601)

Комментарий исходника

```
Sets the floor mesh rotation
```

<a id="sym-996707"></a>

## FAdvancedPreviewScene::SetFloorMeshScale

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 109 · prototype

```
UE_API void FAdvancedPreviewScene::SetFloorMeshScale(const FVector & InScale)
```

[Разбор связанной реализации](symbols-0997.md#sym-996602)

Комментарий исходника

```
Sets the floor mesh scale
```

<a id="sym-996708"></a>

## FAdvancedPreviewScene::AddPreviewSceneInteractions

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 112 · prototype

```
UE_API void FAdvancedPreviewScene::AddPreviewSceneInteractions(class UViewportInteractionsBehaviorSource * InBehaviorSource)
```

[Разбор связанной реализации](symbols-0997.md#sym-996606)

Комментарий исходника

```
Register sky rotation and light rotation viewport interactions on the given behavior source.
```

<a id="sym-996709"></a>

## FAdvancedPreviewScene::BindCommands

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 116 · prototype

```
UE_API void FAdvancedPreviewScene::BindCommands()
```

[Разбор связанной реализации](symbols-0997.md#sym-996589)

Комментарий исходника

```
Create and map the command list.
```

<a id="sym-996710"></a>

## FAdvancedPreviewScene::CreateCommandList

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 119 · prototype

```
UE_API TSharedRef<FUICommandList> FAdvancedPreviewScene::CreateCommandList()
```

[Разбор связанной реализации](symbols-0997.md#sym-996590)

Комментарий исходника

```
Add commands to a provided command list.
```

<a id="sym-996711"></a>

## FAdvancedPreviewScene::OnAssetViewerSettingsRefresh

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 122 · prototype

```
UE_API void FAdvancedPreviewScene::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0997.md#sym-996603)

Комментарий исходника

```
Handle refreshing the scene when settings change
```

<a id="sym-996712"></a>

## FAdvancedPreviewScene::UsesViewportInteractions

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 124 · prototype

```
UE_API bool FAdvancedPreviewScene::UsesViewportInteractions(const FEditorViewportClient * InViewportClient) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996604)

<a id="sym-996713"></a>

## FAdvancedPreviewScene::NavigateProfile

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewScene.h, строка 132 · prototype

```
UE_API void FAdvancedPreviewScene::NavigateProfile(ENavigationDirection InDirection)
```

[Разбор связанной реализации](symbols-0997.md#sym-996605)

<a id="sym-996714"></a>

## FAdvancedPreviewSceneCommands::FAdvancedPreviewSceneCommands

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneCommands.h, строка 21 · function

```
FAdvancedPreviewSceneCommands::FAdvancedPreviewSceneCommands()
```

AST · строки 21–28

```
21 Инициализирует — : TCommands<FAdvancedPreviewSceneCommands> ( "AdvancedPreviewScene", NSLOCTEXT("Contexts", "AdvancedPreviewScene", "Advanced Preview Scene"), NAME_None, FAppStyle::Get().GetStyleSetName() )
28 Пустое тело функции.
```

<a id="sym-996715"></a>

## FAdvancedPreviewSceneCommands::RegisterCommands

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneCommands.h, строка 52 · prototype

```
void FAdvancedPreviewSceneCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0997.md#sym-996607)

Комментарий исходника

```
Initialize commands
```

<a id="sym-996716"></a>

## UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowToggleEnvironment

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneMenus.h, строка 24 · function

```
FSettingsOptions & UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowToggleEnvironment(bool bInShowToggleEnvironment)
```

Границы Ctags · строки 24–28

```
26 Записывает в bShowToggleEnvironment значение bInShowToggleEnvironment
27 Возвращает *this
```

<a id="sym-996717"></a>

## UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowToggleGrid

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneMenus.h, строка 31 · function

```
FSettingsOptions & UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowToggleGrid(bool bInShowToggleGrid)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 31–34

```
33 Возвращает *this
```

<a id="sym-996718"></a>

## UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowToggleFloor

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneMenus.h, строка 36 · function

```
FSettingsOptions & UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowToggleFloor(bool bInShowToggleFloor)
```

Границы Ctags · строки 36–40

```
38 Записывает в bShowToggleFloor значение bInShowToggleFloor
39 Возвращает *this
```

<a id="sym-996719"></a>

## UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowTogglePostProcessing

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneMenus.h, строка 42 · function

```
FSettingsOptions & UE::AdvancedPreviewScene::Menus::FSettingsOptions::ShowTogglePostProcessing(bool bInShowTogglePostProcessing)
```

Границы Ctags · строки 42–46

```
44 Записывает в bShowTogglePostProcessing значение bInShowTogglePostProcessing
45 Возвращает *this
```

<a id="sym-996720"></a>

## UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneMenus.h, строка 49 · prototype

```
void UE::AdvancedPreviewScene::Menus::ExtendAdvancedPreviewSceneSettings(FName InAssetViewerProfileSubmenuName,const FSettingsOptions & InSettingsOptions={})
```

[Разбор связанной реализации](symbols-0997.md#sym-996608)

<a id="sym-996721"></a>

## UE::AdvancedPreviewScene::DefaultOnSettingsChangedHandler

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneMenus.h, строка 59 · prototype

```
void UE::AdvancedPreviewScene::DefaultOnSettingsChangedHandler(const FPreviewSceneProfile & Profile,FName PropertyName,TWeakPtr<FEditorViewportClient> Client)
```

[Разбор связанной реализации](symbols-0997.md#sym-996610)

Комментарий исходника

```
A default handler for `FAdvancedPreviewScene::OnProfileChanged()`. Syncs the profile to the provided client's show flags and other settings.
```

<a id="sym-996722"></a>

## UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneMenus.h, строка 65 · prototype

```
void UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(const TSharedPtr<FAdvancedPreviewScene> & Scene,const TSharedPtr<FEditorViewportClient> & Client)
```

[Разбор связанной реализации](symbols-0997.md#sym-996609)

Комментарий исходника

```
Attaches `DefaultOnSettingsChangedHandler()` to the provided scene's `OnProfileChanged` delegate & calls the function with the current profile to syncronize the client.
This is a convenience that alleviates the annoyance of having to manually downcast subtypes of FEditorViewporClient.
```

<a id="sym-996723"></a>

## FAdvancedPreviewSceneModule::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneModule.h, строка 35 · prototype

```
FAdvancedPreviewSceneModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreviewSceneChanged,TSharedRef<FAdvancedPreviewScene>)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreviewSceneChanged,TSharedRef<FAdvancedPreviewScene>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-996724"></a>

## FAdvancedPreviewSceneModule::StartupModule

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneModule.h, строка 44 · prototype

```
void FAdvancedPreviewSceneModule::StartupModule()
```

[Разбор связанной реализации](symbols-0997.md#sym-996611)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-996725"></a>

## FAdvancedPreviewSceneModule::ShutdownModule

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneModule.h, строка 45 · prototype

```
void FAdvancedPreviewSceneModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0997.md#sym-996612)

<a id="sym-996726"></a>

## FAdvancedPreviewSceneModule::CreateAdvancedPreviewSceneSettingsWidget

Source/Editor/AdvancedPreviewScene/Public/AdvancedPreviewSceneModule.h, строка 57 · prototype

```
TSharedRef<SWidget> FAdvancedPreviewSceneModule::CreateAdvancedPreviewSceneSettingsWidget(const TSharedRef<FAdvancedPreviewScene> & InPreviewScene,UObject * InAdditionalSettings=nullptr,const TArray<FDetailCustomizationInfo> & InDetailCustomizations=TArray<FDetailCustomizationInfo> (),const TArray<FPropertyTypeCustomizationInfo> & InPropertyTypeCustomizations=TArray<FPropertyTypeCustomizationInfo> (),const TArray<FDetailDelegates> & InDelegates=TArray<FDetailDelegates> ())
```

[Разбор связанной реализации](symbols-0997.md#sym-996613)

Комментарий исходника

```
Create an advanced preview scene settings widget.

@param	InPreviewScene					The preview scene to create the widget for
@param	InAdditionalSettings			Additional settings object to display in the view
@param	InDetailCustomizations			Customizations to use for this details tab
@param	InPropertyTypeCustomizations	Customizations to use for this details tab
@param	InDelegates						Delegates to use for this details tab. Array to match other args
@return a new widget
```

<a id="sym-996727"></a>

## FPreviewSceneProfile::FPreviewSceneProfile

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 37 · function

```
FPreviewSceneProfile::FPreviewSceneProfile()
```

AST · строки 37–70

```
39 Записывает в bSharedProfile значение false
40 Записывает в bIsEngineDefaultProfile значение false
41 Записывает в bUseSkyLighting значение true
42 Записывает в bShowFloor значение true
43 Записывает в bShowEnvironment значение true
44 Записывает в bRotateLightingRig значение false
45 Записывает в DirectionalLightIntensity значение 1.0f
46 Записывает в DirectionalLightColor значение FLinearColor::White
47 Записывает в SkyLightIntensity значение 1.0f
48 Записывает в LightingRigRotation значение 0.0f
49 Записывает в RotationSpeed значение 2.0f
50 Записывает в EnvironmentIntensity значение 1.0f
51 Записывает в EnvironmentColor значение FLinearColor(0.2f, 0.2f, 0.2f, 1.0f)
53 Записывает в EnvironmentCubeMap значение nullptr
54 Записывает в EnvironmentCubeMapPath значение TEXT("/Engine/EditorMaterials/AssetViewer/EpicQuadPanorama_CC+EV1.EpicQuadPanorama_CC+EV1")
55 Записывает в EnvironmentFloorMesh значение nullptr
56 Записывает в EnvironmentFloorMeshPath значение TEXT("/Engine/EditorMeshes/AssetViewer/Floor_Mesh.Floor_Mesh")
57 Записывает в EnvironmentFloorMaterial значение nullptr
58 Записывает в EnvironmentFloorMaterialPath значение TEXT("/Engine/EngineMaterials/M_Grid.M_Grid")
59 Записывает в EnvironmentFloorScale значение FVector(4.0f, 4.0f, 1.0f)
60 Записывает в EnvironmentFloorRotation значение FRotator()
61 Записывает в bPostProcessingEnabled значение true
62 Записывает в DirectionalLightRotation значение FRotator(-40.f, -67.5f, 0.f)
63 Записывает в bEnableToneMapping значение true
64 Записывает в bShowMeshEdges значение false
66 Записывает в PostProcessingSettings.bOverride_AutoExposureMinBrightness значение true
67 Записывает в PostProcessingSettings.AutoExposureMinBrightness значение -1
68 Записывает в PostProcessingSettings.bOverride_AutoExposureMaxBrightness значение true
69 Записывает в PostProcessingSettings.AutoExposureMaxBrightness значение 1
```

<a id="sym-996728"></a>

## FPreviewSceneProfile::LoadEnvironmentMap

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 186 · function

```
void FPreviewSceneProfile::LoadEnvironmentMap()
```

AST · строки 186–202

```
188 Если (EnvironmentCubeMap == nullptr)
190   Если (!EnvironmentCubeMapPath.IsEmpty())
193     Объявляет — UObject* LoadedObject = LoadObject<UObject>(nullptr, *EnvironmentCubeMapPath);
194     Цикл с условием — while (UObjectRedirector* Redirector = Cast<UObjectRedirector>(LoadedObject))
196       Записывает в LoadedObject значение Redirector->DestinationObject
199     Записывает в EnvironmentCubeMap значение Cast<UTextureCube>(LoadedObject)
```

<a id="sym-996729"></a>

## FPreviewSceneProfile::SetShowFlags

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 204 · function

```
void FPreviewSceneProfile::SetShowFlags(FEngineShowFlags & ShowFlags) const
```

AST · строки 204–223

```
208 Вызывает ShowFlags.DisableAdvancedFeatures()
210 Если (bPostProcessingEnabled)
212   Вызывает ShowFlags.EnableAdvancedFeatures()
213   Вызывает ShowFlags.SetBloom(true)
215 Иначе
217   Вызывает ShowFlags.DisableAdvancedFeatures()
218   Вызывает ShowFlags.SetBloom(false)
221 Вызывает ShowFlags.SetTonemapper(bEnableToneMapping)
222 Вызывает ShowFlags.SetMeshEdges(bShowMeshEdges)
```

<a id="sym-996730"></a>

## FPreviewSceneProfile::GetEnvironmentFloorMesh

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 226 · prototype

```
UE_API UStaticMesh * FPreviewSceneProfile::GetEnvironmentFloorMesh() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996617)

Комментарий исходника

```
Loads and returns the environment floor mesh
```

<a id="sym-996731"></a>

## FPreviewSceneProfile::GetEnvironmentFloorMaterial

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 229 · prototype

```
UE_API UMaterialInterface * FPreviewSceneProfile::GetEnvironmentFloorMaterial() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996618)

Комментарий исходника

```
Loads and returns the environment floor material
```

<a id="sym-996732"></a>

## FPreviewSceneProfile::LoadProfileObjects

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 232 · prototype

```
UE_API void FPreviewSceneProfile::LoadProfileObjects()
```

[Разбор связанной реализации](symbols-0997.md#sym-996619)

Комментарий исходника

```
Loads required objects for this profile
```

<a id="sym-996733"></a>

## FPreviewSceneProfile::PostEditChangeProperty

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 235 · prototype

```
void FPreviewSceneProfile::PostEditChangeProperty(FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996620)

Комментарий исходника

```
Called when a profile property has been changed
```

<a id="sym-996734"></a>

## FPreviewSceneProfile::operator ==

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 237 · function

```
bool FPreviewSceneProfile::operator ==(const FPreviewSceneProfile & InOther) const
```

Возвращает результат ProfileName.Equals с аргументами InOther.ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает ProfileName.Equals(InOther.ProfileName)
```

<a id="sym-996735"></a>

## FPreviewSceneProfile::operator !=

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 242 · function

```
bool FPreviewSceneProfile::operator !=(const FPreviewSceneProfile & InOther) const
```

AST · строки 242–245

```
244 Возвращает !(*this == InOther)
```

<a id="sym-996736"></a>

## GetTypeHash

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 247 · function

```
uint32 GetTypeHash(const FPreviewSceneProfile & InItem)
```

Возвращает результат GetTypeHash с аргументами InItem.ProfileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает GetTypeHash(InItem.ProfileName)
```

<a id="sym-996737"></a>

## UDefaultEditorProfiles::UDefaultEditorProfiles

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 261 · function

```
UDefaultEditorProfiles::UDefaultEditorProfiles()
```

AST · строки 261–296

```
263 Объявляет — FPreviewSceneProfile DefaultProfile;
264 Записывает в DefaultProfile.bIsEngineDefaultProfile значение true
265 Записывает в DefaultProfile.bSharedProfile значение true
266 Записывает в DefaultProfile.ProfileName значение DefaultProfileName.ToString()
267 Вызывает Profiles.Add(DefaultProfile)
269 Объявляет — FPreviewSceneProfile EditingProfile;
270 Записывает в EditingProfile.ProfileName значение EditingProfileName.ToString()
271 Записывает в EditingProfile.bIsEngineDefaultProfile значение true
272 Записывает в EditingProfile.bSharedProfile значение true
273 Записывает в EditingProfile.bShowEnvironment значение false
274 Записывает в EditingProfile.bShowFloor значение false
275 Записывает в EditingProfile.EnvironmentColor значение FLinearColor::MakeFromHSV8(0,0,10)
276 Записывает в EditingProfile.bUseSkyLighting значение true
277 Записывает в EditingProfile.bPostProcessingEnabled значение false
278 Записывает в EditingProfile.bShowMeshEdges значение true
279 Записывает в EditingProfile.bEnableToneMapping значение false
280 Вызывает Profiles.Add(EditingProfile)
282 Объявляет — FPreviewSceneProfile GreyAmbientProfile;
283 Записывает в GreyAmbientProfile.ProfileName значение GreyAmbientProfileName.ToString()
284 Записывает в GreyAmbientProfile.bIsEngineDefaultProfile значение true
285 Записывает в GreyAmbientProfile.bSharedProfile значение true
286 Записывает в GreyAmbientProfile.bShowEnvironment значение true
287 Записывает в GreyAmbientProfile.bShowFloor значение true
288 Записывает в GreyAmbientProfile.bUseSkyLighting значение true
289 Записывает в GreyAmbientProfile.bPostProcessingEnabled значение false
290 Записывает в GreyAmbientProfile.bShowMeshEdges значение false
291 Записывает в GreyAmbientProfile.bEnableToneMapping значение false
292 Записывает в GreyAmbientProfile.DirectionalLightIntensity значение 4.0
293 Записывает в GreyAmbientProfile.SkyLightIntensity значение 2.0
294 Записывает в GreyAmbientProfile.EnvironmentCubeMapPath значение TEXT("/Engine/EditorMaterials/AssetViewer/T_GreyAmbient")
295 Вызывает Profiles.Add(GreyAmbientProfile)
```

<a id="sym-996738"></a>

## UDefaultEditorProfiles::GetProfile

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 298 · prototype

```
UE_API const FPreviewSceneProfile * UDefaultEditorProfiles::GetProfile(const FString & ProfileName)
```

[Разбор связанной реализации](symbols-0997.md#sym-996621)

<a id="sym-996739"></a>

## USharedProfiles::GetVersion

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 324 · prototype

```
EProfileConfigVersion USharedProfiles::GetVersion() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996615)

<a id="sym-996740"></a>

## USharedProfiles::SetVersionToLatest

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 325 · prototype

```
void USharedProfiles::SetVersionToLatest()
```

[Разбор связанной реализации](symbols-0997.md#sym-996616)

<a id="sym-996741"></a>

## UAssetViewerSettings::UAssetViewerSettings

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 345 · prototype

```
UE_API UAssetViewerSettings::UAssetViewerSettings()
```

[Разбор связанной реализации](symbols-0997.md#sym-996622)

<a id="sym-996742"></a>

## UAssetViewerSettings::~UAssetViewerSettings

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 346 · prototype

```
UE_API UAssetViewerSettings::~UAssetViewerSettings()
```

[Разбор связанной реализации](symbols-0997.md#sym-996623)

<a id="sym-996743"></a>

## UAssetViewerSettings::Get

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 348 · prototype

```
UE_API UAssetViewerSettings * UAssetViewerSettings::Get()
```

[Разбор связанной реализации](symbols-0997.md#sym-996624)

<a id="sym-996744"></a>

## UAssetViewerSettings::GetCurrentUserProjectProfile

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 350 · prototype

```
UE_API FPreviewSceneProfile & UAssetViewerSettings::GetCurrentUserProjectProfile()
```

[Разбор связанной реализации](symbols-0997.md#sym-996625)

<a id="sym-996745"></a>

## UAssetViewerSettings::Save

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 356 · prototype

```
UE_API void UAssetViewerSettings::Save(bool bWarnIfFail=true)
```

[Разбор связанной реализации](symbols-0997.md#sym-996626)

Комментарий исходника

```
Saves the config data out to the ini files
@param bWarnIfFail Should we log a warning if a ini file couldn't be saved.
```

<a id="sym-996746"></a>

## UAssetViewerSettings::DECLARE_EVENT_OneParam

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 358 · prototype

```
UAssetViewerSettings::DECLARE_EVENT_OneParam(UAssetViewerSettings,FOnAssetViewerSettingsChangedEvent,const FName &)
```

Явное объявление · строки 358–358

```
Объявляет событие. Аргументы объявления — (UAssetViewerSettings,FOnAssetViewerSettingsChangedEvent,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-996747"></a>

## UAssetViewerSettings::OnAssetViewerSettingsChanged

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 359 · function

```
FOnAssetViewerSettingsChangedEvent & UAssetViewerSettings::OnAssetViewerSettingsChanged()
```

Границы Ctags · строки 359–359

```
359 Возвращает OnAssetViewerSettingsChangedEvent
```

<a id="sym-996748"></a>

## UAssetViewerSettings::DECLARE_EVENT

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 361 · prototype

```
UAssetViewerSettings::DECLARE_EVENT(UAssetViewerSettings,FOnAssetViewerProfileAddRemovedEvent)
```

Явное объявление · строки 361–361

```
Объявляет событие. Аргументы объявления — (UAssetViewerSettings,FOnAssetViewerProfileAddRemovedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-996749"></a>

## UAssetViewerSettings::OnAssetViewerProfileAddRemoved

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 362 · function

```
FOnAssetViewerProfileAddRemovedEvent & UAssetViewerSettings::OnAssetViewerProfileAddRemoved()
```

Границы Ctags · строки 362–362

```
362 Возвращает OnAssetViewerProfileAddRemovedEvent
```

<a id="sym-996750"></a>

## UAssetViewerSettings::DECLARE_EVENT

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 364 · prototype

```
UAssetViewerSettings::DECLARE_EVENT(UAssetViewerSettings,FOnAssetViewerSettingsPostUndo)
```

Явное объявление · строки 364–364

```
Объявляет событие. Аргументы объявления — (UAssetViewerSettings,FOnAssetViewerSettingsPostUndo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-996751"></a>

## UAssetViewerSettings::OnAssetViewerSettingsPostUndo

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 365 · function

```
FOnAssetViewerSettingsPostUndo & UAssetViewerSettings::OnAssetViewerSettingsPostUndo()
```

Границы Ctags · строки 365–365

```
365 Возвращает OnAssetViewerSettingsPostUndoEvent
```

<a id="sym-996752"></a>

## UAssetViewerSettings::PostEditChangeProperty

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 368 · prototype

```
UE_API void UAssetViewerSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996627)

Комментарий исходника

```
Begin UObject
```

<a id="sym-996753"></a>

## UAssetViewerSettings::PostEditChangeChainProperty

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 369 · prototype

```
UE_API void UAssetViewerSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0997.md#sym-996628)

<a id="sym-996754"></a>

## UAssetViewerSettings::PostInitProperties

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 370 · prototype

```
UE_API void UAssetViewerSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0997.md#sym-996629)

<a id="sym-996755"></a>

## UAssetViewerSettings::PostUndo

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 374 · prototype

```
UE_API void UAssetViewerSettings::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0997.md#sym-996631)

Комментарий исходника

```
Begin FEditorUndoClient
```

<a id="sym-996756"></a>

## UAssetViewerSettings::PostRedo

Source/Editor/AdvancedPreviewScene/Public/AssetViewerSettings.h, строка 375 · prototype

```
UE_API void UAssetViewerSettings::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0997.md#sym-996632)

<a id="sym-996757"></a>

## FPreviewProfileController::FPreviewProfileController

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 23 · prototype

```
UE_API FPreviewProfileController::FPreviewProfileController()
```

[Разбор связанной реализации](symbols-0997.md#sym-996633)

<a id="sym-996758"></a>

## FPreviewProfileController::~FPreviewProfileController

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 24 · prototype

```
UE_API FPreviewProfileController::~FPreviewProfileController()
```

[Разбор связанной реализации](symbols-0997.md#sym-996636)

<a id="sym-996759"></a>

## FPreviewProfileController::GetPreviewProfiles

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 27 · prototype

```
UE_API TArray<FString> FPreviewProfileController::GetPreviewProfiles(int32 & OutCurrentProfileIndex) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996638)

Комментарий исходника

```
Returns the list of available preview profiles names.
```

<a id="sym-996760"></a>

## FPreviewProfileController::SetActiveProfile

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 30 · prototype

```
UE_API bool FPreviewProfileController::SetActiveProfile(const FString & ProfileName)
```

[Разбор связанной реализации](symbols-0997.md#sym-996639)

Комментарий исходника

```
Set the specified preview profiles as the active one.
```

<a id="sym-996761"></a>

## FPreviewProfileController::GetActiveProfile

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 33 · prototype

```
UE_API FString FPreviewProfileController::GetActiveProfile() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996640)

Комментарий исходника

```
Returns the preview profiles currently active.
```

<a id="sym-996762"></a>

## FPreviewProfileController::HasAnyUserProfiles

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 36 · prototype

```
UE_API bool FPreviewProfileController::HasAnyUserProfiles() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996641)

Комментарий исходника

```
Returns true if user has added one or more of their own profiles
```

<a id="sym-996763"></a>

## FPreviewProfileController::OnPreviewProfileListChanged

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 39 · function

```
FOnPreviewProfileListChanged & FPreviewProfileController::OnPreviewProfileListChanged()
```

Границы Ctags · строки 39–39

```
39 Возвращает OnPreviewProfileListChangedDelegate
```

<a id="sym-996764"></a>

## FPreviewProfileController::OnPreviewProfileChanged

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 42 · function

```
FOnPreviewProfileChanged & FPreviewProfileController::OnPreviewProfileChanged()
```

Границы Ctags · строки 42–42

```
42 Возвращает OnPreviewSettingChangedDelegate
```

<a id="sym-996765"></a>

## FPreviewProfileController::UpdateAssetViewerProfiles

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 45 · prototype

```
UE_API void FPreviewProfileController::UpdateAssetViewerProfiles()
```

[Разбор связанной реализации](symbols-0997.md#sym-996637)

<a id="sym-996766"></a>

## FPreviewProfileController::EnsureProfilesStateCoherence

Source/Editor/AdvancedPreviewScene/Public/PreviewProfileController.h, строка 46 · prototype

```
UE_API void FPreviewProfileController::EnsureProfilesStateCoherence() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996642)

<a id="sym-996767"></a>

## SAdvancedPreviewDetailsTab::SLATE_BEGIN_ARGS

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 23 · function

```
SAdvancedPreviewDetailsTab::SLATE_BEGIN_ARGS(SAdvancedPreviewDetailsTab)
```

AST · строки 23–25

```
24 Инициализирует — : _AdditionalSettings(nullptr)
25 Пустое тело функции.
```

<a id="sym-996768"></a>

## SAdvancedPreviewDetailsTab::SLATE_ARGUMENT

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 28 · prototype

```
SAdvancedPreviewDetailsTab::SLATE_ARGUMENT(UObject *,AdditionalSettings)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Additional settings object to display in the view
```

<a id="sym-996769"></a>

## SAdvancedPreviewDetailsTab::~SAdvancedPreviewDetailsTab

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 42 · prototype

```
UE_API SAdvancedPreviewDetailsTab::~SAdvancedPreviewDetailsTab()
```

[Разбор связанной реализации](symbols-0997.md#sym-996645)

<a id="sym-996770"></a>

## SAdvancedPreviewDetailsTab::Construct

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 45 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::Construct(const FArguments & InArgs,const TSharedRef<FAdvancedPreviewScene> & InPreviewScene)
```

[Разбор связанной реализации](symbols-0997.md#sym-996646)

Комментарий исходника

```
SWidget functions
```

<a id="sym-996771"></a>

## SAdvancedPreviewDetailsTab::Refresh

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 47 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::Refresh()
```

[Разбор связанной реализации](symbols-0997.md#sym-996659)

<a id="sym-996772"></a>

## SAdvancedPreviewDetailsTab::CreateSettingsView

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 50 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::CreateSettingsView()
```

[Разбор связанной реализации](symbols-0997.md#sym-996658)

<a id="sym-996773"></a>

## SAdvancedPreviewDetailsTab::ComboBoxSelectionChanged

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 51 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::ComboBoxSelectionChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0997.md#sym-996651)

<a id="sym-996774"></a>

## SAdvancedPreviewDetailsTab::UpdateSettingsView

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 52 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::UpdateSettingsView()
```

[Разбор связанной реализации](symbols-0997.md#sym-996652)

<a id="sym-996775"></a>

## SAdvancedPreviewDetailsTab::UpdateProfileNames

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 53 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::UpdateProfileNames()
```

[Разбор связанной реализации](symbols-0997.md#sym-996653)

<a id="sym-996776"></a>

## SAdvancedPreviewDetailsTab::AddProfileButtonClick

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 54 · prototype

```
UE_API FReply SAdvancedPreviewDetailsTab::AddProfileButtonClick()
```

[Разбор связанной реализации](symbols-0997.md#sym-996654)

<a id="sym-996777"></a>

## SAdvancedPreviewDetailsTab::CloneProfileButtonClick

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 55 · prototype

```
UE_API FReply SAdvancedPreviewDetailsTab::CloneProfileButtonClick()
```

[Разбор связанной реализации](symbols-0997.md#sym-996655)

<a id="sym-996778"></a>

## SAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 56 · prototype

```
UE_API FReply SAdvancedPreviewDetailsTab::RemoveOrResetProfileButtonClick()
```

[Разбор связанной реализации](symbols-0997.md#sym-996656)

<a id="sym-996779"></a>

## SAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 58 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::OnAssetViewerSettingsRefresh(const FName & InPropertyName)
```

[Разбор связанной реализации](symbols-0997.md#sym-996657)

<a id="sym-996780"></a>

## SAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 59 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::OnAssetViewerSettingsPostUndo()
```

[Разбор связанной реализации](symbols-0997.md#sym-996660)

<a id="sym-996781"></a>

## SAdvancedPreviewDetailsTab::OnPreviewSceneChanged

Source/Editor/AdvancedPreviewScene/Public/SAdvancedPreviewDetailsTab.h, строка 71 · prototype

```
UE_API void SAdvancedPreviewDetailsTab::OnPreviewSceneChanged(TSharedRef<FAdvancedPreviewScene> PreviewScene)
```

[Разбор связанной реализации](symbols-0997.md#sym-996661)

<a id="sym-996782"></a>

## UViewportLightRotationInteraction::UViewportLightRotationInteraction

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportLightRotationInteraction.h, строка 23 · prototype

```
UViewportLightRotationInteraction::UViewportLightRotationInteraction()
```

[Разбор связанной реализации](symbols-0997.md#sym-996662)

<a id="sym-996783"></a>

## UViewportLightRotationInteraction::Render

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportLightRotationInteraction.h, строка 25 · prototype

```
void UViewportLightRotationInteraction::Render(IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-0997.md#sym-996663)

<a id="sym-996784"></a>

## UViewportLightRotationInteraction::CanBeActivated

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportLightRotationInteraction.h, строка 27 · prototype

```
bool UViewportLightRotationInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996664)

<a id="sym-996785"></a>

## UViewportLightRotationInteraction::OnDrag

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportLightRotationInteraction.h, строка 28 · prototype

```
void UViewportLightRotationInteraction::OnDrag(const FDragArgs & InDrag)
```

[Разбор связанной реализации](symbols-0997.md#sym-996665)

<a id="sym-996786"></a>

## UViewportLightRotationInteraction::OnDragDelta

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportLightRotationInteraction.h, строка 29 · prototype

```
void UViewportLightRotationInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-0997.md#sym-996666)

<a id="sym-996787"></a>

## UViewportLightRotationInteraction::GetAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportLightRotationInteraction.h, строка 34 · prototype

```
FAdvancedPreviewScene * UViewportLightRotationInteraction::GetAdvancedPreviewScene() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996667)

<a id="sym-996788"></a>

## UViewportSkyRotationInteraction::UViewportSkyRotationInteraction

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportSkyRotationInteraction.h, строка 21 · prototype

```
UViewportSkyRotationInteraction::UViewportSkyRotationInteraction()
```

[Разбор связанной реализации](symbols-0997.md#sym-996668)

<a id="sym-996789"></a>

## UViewportSkyRotationInteraction::CanBeActivated

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportSkyRotationInteraction.h, строка 23 · prototype

```
bool UViewportSkyRotationInteraction::CanBeActivated() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996669)

<a id="sym-996790"></a>

## UViewportSkyRotationInteraction::OnDragDelta

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportSkyRotationInteraction.h, строка 24 · prototype

```
void UViewportSkyRotationInteraction::OnDragDelta(float InMouseDeltaX,float InMouseDeltaY)
```

[Разбор связанной реализации](symbols-0997.md#sym-996670)

<a id="sym-996791"></a>

## UViewportSkyRotationInteraction::GetAdvancedPreviewScene

Source/Editor/AdvancedPreviewScene/Public/ViewportInteractions/ViewportSkyRotationInteraction.h, строка 27 · prototype

```
FAdvancedPreviewScene * UViewportSkyRotationInteraction::GetAdvancedPreviewScene() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996671)

<a id="sym-996792"></a>

## UAnimBlueprintExtension_Base::ProcessPosePins

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 32 · prototype

```
void UAnimBlueprintExtension_Base::ProcessPosePins(UAnimGraphNode_Base * InNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997081)

Комментарий исходника

```
Processes pose pins, building a map of pose links for later processing
```

<a id="sym-996793"></a>

## UAnimBlueprintExtension_Base::FRIEND_ENUM_CLASS_FLAGS

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 44 · prototype

```
UAnimBlueprintExtension_Base::FRIEND_ENUM_CLASS_FLAGS(EPinProcessingFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-996794"></a>

## UAnimBlueprintExtension_Base::ProcessNonPosePins

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 49 · prototype

```
void UAnimBlueprintExtension_Base::ProcessNonPosePins(UAnimGraphNode_Base * InNode,IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData,EPinProcessingFlags InFlags)
```

[Разбор связанной реализации](symbols-0998.md#sym-997082)

Комментарий исходника

```
Processes a node's non-pose pins:
- Adds a map of struct eval handlers for the specified node
- Builds property binding data
```

<a id="sym-996795"></a>

## UAnimBlueprintExtension_Base::CreateEvaluationHandlerForNode

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 52 · prototype

```
void UAnimBlueprintExtension_Base::CreateEvaluationHandlerForNode(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InNode)
```

[Разбор связанной реализации](symbols-0998.md#sym-997083)

Комментарий исходника

```
Create an 'expanded' evaluation handler for the specified node, called in the compiler's node expansion step
```

<a id="sym-996796"></a>

## UAnimBlueprintExtension_Base::HandleStartCompilingClass

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 56 · prototype

```
void UAnimBlueprintExtension_Base::HandleStartCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997077)

Комментарий исходника

```
UAnimBlueprintExtension interface
```

<a id="sym-996797"></a>

## UAnimBlueprintExtension_Base::HandleFinishCompilingClass

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 57 · prototype

```
void UAnimBlueprintExtension_Base::HandleFinishCompilingClass(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997080)

<a id="sym-996798"></a>

## UAnimBlueprintExtension_Base::HandlePostExpansionStep

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 58 · prototype

```
void UAnimBlueprintExtension_Base::HandlePostExpansionStep(const UEdGraph * InGraph,IAnimBlueprintPostExpansionStepContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997075)

<a id="sym-996799"></a>

## UAnimBlueprintExtension_Base::HandleCopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 59 · prototype

```
void UAnimBlueprintExtension_Base::HandleCopyTermDefaultsToDefaultObject(UObject * InDefaultObject,IAnimBlueprintCopyTermDefaultsContext & InCompilationContext,IAnimBlueprintExtensionCopyTermDefaultsContext & InPerExtensionContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-996800"></a>

## UAnimBlueprintExtension_Base::PatchEvaluationHandlers

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 62 · prototype

```
void UAnimBlueprintExtension_Base::PatchEvaluationHandlers(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

[Разбор связанной реализации](symbols-0998.md#sym-997076)

Комментарий исходника

```
Patch all node's evaluation handlers
```

<a id="sym-996801"></a>

## UAnimBlueprintExtension_Base::FPropertyCopyRecord::FPropertyCopyRecord

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 68 · function

```
UAnimBlueprintExtension_Base::FPropertyCopyRecord::FPropertyCopyRecord(UEdGraphPin * InDestPin,FProperty * InDestProperty,int32 InDestArrayIndex,TArray<FString> && InDestPropertyPath)
```

AST · строки 68–77

```
69 Инициализирует — : DestPin(InDestPin) , DestProperty(InDestProperty) , DestArrayIndex(InDestArrayIndex) , DestPropertyPath(MoveTemp(InDestPropertyPath)) , BindingContextId(NAME_None) , Operation(EPostCopyOperation::None) , bIsFastPath(true) , bOnlyUpdateWhenActive(false)
77 Пустое тело функции.
```

<a id="sym-996802"></a>

## UAnimBlueprintExtension_Base::FPropertyCopyRecord::FPropertyCopyRecord

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 79 · function

```
UAnimBlueprintExtension_Base::FPropertyCopyRecord::FPropertyCopyRecord(const TArray<FString> & InSourcePropertyPath,const TArray<FString> & InDestPropertyPath)
```

AST · строки 79–89

```
80 Инициализирует — : DestPin(nullptr) , DestProperty(nullptr) , DestArrayIndex(INDEX_NONE) , SourcePropertyPath(InSourcePropertyPath) , DestPropertyPath(InDestPropertyPath) , BindingContextId(NAME_None) , Operation(EPostCopyOperation::None) , bIsFastPath(true) , bOnlyUpdateWhenActive(false)
89 Пустое тело функции.
```

<a id="sym-996803"></a>

## UAnimBlueprintExtension_Base::FPropertyCopyRecord::IsFastPath

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 91 · function

```
bool UAnimBlueprintExtension_Base::FPropertyCopyRecord::IsFastPath() const
```

AST · строки 91–94

```
93 Возвращает SourcePropertyPath.Num() > 0 && bIsFastPath
```

<a id="sym-996804"></a>

## UAnimBlueprintExtension_Base::FPropertyCopyRecord::InvalidateFastPath

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 96 · function

```
void UAnimBlueprintExtension_Base::FPropertyCopyRecord::InvalidateFastPath()
```

Выполняет присваивание bIsFastPath из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в bIsFastPath значение false
```

<a id="sym-996805"></a>

## UAnimBlueprintExtension_Base::FCopyRecordGraphCheckContext::FCopyRecordGraphCheckContext

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 137 · function

```
UAnimBlueprintExtension_Base::FCopyRecordGraphCheckContext::FCopyRecordGraphCheckContext(FPropertyCopyRecord & InCopyRecord,TArray<FPropertyCopyRecord> & InAdditionalCopyRecords,FCompilerResultsLog & InMessageLog)
```

AST · строки 137–141

```
138 Инициализирует — : CopyRecord(&InCopyRecord) , AdditionalCopyRecords(InAdditionalCopyRecords) , MessageLog(InMessageLog)
141 Пустое тело функции.
```

<a id="sym-996806"></a>

## UAnimBlueprintExtension_Base::FAnimNodeSinglePropertyHandler::FAnimNodeSinglePropertyHandler

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 162 · function

```
UAnimBlueprintExtension_Base::FAnimNodeSinglePropertyHandler::FAnimNodeSinglePropertyHandler()
```

AST · строки 162–165

```
163 Инициализирует — : bInstanceIsTarget(false)
164 Пустое тело функции.
```

<a id="sym-996807"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::FEvaluationHandlerRecord

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 201 · function

```
UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::FEvaluationHandlerRecord()
```

AST · строки 201–209

```
202 Инициализирует — : AnimGraphNode(nullptr) , NodeVariableProperty(nullptr) , EvaluationHandlerIdx(INDEX_NONE) , bServicesNodeProperties(false) , bServicesInstanceProperties(false) , bHasProperties(false) , HandlerFunctionName(NAME_None)
209 Пустое тело функции.
```

<a id="sym-996808"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::IsFastPath

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 211 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::IsFastPath() const
```

AST · строки 211–226

```
213 Цикл — for(TMap<FName, FAnimNodeSinglePropertyHandler>::TConstIterator It(ServicedProperties); It; ++It)
215   Объявляет — const FAnimNodeSinglePropertyHandler& AnimNodeSinglePropertyHandler = It.Value();
216   Перебор — for (const FPropertyCopyRecord& CopyRecord : AnimNodeSinglePropertyHandler.CopyRecords)
218     Если (!CopyRecord.IsFastPath())
220       Возвращает false
225 Возвращает true
```

<a id="sym-996809"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::IsValid

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 228 · function

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::IsValid() const
```

Результат определяет оператор != для левого операнда NodeVariableProperty и правого операнда nullptr.

AST · строки 228–231

```
230 Возвращает NodeVariableProperty != nullptr
```

<a id="sym-996810"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::PatchAnimNodeExposedValueHandler

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 234 · prototype

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::PatchAnimNodeExposedValueHandler(const UClass * InClass,IAnimBlueprintCompilationBracketContext & InCompilationContext) const
```

[Разбор связанной реализации](symbols-0998.md#sym-997090)

<a id="sym-996811"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPin

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 236 · prototype

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPin(UEdGraphPin * DestPin,FProperty * AssociatedProperty,int32 AssociatedPropertyArrayIndex,bool bAllowFastPath)
```

[Разбор связанной реализации](symbols-0998.md#sym-997094)

<a id="sym-996812"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPropertyBinding

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 238 · prototype

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::RegisterPropertyBinding(FProperty * InProperty,const FAnimGraphNodePropertyBinding & InBinding)
```

[Разбор связанной реализации](symbols-0998.md#sym-997095)

<a id="sym-996813"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::GetHandlerNodeProperty

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 240 · function

```
FStructProperty * UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::GetHandlerNodeProperty() const
```

AST · строки 240–240

```
240 Возвращает NodeVariableProperty
```

<a id="sym-996814"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::BuildFastPathCopyRecords

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 242 · prototype

```
void UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::BuildFastPathCopyRecords(IAnimBlueprintPostExpansionStepContext & InCompilationContext)
```

[Разбор связанной реализации](symbols-0998.md#sym-997096)

<a id="sym-996815"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForVariableGet

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 246 · prototype

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForVariableGet(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997099)

<a id="sym-996816"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForLogicalNot

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 248 · prototype

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForLogicalNot(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997100)

<a id="sym-996817"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForStructMemberAccess

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 250 · prototype

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForStructMemberAccess(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997103)

<a id="sym-996818"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForMemberOnlyAccess

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 252 · prototype

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForMemberOnlyAccess(FPropertyCopyRecord & Context,UEdGraphPin * DestPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997108)

<a id="sym-996819"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 254 · prototype

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForSplitPinAccess(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997104)

<a id="sym-996820"></a>

## UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForArrayAccess

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 256 · prototype

```
bool UAnimBlueprintExtension_Base::FEvaluationHandlerRecord::CheckForArrayAccess(FCopyRecordGraphCheckContext & Context,UEdGraphPin * DestPin)
```

[Разбор связанной реализации](symbols-0998.md#sym-997107)

<a id="sym-996821"></a>

## UAnimBlueprintExtension_Base::CreateEvaluationHandler

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 260 · prototype

```
void UAnimBlueprintExtension_Base::CreateEvaluationHandler(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InNode,FEvaluationHandlerRecord & Record)
```

[Разбор связанной реализации](symbols-0998.md#sym-997087)

Комментарий исходника

```
Create an evaluation handler for the specified node/record
```

<a id="sym-996822"></a>

## UAnimBlueprintExtension_Base::RedirectPropertyAccesses

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 263 · prototype

```
void UAnimBlueprintExtension_Base::RedirectPropertyAccesses(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InNode,FEvaluationHandlerRecord & InRecord)
```

[Разбор связанной реализации](symbols-0998.md#sym-997089)

Комментарий исходника

```
Redirect any property accesses that are affected by constant folding
```

<a id="sym-996823"></a>

## ENUM_CLASS_FLAGS

Source/Editor/AnimGraph/Internal/AnimBlueprintExtension_Base.h, строка 285 · prototype

```
ENUM_CLASS_FLAGS(UAnimBlueprintExtension_Base::EPinProcessingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-996824"></a>

## UAnimGraphNodeBinding::GetAnimNodeHandlerStruct

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 26 · function

```
UScriptStruct * UAnimGraphNodeBinding::GetAnimNodeHandlerStruct() const
```

Границы Ctags · строки 26–29

```
29 Пустое тело функции.
```

<a id="sym-996825"></a>

## UAnimGraphNodeBinding::OnReconstructNode

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 32 · function

```
void UAnimGraphNodeBinding::OnReconstructNode(UAnimGraphNode_Base * InNode)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-996826"></a>

## UAnimGraphNodeBinding::OnExpandNode

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 35 · function

```
void UAnimGraphNodeBinding::OnExpandNode(IAnimBlueprintCompilationContext & InCompilationContext,UAnimGraphNode_Base * InNode,UEdGraph * InSourceGraph)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-996827"></a>

## UAnimGraphNodeBinding::HasBinding

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 38 · function

```
bool UAnimGraphNodeBinding::HasBinding(FName InBindingName,bool bCheckArrayIndexName) const
```

Границы Ctags · строки 38–44

```
44 Пустое тело функции.
```

<a id="sym-996828"></a>

## UAnimGraphNodeBinding::HandleVariableRenamed

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 46 · function

```
void UAnimGraphNodeBinding::HandleVariableRenamed(UBlueprint * InBlueprint,UClass * InVariableClass,UEdGraph * InGraph,const FName & InOldVarName,const FName & InNewVarName)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-996829"></a>

## UAnimGraphNodeBinding::HandleFunctionRenamed

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 48 · function

```
void UAnimGraphNodeBinding::HandleFunctionRenamed(UBlueprint * InBlueprint,UClass * InFunctionClass,UEdGraph * InGraph,const FName & InOldFuncName,const FName & InNewFuncName)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-996830"></a>

## UAnimGraphNodeBinding::ReplaceReferences

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 50 · function

```
void UAnimGraphNodeBinding::ReplaceReferences(UBlueprint * InBlueprint,UBlueprint * InReplacementBlueprint,const FMemberReference & InSource,const FMemberReference & InReplacement)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-996831"></a>

## UAnimGraphNodeBinding::ReferencesVariable

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 52 · function

```
bool UAnimGraphNodeBinding::ReferencesVariable(const FName & InVarName,const UStruct * InScope) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-996832"></a>

## UAnimGraphNodeBinding::ReferencesFunction

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 54 · function

```
bool UAnimGraphNodeBinding::ReferencesFunction(const FName & InFunctionName,const UStruct * InScope) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-996833"></a>

## UAnimGraphNodeBinding::UpdateBindingNames

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 58 · function

```
void UAnimGraphNodeBinding::UpdateBindingNames(TFunctionRef<FString (const FString & InOldName)> InModifierFunction)
```

Границы Ctags · строки 58–61

```
61 Пустое тело функции.
```

<a id="sym-996834"></a>

## UAnimGraphNodeBinding::ProcessDuringCompilation

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 64 · function

```
void UAnimGraphNodeBinding::ProcessDuringCompilation(IAnimBlueprintCompilationContext & InCompilationContext,IAnimBlueprintGeneratedClassCompiledData & OutCompiledData)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-996835"></a>

## UAnimGraphNodeBinding::MakePropertyBindingWidget

Source/Editor/AnimGraph/Internal/AnimGraphNodeBinding.h, строка 68 · function

```
TSharedRef<SWidget> UAnimGraphNodeBinding::MakePropertyBindingWidget(const UAnimGraphNode_Base::FAnimPropertyBindingWidgetArgs & InArgs)
```

AST · строки 68–68

```
68 Возвращает SNullWidget::NullWidget
```

<a id="sym-996836"></a>

## IAnimBlueprintCompilationContext::Get

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 7 · function

```
TUniquePtr<IAnimBlueprintCompilationContext> IAnimBlueprintCompilationContext::Get(FKismetCompilerContext & InKismetCompiler)
```

AST · строки 7–10

```
9 Возвращает TUniquePtr<IAnimBlueprintCompilationContext>(new FAnimBlueprintCompilationContext(static_cast<FAnimBlueprintCompilerContext*>(&InKismetCompiler)))
```

<a id="sym-996837"></a>

## FAnimBlueprintCompilationContext::AddPoseLinkMappingRecordImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 12 · function

```
void FAnimBlueprintCompilationContext::AddPoseLinkMappingRecordImpl(const FPoseLinkMappingRecord & InRecord)
```

Передаёт управление CompilerContext->ValidPoseLinkList.Add с аргументами InRecord. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает CompilerContext->ValidPoseLinkList.Add(InRecord)
```

<a id="sym-996838"></a>

## FAnimBlueprintCompilationContext::ProcessAnimationNodesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 17 · function

```
void FAnimBlueprintCompilationContext::ProcessAnimationNodesImpl(TArray<UAnimGraphNode_Base * > & AnimNodeList)
```

Передаёт управление CompilerContext->ProcessAnimationNodes с аргументами AnimNodeList. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает CompilerContext->ProcessAnimationNodes(AnimNodeList)
```

<a id="sym-996839"></a>

## FAnimBlueprintCompilationContext::PruneIsolatedAnimationNodesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 22 · function

```
void FAnimBlueprintCompilationContext::PruneIsolatedAnimationNodesImpl(const TArray<UAnimGraphNode_Base * > & RootSet,TArray<UAnimGraphNode_Base * > & GraphNodes)
```

Передаёт управление CompilerContext->PruneIsolatedAnimationNodes с аргументами RootSet, GraphNodes. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает CompilerContext->PruneIsolatedAnimationNodes(RootSet, GraphNodes)
```

<a id="sym-996840"></a>

## FAnimBlueprintCompilationContext::ExpansionStepImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 27 · function

```
void FAnimBlueprintCompilationContext::ExpansionStepImpl(UEdGraph * Graph,bool bAllowUbergraphExpansions)
```

Передаёт управление CompilerContext->ExpansionStep с аргументами Graph, bAllowUbergraphExpansions. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает CompilerContext->ExpansionStep(Graph, bAllowUbergraphExpansions)
```

<a id="sym-996841"></a>

## FAnimBlueprintCompilationContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 32 · function

```
FCompilerResultsLog & FAnimBlueprintCompilationContext::GetMessageLogImpl() const
```

Границы Ctags · строки 32–35

```
34 Возвращает CompilerContext->MessageLog
```

<a id="sym-996842"></a>

## FAnimBlueprintCompilationContext::ValidateGraphIsWellFormedImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 37 · function

```
bool FAnimBlueprintCompilationContext::ValidateGraphIsWellFormedImpl(UEdGraph * Graph) const
```

Возвращает результат CompilerContext->ValidateGraphIsWellFormed с аргументами Graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает CompilerContext->ValidateGraphIsWellFormed(Graph)
```

<a id="sym-996843"></a>

## FAnimBlueprintCompilationContext::GetAllocationIndexOfNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 42 · function

```
int32 FAnimBlueprintCompilationContext::GetAllocationIndexOfNodeImpl(UAnimGraphNode_Base * VisualAnimNode) const
```

Возвращает результат CompilerContext->GetAllocationIndexOfNode с аргументами VisualAnimNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает CompilerContext->GetAllocationIndexOfNode(VisualAnimNode)
```

<a id="sym-996844"></a>

## FAnimBlueprintCompilationContext::GetBlueprintImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 47 · function

```
const UBlueprint * FAnimBlueprintCompilationContext::GetBlueprintImpl() const
```

AST · строки 47–50

```
49 Возвращает CompilerContext->Blueprint
```

<a id="sym-996845"></a>

## FAnimBlueprintCompilationContext::GetAnimBlueprintImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 52 · function

```
const UAnimBlueprint * FAnimBlueprintCompilationContext::GetAnimBlueprintImpl() const
```

AST · строки 52–55

```
54 Возвращает CompilerContext->AnimBlueprint
```

<a id="sym-996846"></a>

## FAnimBlueprintCompilationContext::GetConsolidatedEventGraphImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 57 · function

```
UEdGraph * FAnimBlueprintCompilationContext::GetConsolidatedEventGraphImpl() const
```

AST · строки 57–60

```
59 Возвращает CompilerContext->ConsolidatedEventGraph
```

<a id="sym-996847"></a>

## FAnimBlueprintCompilationContext::GetLinkedAnimNodesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 62 · function

```
void FAnimBlueprintCompilationContext::GetLinkedAnimNodesImpl(UAnimGraphNode_Base * InGraphNode,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

Передаёт управление CompilerContext->GetLinkedAnimNodes с аргументами InGraphNode, LinkedAnimNodes. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает CompilerContext->GetLinkedAnimNodes(InGraphNode, LinkedAnimNodes)
```

<a id="sym-996848"></a>

## FAnimBlueprintCompilationContext::GetAllocatedAnimNodeIndicesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 67 · function

```
const TMap<UAnimGraphNode_Base *,int32> & FAnimBlueprintCompilationContext::GetAllocatedAnimNodeIndicesImpl() const
```

Границы Ctags · строки 67–70

```
69 Возвращает CompilerContext->AllocatedAnimNodeIndices
```

<a id="sym-996849"></a>

## FAnimBlueprintCompilationContext::GetSourceNodeToProcessedNodeMapImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 72 · function

```
const TMap<UAnimGraphNode_Base *,UAnimGraphNode_Base * > & FAnimBlueprintCompilationContext::GetSourceNodeToProcessedNodeMapImpl() const
```

Границы Ctags · строки 72–75

```
74 Возвращает CompilerContext->SourceNodeToProcessedNodeMap
```

<a id="sym-996850"></a>

## FAnimBlueprintCompilationContext::GetAllocatedPropertiesByIndexImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 77 · function

```
const TMap<int32,FProperty * > & FAnimBlueprintCompilationContext::GetAllocatedPropertiesByIndexImpl() const
```

Границы Ctags · строки 77–80

```
79 Возвращает CompilerContext->AllocatedPropertiesByIndex
```

<a id="sym-996851"></a>

## FAnimBlueprintCompilationContext::GetAllocatedPropertiesByNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 82 · function

```
const TMap<UAnimGraphNode_Base *,FProperty * > & FAnimBlueprintCompilationContext::GetAllocatedPropertiesByNodeImpl() const
```

Границы Ctags · строки 82–85

```
84 Возвращает CompilerContext->AllocatedAnimNodes
```

<a id="sym-996852"></a>

## FAnimBlueprintCompilationContext::GetAllocatedHandlerPropertiesByNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 87 · function

```
const TMap<UAnimGraphNode_Base *,FProperty * > & FAnimBlueprintCompilationContext::GetAllocatedHandlerPropertiesByNodeImpl() const
```

Границы Ctags · строки 87–90

```
89 Возвращает CompilerContext->AllocatedAnimNodeHandlers
```

<a id="sym-996853"></a>

## FAnimBlueprintCompilationContext::AddAttributesToNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 92 · function

```
void FAnimBlueprintCompilationContext::AddAttributesToNodeImpl(UAnimGraphNode_Base * InNode,TArrayView<const FName> InAttributes) const
```

Передаёт управление CompilerContext->AddAttributesToNode с аргументами InNode, InAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает CompilerContext->AddAttributesToNode(InNode, InAttributes)
```

<a id="sym-996854"></a>

## FAnimBlueprintCompilationContext::GetAttributesFromNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 97 · function

```
TArrayView<const FName> FAnimBlueprintCompilationContext::GetAttributesFromNodeImpl(UAnimGraphNode_Base * InNode) const
```

Возвращает результат CompilerContext->GetAttributesFromNode с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает CompilerContext->GetAttributesFromNode(InNode)
```

<a id="sym-996855"></a>

## FAnimBlueprintCompilationContext::IsAnimGraphNodeFoldedImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 102 · function

```
bool FAnimBlueprintCompilationContext::IsAnimGraphNodeFoldedImpl(UAnimGraphNode_Base * InNode) const
```

Возвращает результат CompilerContext->IsAnimGraphNodeFolded с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает CompilerContext->IsAnimGraphNodeFolded(InNode)
```

<a id="sym-996856"></a>

## FAnimBlueprintCompilationContext::GetFoldedPropertyRecordImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 107 · function

```
const IAnimBlueprintCompilationContext::FFoldedPropertyRecord * FAnimBlueprintCompilationContext::GetFoldedPropertyRecordImpl(UAnimGraphNode_Base * InNode,FName InPropertyName) const
```

Возвращает результат CompilerContext->GetFoldedPropertyRecord с аргументами InNode, InPropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает CompilerContext->GetFoldedPropertyRecord(InNode, InPropertyName)
```

<a id="sym-996857"></a>

## FAnimBlueprintCompilationContext::GetMutableDataPropertyImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 112 · function

```
const FStructProperty * FAnimBlueprintCompilationContext::GetMutableDataPropertyImpl() const
```

AST · строки 112–115

```
114 Возвращает CompilerContext->NewMutablesProperty
```

<a id="sym-996858"></a>

## FAnimBlueprintCompilationContext::GetKismetCompiler

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 117 · function

```
FKismetCompilerContext * FAnimBlueprintCompilationContext::GetKismetCompiler() const
```

AST · строки 117–120

```
119 Возвращает static_cast<FKismetCompilerContext*>(CompilerContext)
```

<a id="sym-996859"></a>

## FAnimBlueprintCompilationBracketContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 122 · function

```
FCompilerResultsLog & FAnimBlueprintCompilationBracketContext::GetMessageLogImpl() const
```

Границы Ctags · строки 122–125

```
124 Возвращает CompilerContext->MessageLog
```

<a id="sym-996860"></a>

## FAnimBlueprintCompilationBracketContext::GetAllocatedAnimNodeIndicesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 127 · function

```
const TMap<UAnimGraphNode_Base *,int32> & FAnimBlueprintCompilationBracketContext::GetAllocatedAnimNodeIndicesImpl() const
```

Границы Ctags · строки 127–130

```
129 Возвращает CompilerContext->AllocatedAnimNodeIndices
```

<a id="sym-996861"></a>

## FAnimBlueprintCompilationBracketContext::GetAllocatedHandlerPropertiesByNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 132 · function

```
const TMap<UAnimGraphNode_Base *,FProperty * > & FAnimBlueprintCompilationBracketContext::GetAllocatedHandlerPropertiesByNodeImpl() const
```

Границы Ctags · строки 132–135

```
134 Возвращает CompilerContext->AllocatedAnimNodeHandlers
```

<a id="sym-996862"></a>

## FAnimBlueprintCopyTermDefaultsContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 137 · function

```
FCompilerResultsLog & FAnimBlueprintCopyTermDefaultsContext::GetMessageLogImpl() const
```

Границы Ctags · строки 137–140

```
139 Возвращает CompilerContext->MessageLog
```

<a id="sym-996863"></a>

## FAnimBlueprintCopyTermDefaultsContext::GetAnimBlueprintImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 142 · function

```
const UAnimBlueprint * FAnimBlueprintCopyTermDefaultsContext::GetAnimBlueprintImpl() const
```

AST · строки 142–145

```
144 Возвращает CompilerContext->AnimBlueprint
```

<a id="sym-996864"></a>

## FAnimBlueprintPostExpansionStepContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 147 · function

```
FCompilerResultsLog & FAnimBlueprintPostExpansionStepContext::GetMessageLogImpl() const
```

Границы Ctags · строки 147–150

```
149 Возвращает CompilerContext->MessageLog
```

<a id="sym-996865"></a>

## FAnimBlueprintPostExpansionStepContext::GetConsolidatedEventGraphImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 152 · function

```
UEdGraph * FAnimBlueprintPostExpansionStepContext::GetConsolidatedEventGraphImpl() const
```

AST · строки 152–155

```
154 Возвращает CompilerContext->ConsolidatedEventGraph
```

<a id="sym-996866"></a>

## FAnimBlueprintPostExpansionStepContext::GetCompileOptionsImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 157 · function

```
const FKismetCompilerOptions & FAnimBlueprintPostExpansionStepContext::GetCompileOptionsImpl() const
```

Границы Ctags · строки 157–160

```
159 Возвращает CompilerContext->CompileOptions
```

<a id="sym-996867"></a>

## FAnimBlueprintPostExpansionStepContext::GetAllocatedAnimNodeIndicesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.cpp, строка 162 · function

```
const TMap<UAnimGraphNode_Base *,int32> & FAnimBlueprintPostExpansionStepContext::GetAllocatedAnimNodeIndicesImpl() const
```

Границы Ctags · строки 162–165

```
164 Возвращает CompilerContext->AllocatedAnimNodeIndices
```

<a id="sym-996868"></a>

## FAnimBlueprintCompilationContext::FAnimBlueprintCompilationContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 23 · function

```
FAnimBlueprintCompilationContext::FAnimBlueprintCompilationContext(FAnimBlueprintCompilerContext * InCompilerContext)
```

AST · строки 23–25

```
24 Инициализирует — : CompilerContext(InCompilerContext)
25 Пустое тело функции.
```

<a id="sym-996869"></a>

## FAnimBlueprintCompilationContext::AddPoseLinkMappingRecordImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 27 · prototype

```
void FAnimBlueprintCompilationContext::AddPoseLinkMappingRecordImpl(const FPoseLinkMappingRecord & InRecord)
```

[Разбор связанной реализации](symbols-0997.md#sym-996837)

<a id="sym-996870"></a>

## FAnimBlueprintCompilationContext::ProcessAnimationNodesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 28 · prototype

```
void FAnimBlueprintCompilationContext::ProcessAnimationNodesImpl(TArray<UAnimGraphNode_Base * > & AnimNodeList)
```

[Разбор связанной реализации](symbols-0997.md#sym-996838)

<a id="sym-996871"></a>

## FAnimBlueprintCompilationContext::PruneIsolatedAnimationNodesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 29 · prototype

```
void FAnimBlueprintCompilationContext::PruneIsolatedAnimationNodesImpl(const TArray<UAnimGraphNode_Base * > & RootSet,TArray<UAnimGraphNode_Base * > & GraphNodes)
```

[Разбор связанной реализации](symbols-0997.md#sym-996839)

<a id="sym-996872"></a>

## FAnimBlueprintCompilationContext::ExpansionStepImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 30 · prototype

```
void FAnimBlueprintCompilationContext::ExpansionStepImpl(UEdGraph * Graph,bool bAllowUbergraphExpansions)
```

[Разбор связанной реализации](symbols-0997.md#sym-996840)

<a id="sym-996873"></a>

## FAnimBlueprintCompilationContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 31 · prototype

```
FCompilerResultsLog & FAnimBlueprintCompilationContext::GetMessageLogImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996841)

<a id="sym-996874"></a>

## FAnimBlueprintCompilationContext::ValidateGraphIsWellFormedImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 32 · prototype

```
bool FAnimBlueprintCompilationContext::ValidateGraphIsWellFormedImpl(UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996842)

<a id="sym-996875"></a>

## FAnimBlueprintCompilationContext::GetAllocationIndexOfNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 33 · prototype

```
int32 FAnimBlueprintCompilationContext::GetAllocationIndexOfNodeImpl(UAnimGraphNode_Base * VisualAnimNode) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996843)

<a id="sym-996876"></a>

## FAnimBlueprintCompilationContext::GetBlueprintImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 34 · prototype

```
const UBlueprint * FAnimBlueprintCompilationContext::GetBlueprintImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996844)

<a id="sym-996877"></a>

## FAnimBlueprintCompilationContext::GetAnimBlueprintImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 35 · prototype

```
const UAnimBlueprint * FAnimBlueprintCompilationContext::GetAnimBlueprintImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996845)

<a id="sym-996878"></a>

## FAnimBlueprintCompilationContext::GetConsolidatedEventGraphImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 36 · prototype

```
UEdGraph * FAnimBlueprintCompilationContext::GetConsolidatedEventGraphImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996846)

<a id="sym-996879"></a>

## FAnimBlueprintCompilationContext::GetLinkedAnimNodesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 37 · prototype

```
void FAnimBlueprintCompilationContext::GetLinkedAnimNodesImpl(UAnimGraphNode_Base * InGraphNode,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996847)

<a id="sym-996880"></a>

## FAnimBlueprintCompilationContext::GetAllocatedAnimNodeIndicesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 38 · prototype

```
const TMap<UAnimGraphNode_Base *,int32> & FAnimBlueprintCompilationContext::GetAllocatedAnimNodeIndicesImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996848)

<a id="sym-996881"></a>

## FAnimBlueprintCompilationContext::GetSourceNodeToProcessedNodeMapImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 39 · prototype

```
const TMap<UAnimGraphNode_Base *,UAnimGraphNode_Base * > & FAnimBlueprintCompilationContext::GetSourceNodeToProcessedNodeMapImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996849)

<a id="sym-996882"></a>

## FAnimBlueprintCompilationContext::GetAllocatedPropertiesByIndexImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 40 · prototype

```
const TMap<int32,FProperty * > & FAnimBlueprintCompilationContext::GetAllocatedPropertiesByIndexImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996850)

<a id="sym-996883"></a>

## FAnimBlueprintCompilationContext::GetAllocatedPropertiesByNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 41 · prototype

```
const TMap<UAnimGraphNode_Base *,FProperty * > & FAnimBlueprintCompilationContext::GetAllocatedPropertiesByNodeImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996851)

<a id="sym-996884"></a>

## FAnimBlueprintCompilationContext::GetAllocatedHandlerPropertiesByNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 42 · prototype

```
const TMap<UAnimGraphNode_Base *,FProperty * > & FAnimBlueprintCompilationContext::GetAllocatedHandlerPropertiesByNodeImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996852)

<a id="sym-996885"></a>

## FAnimBlueprintCompilationContext::AddAttributesToNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 43 · prototype

```
void FAnimBlueprintCompilationContext::AddAttributesToNodeImpl(UAnimGraphNode_Base * InNode,TArrayView<const FName> InAttributes) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996853)

<a id="sym-996886"></a>

## FAnimBlueprintCompilationContext::GetAttributesFromNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 44 · prototype

```
TArrayView<const FName> FAnimBlueprintCompilationContext::GetAttributesFromNodeImpl(UAnimGraphNode_Base * InNode) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996854)

<a id="sym-996887"></a>

## FAnimBlueprintCompilationContext::IsAnimGraphNodeFoldedImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 45 · prototype

```
bool FAnimBlueprintCompilationContext::IsAnimGraphNodeFoldedImpl(UAnimGraphNode_Base * InNode) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996855)

<a id="sym-996888"></a>

## FAnimBlueprintCompilationContext::GetFoldedPropertyRecordImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 46 · prototype

```
const IAnimBlueprintCompilationContext::FFoldedPropertyRecord * FAnimBlueprintCompilationContext::GetFoldedPropertyRecordImpl(UAnimGraphNode_Base * InNode,FName InPropertyName) const
```

[Разбор связанной реализации](symbols-0997.md#sym-996856)

<a id="sym-996889"></a>

## FAnimBlueprintCompilationContext::GetMutableDataPropertyImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 47 · prototype

```
const FStructProperty * FAnimBlueprintCompilationContext::GetMutableDataPropertyImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996857)

<a id="sym-996890"></a>

## FAnimBlueprintCompilationContext::GetKismetCompiler

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 48 · prototype

```
FKismetCompilerContext * FAnimBlueprintCompilationContext::GetKismetCompiler() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996858)

<a id="sym-996891"></a>

## FAnimBlueprintCompilationBracketContext::FAnimBlueprintCompilationBracketContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 58 · function

```
FAnimBlueprintCompilationBracketContext::FAnimBlueprintCompilationBracketContext(FAnimBlueprintCompilerContext * InCompilerContext)
```

AST · строки 58–60

```
59 Инициализирует — : CompilerContext(InCompilerContext)
60 Пустое тело функции.
```

<a id="sym-996892"></a>

## FAnimBlueprintCompilationBracketContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 62 · prototype

```
FCompilerResultsLog & FAnimBlueprintCompilationBracketContext::GetMessageLogImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996859)

<a id="sym-996893"></a>

## FAnimBlueprintCompilationBracketContext::GetAllocatedAnimNodeIndicesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 63 · prototype

```
const TMap<UAnimGraphNode_Base *,int32> & FAnimBlueprintCompilationBracketContext::GetAllocatedAnimNodeIndicesImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996860)

<a id="sym-996894"></a>

## FAnimBlueprintCompilationBracketContext::GetAllocatedHandlerPropertiesByNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 64 · prototype

```
const TMap<UAnimGraphNode_Base *,FProperty * > & FAnimBlueprintCompilationBracketContext::GetAllocatedHandlerPropertiesByNodeImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996861)

<a id="sym-996895"></a>

## FAnimBlueprintCopyTermDefaultsContext::FAnimBlueprintCopyTermDefaultsContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 74 · function

```
FAnimBlueprintCopyTermDefaultsContext::FAnimBlueprintCopyTermDefaultsContext(FAnimBlueprintCompilerContext * InCompilerContext)
```

AST · строки 74–76

```
75 Инициализирует — : CompilerContext(InCompilerContext)
76 Пустое тело функции.
```

<a id="sym-996896"></a>

## FAnimBlueprintCopyTermDefaultsContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 78 · prototype

```
FCompilerResultsLog & FAnimBlueprintCopyTermDefaultsContext::GetMessageLogImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996862)

<a id="sym-996897"></a>

## FAnimBlueprintCopyTermDefaultsContext::GetAnimBlueprintImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 79 · prototype

```
const UAnimBlueprint * FAnimBlueprintCopyTermDefaultsContext::GetAnimBlueprintImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996863)

<a id="sym-996898"></a>

## FAnimBlueprintNodeCopyTermDefaultsContext::FAnimBlueprintNodeCopyTermDefaultsContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 89 · function

```
FAnimBlueprintNodeCopyTermDefaultsContext::FAnimBlueprintNodeCopyTermDefaultsContext(UObject * InCDO,const FProperty * InTargetProperty,uint8 * InDestinationPtr,const uint8 * InSourcePtr,int32 InNodePropertyIndex)
```

AST · строки 89–95

```
90 Инициализирует — : CDO(InCDO) , TargetProperty(InTargetProperty) , DestinationPtr(InDestinationPtr) , SourcePtr(InSourcePtr) , NodePropertyIndex(InNodePropertyIndex)
95 Пустое тело функции.
```

<a id="sym-996899"></a>

## FAnimBlueprintNodeCopyTermDefaultsContext::GetClassDefaultObjectImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 97 · function

```
UObject * FAnimBlueprintNodeCopyTermDefaultsContext::GetClassDefaultObjectImpl() const
```

AST · строки 97–97

```
97 Возвращает CDO
```

<a id="sym-996900"></a>

## FAnimBlueprintNodeCopyTermDefaultsContext::GetTargetPropertyImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 98 · function

```
const FProperty * FAnimBlueprintNodeCopyTermDefaultsContext::GetTargetPropertyImpl() const
```

AST · строки 98–98

```
98 Возвращает TargetProperty
```

<a id="sym-996901"></a>

## FAnimBlueprintNodeCopyTermDefaultsContext::GetDestinationPtrImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 99 · function

```
uint8 * FAnimBlueprintNodeCopyTermDefaultsContext::GetDestinationPtrImpl() const
```

AST · строки 99–99

```
99 Возвращает DestinationPtr
```

<a id="sym-996902"></a>

## FAnimBlueprintNodeCopyTermDefaultsContext::GetSourcePtrImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 100 · function

```
const uint8 * FAnimBlueprintNodeCopyTermDefaultsContext::GetSourcePtrImpl() const
```

AST · строки 100–100

```
100 Возвращает SourcePtr
```

<a id="sym-996903"></a>

## FAnimBlueprintNodeCopyTermDefaultsContext::GetNodePropertyIndexImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 101 · function

```
int32 FAnimBlueprintNodeCopyTermDefaultsContext::GetNodePropertyIndexImpl() const
```

AST · строки 101–101

```
101 Возвращает NodePropertyIndex
```

<a id="sym-996904"></a>

## FAnimBlueprintExtensionCopyTermDefaultsContext::FAnimBlueprintExtensionCopyTermDefaultsContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 115 · function

```
FAnimBlueprintExtensionCopyTermDefaultsContext::FAnimBlueprintExtensionCopyTermDefaultsContext(UObject * InCDO,const FProperty * InTargetProperty,uint8 * InDestinationPtr,const uint8 * InSourcePtr,int32 InNodePropertyIndex)
```

AST · строки 115–121

```
116 Инициализирует — : CDO(InCDO) , TargetProperty(InTargetProperty) , DestinationPtr(InDestinationPtr) , SourcePtr(InSourcePtr) , NodePropertyIndex(InNodePropertyIndex)
121 Пустое тело функции.
```

<a id="sym-996905"></a>

## FAnimBlueprintExtensionCopyTermDefaultsContext::GetClassDefaultObjectImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 123 · function

```
UObject * FAnimBlueprintExtensionCopyTermDefaultsContext::GetClassDefaultObjectImpl() const
```

AST · строки 123–123

```
123 Возвращает CDO
```

<a id="sym-996906"></a>

## FAnimBlueprintExtensionCopyTermDefaultsContext::GetTargetPropertyImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 124 · function

```
const FProperty * FAnimBlueprintExtensionCopyTermDefaultsContext::GetTargetPropertyImpl() const
```

AST · строки 124–124

```
124 Возвращает TargetProperty
```

<a id="sym-996907"></a>

## FAnimBlueprintExtensionCopyTermDefaultsContext::GetDestinationPtrImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 125 · function

```
uint8 * FAnimBlueprintExtensionCopyTermDefaultsContext::GetDestinationPtrImpl() const
```

AST · строки 125–125

```
125 Возвращает DestinationPtr
```

<a id="sym-996908"></a>

## FAnimBlueprintExtensionCopyTermDefaultsContext::GetSourcePtrImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 126 · function

```
const uint8 * FAnimBlueprintExtensionCopyTermDefaultsContext::GetSourcePtrImpl() const
```

AST · строки 126–126

```
126 Возвращает SourcePtr
```

<a id="sym-996909"></a>

## FAnimBlueprintExtensionCopyTermDefaultsContext::GetNodePropertyIndexImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 127 · function

```
int32 FAnimBlueprintExtensionCopyTermDefaultsContext::GetNodePropertyIndexImpl() const
```

AST · строки 127–127

```
127 Возвращает NodePropertyIndex
```

<a id="sym-996910"></a>

## FAnimBlueprintPostExpansionStepContext::FAnimBlueprintPostExpansionStepContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 141 · function

```
FAnimBlueprintPostExpansionStepContext::FAnimBlueprintPostExpansionStepContext(FAnimBlueprintCompilerContext * InCompilerContext)
```

AST · строки 141–143

```
142 Инициализирует — : CompilerContext(InCompilerContext)
143 Пустое тело функции.
```

<a id="sym-996911"></a>

## FAnimBlueprintPostExpansionStepContext::GetMessageLogImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 145 · prototype

```
FCompilerResultsLog & FAnimBlueprintPostExpansionStepContext::GetMessageLogImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996864)

<a id="sym-996912"></a>

## FAnimBlueprintPostExpansionStepContext::GetConsolidatedEventGraphImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 146 · prototype

```
UEdGraph * FAnimBlueprintPostExpansionStepContext::GetConsolidatedEventGraphImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996865)

<a id="sym-996913"></a>

## FAnimBlueprintPostExpansionStepContext::GetCompileOptionsImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 147 · prototype

```
const FKismetCompilerOptions & FAnimBlueprintPostExpansionStepContext::GetCompileOptionsImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996866)

<a id="sym-996914"></a>

## FAnimBlueprintPostExpansionStepContext::GetAllocatedAnimNodeIndicesImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 148 · prototype

```
const TMap<UAnimGraphNode_Base *,int32> & FAnimBlueprintPostExpansionStepContext::GetAllocatedAnimNodeIndicesImpl() const
```

[Разбор связанной реализации](symbols-0997.md#sym-996867)

<a id="sym-996915"></a>

## FAnimBlueprintNodeOverrideAssetsContext::FAnimBlueprintNodeOverrideAssetsContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 158 · function

```
FAnimBlueprintNodeOverrideAssetsContext::FAnimBlueprintNodeOverrideAssetsContext(FAnimNode_Base * InAnimNode,UScriptStruct * InAnimNodeType)
```

AST · строки 158–161

```
159 Инициализирует — : AnimNode(InAnimNode) , AnimNodeType(InAnimNodeType)
161 Пустое тело функции.
```

<a id="sym-996916"></a>

## FAnimBlueprintNodeOverrideAssetsContext::AddAsset

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 164 · function

```
void FAnimBlueprintNodeOverrideAssetsContext::AddAsset(UObject * InAsset)
```

Передаёт управление Assets.Add с аргументами InAsset. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает Assets.Add(InAsset)
```

<a id="sym-996917"></a>

## FAnimBlueprintNodeOverrideAssetsContext::GetAnimNodeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 166 · function

```
FAnimNode_Base * FAnimBlueprintNodeOverrideAssetsContext::GetAnimNodeImpl() const
```

AST · строки 166–166

```
166 Возвращает AnimNode
```

<a id="sym-996918"></a>

## FAnimBlueprintNodeOverrideAssetsContext::GetAnimNodeTypeImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 167 · function

```
UScriptStruct * FAnimBlueprintNodeOverrideAssetsContext::GetAnimNodeTypeImpl() const
```

AST · строки 167–167

```
167 Возвращает AnimNodeType
```

<a id="sym-996919"></a>

## FAnimBlueprintNodeOverrideAssetsContext::GetAssetsImpl

Source/Editor/AnimGraph/Private/AnimBlueprintCompilationContext.h, строка 168 · function

```
TArrayView<UObject * const> FAnimBlueprintNodeOverrideAssetsContext::GetAssetsImpl() const
```

Возвращает результат MakeArrayView с аргументами Assets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает MakeArrayView(Assets)
```

<a id="sym-996920"></a>

## FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 53 · function

```
FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext(UAnimBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

AST · строки 53–169

```
54 Инициализирует — : FKismetCompilerContext(SourceSketch, InMessageLog, InCompileOptions) , NewAnimBlueprintConstants(nullptr) , NewAnimBlueprintMutables(nullptr) , NewMutablesProperty(nullptr) , AnimBlueprint(SourceSketch) , OldSparseClassDataStruct(nullptr) , bIsDerivedAnimBlueprint(false)
63 Вызывает KnownGraphSchemas.AddUnique(UAnimationGraphSchema::StaticClass())
66 Если (AnimBlueprint->TargetSkeleton != nullptr)
68   Если (FLinkerLoad* Linker = AnimBlueprint->TargetSkeleton->GetLinker())
70     Вызывает Linker->Preload(AnimBlueprint->TargetSkeleton)
75 Если (AnimBlueprint->bRefreshExtensions)
77   Вызывает UAnimBlueprintExtension::RefreshExtensions(AnimBlueprint)
78   Записывает в AnimBlueprint->bRefreshExtensions значение false
81 Если (AnimBlueprint->HasAnyFlags(RF_NeedPostLoad))
85   Объявляет — TArray<UEdGraph*> ChildGraphs;
86   Вызывает ChildGraphs.Reserve(20)
88   Объявляет — TMap<FGuid, UEdGraphNode*> GuidMap;
89   Вызывает GuidMap.Reserve(200)
92   Объявляет — bool bNodeGuidsRegenerated = false;
94   Объявляет — auto CheckGraph = [&bNodeGuidsRegenerated, &GuidMap, &ChildGraphs](UEdGraph* InGraph) { if (AnimationEditorUtils::IsAnimGraph(InGraph)) { ChildGraphs.Reset(); AnimationEditorUtils::FindChildGraphsFromNodes(InGraph, ChildGraphs); for (int32 Index = 0; Index < ChildGraphs.Num(); ++Index) // Not ranged for as we modify array within the loop { UEdGraph* ChildGraph = ChildGraphs[Index]; // Get subgraphs before continuing AnimationEditorUtils::FindChildGraphsFromNodes(ChildGraph, ChildGraphs); for (UEdGraphNode* Node : ChildGraph->Nodes) { if (Node) { if (UEdGraphNode** FoundNode = GuidMap.Find(Node->NodeGuid)) { if (*FoundNode != Node) { bNodeGuidsRegenerated = true; Node->CreateNewGuid(); // GUID is already being used, create a new one. } } else { GuidMap.Add(Node->NodeGuid, Node); } } } } } };
131   Перебор — for (UEdGraph* Graph : AnimBlueprint->FunctionGraphs)
133     Вызывает CheckGraph(Graph)
136   Перебор — for(FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
138     Перебор — for(UEdGraph* Graph : InterfaceDesc.Graphs)
140       Вызывает CheckGraph(Graph)
144   Если (bNodeGuidsRegenerated)
146     Вызывает UE_LOGF(LogAnimation, Warning, "Animation Blueprint %ls has nodes with invalid node guids that have been regenerated. This blueprint " "will not cook deterministically until it is resaved.", *AnimBlueprint->GetPathName())
151 Объявляет — FAnimBlueprintCompilerCreationContext CreationContext(this);
152 Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [&CreationContext](UAnimBlueprintExtension* InExtension) { InExtension->BeginCompilation(CreationContext); })
158 Записывает в bIsDerivedAnimBlueprint значение UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint) != NULL
162 Вызывает CreateAnimGraphStubFunctions()
165 Если (AnimBlueprint->GeneratedClass && AnimBlueprint->GeneratedClass->GetSparseClassDataStruct())
167   Записывает в OldSparseClassDataStruct значение AnimBlueprint->GeneratedClass->GetSparseClassDataStruct()
```

<a id="sym-996921"></a>

## FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext::__anona77d0f110102

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 95 · function

```
FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext::__anona77d0f110102(UEdGraph* InGraph)
```

Лямбда AST · строки 95–129

```
94 Захват лямбды — [&bNodeGuidsRegenerated, &GuidMap, &ChildGraphs]
96 Если (AnimationEditorUtils::IsAnimGraph(InGraph))
98   Вызывает ChildGraphs.Reset()
99   Вызывает AnimationEditorUtils::FindChildGraphsFromNodes(InGraph, ChildGraphs)
101   Цикл — for (int32 Index = 0; Index < ChildGraphs.Num(); ++Index) // Not ranged for as we modify array within the loop
103     Объявляет — UEdGraph* ChildGraph = ChildGraphs[Index];
106     Вызывает AnimationEditorUtils::FindChildGraphsFromNodes(ChildGraph, ChildGraphs)
108     Перебор — for (UEdGraphNode* Node : ChildGraph->Nodes)
110       Если (Node)
112         Если (UEdGraphNode** FoundNode = GuidMap.Find(Node->NodeGuid))
114           Если (*FoundNode != Node)
116             Записывает в bNodeGuidsRegenerated значение true
118             Вызывает Node->CreateNewGuid()
121         Иначе
123           Вызывает GuidMap.Add(Node->NodeGuid, Node)
```

<a id="sym-996922"></a>

## FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext::__anona77d0f110202

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 153 · function

```
FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext::__anona77d0f110202(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [&CreationContext]
154 Вызывает InExtension->BeginCompilation(CreationContext)
```

<a id="sym-996923"></a>

## FAnimBlueprintCompilerContext::~FAnimBlueprintCompilerContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 171 · function

```
FAnimBlueprintCompilerContext::~FAnimBlueprintCompilerContext()
```

AST · строки 171–179

```
173 Вызывает DestroyAnimGraphStubFunctions()
175 Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [](UAnimBlueprintExtension* InExtension) { InExtension->EndCompilation(); })
```

<a id="sym-996924"></a>

## FAnimBlueprintCompilerContext::~FAnimBlueprintCompilerContext::__anona77d0f110302

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 176 · function

```
FAnimBlueprintCompilerContext::~FAnimBlueprintCompilerContext::__anona77d0f110302(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — []
177 Вызывает InExtension->EndCompilation()
```

<a id="sym-996925"></a>

## FAnimBlueprintCompilerContext::ForAllSubGraphs

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 181 · function

```
void FAnimBlueprintCompilerContext::ForAllSubGraphs(UEdGraph * InGraph,TFunctionRef<void (UEdGraph *)> InPerGraphFunction)
```

AST · строки 181–191

```
183 Объявляет — TArray<UEdGraph*> AllGraphs;
184 Вызывает AllGraphs.Add(InGraph)
185 Вызывает InGraph->GetAllChildrenGraphs(AllGraphs)
187 Перебор — for(UEdGraph* CurrGraph : AllGraphs)
189   Вызывает InPerGraphFunction(CurrGraph)
```

<a id="sym-996926"></a>

## FAnimBlueprintCompilerContext::CreateClassVariablesFromBlueprint

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 193 · function

```
void FAnimBlueprintCompilerContext::CreateClassVariablesFromBlueprint()
```

AST · строки 193–228

```
195 Вызывает FKismetCompilerContext::CreateClassVariablesFromBlueprint()
197 Если (!bIsDerivedAnimBlueprint)
199   Объявляет — auto ProcessGraph = [this](UEdGraph* InGraph) { TArray<IClassVariableCreator*> ClassVariableCreators; InGraph->GetNodesOfClass(ClassVariableCreators); FAnimBlueprintVariableCreationContext CreationContext(this); for(IClassVariableCreator* ClassVariableCreator : ClassVariableCreators) { ClassVariableCreator->CreateClassVariablesFromBlueprint(CreationContext); } };
210   Перебор — for (UEdGraph* UbergraphPage : Blueprint->UbergraphPages)
212     Вызывает ForAllSubGraphs(UbergraphPage, ProcessGraph)
215   Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
217     Вызывает ForAllSubGraphs(Graph, ProcessGraph)
220   Перебор — for(FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
222     Перебор — for(UEdGraph* Graph : InterfaceDesc.Graphs)
224       Вызывает ForAllSubGraphs(Graph, ProcessGraph)
```

<a id="sym-996927"></a>

## FAnimBlueprintCompilerContext::CreateClassVariablesFromBlueprint::__anona77d0f110402

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 200 · function

```
FAnimBlueprintCompilerContext::CreateClassVariablesFromBlueprint::__anona77d0f110402(UEdGraph* InGraph)
```

Лямбда AST · строки 200–208

```
199 Захват лямбды — [this]
201 Объявляет — TArray<IClassVariableCreator*> ClassVariableCreators;
202 Вызывает InGraph->GetNodesOfClass(ClassVariableCreators)
203 Объявляет — FAnimBlueprintVariableCreationContext CreationContext(this);
204 Перебор — for(IClassVariableCreator* ClassVariableCreator : ClassVariableCreators)
206   Вызывает ClassVariableCreator->CreateClassVariablesFromBlueprint(CreationContext)
```

<a id="sym-996928"></a>

## FAnimBlueprintCompilerContext::CreateSchema

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 231 · function

```
UEdGraphSchema_K2 * FAnimBlueprintCompilerContext::CreateSchema()
```

AST · строки 231–235

```
233 Записывает в AnimSchema значение NewObject<UAnimationGraphSchema>()
234 Возвращает AnimSchema
```

<a id="sym-996929"></a>

## FAnimBlueprintCompilerContext::ProcessAnimationNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 237 · function

```
void FAnimBlueprintCompilerContext::ProcessAnimationNode(UAnimGraphNode_Base * VisualAnimNode)
```

AST · строки 237–328

```
239 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_ProcessAnimationNode)
242 Если (AllocatedAnimNodes.Contains(VisualAnimNode))
244   Завершает вызов без значения
248 Объявляет — const UScriptStruct* NodeType = VisualAnimNode->GetFNodeType();
249 Если (NodeType == nullptr)
251   Вызывает MessageLog.Error(TEXT("@@ has no animation node member"), VisualAnimNode)
252   Завершает вызов без значения
257 Объявляет — const int32 PreValidationErrorCount = MessageLog.NumErrors;
258 Вызывает VisualAnimNode->ValidateAnimNodeDuringCompilation(AnimBlueprint->TargetSkeleton, MessageLog)
259 Вызывает VisualAnimNode->BakeDataDuringCompilation(MessageLog)
260 Если (MessageLog.NumErrors != PreValidationErrorCount)
262   Завершает вызов без значения
267 Объявляет — const FString NodeVariableName = ClassScopeNetNameMap.MakeValidName(VisualAnimNode);
269 Объявляет — const UAnimationGraphSchema* AnimGraphDefaultSchema = GetDefault<UAnimationGraphSchema>();
271 Объявляет — FEdGraphPinType NodeVariableType;
272 Записывает в NodeVariableType.PinCategory значение UAnimationGraphSchema::PC_Struct
273 Записывает в NodeVariableType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UScriptStruct*>(NodeType))
275 Объявляет — FStructProperty* NewProperty = CastField<FStructProperty>(CreateVariable(FName(*NodeVariableName), NodeVariableType));
277 Если (NewProperty == nullptr)
279   Вызывает MessageLog.Error(TEXT("ICE: Failed to create node property for @@"), VisualAnimNode)
283 Объявляет — UScriptStruct* HandlerStruct = nullptr;
284 Если (const UAnimGraphNodeBinding* Binding = VisualAnimNode->GetBinding())
286   Записывает в HandlerStruct значение Binding->GetAnimNodeHandlerStruct()
287   Вызывает check(HandlerStruct->IsChildOf(FAnimNodeExposedValueHandler::StaticStruct()))
289 Иначе
291   Записывает в HandlerStruct значение FAnimNodeExposedValueHandler::StaticStruct()
294 Объявляет — FEdGraphPinType HandlerVariableType;
295 Записывает в HandlerVariableType.PinCategory значение UAnimationGraphSchema::PC_Struct
296 Записывает в HandlerVariableType.PinSubCategoryObject значение MakeWeakObjectPtr(HandlerStruct)
298 Объявляет — FStructProperty* NewHandlerProperty = CastField<FStructProperty>(CreateStructVariable(NewAnimBlueprintConstants, FName(*NodeVariableName), HandlerVariableType));
299 Если (NewHandlerProperty == nullptr)
301   Вызывает MessageLog.Error(TEXT("ICE: Failed to create node handler property for @@"), VisualAnimNode)
304 Вызывает GatherFoldRecordsForAnimationNode(NodeType, NewProperty, VisualAnimNode)
307 Объявляет — const int32 AllocatedIndex = AllocateNodeIndexCounter++;
308 Вызывает AllocatedAnimNodes.Add(VisualAnimNode, NewProperty)
309 Вызывает AllocatedAnimNodeHandlers.Add(VisualAnimNode, NewHandlerProperty)
310 Вызывает AllocatedNodePropertiesToNodes.Add(NewProperty, VisualAnimNode)
311 Вызывает AllocatedAnimNodeIndices.Add(VisualAnimNode, AllocatedIndex)
312 Вызывает AllocatedPropertiesByIndex.Add(AllocatedIndex, NewProperty)
314 Объявляет — UAnimGraphNode_Base* TrueSourceObject = MessageLog.FindSourceObjectTypeChecked<UAnimGraphNode_Base>(VisualAnimNode);
315 Вызывает SourceNodeToProcessedNodeMap.Add(TrueSourceObject, VisualAnimNode)
318 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
319 Объявляет — FAnimBlueprintDebugData& NewAnimBlueprintDebugData = NewAnimBlueprintClass->GetAnimBlueprintDebugData();
320 Вызывает NewAnimBlueprintDebugData.NodePropertyToIndexMap.Add(TrueSourceObject, AllocatedIndex)
321 Вызывает NewAnimBlueprintDebugData.NodeGuidToIndexMap.Add(TrueSourceObject->NodeGuid, AllocatedIndex)
322 Вызывает NewAnimBlueprintDebugData.NodePropertyIndexToNodeMap.Add(AllocatedIndex, TrueSourceObject)
323 Вызывает NewAnimBlueprintClass->GetDebugData().RegisterClassPropertyAssociation(TrueSourceObject, NewProperty)
325 Объявляет — FAnimBlueprintGeneratedClassCompiledData CompiledData(NewAnimBlueprintClass);
326 Объявляет — FAnimBlueprintCompilationContext CompilerContext(this);
327 Вызывает VisualAnimNode->ProcessDuringCompilation(CompilerContext, CompiledData)
```

<a id="sym-996930"></a>

## FAnimBlueprintCompilerContext::ProcessExtensions

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 330 · function

```
void FAnimBlueprintCompilerContext::ProcessExtensions()
```

AST · строки 330–391

```
332 Объявляет — TArray<UAnimBlueprintExtension*> Extensions = UAnimBlueprintExtension::GetExtensions(AnimBlueprint);
335 Вызывает Algo::Sort(Extensions, [](UAnimBlueprintExtension* InExtensionA, UAnimBlueprintExtension* InExtensionB) { return InExtensionA->GetClass()->GetName() < InExtensionB->GetClass()->GetName(); })
341 Перебор — for(UAnimBlueprintExtension* Extension : Extensions)
343   Объявляет — const FString ExtensionVariableName = ClassScopeNetNameMap.MakeValidName(Extension);
345   Объявляет — const UScriptStruct* InstanceDataType = Extension->GetInstanceDataType();
346   Вызывает check(InstanceDataType->IsChildOf(FAnimSubsystemInstance::StaticStruct()))
348   Объявляет — const UScriptStruct* ClassDataType = Extension->GetClassDataType();
349   Вызывает check(ClassDataType->IsChildOf(FAnimSubsystem::StaticStruct()))
352   Если (InstanceDataType != FAnimSubsystemInstance::StaticStruct() || ClassDataType != FAnimSubsystem::StaticStruct())
356     Объявляет — FEdGraphPinType ExtensionVariableType;
357     Записывает в ExtensionVariableType.PinCategory значение UAnimationGraphSchema::PC_Struct
358     Записывает в ExtensionVariableType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UScriptStruct*>(InstanceDataType))
360     Объявляет — FStructProperty* NewProperty = CastField<FStructProperty>(CreateVariable(FName(*ExtensionVariableName), ExtensionVariableType));
361     Если (NewProperty == nullptr)
363       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("ExtensionPropertyCreationFailed", "Failed to create extension property for '{0}'"), FText::FromString(Extension->GetName())).ToString())
365     Иначе
367       Вызывает ExtensionToInstancePropertyMap.Add(Extension, NewProperty)
368       Вызывает InstancePropertyToExtensionMap.Add(NewProperty, Extension)
374     Объявляет — FEdGraphPinType ExtensionVariableType;
375     Записывает в ExtensionVariableType.PinCategory значение UAnimationGraphSchema::PC_Struct
376     Записывает в ExtensionVariableType.PinSubCategoryObject значение MakeWeakObjectPtr(const_cast<UScriptStruct*>(ClassDataType))
378     Объявляет — FStructProperty* NewProperty = CastField<FStructProperty>(CreateStructVariable(NewAnimBlueprintConstants, FName(*ExtensionVariableName), ExtensionVariableType));
379     Если (NewProperty == nullptr)
381       Вызывает MessageLog.Error(*FText::Format(LOCTEXT("ExtensionPropertyCreationFailed", "Failed to create extension property for '{0}'"), FText::FromString(Extension->GetName())).ToString())
383     Иначе
385       Вызывает ExtensionToClassPropertyMap.Add(Extension, NewProperty)
386       Вызывает ClassPropertyToExtensionMap.Add(NewProperty, Extension)
```

<a id="sym-996931"></a>

## FAnimBlueprintCompilerContext::ProcessExtensions::__anona77d0f110502

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 336 · function

```
FAnimBlueprintCompilerContext::ProcessExtensions::__anona77d0f110502(UAnimBlueprintExtension* InExtensionA, UAnimBlueprintExtension* InExtensionB)
```

Лямбда AST · строки 336–338

```
335 Захват лямбды — []
337 Возвращает InExtensionA->GetClass()->GetName() < InExtensionB->GetClass()->GetName()
```

<a id="sym-996932"></a>

## FAnimBlueprintCompilerContext::GatherFoldRecordsForAnimationNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 393 · function

```
void FAnimBlueprintCompilerContext::GatherFoldRecordsForAnimationNode(const UScriptStruct * InNodeType,FStructProperty * InNodeProperty,UAnimGraphNode_Base * InVisualAnimNode)
```

AST · строки 393–502

```
395 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_GatherFoldRecords)
397 Объявляет — static const FName NAME_FoldProperty("FoldProperty");
400 Цикл — for(TFieldIterator<FProperty> It(InNodeType); It; ++It)
402   Объявляет — FProperty* SubProperty = *It;
404   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SubProperty))
406     Объявляет — bool bAllPinsExposed = true;
407     Объявляет — bool bAllPinsDisconnected = true;
408     Объявляет — const bool bAlwaysDynamic = InVisualAnimNode->AlwaysDynamicProperties.Contains(SubProperty->GetFName());
411     Если (SubProperty->HasAnyPropertyFlags(CPF_Edit|CPF_BlueprintVisible))
413       Объявляет — FStructProperty* AnimGraphNodeProperty = InVisualAnimNode->GetFNodeProperty();
416       Вызывает check(AnimGraphNodeProperty->GetOwner<UClass>() && InVisualAnimNode->GetClass()->IsChildOf(AnimGraphNodeProperty->GetOwner<UClass>()))
417       Объявляет — const void* Node = AnimGraphNodeProperty->ContainerPtrToValuePtr<void>(InVisualAnimNode);
420       Вызывает check(SubProperty->GetOwner<UStruct>() && AnimGraphNodeProperty->Struct->IsChildOf(SubProperty->GetOwner<UStruct>()))
421       Объявляет — const void* TargetPtr = SubProperty->ContainerPtrToValuePtr<void>(Node);
424       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, TargetPtr);
426       Цикл — for(int32 ArrayIndex = 0; ArrayIndex < ArrayHelper.Num(); ++ArrayIndex)
428         Объявляет — const FString ArrayElementPinName = SubProperty->GetName() + FString::Printf(TEXT("_%d"), ArrayIndex);
429         Объявляет — UEdGraphPin* Pin = InVisualAnimNode->FindPin(ArrayElementPinName);
430         Объявляет — const bool bExposedOnPin = Pin != nullptr;
431         Объявляет — const bool bPinConnected = InVisualAnimNode->IsPinExposedAndLinked(ArrayElementPinName, EGPD_Input);
432         Объявляет — const bool bPinBound = InVisualAnimNode->IsPinExposedAndBound(ArrayElementPinName, EGPD_Input);
434         Если (bExposedOnPin)
436           Если (!(bPinConnected || bPinBound))
438             Вызывает check(Pin)
440             Если (!FBlueprintEditorUtils::PropertyValueFromString_Direct(ArrayProperty->Inner, Pin->GetDefaultAsString(), ArrayHelper.GetRawPtr(ArrayIndex)))
442               Вызывает MessageLog.Warning(TEXT("Unable to push default value for array pin @@ on @@"), Pin, InVisualAnimNode)
445           Иначе
447             Записывает в bAllPinsDisconnected значение false
450         Иначе
452           Записывает в bAllPinsExposed значение false
457     Если (SubProperty->HasMetaData(NAME_FoldProperty))
460       Вызывает AddFoldedPropertyRecord(InVisualAnimNode, InNodeProperty, SubProperty, bAllPinsExposed, !bAllPinsDisconnected, bAlwaysDynamic)
463   Иначе
465     Объявляет — UEdGraphPin* Pin = InVisualAnimNode->FindPin(SubProperty->GetName());
466     Объявляет — const bool bExposedOnPin = Pin != nullptr;
467     Объявляет — const bool bPinConnected = InVisualAnimNode->IsPinExposedAndLinked(SubProperty->GetName(), EGPD_Input);
468     Объявляет — const bool bPinBound = InVisualAnimNode->IsPinExposedAndBound(SubProperty->GetName(), EGPD_Input);
469     Объявляет — const bool bAlwaysDynamic = InVisualAnimNode->AlwaysDynamicProperties.Contains(SubProperty->GetFName());
472     Если (SubProperty->HasAnyPropertyFlags(CPF_Edit|CPF_BlueprintVisible))
474       Если (bExposedOnPin && !(bPinConnected || bPinBound))
476         Вызывает check(Pin)
478         Объявляет — FStructProperty* AnimGraphNodeProperty = InVisualAnimNode->GetFNodeProperty();
481         Вызывает check(AnimGraphNodeProperty->GetOwner<UClass>() && InVisualAnimNode->GetClass()->IsChildOf(AnimGraphNodeProperty->GetOwner<UClass>()))
482         Объявляет — const void* Node = AnimGraphNodeProperty->ContainerPtrToValuePtr<void>(InVisualAnimNode);
485         Вызывает check(SubProperty->GetOwner<UStruct>() && AnimGraphNodeProperty->Struct->IsChildOf(SubProperty->GetOwner<UStruct>()))
486         Объявляет — const void* TargetPtr = SubProperty->ContainerPtrToValuePtr<void>(Node);
488         Если (!FBlueprintEditorUtils::PropertyValueFromString_Direct(SubProperty, Pin->GetDefaultAsString(), (uint8*)TargetPtr))
490           Вызывает MessageLog.Warning(TEXT("Unable to push default value for pin @@ on @@"), Pin, InVisualAnimNode)
495     Если (SubProperty->HasMetaData(NAME_FoldProperty))
498       Вызывает AddFoldedPropertyRecord(InVisualAnimNode, InNodeProperty, SubProperty, bExposedOnPin, bPinConnected || bPinBound, bAlwaysDynamic)
```

<a id="sym-996933"></a>

## FAnimBlueprintCompilerContext::GetAllocationIndexOfNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 504 · function

```
int32 FAnimBlueprintCompilerContext::GetAllocationIndexOfNode(UAnimGraphNode_Base * VisualAnimNode)
```

AST · строки 504–509

```
506 Вызывает ProcessAnimationNode(VisualAnimNode)
507 Объявляет — int32* pResult = AllocatedAnimNodeIndices.Find(VisualAnimNode);
508 Возвращает (pResult != NULL) ? *pResult : INDEX_NONE
```

<a id="sym-996934"></a>

## FAnimBlueprintCompilerContext::ShouldForceKeepNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 511 · function

```
bool FAnimBlueprintCompilerContext::ShouldForceKeepNode(const UEdGraphNode * Node) const
```

AST · строки 511–516

```
515 Возвращает Node->IsA<UAnimGraphNode_Base>()
```

<a id="sym-996935"></a>

## FAnimBlueprintCompilerContext::PostExpansionStep

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 518 · function

```
void FAnimBlueprintCompilerContext::PostExpansionStep(const UEdGraph * Graph)
```

AST · строки 518–526

```
520 Объявляет — FAnimBlueprintGeneratedClassCompiledData CompiledData(GetNewAnimBlueprintClass());
521 Объявляет — FAnimBlueprintPostExpansionStepContext CompilerContext(this);
522 Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [Graph, &CompiledData, &CompilerContext](UAnimBlueprintExtension* InExtension) { InExtension->PostExpansionStep(Graph, CompilerContext, CompiledData); })
```

<a id="sym-996936"></a>

## FAnimBlueprintCompilerContext::PostExpansionStep::__anona77d0f110602

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 523 · function

```
FAnimBlueprintCompilerContext::PostExpansionStep::__anona77d0f110602(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — [Graph, &CompiledData, &CompilerContext]
524 Вызывает InExtension->PostExpansionStep(Graph, CompilerContext, CompiledData)
```

<a id="sym-996937"></a>

## FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 528 · function

```
void FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes(const TArray<UAnimGraphNode_Base * > & RootSet,TArray<UAnimGraphNode_Base * > & GraphNodes)
```

AST · строки 528–586

```
530 Операция — struct FNodeVisitorDownPoseWires { TSet<UEdGraphNode*> VisitedNodes; const UAnimationGraphSchema* Schema; FNodeVisitorDownPoseWires() { Schema = GetDefault<UAnimationGraphSchema>(); } void TraverseNodes(UEdGraphNode* Node) { VisitedNodes.Add(Node); // Follow every exec output pin for (int32 i = 0; i < Node->Pins.Num(); ++i) { UEdGraphPin* MyPin = Node->Pins[i]; if ((MyPin->Direction == EGPD_Input) && (Schema->IsPosePin(MyPin->PinType))) { for (int32 j = 0; j < MyPin->LinkedTo.Num(); ++j) { UEdGraphPin* OtherPin = MyPin->LinkedTo[j]; UEdGraphNode* OtherNode = OtherPin->GetOwningNode(); if (!VisitedNodes.Contains(OtherNode)) { TraverseNodes(OtherNode); } } } } } }
566 Объявляет — FNodeVisitorDownPoseWires Visitor;
568 Цикл — for (auto RootIt = RootSet.CreateConstIterator(); RootIt; ++RootIt)
570   Объявляет — UAnimGraphNode_Base* RootNode = *RootIt;
571   Вызывает Visitor.TraverseNodes(RootNode)
574 Цикл — for (int32 NodeIndex = 0; NodeIndex < GraphNodes.Num(); ++NodeIndex)
576   Объявляет — UAnimGraphNode_Base* Node = GraphNodes[NodeIndex];
579   Если (!Visitor.VisitedNodes.Contains(Node) && !IsNodePure(Node) && !Node->IsA<UAnimGraphNode_LinkedInputPose>())
581     Вызывает Node->BreakAllNodeLinks()
582     Вызывает GraphNodes.RemoveAtSwap(NodeIndex)
583     Операция — --NodeIndex
```

<a id="sym-996938"></a>

## FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes::FNodeVisitorDownPoseWires::FNodeVisitorDownPoseWires

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 535 · function

```
FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes::FNodeVisitorDownPoseWires::FNodeVisitorDownPoseWires()
```

AST · строки 535–538

```
537 Записывает в Schema значение GetDefault<UAnimationGraphSchema>()
```

<a id="sym-996939"></a>

## FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes::FNodeVisitorDownPoseWires::TraverseNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 540 · function

```
void FAnimBlueprintCompilerContext::PruneIsolatedAnimationNodes::FNodeVisitorDownPoseWires::TraverseNodes(UEdGraphNode * Node)
```

AST · строки 540–562

```
542 Вызывает VisitedNodes.Add(Node)
545 Цикл — for (int32 i = 0; i < Node->Pins.Num(); ++i)
547   Объявляет — UEdGraphPin* MyPin = Node->Pins[i];
549   Если ((MyPin->Direction == EGPD_Input) && (Schema->IsPosePin(MyPin->PinType)))
551     Цикл — for (int32 j = 0; j < MyPin->LinkedTo.Num(); ++j)
553       Объявляет — UEdGraphPin* OtherPin = MyPin->LinkedTo[j];
554       Объявляет — UEdGraphNode* OtherNode = OtherPin->GetOwningNode();
555       Если (!VisitedNodes.Contains(OtherNode))
557         Вызывает TraverseNodes(OtherNode)
```

<a id="sym-996940"></a>

## FAnimBlueprintCompilerContext::ProcessAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 588 · function

```
void FAnimBlueprintCompilerContext::ProcessAnimationNodes(TArray<UAnimGraphNode_Base * > & AnimNodeList)
```

AST · строки 588–597

```
590 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_ProcessAnimationNodes)
593 Перебор — for (UAnimGraphNode_Base* AnimNode : AnimNodeList)
595   Вызывает ProcessAnimationNode(AnimNode)
```

<a id="sym-996941"></a>

## FAnimBlueprintCompilerContext::GetLinkedAnimNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 599 · function

```
void FAnimBlueprintCompilerContext::GetLinkedAnimNodes(UAnimGraphNode_Base * InGraphNode,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

AST · строки 599–615

```
601 Перебор — for(UEdGraphPin* Pin : InGraphNode->Pins)
603   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input && Pin->PinType.PinCategory == TEXT("struct"))
606     Если (UScriptStruct* Struct = Cast<UScriptStruct>(Pin->PinType.PinSubCategoryObject.Get()))
608       Если (Struct->IsChildOf(FPoseLinkBase::StaticStruct()))
610         Вызывает GetLinkedAnimNodes_TraversePin(Pin, LinkedAnimNodes)
```

<a id="sym-996942"></a>

## FAnimBlueprintCompilerContext::GetLinkedAnimNodes_TraversePin

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 617 · function

```
void FAnimBlueprintCompilerContext::GetLinkedAnimNodes_TraversePin(UEdGraphPin * InPin,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

AST · строки 617–642

```
619 Если (!InPin)
621   Завершает вызов без значения
624 Перебор — for(UEdGraphPin* LinkedPin : InPin->LinkedTo)
626   Если (!LinkedPin)
628     Переходит к следующей итерации — continue;
631   Объявляет — UEdGraphNode* OwningNode = LinkedPin->GetOwningNode();
633   Если (UK2Node_Knot* InnerKnot = Cast<UK2Node_Knot>(OwningNode))
635     Вызывает GetLinkedAnimNodes_TraversePin(InnerKnot->GetInputPin(), LinkedAnimNodes)
637   Иначе
637     Если (UAnimGraphNode_Base* AnimNode = Cast<UAnimGraphNode_Base>(OwningNode))
639       Вызывает GetLinkedAnimNodes_ProcessAnimNode(AnimNode, LinkedAnimNodes)
```

<a id="sym-996943"></a>

## FAnimBlueprintCompilerContext::GetLinkedAnimNodes_ProcessAnimNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 644 · function

```
void FAnimBlueprintCompilerContext::GetLinkedAnimNodes_ProcessAnimNode(UAnimGraphNode_Base * AnimNode,TArray<UAnimGraphNode_Base * > & LinkedAnimNodes) const
```

AST · строки 644–664

```
646 Если (!AllocatedAnimNodes.Contains(AnimNode))
648   Объявляет — UAnimGraphNode_Base* TrueSourceNode = MessageLog.FindSourceObjectTypeChecked<UAnimGraphNode_Base>(AnimNode);
650   Если (UAnimGraphNode_Base*const* AllocatedNode = SourceNodeToProcessedNodeMap.Find(TrueSourceNode))
652     Вызывает LinkedAnimNodes.Add(*AllocatedNode)
654   Иначе
656     Объявляет — FString ErrorString = FText::Format(LOCTEXT("MissingLinkFmt", "Missing allocated node for {0} while searching for node links - likely due to the node having outstanding errors."), FText::FromString(AnimNode->GetName())).ToString();
657     Вызывает MessageLog.Error(*ErrorString)
660 Иначе
662   Вызывает LinkedAnimNodes.Add(AnimNode)
```

<a id="sym-996944"></a>

## FAnimBlueprintCompilerContext::ProcessAllAnimationNodes

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 666 · function

```
void FAnimBlueprintCompilerContext::ProcessAllAnimationNodes()
```

AST · строки 666–745

```
668 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_ProcessAllAnimationNodes)
671 Если ((AnimBlueprint->TargetSkeleton == nullptr) && !AnimBlueprint->bIsNewlyCreated && !AnimBlueprint->bIsTemplate)
673   Вызывает MessageLog.Error(*LOCTEXT("NoSkeleton", "@@ - The skeleton asset for this animation Blueprint is missing, so it cannot be compiled!").ToString(), AnimBlueprint)
674   Завершает вызов без значения
678 Объявляет — TArray<UAnimGraphNode_Base*> RootAnimNodeList;
679 Вызывает ConsolidatedEventGraph->GetNodesOfClass<UAnimGraphNode_Base>(RootAnimNodeList)
683 Объявляет — TArray<UAnimGraphNode_Base*> AllSubGraphsAnimNodeList;
684 Вызывает ForAllSubGraphs(ConsolidatedEventGraph, [&AllSubGraphsAnimNodeList](UEdGraph* InGraph) { InGraph->GetNodesOfClass<UAnimGraphNode_Base>(AllSubGraphsAnimNodeList); })
690 Объявляет — TArray<UAnimGraphNode_Base*> RootSet;
692 Записывает в AllocateNodeIndexCounter значение 0
694 Перебор — for (UAnimGraphNode_Base* SourceNode : RootAnimNodeList)
696   Объявляет — UAnimGraphNode_Base* TrueNode = MessageLog.FindSourceObjectTypeChecked<UAnimGraphNode_Base>(SourceNode);
697   Записывает в TrueNode->BlueprintUsage значение EBlueprintUsage::NoProperties
699   Если (SourceNode->IsNodeRootSet())
701     Вызывает RootSet.Add(SourceNode)
705 Если (RootAnimNodeList.Num() > 0)
708   Вызывает PruneIsolatedAnimationNodes(RootSet, RootAnimNodeList)
712   Объявляет — TGuardValue<bool> SilentModeGuard(MessageLog.bSilentMode, true);
713   Объявляет — TGuardValue<bool> AnnotateMentionedNodesGuard(MessageLog.bAnnotateMentionedNodes, false);
715   Вызывает ValidateGraphIsWellFormed(ConsolidatedEventGraph)
717   Вызывает MessageLog.Messages.Empty()
720   Объявляет — FAnimBlueprintGeneratedClassCompiledData CompiledData(GetNewAnimBlueprintClass());
721   Объявляет — FAnimBlueprintCompilationContext CompilerContext(this);
722   Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [&AllSubGraphsAnimNodeList, &CompiledData, &CompilerContext](UAnimBlueprintExtension* InExtension) { InExtension->PreProcessAnimationNodes(AllSubGraphsAnimNodeList, CompilerContext, CompiledData); })
728   Вызывает ProcessAnimationNodes(RootAnimNodeList)
731   Вызывает ProcessExtensions()
734   Вызывает ProcessFoldedPropertyRecords()
736   Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [&AllSubGraphsAnimNodeList, &CompiledData, &CompilerContext](UAnimBlueprintExtension* InExtension) { InExtension->PostProcessAnimationNodes(AllSubGraphsAnimNodeList, CompilerContext, CompiledData); })
741 Иначе
743   Вызывает MessageLog.Error(*LOCTEXT("ExpectedAFunctionEntry_Error", "Expected at least one animation node, but did not find any").ToString())
```

<a id="sym-996945"></a>

## FAnimBlueprintCompilerContext::ProcessAllAnimationNodes::__anona77d0f110702

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 685 · function

```
FAnimBlueprintCompilerContext::ProcessAllAnimationNodes::__anona77d0f110702(UEdGraph* InGraph)
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [&AllSubGraphsAnimNodeList]
686 Вызывает InGraph->GetNodesOfClass<UAnimGraphNode_Base>(AllSubGraphsAnimNodeList)
```

<a id="sym-996946"></a>

## FAnimBlueprintCompilerContext::ProcessAllAnimationNodes::__anona77d0f110802

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 723 · function

```
FAnimBlueprintCompilerContext::ProcessAllAnimationNodes::__anona77d0f110802(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 723–725

```
722 Захват лямбды — [&AllSubGraphsAnimNodeList, &CompiledData, &CompilerContext]
724 Вызывает InExtension->PreProcessAnimationNodes(AllSubGraphsAnimNodeList, CompilerContext, CompiledData)
```

<a id="sym-996947"></a>

## FAnimBlueprintCompilerContext::ProcessAllAnimationNodes::__anona77d0f110902

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 737 · function

```
FAnimBlueprintCompilerContext::ProcessAllAnimationNodes::__anona77d0f110902(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 737–739

```
736 Захват лямбды — [&AllSubGraphsAnimNodeList, &CompiledData, &CompilerContext]
738 Вызывает InExtension->PostProcessAnimationNodes(AllSubGraphsAnimNodeList, CompilerContext, CompiledData)
```

<a id="sym-996948"></a>

## FAnimBlueprintCompilerContext::CopyTermDefaultsToDefaultObject

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 747 · function

```
void FAnimBlueprintCompilerContext::CopyTermDefaultsToDefaultObject(UObject * DefaultObject)
```

AST · строки 747–1165

```
749 Вызывает Super::CopyTermDefaultsToDefaultObject(DefaultObject)
751 Объявляет — UAnimInstance* DefaultAnimInstance = Cast<UAnimInstance>(DefaultObject);
752 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
754 Если (bIsDerivedAnimBlueprint && DefaultAnimInstance)
757   Если (NewAnimBlueprintClass->GetSparseClassDataStruct() == nullptr)
759     Вызывает RecreateSparseClassData()
761   Иначе
764     Вызывает NewAnimBlueprintClass->BuildConstantProperties()
766   Вызывает CopyAnimNodeDataFromRoot()
770   Объявляет — UAnimBlueprintGeneratedClass* RootAnimClass = NewAnimBlueprintClass;
771   Цикл с условием — while (UAnimBlueprintGeneratedClass* NextClass = Cast<UAnimBlueprintGeneratedClass>(RootAnimClass->GetSuperClass()))
773     Записывает в RootAnimClass значение NextClass
776   Объявляет — UObject* RootDefaultObject = RootAnimClass->GetDefaultObject();
778   Цикл — for (TFieldIterator<FProperty> It(RootAnimClass); It; ++It)
780     Объявляет — FProperty* RootProp = *It;
782     Если (FStructProperty* RootStructProp = CastField<FStructProperty>(RootProp))
784       Если (RootStructProp->Struct->IsChildOf(FAnimNode_Base::StaticStruct()))
786         Объявляет — FStructProperty* ChildStructProp = FindFProperty<FStructProperty>(NewAnimBlueprintClass, *RootStructProp->GetName());
787         Вызывает check(ChildStructProp)
788         Объявляет — uint8* SourcePtr = RootStructProp->ContainerPtrToValuePtr<uint8>(RootDefaultObject);
789         Объявляет — uint8* DestPtr = ChildStructProp->ContainerPtrToValuePtr<uint8>(DefaultAnimInstance);
790         Вызывает check(SourcePtr && DestPtr)
791         Вызывает RootStructProp->CopyCompleteValue(DestPtr, SourcePtr)
797   Если (NewAnimBlueprintClass->GetConstantNodeData() && RootAnimClass->GetConstantNodeData())
799     Вызывает checkf(NewAnimBlueprintClass->GetSparseClassDataStruct()->IsChildOf(RootAnimClass->GetSparseClassDataStruct()), TEXT("SparseClassDataStruct for AnimBPClass '%s' (Struct:%s) is not a child of SparseClassDataStruct for AnimBPClass '%s' (Struct:%s)"), *GetPathNameSafe(NewAnimBlueprintClass), *GetFullNameSafe(NewAnimBlueprintClass->GetSparseClassDataStruct()), *GetPathNameSafe(RootAnimClass), *GetFullNameSafe(RootAnimClass->GetSparseClassDataStruct()))
801     Цикл — for (TFieldIterator<FProperty> PropertyIt(RootAnimClass->GetSparseClassDataStruct()); PropertyIt; ++PropertyIt)
803       Объявляет — FProperty* RootProperty = *PropertyIt;
804       Объявляет — FProperty* ChildProperty = FindFProperty<FProperty>(NewAnimBlueprintClass->GetSparseClassDataStruct(), *RootProperty->GetName());
805       Вызывает check(ChildProperty)
807       Объявляет — const uint8* SourcePtr = RootProperty->ContainerPtrToValuePtr<uint8>(RootAnimClass->GetConstantNodeData());
808       Объявляет — uint8* DestPtr = const_cast<uint8*>(ChildProperty->ContainerPtrToValuePtr<uint8>(NewAnimBlueprintClass->GetConstantNodeData()));
809       Вызывает check(SourcePtr && DestPtr)
810       Вызывает RootProperty->CopyCompleteValue(DestPtr, SourcePtr)
815   Если (NewAnimBlueprintClass->GetMutableNodeData(DefaultObject) && RootAnimClass->GetMutableNodeData(RootDefaultObject))
818     Вызывает check(RootAnimClass->MutableNodeDataProperty)
819     Вызывает check(RootAnimClass->MutableNodeDataProperty->Struct)
820     Вызывает check(NewAnimBlueprintClass->MutableNodeDataProperty)
821     Вызывает check(NewAnimBlueprintClass->MutableNodeDataProperty->Struct)
823     Цикл — for (TFieldIterator<FProperty> PropertyIt(RootAnimClass->MutableNodeDataProperty->Struct); PropertyIt; ++PropertyIt)
825       Объявляет — FProperty* RootProperty = *PropertyIt;
826       Объявляет — FProperty* ChildProperty = FindFProperty<FProperty>(NewAnimBlueprintClass->MutableNodeDataProperty->Struct, *RootProperty->GetName());
827       Вызывает check(ChildProperty != nullptr)
829       Объявляет — const uint8* SourcePtr = RootProperty->ContainerPtrToValuePtr<uint8>(RootAnimClass->GetMutableNodeData(RootDefaultObject));
830       Объявляет — uint8* DestPtr = ChildProperty->ContainerPtrToValuePtr<uint8>(NewAnimBlueprintClass->GetMutableNodeData(DefaultObject));
831       Вызывает check(SourcePtr != nullptr && DestPtr != nullptr)
832       Вызывает RootProperty->CopyCompleteValue(DestPtr, SourcePtr)
837   Вызывает NewAnimBlueprintClass->InitializeAnimNodeData(DefaultObject, true)
841 Если (DefaultAnimInstance)
843   Вызывает DefaultAnimInstance->ApplyAnimOverridesToCDO(MessageLog)
846 Если (bIsDerivedAnimBlueprint && DefaultAnimInstance)
849   Объявляет — TArray<FAnimParentNodeAssetOverride*> AssetOverrides;
850   Вызывает AnimBlueprint->GetAssetOverrides(AssetOverrides)
851   Перебор — for (FAnimParentNodeAssetOverride* Override : AssetOverrides)
853     Если (Override->NewAsset)
855       Объявляет — int32 NodeIndex = NewAnimBlueprintClass->GetNodeIndexFromGuid(Override->ParentNodeGuid, EPropertySearchMode::Hierarchy);
856       Если (NodeIndex != INDEX_NONE)
858         Объявляет — const UAnimGraphNode_Base* GraphNode = Cast<UAnimGraphNode_Base>(NewAnimBlueprintClass->GetVisualNodeFromNodePropertyIndex(NodeIndex, EPropertySearchMode::Hierarchy));
859         Объявляет — FAnimNode_Base* BaseNode = NewAnimBlueprintClass->GetPropertyInstance<FAnimNode_Base>(DefaultAnimInstance, Override->ParentNodeGuid, EPropertySearchMode::Hierarchy);
860         Если (GraphNode && BaseNode)
862           Объявляет — FAnimBlueprintNodeOverrideAssetsContext Context(BaseNode, GraphNode->GetFNodeType());
863           Вызывает Context.AddAsset(Override->NewAsset)
864           Вызывает GraphNode->OverrideAssets(Context)
870   Завершает вызов без значения
873 Если (DefaultAnimInstance)
875   Объявляет — int32 LinkIndexCount = 0;
876   Объявляет — TMap<UAnimGraphNode_Base*, int32> LinkIndexMap;
877   Объявляет — TMap<UAnimGraphNode_Base*, uint8*> NodeBaseAddresses;
879   Объявляет — FAnimBlueprintGeneratedClassCompiledData CompiledData(NewAnimBlueprintClass);
880   Объявляет — FAnimBlueprintCopyTermDefaultsContext CompilerContext(this);
883   Цикл — for (TFieldIterator<FProperty> It(DefaultAnimInstance->GetClass(), EFieldIteratorFlags::ExcludeSuper); It; ++It)
885     Объявляет — FProperty* TargetProperty = *It;
887     Если (UAnimGraphNode_Base* VisualAnimNode = AllocatedNodePropertiesToNodes.FindRef(TargetProperty))
889       Объявляет — const FStructProperty* SourceNodeProperty = VisualAnimNode->GetFNodeProperty();
890       Вызывает check(SourceNodeProperty != NULL)
891       Вызывает check(CastFieldChecked<FStructProperty>(TargetProperty)->Struct == SourceNodeProperty->Struct)
893       Объявляет — uint8* DestinationPtr = TargetProperty->ContainerPtrToValuePtr<uint8>(DefaultAnimInstance);
894       Объявляет — const uint8* SourcePtr = SourceNodeProperty->ContainerPtrToValuePtr<uint8>(VisualAnimNode);
896       Объявляет — FAnimBlueprintNodeCopyTermDefaultsContext NodeContext(DefaultObject, TargetProperty, DestinationPtr, SourcePtr, LinkIndexCount);
897       Объявляет — UAnimGraphNode_Base* OriginalAnimNode = Cast<UAnimGraphNode_Base>(MessageLog.FindSourceObject(VisualAnimNode));
898       Вызывает OriginalAnimNode->CopyTermDefaultsToDefaultObject(CompilerContext, NodeContext, CompiledData)
900       Вызывает LinkIndexMap.Add(VisualAnimNode, LinkIndexCount)
901       Вызывает NodeBaseAddresses.Add(VisualAnimNode, DestinationPtr)
902       Операция — ++LinkIndexCount
907   Объявляет — auto PatchDataArea = [](void* InData, UScriptStruct* InStruct, const TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>& InRecords) { for(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record : InRecords) { if(Record->GeneratedProperty != nullptr) { FStructProperty* AnimGraphNodeProperty = Record->AnimGraphNode->GetFNodeProperty(); // Check the anim node property is contained in the anim graph node check(AnimGraphNodeProperty->GetOwner<UClass>() && Record->AnimGraphNode->GetClass()->IsChildOf(AnimGraphNodeProperty->GetOwner<UClass>())); const void* Node = AnimGraphNodeProperty->ContainerPtrToValuePtr<void>(Record->AnimGraphNode); // Check the anim node's property is contained in the anim node check(Record->Property->GetOwner<UStruct>() && AnimGraphNodeProperty->Struct->IsChildOf(Record->Property->GetOwner<UStruct>())); const void* SourcePtr = Record->Property->ContainerPtrToValuePtr<void>(Node); // Check the generated property is a member of the constants struct check(Record->GeneratedProperty->GetOwner<UStruct>() && InStruct->IsChildOf(Record->GeneratedProperty->GetOwner<UStruct>())); void* TargetPtr = Record->GeneratedProperty->ContainerPtrToValuePtr<void>(InData); // Extract underlying property for enums FProperty* PropertyToCopyWith = Record->GeneratedProperty; if(const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Record->GeneratedProperty)) { PropertyToCopyWith = EnumProperty->GetUnderlyingProperty(); } PropertyToCopyWith->CopyCompleteValue(TargetPtr, SourcePtr); } } };
939   Если (void* Constants = NewAnimBlueprintClass->GetOrCreateSparseClassData())
941     Объявляет — UScriptStruct* ConstantsStruct = NewAnimBlueprintClass->GetSparseClassDataStruct();
942     Вызывает check(ConstantsStruct == NewAnimBlueprintConstants)
945     Цикл — for (TFieldIterator<FStructProperty> It(ConstantsStruct, EFieldIteratorFlags::ExcludeSuper); It; ++It)
947       Объявляет — FStructProperty* TargetProperty = *It;
949       Если (UAnimBlueprintExtension* Extension = ClassPropertyToExtensionMap.FindRef(TargetProperty))
951         Если (const FStructProperty* SourceExtensionProperty = Extension->GetClassDataProperty())
953           Вызывает check(SourceExtensionProperty != NULL)
954           Вызывает check(TargetProperty->Struct == SourceExtensionProperty->Struct)
956           Объявляет — uint8* DestinationPtr = TargetProperty->ContainerPtrToValuePtr<uint8>(Constants);
957           Объявляет — const uint8* SourcePtr = SourceExtensionProperty->ContainerPtrToValuePtr<uint8>(Extension);
959           Объявляет — FAnimBlueprintExtensionCopyTermDefaultsContext NodeContext(DefaultObject, TargetProperty, DestinationPtr, SourcePtr, LinkIndexCount);
960           Вызывает Extension->CopyTermDefaultsToSparseClassData(CompilerContext, NodeContext)
966     Вызывает PatchDataArea(Constants, ConstantsStruct, ConstantPropertyRecords)
969   Если (NewMutablesProperty)
971     Вызывает check(NewMutablesProperty->GetOwner<UClass>() && DefaultObject->GetClass()->IsChildOf(NewMutablesProperty->GetOwner<UClass>()))
972     Объявляет — void* Mutables = NewMutablesProperty->ContainerPtrToValuePtr<void>(DefaultObject);
973     Объявляет — UScriptStruct* MutablesStruct = NewMutablesProperty->Struct;
974     Вызывает check(MutablesStruct == NewAnimBlueprintMutables)
977     Вызывает PatchDataArea(Mutables, MutablesStruct, MutablePropertyRecords)
981   Цикл — for (TFieldIterator<FStructProperty> It(DefaultAnimInstance->GetClass(), EFieldIteratorFlags::ExcludeSuper); It; ++It)
983     Объявляет — FStructProperty* TargetProperty = *It;
985     Если (UAnimBlueprintExtension* Extension = InstancePropertyToExtensionMap.FindRef(TargetProperty))
987       Объявляет — uint8* DestinationPtr = TargetProperty->ContainerPtrToValuePtr<uint8>(DefaultAnimInstance);
988       Объявляет — const uint8* SourcePtr = nullptr;
989       Объявляет — const FStructProperty* SourceExtensionProperty = Extension->GetInstanceDataProperty();
991       Если (SourceExtensionProperty)
993         Вызывает check(TargetProperty->Struct == SourceExtensionProperty->Struct)
994         Записывает в SourcePtr значение SourceExtensionProperty->ContainerPtrToValuePtr<uint8>(Extension)
997       Объявляет — FAnimBlueprintExtensionCopyTermDefaultsContext ExtensionContext(DefaultObject, TargetProperty, DestinationPtr, SourcePtr, LinkIndexCount);
998       Вызывает Extension->CopyTermDefaultsToDefaultObject(DefaultAnimInstance, CompilerContext, ExtensionContext)
1003   Цикл — for (auto PoseLinkIt = ValidPoseLinkList.CreateIterator(); PoseLinkIt; ++PoseLinkIt)
1005     Объявляет — FPoseLinkMappingRecord& Record = *PoseLinkIt;
1007     Объявляет — UAnimGraphNode_Base* LinkingNode = Record.GetLinkingNode();
1008     Объявляет — UAnimGraphNode_Base* LinkedNode = Record.GetLinkedNode();
1013     Если (LinkIndexMap.Contains(LinkingNode) && LinkIndexMap.Contains(LinkedNode))
1015       Объявляет — const int32 SourceNodeIndex = LinkIndexMap.FindChecked(LinkingNode);
1016       Объявляет — const int32 LinkedNodeIndex = LinkIndexMap.FindChecked(LinkedNode);
1017       Объявляет — uint8* DestinationPtr = NodeBaseAddresses.FindChecked(LinkingNode);
1019       Вызывает Record.PatchLinkIndex(DestinationPtr, LinkedNodeIndex, SourceNodeIndex)
1023   Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintGeneratedClass = CastChecked<UAnimBlueprintGeneratedClass>(NewClass);
1026   Записывает в DefaultAnimInstance->bUseMultiThreadedAnimationUpdate значение AnimBlueprint->bUseMultiThreadedAnimationUpdate
1029   Если (GetDefault<UEngine>()->bAllowMultiThreadedAnimationUpdate && DefaultAnimInstance->bUseMultiThreadedAnimationUpdate)
1032     Если (UAnimBlueprintGeneratedClass* ParentClass = Cast<UAnimBlueprintGeneratedClass>(AnimBlueprintGeneratedClass->GetSuperClass()))
1034       Объявляет — UAnimBlueprint* ParentAnimBlueprint = Cast<UAnimBlueprint>(ParentClass->ClassGeneratedBy);
1035       Если (ParentAnimBlueprint && !ParentAnimBlueprint->bUseMultiThreadedAnimationUpdate)
1037         Записывает в DefaultAnimInstance->bUseMultiThreadedAnimationUpdate значение false
1040       Объявляет — UAnimInstance* ParentDefaultObject = Cast<UAnimInstance>(ParentClass->GetDefaultObject(false));
1041       Если (ParentDefaultObject && !ParentDefaultObject->bUseMultiThreadedAnimationUpdate)
1043         Записывает в DefaultAnimInstance->bUseMultiThreadedAnimationUpdate значение false
1048     Перебор — for (FStructProperty* Property : TFieldRange<FStructProperty>(AnimBlueprintGeneratedClass, EFieldIteratorFlags::IncludeSuper))
1050       Если (Property->Struct->IsChildOf(FAnimNode_Base::StaticStruct()))
1052         Объявляет — FAnimNode_Base* AnimNode = Property->ContainerPtrToValuePtr<FAnimNode_Base>(DefaultAnimInstance);
1053         Если (!AnimNode->CanUpdateInWorkerThread())
1055           Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("HasIncompatibleNode", "Found incompatible node \"{0}\" in blend graph. Disable threaded update or use member variable access."), FText::FromName(Property->Struct->GetFName())).ToString()) ->AddToken(FDocumentationToken::Create(TEXT("Engine/Animation/AnimBlueprints/AnimGraph")))
1056           Операция — ;
1058           Записывает в DefaultAnimInstance->bUseMultiThreadedAnimationUpdate значение false
1063     Если (FunctionList.Num() > 0)
1066       Объявляет — FKismetFunctionContext* UbergraphFunctionContext = nullptr;
1067       Перебор — for (FKismetFunctionContext& FunctionContext : FunctionList)
1069         Если (FunctionList[0].Function->GetName().StartsWith(TEXT("ExecuteUbergraph")))
1071           Записывает в UbergraphFunctionContext значение &FunctionContext
1072           Выходит из ближайшего цикла или switch — break;
1076       Если (UbergraphFunctionContext)
1079         Перебор — for (const TPair<UEdGraphNode*, TArray<FBlueprintCompiledStatement*>>& StatementPair : UbergraphFunctionContext->StatementsPerNode)
1081           Если (UK2Node_StructMemberSet* StructMemberSetNode = Cast<UK2Node_StructMemberSet>(StatementPair.Key))
1083             Объявляет — UK2Node* SourceNode = CastChecked<UK2Node>(MessageLog.FindSourceObject(StructMemberSetNode));
1085             Если (SourceNode && (StructMemberSetNode->StructType->IsChildOf(FAnimNode_Base::StaticStruct()) || StructMemberSetNode->StructType->IsChildOf(FAnimBlueprintMutableData::StaticStruct())))
1087               Объявляет — UEdGraph* SourceGraph = SourceNode->GetGraph();
1089               Объявляет — const bool bEmitErrors = false;
1090               Объявляет — bool bIsThreadSafe = true;
1092               Объявляет — static const FBoolConfigValueHelper UseLegacyAnimBlueprintThreadSafetyChecks(TEXT("Kismet"), TEXT("bUseLegacyAnimBlueprintThreadSafetyChecks"), GEngineIni);
1093               Если (UseLegacyAnimBlueprintThreadSafetyChecks)
1095                 Перебор — for (FBlueprintCompiledStatement* Statement : StatementPair.Value)
1097                   Если (Statement->Type == KCST_CallFunction && Statement->FunctionToCall)
1100                     Объявляет — const bool bPureFunctionCall = Statement->FunctionToCall->HasAnyFunctionFlags(FUNC_BlueprintPure);
1103                     Объявляет — UClass* FunctionClass = CastChecked<UClass>(Statement->FunctionToCall->GetOuter());
1104                     Объявляет — const bool bFunctionLibraryCall = FunctionClass->IsChildOf<UBlueprintFunctionLibrary>();
1105                     Объявляет — const bool bAnimInstanceCall = FunctionClass->IsChildOf<UAnimInstance>();
1110                     Объявляет — const bool bClassThreadSafe = FunctionClass->HasMetaData(TEXT("BlueprintThreadSafe"));
1111                     Объявляет — const bool bClassNotThreadSafe = FunctionClass->HasMetaData(TEXT("NotBlueprintThreadSafe")) || !FunctionClass->HasMetaData(TEXT("BlueprintThreadSafe"));
1112                     Объявляет — const bool bFunctionThreadSafe = Statement->FunctionToCall->HasMetaData(TEXT("BlueprintThreadSafe"));
1113                     Объявляет — const bool bFunctionNotThreadSafe = Statement->FunctionToCall->HasMetaData(TEXT("NotBlueprintThreadSafe"));
1115                     Объявляет — const bool bThreadSafe = (bClassThreadSafe && !bFunctionNotThreadSafe) || (bClassNotThreadSafe && bFunctionThreadSafe);
1117                     Объявляет — const bool bValidForUsage = bPureFunctionCall && bThreadSafe && (bFunctionLibraryCall || bAnimInstanceCall);
1119                     Если (!bValidForUsage)
1121                       Объявляет — UEdGraphNode* FunctionNode = nullptr;
1122                       Если (Statement->FunctionContext && Statement->FunctionContext->SourcePin)
1124                         Записывает в FunctionNode значение Statement->FunctionContext->SourcePin->GetOwningNode()
1126                       Иначе
1126                         Если (Statement->LHS && Statement->LHS->SourcePin)
1128                           Записывает в FunctionNode значение Statement->LHS->SourcePin->GetOwningNode()
1131                       Если (FunctionNode)
1133                         Вызывает MessageLog.Warning(*LOCTEXT("NotThreadSafeWarningNodeContext", "Node @@ uses potentially thread-unsafe call @@. Disable threaded update or use a thread-safe call. Function may need BlueprintThreadSafe metadata adding.").ToString(), SourceNode, FunctionNode) ->AddToken(FDocumentationToken::Create(TEXT("Engine/Animation/AnimBlueprints/AnimGraph")))
1136                       Иначе
1136                         Если (Statement->FunctionToCall)
1138                           Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("NotThreadSafeWarningFunctionContext", "Node @@ uses potentially thread-unsafe call {0}. Disable threaded update or use a thread-safe call. Function may need BlueprintThreadSafe metadata adding."), Statement->FunctionToCall->GetDisplayNameText()).ToString(), SourceNode) ->AddToken(FDocumentationToken::Create(TEXT("Engine/Animation/AnimBlueprints/AnimGraph")))
1141                         Иначе
1143                           Вызывает MessageLog.Warning(*LOCTEXT("NotThreadSafeWarningUnknownContext", "Node @@ uses potentially thread-unsafe call. Disable threaded update or use a thread-safe call.").ToString(), SourceNode) ->AddToken(FDocumentationToken::Create(TEXT("Engine/Animation/AnimBlueprints/AnimGraph")))
1147                       Записывает в bIsThreadSafe значение false
1152               Иначе
1154                 Записывает в bIsThreadSafe значение FKismetCompilerUtilities::CheckFunctionCompiledStatementsThreadSafety(SourceNode, SourceGraph, StatementPair.Value, MessageLog, bEmitErrors)
1157               Записывает в DefaultAnimInstance->bUseMultiThreadedAnimationUpdate значение bIsThreadSafe
```

<a id="sym-996949"></a>

## FAnimBlueprintCompilerContext::CopyTermDefaultsToDefaultObject::__anona77d0f110a02

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 908 · function

```
FAnimBlueprintCompilerContext::CopyTermDefaultsToDefaultObject::__anona77d0f110a02(void* InData, UScriptStruct* InStruct, const TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>& InRecords)
```

Лямбда AST · строки 908–937

```
907 Захват лямбды — []
909 Перебор — for(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record : InRecords)
911   Если (Record->GeneratedProperty != nullptr)
913     Объявляет — FStructProperty* AnimGraphNodeProperty = Record->AnimGraphNode->GetFNodeProperty();
916     Вызывает check(AnimGraphNodeProperty->GetOwner<UClass>() && Record->AnimGraphNode->GetClass()->IsChildOf(AnimGraphNodeProperty->GetOwner<UClass>()))
917     Объявляет — const void* Node = AnimGraphNodeProperty->ContainerPtrToValuePtr<void>(Record->AnimGraphNode);
920     Вызывает check(Record->Property->GetOwner<UStruct>() && AnimGraphNodeProperty->Struct->IsChildOf(Record->Property->GetOwner<UStruct>()))
921     Объявляет — const void* SourcePtr = Record->Property->ContainerPtrToValuePtr<void>(Node);
924     Вызывает check(Record->GeneratedProperty->GetOwner<UStruct>() && InStruct->IsChildOf(Record->GeneratedProperty->GetOwner<UStruct>()))
925     Объявляет — void* TargetPtr = Record->GeneratedProperty->ContainerPtrToValuePtr<void>(InData);
928     Объявляет — FProperty* PropertyToCopyWith = Record->GeneratedProperty;
929     Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Record->GeneratedProperty))
931       Записывает в PropertyToCopyWith значение EnumProperty->GetUnderlyingProperty()
934     Вызывает PropertyToCopyWith->CopyCompleteValue(TargetPtr, SourcePtr)
```

<a id="sym-996950"></a>

## FAnimBlueprintCompilerContext::ExpandSplitPins

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1167 · function

```
void FAnimBlueprintCompilerContext::ExpandSplitPins(UEdGraph * InGraph)
```

AST · строки 1167–1179

```
1169 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_ExpandSplitPins)
1171 Цикл — for (auto NodeIt = InGraph->Nodes.CreateIterator(); NodeIt; ++NodeIt)
1173   Объявляет — UK2Node* K2Node = Cast<UK2Node>(*NodeIt);
1174   Если (K2Node != nullptr)
1176     Вызывает K2Node->ExpandSplitPins(*this, InGraph)
```

<a id="sym-996951"></a>

## FAnimBlueprintCompilerContext::MergeUbergraphPagesIn

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1182 · function

```
void FAnimBlueprintCompilerContext::MergeUbergraphPagesIn(UEdGraph * Ubergraph)
```

AST · строки 1182–1252

```
1184 Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_MergeUbergraphPagesIn)
1186 Вызывает Super::MergeUbergraphPagesIn(Ubergraph)
1188 Если (bIsDerivedAnimBlueprint)
1192   Вызывает RecreateSparseClassData()
1193   Вызывает CopyAnimNodeDataFromRoot()
1195 Иначе
1197   Вызывает RecreateSparseClassData()
1198   Вызывает RecreateMutables()
1201   Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_MoveGraphs)
1204   Объявляет — auto MoveGraph = [this](UEdGraph* InGraph) { if (InGraph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass())) { UEdGraph* ClonedGraph; { BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CloneGraph); // Merge all the animation nodes, contents, etc... into the ubergraph ClonedGraph = FEdGraphUtilities::CloneGraph(InGraph, NULL, &MessageLog, true); } // Prune the graph up-front const bool bIncludePotentialRootNodes = false; PruneIsolatedNodes(ClonedGraph, bIncludePotentialRootNodes); const bool bIsLoading = Blueprint->bIsRegeneratingOnLoad || IsAsyncLoading(); const bool bIsCompiling = Blueprint->bBeingCompiled; ClonedGraph->MoveNodesToAnotherGraph(ConsolidatedEventGraph, bIsLoading, bIsCompiling); // Move subgraphs too ConsolidatedEventGraph->SubGraphs.Append(ClonedGraph->SubGraphs); } };
1229   Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
1231     Вызывает MoveGraph(Graph)
1234   Перебор — for(FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1236     Перебор — for(UEdGraph* Graph : InterfaceDesc.Graphs)
1238       Вызывает MoveGraph(Graph)
1244   Вызывает ForAllSubGraphs(ConsolidatedEventGraph, [this](UEdGraph* InGraph) { ExpandSplitPins(InGraph); })
1250   Вызывает ProcessAllAnimationNodes()
```

<a id="sym-996952"></a>

## FAnimBlueprintCompilerContext::MergeUbergraphPagesIn::__anona77d0f110b02

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1205 · function

```
FAnimBlueprintCompilerContext::MergeUbergraphPagesIn::__anona77d0f110b02(UEdGraph* InGraph)
```

Лямбда AST · строки 1205–1227

```
1204 Захват лямбды — [this]
1206 Если (InGraph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()))
1208   Объявляет — UEdGraph* ClonedGraph;
1210   Вызывает BP_SCOPED_COMPILER_EVENT_STAT(EAnimBlueprintCompilerStats_CloneGraph)
1213   Записывает в ClonedGraph значение FEdGraphUtilities::CloneGraph(InGraph, NULL, &MessageLog, true)
1217   Объявляет — const bool bIncludePotentialRootNodes = false;
1218   Вызывает PruneIsolatedNodes(ClonedGraph, bIncludePotentialRootNodes)
1220   Объявляет — const bool bIsLoading = Blueprint->bIsRegeneratingOnLoad || IsAsyncLoading();
1221   Объявляет — const bool bIsCompiling = Blueprint->bBeingCompiled;
1222   Вызывает ClonedGraph->MoveNodesToAnotherGraph(ConsolidatedEventGraph, bIsLoading, bIsCompiling)
1225   Вызывает ConsolidatedEventGraph->SubGraphs.Append(ClonedGraph->SubGraphs)
```

<a id="sym-996953"></a>

## FAnimBlueprintCompilerContext::MergeUbergraphPagesIn::__anona77d0f110c02

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1245 · function

```
FAnimBlueprintCompilerContext::MergeUbergraphPagesIn::__anona77d0f110c02(UEdGraph* InGraph)
```

Лямбда AST · строки 1245–1247

```
1244 Захват лямбды — [this]
1246 Вызывает ExpandSplitPins(InGraph)
```

<a id="sym-996954"></a>

## FAnimBlueprintCompilerContext::CopyAnimNodeDataFromRoot

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1254 · function

```
void FAnimBlueprintCompilerContext::CopyAnimNodeDataFromRoot() const
```

AST · строки 1254–1272

```
1256 Вызывает check(bIsDerivedAnimBlueprint)
1258 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
1259 Объявляет — UAnimBlueprintGeneratedClass* RootAnimClass = NewAnimBlueprintClass;
1260 Цикл с условием — while (UAnimBlueprintGeneratedClass* NextClass = Cast<UAnimBlueprintGeneratedClass>(RootAnimClass->GetSuperClass()))
1262   Записывает в RootAnimClass значение NextClass
1266 Записывает в NewAnimBlueprintClass->AnimNodeData значение RootAnimClass->AnimNodeData
1267 Записывает в NewAnimBlueprintClass->NodeTypeMap значение RootAnimClass->NodeTypeMap
1268 Перебор — for(FAnimNodeData& NodeData : NewAnimBlueprintClass->AnimNodeData)
1270   Записывает в NodeData.AnimClassInterface значение NewAnimBlueprintClass
```

<a id="sym-996955"></a>

## FAnimBlueprintCompilerContext::ProcessOneFunctionGraph

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1274 · function

```
void FAnimBlueprintCompilerContext::ProcessOneFunctionGraph(UEdGraph * SourceGraph,bool bInternalFunction)
```

AST · строки 1274–1284

```
1276 Если (!KnownGraphSchemas.FindByPredicate([SourceGraph](const TSubclassOf<UEdGraphSchema>& InSchemaClass) { return SourceGraph->Schema->IsChildOf(InSchemaClass.Get()); }))
1282   Вызывает Super::ProcessOneFunctionGraph(SourceGraph, bInternalFunction)
```

<a id="sym-996956"></a>

## FAnimBlueprintCompilerContext::ProcessOneFunctionGraph::__anona77d0f110d02

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1277 · function

```
FAnimBlueprintCompilerContext::ProcessOneFunctionGraph::__anona77d0f110d02(const TSubclassOf<UEdGraphSchema>& InSchemaClass)
```

Лямбда AST · строки 1277–1279

```
1276 Захват лямбды — [SourceGraph]
1278 Возвращает SourceGraph->Schema->IsChildOf(InSchemaClass.Get())
```

<a id="sym-996957"></a>

## FAnimBlueprintCompilerContext::EnsureProperGeneratedClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1286 · function

```
void FAnimBlueprintCompilerContext::EnsureProperGeneratedClass(UClass * & TargetUClass)
```

AST · строки 1286–1293

```
1288 Если ( TargetUClass && !((UObject*)TargetUClass)->IsA(UAnimBlueprintGeneratedClass::StaticClass()) )
1290   Вызывает FKismetCompilerUtilities::ConsignToOblivion(TargetUClass, Blueprint->bIsRegeneratingOnLoad)
1291   Записывает в TargetUClass значение NULL
```

<a id="sym-996958"></a>

## FAnimBlueprintCompilerContext::RecreateSparseClassData

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1295 · function

```
void FAnimBlueprintCompilerContext::RecreateSparseClassData()
```

AST · строки 1295–1345

```
1297 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
1300 Если (bIsDerivedAnimBlueprint)
1303   Объявляет — UAnimBlueprint* ParentAnimBP = UAnimBlueprint::GetParentAnimBlueprint(AnimBlueprint);
1304   Объявляет — UAnimBlueprintGeneratedClass* ParentAnimClass = Cast<UAnimBlueprintGeneratedClass>(ParentAnimBP->GeneratedClass);
1306   Вызывает check(ParentAnimClass)
1307   Если (ParentAnimClass->TargetSkeleton)
1310     Вызывает check(ParentAnimClass->GetSparseClassDataStruct())
1314   Записывает в NewAnimBlueprintConstants значение NewObject<UScriptStruct>(NewAnimBlueprintClass, UAnimBlueprintGeneratedClass::GetConstantsStructName(), RF_Public)
1317   Объявляет — UScriptStruct* ParentStruct = ParentAnimClass->GetSparseClassDataStruct();
1318   Объявляет — UScriptStruct* SuperStruct = ParentStruct ? ParentStruct : FAnimBlueprintConstantData::StaticStruct();
1319   Вызывает NewAnimBlueprintConstants->SetSuperStruct(SuperStruct)
1322   Вызывает NewAnimBlueprintConstants->StaticLink(true)
1323   Вызывает NewAnimBlueprintClass->SetSparseClassDataStruct(NewAnimBlueprintConstants)
1324   Вызывает NewAnimBlueprintClass->GetOrCreateSparseClassData()
1325   Вызывает NewAnimBlueprintClass->BuildConstantProperties()
1327 Иначе
1329   Объявляет — UClass* ParentClass = NewAnimBlueprintClass->GetSuperClass();
1330   Вызывает check(ParentClass)
1333   Записывает в NewAnimBlueprintConstants значение NewObject<UScriptStruct>(NewAnimBlueprintClass, UAnimBlueprintGeneratedClass::GetConstantsStructName(), RF_Public)
1336   Объявляет — UScriptStruct* ParentStruct = ParentClass->GetSparseClassDataStruct();
1337   Объявляет — UScriptStruct* SuperStruct = ParentStruct ? ParentStruct : FAnimBlueprintConstantData::StaticStruct();
1338   Вызывает NewAnimBlueprintConstants->SetSuperStruct(SuperStruct)
1341 Если (OldSparseClassDataStruct)
1343   Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(OldSparseClassDataStruct, NewAnimBlueprintConstants)
```

<a id="sym-996959"></a>

## FAnimBlueprintCompilerContext::RecreateMutables

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1347 · function

```
void FAnimBlueprintCompilerContext::RecreateMutables()
```

AST · строки 1347–1361

```
1349 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
1351 Объявляет — UScriptStruct* OldMutablesStruct = FindObject<UScriptStruct>(NewAnimBlueprintClass, *UAnimBlueprintGeneratedClass::GetMutablesStructName().ToString());
1354 Записывает в NewAnimBlueprintMutables значение NewObject<UScriptStruct>(NewAnimBlueprintClass, UAnimBlueprintGeneratedClass::GetMutablesStructName(), RF_Public)
1355 Вызывает NewAnimBlueprintMutables->SetSuperStruct(FAnimBlueprintMutableData::StaticStruct())
1357 Если (OldMutablesStruct)
1359   Вызывает FLinkerLoad::PRIVATE_PatchNewObjectIntoExport(OldMutablesStruct, NewAnimBlueprintMutables)
```

<a id="sym-996960"></a>

## FAnimBlueprintCompilerContext::SpawnNewClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1363 · function

```
void FAnimBlueprintCompilerContext::SpawnNewClass(const FString & NewClassName)
```

AST · строки 1363–1383

```
1365 Записывает в NewClass значение FindObject<UAnimBlueprintGeneratedClass>(Blueprint->GetOutermost(), *NewClassName)
1367 Если (NewClass == NULL)
1369   Записывает в NewClass значение NewObject<UAnimBlueprintGeneratedClass>(Blueprint->GetOutermost(), *NewClassName, RF_Public | RF_Transactional)
1371 Иначе
1374   Вызывает FBlueprintCompileReinstancer::Create(NewClass)
1377 Объявляет — FAnimBlueprintGeneratedClassCompiledData CompiledData(GetNewAnimBlueprintClass());
1378 Объявляет — FAnimBlueprintCompilationBracketContext CompilerContext(this);
1379 Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [this, &CompiledData, &CompilerContext](UAnimBlueprintExtension* InExtension) { InExtension->StartCompilingClass(GetNewAnimBlueprintClass(), CompilerContext, CompiledData); })
```

<a id="sym-996961"></a>

## FAnimBlueprintCompilerContext::SpawnNewClass::__anona77d0f110e02

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1380 · function

```
FAnimBlueprintCompilerContext::SpawnNewClass::__anona77d0f110e02(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 1380–1382

```
1379 Захват лямбды — [this, &CompiledData, &CompilerContext]
1381 Вызывает InExtension->StartCompilingClass(GetNewAnimBlueprintClass(), CompilerContext, CompiledData)
```

<a id="sym-996962"></a>

## FAnimBlueprintCompilerContext::OnPostCDOCompiled

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1385 · function

```
void FAnimBlueprintCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & Context)
```

AST · строки 1385–1394

```
1387 Если (Context.bIsSkeletonOnly)
1389   Завершает вызов без значения
1392 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
1393 Вызывает NewAnimBlueprintClass->OnPostLoadDefaults(NewAnimBlueprintClass->GetDefaultObject(false))
```

<a id="sym-996963"></a>

## FAnimBlueprintCompilerContext::OnNewClassSet

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1396 · function

```
void FAnimBlueprintCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * ClassToUse)
```

AST · строки 1396–1399

```
1398 Записывает в NewClass значение CastChecked<UAnimBlueprintGeneratedClass>(ClassToUse)
```

<a id="sym-996964"></a>

## FAnimBlueprintCompilerContext::CleanAndSanitizeClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1401 · function

```
void FAnimBlueprintCompilerContext::CleanAndSanitizeClass(UBlueprintGeneratedClass * ClassToClean,UObject * & InOldCDO)
```

AST · строки 1401–1456

```
1403 Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintClassToClean = CastChecked<UAnimBlueprintGeneratedClass>(ClassToClean);
1405 Объявляет — UScriptStruct* CurrentSparseClassDataStruct = AnimBlueprintClassToClean->GetSparseClassDataStruct();
1406 Если (CurrentSparseClassDataStruct && CurrentSparseClassDataStruct->GetOuter() == AnimBlueprintClassToClean)
1411   Вызывает AnimBlueprintClassToClean->ClearSparseClassDataStruct(Blueprint->bIsRegeneratingOnLoad)
1413 Иначе
1415   Вызывает AnimBlueprintClassToClean->SetSparseClassDataStruct(nullptr)
1419 Вызывает Super::CleanAndSanitizeClass(ClassToClean, InOldCDO)
1422 Вызывает AnimBlueprintClassToClean->SetSparseClassDataStruct(nullptr)
1424 Записывает в AnimBlueprintClassToClean->AnimBlueprintDebugData значение FAnimBlueprintDebugData()
1428 Вызывает AnimBlueprintClassToClean->BakedStateMachines.Empty()
1429 Вызывает AnimBlueprintClassToClean->AnimNotifies.Empty()
1430 Вызывает AnimBlueprintClassToClean->AnimBlueprintFunctions.Empty()
1431 Вызывает AnimBlueprintClassToClean->OrderedSavedPoseIndicesMap.Empty()
1432 Вызывает AnimBlueprintClassToClean->AnimNodeProperties.Empty()
1433 Вызывает AnimBlueprintClassToClean->LinkedAnimGraphNodeProperties.Empty()
1434 Вызывает AnimBlueprintClassToClean->LinkedAnimLayerNodeProperties.Empty()
1435 Вызывает AnimBlueprintClassToClean->PreUpdateNodeProperties.Empty()
1436 Вызывает AnimBlueprintClassToClean->DynamicResetNodeProperties.Empty()
1437 Вызывает AnimBlueprintClassToClean->StateMachineNodeProperties.Empty()
1438 Вызывает AnimBlueprintClassToClean->InitializationNodeProperties.Empty()
1439 Вызывает AnimBlueprintClassToClean->GraphAssetPlayerInformation.Empty()
1440 Вызывает AnimBlueprintClassToClean->GraphBlendOptions.Empty()
1441 Вызывает AnimBlueprintClassToClean->AnimNodeData.Empty()
1442 Вызывает AnimBlueprintClassToClean->NodeTypeMap.Empty()
1445 Записывает в AnimBlueprintClassToClean->TargetSkeleton значение AnimBlueprint->TargetSkeleton
1447 Объявляет — UAnimBlueprint* RootAnimBP = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint);
1448 Записывает в bIsDerivedAnimBlueprint значение RootAnimBP != NULL
1450 Объявляет — FAnimBlueprintGeneratedClassCompiledData CompiledData(AnimBlueprintClassToClean);
1451 Объявляет — FAnimBlueprintCompilationBracketContext CompilerContext(this);
1452 Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [this, &CompiledData, &CompilerContext, AnimBlueprintClassToClean](UAnimBlueprintExtension* InExtension) { InExtension->StartCompilingClass(AnimBlueprintClassToClean, CompilerContext, CompiledData); })
```

<a id="sym-996965"></a>

## FAnimBlueprintCompilerContext::CleanAndSanitizeClass::__anona77d0f110f02

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1453 · function

```
FAnimBlueprintCompilerContext::CleanAndSanitizeClass::__anona77d0f110f02(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 1453–1455

```
1452 Захват лямбды — [this, &CompiledData, &CompilerContext, AnimBlueprintClassToClean]
1454 Вызывает InExtension->StartCompilingClass(AnimBlueprintClassToClean, CompilerContext, CompiledData)
```

<a id="sym-996966"></a>

## FAnimBlueprintCompilerContext::FinishCompilingClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1458 · function

```
void FAnimBlueprintCompilerContext::FinishCompilingClass(UClass * Class)
```

AST · строки 1458–1506

```
1460 Объявляет — const UAnimBlueprint* PossibleRoot = UAnimBlueprint::FindRootAnimBlueprint(AnimBlueprint);
1461 Объявляет — const UAnimBlueprint* Src = PossibleRoot ? PossibleRoot : AnimBlueprint;
1463 Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintGeneratedClass = CastChecked<UAnimBlueprintGeneratedClass>(Class);
1464 Вызывает AnimBlueprintGeneratedClass->SyncGroupNames.Reset()
1465 Вызывает AnimBlueprintGeneratedClass->SyncGroupNames.Reserve(Src->Groups.Num())
1466 Перебор — for (const FAnimGroupInfo& GroupInfo : Src->Groups)
1468   Вызывает AnimBlueprintGeneratedClass->SyncGroupNames.Add(GroupInfo.Name)
1472 Объявляет — auto AddBlendOptions = [AnimBlueprintGeneratedClass](UEdGraph* Graph) { UAnimationGraph* AnimGraph = Cast<UAnimationGraph>(Graph); if (AnimGraph && (AnimGraph->BlendOptions.BlendInTime >= 0.0f || AnimGraph->BlendOptions.BlendOutTime >= 0.0f)) { AnimBlueprintGeneratedClass->GraphBlendOptions.Add(AnimGraph->GetFName(), AnimGraph->BlendOptions); } };
1482 Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
1484   Вызывает AddBlendOptions(Graph)
1487 Перебор — for (FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1489   Если (InterfaceDesc.Interface != nullptr && InterfaceDesc.Interface->IsChildOf<UAnimLayerInterface>())
1491     Перебор — for (UEdGraph* Graph : InterfaceDesc.Graphs)
1493       Вызывает AddBlendOptions(Graph)
1498 Объявляет — FAnimBlueprintGeneratedClassCompiledData CompiledData(GetNewAnimBlueprintClass());
1499 Объявляет — FAnimBlueprintCompilationBracketContext CompilerContext(this);
1500 Вызывает UAnimBlueprintExtension::ForEachExtension(AnimBlueprint, [this, &CompiledData, &CompilerContext](UAnimBlueprintExtension* InExtension) { InExtension->FinishCompilingClass(GetNewAnimBlueprintClass(), CompilerContext, CompiledData); })
1505 Вызывает Super::FinishCompilingClass(Class)
```

<a id="sym-996967"></a>

## FAnimBlueprintCompilerContext::FinishCompilingClass::__anona77d0f111002

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1473 · function

```
FAnimBlueprintCompilerContext::FinishCompilingClass::__anona77d0f111002(UEdGraph* Graph)
```

Лямбда AST · строки 1473–1479

```
1472 Захват лямбды — [AnimBlueprintGeneratedClass]
1474 Объявляет — UAnimationGraph* AnimGraph = Cast<UAnimationGraph>(Graph);
1475 Если (AnimGraph && (AnimGraph->BlendOptions.BlendInTime >= 0.0f || AnimGraph->BlendOptions.BlendOutTime >= 0.0f))
1477   Вызывает AnimBlueprintGeneratedClass->GraphBlendOptions.Add(AnimGraph->GetFName(), AnimGraph->BlendOptions)
```

<a id="sym-996968"></a>

## FAnimBlueprintCompilerContext::FinishCompilingClass::__anona77d0f111102

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1501 · function

```
FAnimBlueprintCompilerContext::FinishCompilingClass::__anona77d0f111102(UAnimBlueprintExtension* InExtension)
```

Лямбда AST · строки 1501–1503

```
1500 Захват лямбды — [this, &CompiledData, &CompilerContext]
1502 Вызывает InExtension->FinishCompilingClass(GetNewAnimBlueprintClass(), CompilerContext, CompiledData)
```

<a id="sym-996969"></a>

## FAnimBlueprintCompilerContext::PostCompile

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1508 · function

```
void FAnimBlueprintCompilerContext::PostCompile()
```

AST · строки 1508–1533

```
1510 Вызывает Super::PostCompile()
1512 Перебор — for (UPoseWatch* PoseWatch : AnimBlueprint->PoseWatches)
1514   Вызывает AnimationEditorUtils::SetPoseWatch(PoseWatch, AnimBlueprint)
1517 Объявляет — UAnimBlueprintGeneratedClass* AnimBlueprintGeneratedClass = CastChecked<UAnimBlueprintGeneratedClass>(NewClass);
1518 Если (UAnimInstance* DefaultAnimInstance = Cast<UAnimInstance>(AnimBlueprintGeneratedClass->GetDefaultObject()))
1521   Если (const USkeleton* CurrentSkeleton = AnimBlueprint->TargetSkeleton)
1523     Перебор — for (FStructProperty* Property : TFieldRange<FStructProperty>(AnimBlueprintGeneratedClass, EFieldIteratorFlags::IncludeSuper))
1525       Если (Property->Struct->IsChildOf(FAnimNode_Base::StaticStruct()))
1527         Объявляет — FAnimNode_Base* AnimNode = Property->ContainerPtrToValuePtr<FAnimNode_Base>(DefaultAnimInstance);
1528         Вызывает AnimNode->PostCompile(CurrentSkeleton)
```

<a id="sym-996970"></a>

## FAnimBlueprintCompilerContext::PostCompileDiagnostics

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1535 · function

```
void FAnimBlueprintCompilerContext::PostCompileDiagnostics()
```

AST · строки 1535–1582

```
1537 Вызывает FKismetCompilerContext::PostCompileDiagnostics()
1539 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
1541 Ветка препроцессора — #if WITH_EDITORONLY_DATA // ANIMINST_PostCompileValidation
1544   Если (const UAnimInstance* const DefaultAnimInstance = Cast<UAnimInstance>(NewAnimBlueprintClass->GetDefaultObject()))
1546     Если (DefaultAnimInstance->PostCompileValidationClassName.IsValid())
1548       Объявляет — UClass* PostCompileValidationClass = LoadClass<UObject>(nullptr, *DefaultAnimInstance->PostCompileValidationClassName.ToString());
1549       Если (PostCompileValidationClass)
1551         Объявляет — UAnimBlueprintPostCompileValidation* PostCompileValidation = NewObject<UAnimBlueprintPostCompileValidation>(GetTransientPackage(), PostCompileValidationClass);
1552         Если (PostCompileValidation)
1554           Объявляет — FAnimBPCompileValidationParams PCV_Params(DefaultAnimInstance, NewAnimBlueprintClass, MessageLog, AllocatedNodePropertiesToNodes);
1555           Вызывает PostCompileValidation->DoPostCompileValidation(PCV_Params)
1562 Если (!bIsDerivedAnimBlueprint)
1564   Объявляет — bool bUsingCopyPoseFromMesh = false;
1567   Цикл — for (auto NodeIt = AllocatedAnimNodeIndices.CreateConstIterator(); NodeIt; ++NodeIt)
1569     Если (UAnimGraphNode_Base* Node = NodeIt.Key())
1571       Вызывает Node->ValidateAnimNodePostCompile(MessageLog, NewAnimBlueprintClass, NodeIt.Value())
1572       Записывает в bUsingCopyPoseFromMesh значение bUsingCopyPoseFromMesh || Node->UsingCopyPoseFromMesh()
1577   Если (UAnimInstance* const DefaultAnimInstance = Cast<UAnimInstance>(NewAnimBlueprintClass->GetDefaultObject()))
1579     Записывает в DefaultAnimInstance->bUsingCopyPoseFromMesh значение bUsingCopyPoseFromMesh
```

<a id="sym-996971"></a>

## FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1584 · function

```
void FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions()
```

AST · строки 1584–1739

```
1586 Объявляет — TArray<UEdGraph*> NewGraphs;
1588 Объявляет — auto CreateStubForGraph = [this, &NewGraphs](UEdGraph* InGraph) { if(InGraph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass())) { // Check to see if we are implementing an interface, and if so, use the signature from that graph instead // as we may not have yet been conformed to it (it happens later in compilation) UEdGraph* GraphToUseforSignature = InGraph; for(const FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces) { UClass* InterfaceClass = InterfaceDesc.Interface; if(InterfaceClass) { if(UAnimBlueprint* InterfaceAnimBlueprint = Cast<UAnimBlueprint>(InterfaceClass->ClassGeneratedBy)) { TArray<UEdGraph*> AllGraphs; InterfaceAnimBlueprint->GetAllGraphs(AllGraphs); UEdGraph** FoundSourceGraph = AllGraphs.FindByPredicate([InGraph](UEdGraph* InGraphToCheck){ return InGraphToCheck->GetFName() == InGraph->GetFName(); }); if(FoundSourceGraph) { GraphToUseforSignature = *FoundSourceGraph; break; } } } } // Find the root and linked input pose nodes TArray<UAnimGraphNode_Root*> Roots; GraphToUseforSignature->GetNodesOfClass(Roots); TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes; GraphToUseforSignature->GetNodesOfClass(LinkedInputPoseNodes); if(Roots.Num() > 0) { UAnimGraphNode_Root* RootNode = Roots[0]; // Make sure there was only one root node for (int32 RootIndex = 1; RootIndex < Roots.Num(); ++RootIndex) { MessageLog.Error( *LOCTEXT("ExpectedOneRoot_Error", "Expected only one root node in graph @@, but found both @@ and @@").ToString(), InGraph, RootNode, Roots[RootIndex] ); } // Verify no duplicate inputs for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode0 : LinkedInputPoseNodes) { for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode1 : LinkedInputPoseNodes) { if(LinkedInputPoseNode0 != LinkedInputPoseNode1) { if(LinkedInputPoseNode0->Node.Name == LinkedInputPoseNode1->Node.Name) { MessageLog.Error( *LOCTEXT("DuplicateInputNode_Error", "Found duplicate input node @@ in graph @@").ToString(), LinkedInputPoseNode1, InGraph ); } } } } // Create a simple generated graph for our anim 'function'. Decorate it to avoid naming conflicts with the original graph. FName NewGraphName(*(GraphToUseforSignature->GetName() + ANIM_FUNC_DECORATOR)); UEdGraph* StubGraph = NewObject<UEdGraph>(Blueprint, NewGraphName); NewGraphs.Add(StubGraph); StubGraph->Schema = UEdGraphSchema_K2::StaticClass(); StubGraph->SetFlags(RF_Transient); // Add an entry node UK2Node_FunctionEntry* EntryNode = SpawnIntermediateNode<UK2Node_FunctionEntry>(RootNode, StubGraph); EntryNode->NodePosX = -200; EntryNode->CustomGeneratedFunctionName = GraphToUseforSignature->GetFName(); // Note that the function generated from this temporary graph is undecorated const bool bIsDefaultAnimGraph = GraphToUseforSignature->GetFName() == UEdGraphSchema_K2::GN_AnimGraph; EntryNode->MetaData.Category = ((RootNode->Node.GetGroup() == NAME_None) || (bIsDefaultAnimGraph && RootNode->Node.GetGroup() == FAnimNode_Root::DefaultSharedGroup)) ? FText::GetEmpty() : FText::FromName(RootNode->Node.GetGroup()); // Add linked input poses as parameters for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes) { // Add user defined pins for each linked input pose TSharedPtr<FUserPinInfo> PosePinInfo = MakeShared<FUserPinInfo>(); PosePinInfo->PinType = UAnimationGraphSchema::MakeLocalSpacePosePin(); PosePinInfo->PinName = LinkedInputPoseNode->Node.Name; PosePinInfo->DesiredPinDirection = EGPD_Output; EntryNode->UserDefinedPins.Add(PosePinInfo); // Add user defined pins for each linked input pose parameter for(UEdGraphPin* LinkedInputPoseNodePin : LinkedInputPoseNode->Pins) { if(!LinkedInputPoseNodePin->bOrphanedPin && LinkedInputPoseNodePin->Direction == EGPD_Output && !UAnimationGraphSchema::IsPosePin(LinkedInputPoseNodePin->PinType)) { TSharedPtr<FUserPinInfo> ParameterPinInfo = MakeShared<FUserPinInfo>(); ParameterPinInfo->PinType = LinkedInputPoseNodePin->PinType; ParameterPinInfo->PinName = LinkedInputPoseNodePin->PinName; ParameterPinInfo->DesiredPinDirection = EGPD_Output; EntryNode->UserDefinedPins.Add(ParameterPinInfo); } } } EntryNode->AllocateDefaultPins(); UEdGraphPin* EntryExecPin = EntryNode->FindPinChecked(UEdGraphSchema_K2::PN_Then, EGPD_Output); UK2Node_FunctionResult* ResultNode = SpawnIntermediateNode<UK2Node_FunctionResult>(RootNode, StubGraph); ResultNode->NodePosX = 200; // Add root as the 'return value' TSharedPtr<FUserPinInfo> PinInfo = MakeShared<FUserPinInfo>(); PinInfo->PinType = UAnimationGraphSchema::MakeLocalSpacePosePin(); PinInfo->PinName = GraphToUseforSignature->GetFName(); PinInfo->DesiredPinDirection = EGPD_Input; ResultNode->UserDefinedPins.Add(PinInfo); ResultNode->AllocateDefaultPins(); UEdGraphPin* ResultExecPin = ResultNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute, EGPD_Input); // Link up entry to exit EntryExecPin->MakeLinkTo(ResultExecPin); } else { MessageLog.Error(*LOCTEXT("NoRootNodeFound_Error", "Could not find a root node for the graph @@").ToString(), InGraph); } } };
1724 Перебор — for(UEdGraph* Graph : Blueprint->FunctionGraphs)
1726   Вызывает CreateStubForGraph(Graph)
1729 Перебор — for(FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1731   Перебор — for(UEdGraph* Graph : InterfaceDesc.Graphs)
1733     Вызывает CreateStubForGraph(Graph)
1737 Вызывает Blueprint->FunctionGraphs.Append(NewGraphs)
1738 Вызывает GeneratedStubGraphs.Append(NewGraphs)
```

<a id="sym-996972"></a>

## FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions::__anona77d0f111202

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1589 · function

```
FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions::__anona77d0f111202(UEdGraph* InGraph)
```

Лямбда AST · строки 1589–1722

```
1588 Захват лямбды — [this, &NewGraphs]
1590 Если (InGraph->Schema->IsChildOf(UAnimationGraphSchema::StaticClass()))
1594   Объявляет — UEdGraph* GraphToUseforSignature = InGraph;
1595   Перебор — for(const FBPInterfaceDescription& InterfaceDesc : Blueprint->ImplementedInterfaces)
1597     Объявляет — UClass* InterfaceClass = InterfaceDesc.Interface;
1598     Если (InterfaceClass)
1600       Если (UAnimBlueprint* InterfaceAnimBlueprint = Cast<UAnimBlueprint>(InterfaceClass->ClassGeneratedBy))
1602         Объявляет — TArray<UEdGraph*> AllGraphs;
1603         Вызывает InterfaceAnimBlueprint->GetAllGraphs(AllGraphs)
1604         Объявляет — UEdGraph** FoundSourceGraph = AllGraphs.FindByPredicate([InGraph](UEdGraph* InGraphToCheck){ return InGraphToCheck->GetFName() == InGraph->GetFName(); });
1605         Если (FoundSourceGraph)
1607           Записывает в GraphToUseforSignature значение *FoundSourceGraph
1608           Выходит из ближайшего цикла или switch — break;
1615   Объявляет — TArray<UAnimGraphNode_Root*> Roots;
1616   Вызывает GraphToUseforSignature->GetNodesOfClass(Roots)
1618   Объявляет — TArray<UAnimGraphNode_LinkedInputPose*> LinkedInputPoseNodes;
1619   Вызывает GraphToUseforSignature->GetNodesOfClass(LinkedInputPoseNodes)
1621   Если (Roots.Num() > 0)
1623     Объявляет — UAnimGraphNode_Root* RootNode = Roots[0];
1626     Цикл — for (int32 RootIndex = 1; RootIndex < Roots.Num(); ++RootIndex)
1628       Вызывает MessageLog.Error( *LOCTEXT("ExpectedOneRoot_Error", "Expected only one root node in graph @@, but found both @@ and @@").ToString(), InGraph, RootNode, Roots[RootIndex] )
1637     Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode0 : LinkedInputPoseNodes)
1639       Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode1 : LinkedInputPoseNodes)
1641         Если (LinkedInputPoseNode0 != LinkedInputPoseNode1)
1643           Если (LinkedInputPoseNode0->Node.Name == LinkedInputPoseNode1->Node.Name)
1645             Вызывает MessageLog.Error( *LOCTEXT("DuplicateInputNode_Error", "Found duplicate input node @@ in graph @@").ToString(), LinkedInputPoseNode1, InGraph )
1656     Объявляет — FName NewGraphName(*(GraphToUseforSignature->GetName() + ANIM_FUNC_DECORATOR));
1658     Объявляет — UEdGraph* StubGraph = NewObject<UEdGraph>(Blueprint, NewGraphName);
1659     Вызывает NewGraphs.Add(StubGraph)
1660     Записывает в StubGraph->Schema значение UEdGraphSchema_K2::StaticClass()
1661     Вызывает StubGraph->SetFlags(RF_Transient)
1664     Объявляет — UK2Node_FunctionEntry* EntryNode = SpawnIntermediateNode<UK2Node_FunctionEntry>(RootNode, StubGraph);
1665     Записывает в EntryNode->NodePosX значение -200
1666     Записывает в EntryNode->CustomGeneratedFunctionName значение GraphToUseforSignature->GetFName()
1668     Объявляет — const bool bIsDefaultAnimGraph = GraphToUseforSignature->GetFName() == UEdGraphSchema_K2::GN_AnimGraph;
1669     Записывает в EntryNode->MetaData.Category значение ((RootNode->Node.GetGroup() == NAME_None) || (bIsDefaultAnimGraph && RootNode->Node.GetGroup() == FAnimNode_Root::DefaultSharedGroup)) ? FText::GetEmpty() : FText::FromName(RootNode->Node.GetGroup())
1674     Перебор — for(UAnimGraphNode_LinkedInputPose* LinkedInputPoseNode : LinkedInputPoseNodes)
1677       Объявляет — TSharedPtr<FUserPinInfo> PosePinInfo = MakeShared<FUserPinInfo>();
1678       Записывает в PosePinInfo->PinType значение UAnimationGraphSchema::MakeLocalSpacePosePin()
1679       Записывает в PosePinInfo->PinName значение LinkedInputPoseNode->Node.Name
1680       Записывает в PosePinInfo->DesiredPinDirection значение EGPD_Output
1681       Вызывает EntryNode->UserDefinedPins.Add(PosePinInfo)
1684       Перебор — for(UEdGraphPin* LinkedInputPoseNodePin : LinkedInputPoseNode->Pins)
1686         Если (!LinkedInputPoseNodePin->bOrphanedPin && LinkedInputPoseNodePin->Direction == EGPD_Output && !UAnimationGraphSchema::IsPosePin(LinkedInputPoseNodePin->PinType))
1688           Объявляет — TSharedPtr<FUserPinInfo> ParameterPinInfo = MakeShared<FUserPinInfo>();
1689           Записывает в ParameterPinInfo->PinType значение LinkedInputPoseNodePin->PinType
1690           Записывает в ParameterPinInfo->PinName значение LinkedInputPoseNodePin->PinName
1691           Записывает в ParameterPinInfo->DesiredPinDirection значение EGPD_Output
1692           Вызывает EntryNode->UserDefinedPins.Add(ParameterPinInfo)
1696     Вызывает EntryNode->AllocateDefaultPins()
1698     Объявляет — UEdGraphPin* EntryExecPin = EntryNode->FindPinChecked(UEdGraphSchema_K2::PN_Then, EGPD_Output);
1700     Объявляет — UK2Node_FunctionResult* ResultNode = SpawnIntermediateNode<UK2Node_FunctionResult>(RootNode, StubGraph);
1701     Записывает в ResultNode->NodePosX значение 200
1704     Объявляет — TSharedPtr<FUserPinInfo> PinInfo = MakeShared<FUserPinInfo>();
1705     Записывает в PinInfo->PinType значение UAnimationGraphSchema::MakeLocalSpacePosePin()
1706     Записывает в PinInfo->PinName значение GraphToUseforSignature->GetFName()
1707     Записывает в PinInfo->DesiredPinDirection значение EGPD_Input
1708     Вызывает ResultNode->UserDefinedPins.Add(PinInfo)
1710     Вызывает ResultNode->AllocateDefaultPins()
1712     Объявляет — UEdGraphPin* ResultExecPin = ResultNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
1715     Вызывает EntryExecPin->MakeLinkTo(ResultExecPin)
1717   Иначе
1719     Вызывает MessageLog.Error(*LOCTEXT("NoRootNodeFound_Error", "Could not find a root node for the graph @@").ToString(), InGraph)
```

<a id="sym-996973"></a>

## FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions::__anona77d0f111202::__anona77d0f111302

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1604 · function

```
FAnimBlueprintCompilerContext::CreateAnimGraphStubFunctions::__anona77d0f111202::__anona77d0f111302(UEdGraph* InGraphToCheck)
```

Лямбда AST · строки 1604–1604

```
1604 Захват лямбды — [InGraph]
1604 Возвращает InGraphToCheck->GetFName() == InGraph->GetFName()
```

<a id="sym-996974"></a>

## FAnimBlueprintCompilerContext::DestroyAnimGraphStubFunctions

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1741 · function

```
void FAnimBlueprintCompilerContext::DestroyAnimGraphStubFunctions()
```

AST · строки 1741–1749

```
1743 Вызывает Blueprint->FunctionGraphs.RemoveAll([this](UEdGraph* InGraph) { return GeneratedStubGraphs.Contains(InGraph); })
1748 Вызывает GeneratedStubGraphs.Empty()
```

<a id="sym-996975"></a>

## FAnimBlueprintCompilerContext::DestroyAnimGraphStubFunctions::__anona77d0f111402

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1744 · function

```
FAnimBlueprintCompilerContext::DestroyAnimGraphStubFunctions::__anona77d0f111402(UEdGraph* InGraph)
```

Лямбда AST · строки 1744–1746

```
1743 Захват лямбды — [this]
1745 Возвращает GeneratedStubGraphs.Contains(InGraph)
```

<a id="sym-996976"></a>

## FAnimBlueprintCompilerContext::PrecompileFunction

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1751 · function

```
void FAnimBlueprintCompilerContext::PrecompileFunction(FKismetFunctionContext & Context,EInternalCompilerFlags InternalFlags)
```

AST · строки 1751–1778

```
1753 Вызывает Super::PrecompileFunction(Context, InternalFlags)
1755 Если (Context.Function)
1757   Объявляет — auto CompareEntryPointName = [Function = Context.Function](UEdGraph* InGraph) { if(InGraph) { TArray<UK2Node_FunctionEntry*> EntryPoints; InGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryPoints); if(EntryPoints.Num() == 1 && EntryPoints[0]) { return EntryPoints[0]->CustomGeneratedFunctionName == Function->GetFName(); } } return true; };
1772   Если (GeneratedStubGraphs.ContainsByPredicate(CompareEntryPointName))
1774     Вызывает Context.Function->SetMetaData(FBlueprintMetadata::MD_BlueprintInternalUseOnly, TEXT("true"))
1775     Вызывает Context.Function->SetMetaData(FBlueprintMetadata::MD_AnimBlueprintFunction, TEXT("true"))
```

<a id="sym-996977"></a>

## FAnimBlueprintCompilerContext::PrecompileFunction::__anona77d0f111502

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1759 · function

```
FAnimBlueprintCompilerContext::PrecompileFunction::__anona77d0f111502(UEdGraph* InGraph)
```

Лямбда AST · строки 1759–1770

```
1758 Захват лямбды — [Function = Context.Function]
1760 Если (InGraph)
1762   Объявляет — TArray<UK2Node_FunctionEntry*> EntryPoints;
1763   Вызывает InGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryPoints)
1764   Если (EntryPoints.Num() == 1 && EntryPoints[0])
1766     Возвращает EntryPoints[0]->CustomGeneratedFunctionName == Function->GetFName()
1769 Возвращает true
```

<a id="sym-996978"></a>

## FAnimBlueprintCompilerContext::SetCalculatedMetaDataAndFlags

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1780 · function

```
void FAnimBlueprintCompilerContext::SetCalculatedMetaDataAndFlags(UFunction * Function,UK2Node_FunctionEntry * EntryNode,const UEdGraphSchema_K2 * K2Schema)
```

AST · строки 1780–1808

```
1782 Вызывает Super::SetCalculatedMetaDataAndFlags(Function, EntryNode, K2Schema)
1784 Если (Function)
1786   Объявляет — auto CompareEntryPointName = [Function](UEdGraph* InGraph) { if(InGraph) { TArray<UK2Node_FunctionEntry*> EntryPoints; InGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryPoints); if(EntryPoints.Num() == 1 && EntryPoints[0]) { return EntryPoints[0]->CustomGeneratedFunctionName == Function->GetFName(); } } return true; };
1802   Если (GeneratedStubGraphs.ContainsByPredicate(CompareEntryPointName))
1804     Вызывает Function->SetMetaData(FBlueprintMetadata::MD_BlueprintInternalUseOnly, TEXT("true"))
1805     Вызывает Function->SetMetaData(FBlueprintMetadata::MD_AnimBlueprintFunction, TEXT("true"))
```

<a id="sym-996979"></a>

## FAnimBlueprintCompilerContext::SetCalculatedMetaDataAndFlags::__anona77d0f111602

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1788 · function

```
FAnimBlueprintCompilerContext::SetCalculatedMetaDataAndFlags::__anona77d0f111602(UEdGraph* InGraph)
```

Лямбда AST · строки 1788–1799

```
1787 Захват лямбды — [Function]
1789 Если (InGraph)
1791   Объявляет — TArray<UK2Node_FunctionEntry*> EntryPoints;
1792   Вызывает InGraph->GetNodesOfClass<UK2Node_FunctionEntry>(EntryPoints)
1793   Если (EntryPoints.Num() == 1 && EntryPoints[0])
1795     Возвращает EntryPoints[0]->CustomGeneratedFunctionName == Function->GetFName()
1798 Возвращает true
```

<a id="sym-996980"></a>

## FAnimBlueprintCompilerContext::AddAttributesToNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1810 · function

```
void FAnimBlueprintCompilerContext::AddAttributesToNode(UAnimGraphNode_Base * InNode,TArrayView<const FName> InAttributes) const
```

AST · строки 1810–1822

```
1812 Если (UAnimGraphNode_Base* OriginalNode = CastChecked<UAnimGraphNode_Base>(MessageLog.FindSourceObject(InNode)))
1814   Объявляет — TArray<FName>& AttributeSet = GetNewAnimBlueprintClass()->GetAnimBlueprintDebugData().NodeAttributes.FindOrAdd(OriginalNode);
1815   Вызывает AttributeSet.Reserve(AttributeSet.Num() + InAttributes.Num())
1817   Перебор — for(const FName& Attribute : InAttributes)
1819     Вызывает AttributeSet.AddUnique(Attribute)
```

<a id="sym-996981"></a>

## FAnimBlueprintCompilerContext::GetAttributesFromNode

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1824 · function

```
TArrayView<const FName> FAnimBlueprintCompilerContext::GetAttributesFromNode(UAnimGraphNode_Base * InNode) const
```

AST · строки 1824–1835

```
1826 Если (UAnimGraphNode_Base* OriginalNode = CastChecked<UAnimGraphNode_Base>(MessageLog.FindSourceObject(InNode)))
1828   Если (const TArray<FName>* AttributeSetPtr = GetNewAnimBlueprintClass()->GetAnimBlueprintDebugData().NodeAttributes.Find(OriginalNode))
1830     Возвращает MakeArrayView(*AttributeSetPtr)
1834 Возвращает TArrayView<const FName>()
```

<a id="sym-996982"></a>

## FAnimBlueprintCompilerContext::CreateUniqueVariable

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1837 · function

```
FProperty * FAnimBlueprintCompilerContext::CreateUniqueVariable(UObject * InForObject,const FEdGraphPinType & Type)
```

AST · строки 1837–1843

```
1839 Объявляет — const FString VariableName = ClassScopeNetNameMap.MakeValidName(InForObject);
1840 Объявляет — FProperty* Variable = CreateVariable(*VariableName, Type);
1841 Вызывает Variable->SetMetaData(FBlueprintMetadata::MD_Private, TEXT("true"))
1842 Возвращает Variable
```

<a id="sym-996983"></a>

## FAnimBlueprintCompilerContext::CreateStructVariable

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1845 · function

```
FProperty * FAnimBlueprintCompilerContext::CreateStructVariable(UScriptStruct * InStruct,const FName VarName,const FEdGraphPinType & VarType)
```

AST · строки 1845–1865

```
1847 Объявляет — FProperty* NewProperty = FKismetCompilerUtilities::CreatePropertyOnScope(InStruct, VarName, VarType, nullptr, CPF_None, Schema, MessageLog);
1848 Если (NewProperty != nullptr)
1850   Вызывает FKismetCompilerUtilities::LinkAddedProperty(InStruct, NewProperty)
1852 Иначе
1854   Вызывает MessageLog.Error( *FText::Format( LOCTEXT("VariableInvalidType_ErrorFmt", "The variable {0} declared in @@ has an invalid type {1}"), FText::FromName(VarName), UEdGraphSchema_K2::TypeToText(VarType) ).ToString(), Blueprint )
1864 Возвращает NewProperty
```

<a id="sym-996984"></a>

## FAnimBlueprintCompilerContext::AddFoldedPropertyRecord

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1867 · function

```
void FAnimBlueprintCompilerContext::AddFoldedPropertyRecord(UAnimGraphNode_Base * InAnimGraphNode,FStructProperty * InAnimNodeProperty,FProperty * InProperty,bool bInExposedOnPin,bool bInPinConnected,bool bInAlwaysDynamic)
```

AST · строки 1867–1890

```
1869 Объявляет — const bool bConstant = !bInAlwaysDynamic && (!bInExposedOnPin || (bInExposedOnPin && !bInPinConnected));
1871 Если (!InProperty->HasAnyPropertyFlags(CPF_EditorOnly))
1873   Вызывает MessageLog.Warning(*FString::Printf(TEXT("Property %s on @@ is foldable, but not editor only"), *InProperty->GetName()), InAnimGraphNode)
1877 Объявляет — TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord> Record = MakeShared<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>(InAnimGraphNode, InAnimNodeProperty, InProperty, bConstant);
1878 Объявляет — TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>& Array = NodeToFoldedPropertyRecordMap.FindOrAdd(InAnimGraphNode);
1879 Вызывает Array.Add(Record)
1882 Если (bConstant)
1884   Вызывает ConstantPropertyRecords.Add(Record)
1886 Иначе
1888   Вызывает MutablePropertyRecords.Add(Record)
```

<a id="sym-996985"></a>

## FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1892 · function

```
void FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords()
```

AST · строки 1892–2142

```
1894 Объявляет — UAnimBlueprintGeneratedClass* NewAnimBlueprintClass = GetNewAnimBlueprintClass();
1896 Если (ConstantPropertyRecords.Num() > 0)
1899   Вызывает check(NewAnimBlueprintConstants)
1901   Объявляет — auto GetRecordValue = [](const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& InRecord) { FStructProperty* AnimGraphNodeProperty = InRecord->AnimGraphNode->GetFNodeProperty(); check(AnimGraphNodeProperty->GetOwner<UClass>() && InRecord->AnimGraphNode->GetClass()->IsChildOf(AnimGraphNodeProperty->GetOwner<UClass>())); const void* Node = AnimGraphNodeProperty->ContainerPtrToValuePtr<void>(InRecord->AnimGraphNode); check(InRecord->Property->GetOwner<UStruct>() && AnimGraphNodeProperty->Struct->IsChildOf(InRecord->Property->GetOwner<UStruct>())); return InRecord->Property->ContainerPtrToValuePtr<void>(Node); };
1912   Цикл — for(int32 RecordIndex0 = 0; RecordIndex0 < ConstantPropertyRecords.Num(); ++RecordIndex0)
1914     Объявляет — const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record0 = ConstantPropertyRecords[RecordIndex0];
1915     Если (Record0->FoldIndex == INDEX_NONE)
1917       Объявляет — const void* Value0 = GetRecordValue(Record0);
1919       Цикл — for(int32 RecordIndex1 = RecordIndex0 + 1; RecordIndex1 < ConstantPropertyRecords.Num(); ++RecordIndex1)
1921         Объявляет — const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record1 = ConstantPropertyRecords[RecordIndex1];
1922         Если (Record1->FoldIndex == INDEX_NONE)
1924           Если (Record1->Property->SameType(Record0->Property))
1926             Объявляет — const void* Value1 = GetRecordValue(Record1);
1929             Если (Record0->Property->Identical(Value0, Value1))
1932               Записывает в Record1->FoldIndex значение RecordIndex0
1942 Объявляет — auto BuildDataArea = [this, NewAnimBlueprintClass](TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>& InRecords, UScriptStruct* InStruct) { int32 PropertyIndex = 0; if(InStruct) { const UAnimationGraphSchema* AnimationGraphSchema = GetDefault<UAnimationGraphSchema>(); FAnimBlueprintDebugData& AnimBlueprintDebugData = NewAnimBlueprintClass->GetAnimBlueprintDebugData(); for(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record : InRecords) { // Skip folded records if(Record->FoldIndex == INDEX_NONE) { FEdGraphPinType VariableType; if(AnimationGraphSchema->ConvertPropertyToPinType(Record->Property, VariableType)) { // Patch into sparse class data TStringBuilder<64> PropertyNameStringBuilder; // Add prefix for internal use PropertyNameStringBuilder.Append(TEXT("__")); // If we are an object property, we should be named according to the underlying class type to avoid // warnings if we tagged-property-serialize a colliding name with an updated struct layout if(const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Record->Property)) { PropertyNameStringBuilder.Append(ObjectProperty->PropertyClass->GetName()); } else { PropertyNameStringBuilder.Append(Record->Property->GetClass()->GetName()); } const FName PropertyName = FName(PropertyNameStringBuilder.ToString(), InRecords.Num() - 1 - PropertyIndex); Record->GeneratedProperty = CreateStructVariable(InStruct, PropertyName, VariableType); if (Record->GeneratedProperty == nullptr) { MessageLog.Error(*FString::Printf(TEXT("Property %s on node @@ could not be patched into data area."), *Record->Property->GetName()), Record->AnimGraphNode); } else { // Propagate some relevant property flags Record->GeneratedProperty->SetPropertyFlags(Record->Property->GetPropertyFlags() & CPF_EditFixedSize); // Properties need to be BP visible to allow them to be set by the generated exec chains in CreateEvaluationHandlerForNode Record->GeneratedProperty->SetPropertyFlags(CPF_BlueprintVisible); Record->PropertyIndex = PropertyIndex++; // Get the source graph node of the given one as the debug utilities and other users of the graph pin to folded property map // are working with the source graph nodes. UEdGraphNode* GraphNode = CastChecked<UEdGraphNode>(MessageLog.FindSourceObject(Record->AnimGraphNode)); if (GraphNode) { UEdGraphPin* GraphPin = GraphNode->FindPin(Record->Property->GetName()); if (GraphPin) { // Link the graph pin with the generated (folded) property. AnimBlueprintDebugData.GraphPinToFoldedPropertyMap.Add(GraphPin, Record->GeneratedProperty); // Also add all linked pins directly here. This is needed for pins on nodes that are not processed by the compiler as e.g. get variable nodes. for (UEdGraphPin* LinkedToPin : GraphPin->LinkedTo) { AnimBlueprintDebugData.GraphPinToFoldedPropertyMap.Add(LinkedToPin, Record->GeneratedProperty); } } } } } else { MessageLog.Error(*FString::Printf(TEXT("Property %s on node @@ could not be patched into data area."), *Record->Property->GetName()), Record->AnimGraphNode); } } } if(InRecords.Num() > 0) { InStruct->StaticLink(true); } } return PropertyIndex; };
2028 Объявляет — const int32 NumConstantProperties = BuildDataArea(ConstantPropertyRecords, NewAnimBlueprintConstants);
2031 Если (ConstantPropertyRecords.Num() > 0)
2033   Вызывает NewAnimBlueprintClass->SetSparseClassDataStruct(NewAnimBlueprintConstants)
2036 Объявляет — const int32 NumMutableProperties = BuildDataArea(MutablePropertyRecords, NewAnimBlueprintMutables);
2039 Если (MutablePropertyRecords.Num() > 0)
2041   Объявляет — const FName MutablesStructName("__AnimBlueprintMutables");
2042   Объявляет — FEdGraphPinType MutablesPinType;
2043   Записывает в MutablesPinType.PinCategory значение UAnimationGraphSchema::PC_Struct
2044   Записывает в MutablesPinType.PinSubCategoryObject значение MakeWeakObjectPtr(NewAnimBlueprintMutables)
2045   Записывает в NewMutablesProperty значение CastFieldChecked<FStructProperty>(CreateVariable(MutablesStructName, MutablesPinType))
2046   Вызывает NewMutablesProperty->SetMetaData(TEXT("BlueprintCompilerGeneratedDefaults"), TEXT("true"))
2048 Иначе
2051   Вызывает NewAnimBlueprintMutables->MarkAsGarbage()
2055 Вызывает NewAnimBlueprintClass->AnimNodeData.Empty()
2056 Вызывает NewAnimBlueprintClass->AnimNodeData.SetNum(AllocatedAnimNodeIndices.Num())
2057 Вызывает NewAnimBlueprintClass->NodeTypeMap.Empty()
2060 Перебор — for(const TPair<int32, FProperty*>& IndexPropertyPair : AllocatedPropertiesByIndex)
2062   Объявляет — int32 NodeIndex = AllocatedPropertiesByIndex.Num() - 1 - IndexPropertyPair.Key;
2063   Объявляет — FStructProperty* NodeStructProperty = CastFieldChecked<FStructProperty>(IndexPropertyPair.Value);
2064   Объявляет — const UScriptStruct* Struct = NodeStructProperty->Struct;
2065   Объявляет — const FAnimNodeStructData AnimNodeStructData = NewAnimBlueprintClass->NodeTypeMap.Add(Struct, FAnimNodeStructData(Struct));
2066   Объявляет — const int32 NumProperties = AnimNodeStructData.GetNumProperties();
2069   Объявляет — const UScriptStruct* SuperStruct = Cast<UScriptStruct>(Struct->GetSuperStruct());
2070   Цикл с условием — while(SuperStruct)
2072     Вызывает NewAnimBlueprintClass->NodeTypeMap.Add(SuperStruct, FAnimNodeStructData(SuperStruct))
2073     Записывает в SuperStruct значение Cast<UScriptStruct>(SuperStruct->GetSuperStruct())
2076   Объявляет — FAnimNodeData& NodeData = NewAnimBlueprintClass->AnimNodeData[NodeIndex];
2077   Записывает в NodeData.AnimClassInterface значение NewAnimBlueprintClass
2078   Записывает в NodeData.NodeIndex значение NodeIndex
2079   Вызывает check(NumProperties >= 0)
2080   Вызывает NodeData.Entries.SetNum(NumProperties)
2081   Перебор — for(uint32& Entry : NodeData.Entries)
2083     Записывает в Entry значение ANIM_NODE_DATA_INVALID_ENTRY
2087 Объявляет — auto BuildAnimNodeData = [this, &NewAnimBlueprintClass](const TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>& InRecords, int32 InTotalPropertyCount) { const int32 NumNodes = AllocatedAnimNodeIndices.Num(); for(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record : InRecords) { int32 NodeIndex = NumNodes - 1 - AllocatedAnimNodeIndices.FindChecked(Record->AnimGraphNode); FAnimNodeData& NodeData = NewAnimBlueprintClass->AnimNodeData[NodeIndex]; int32 PropertyIndex = Record->PropertyIndex; if(Record->FoldIndex != INDEX_NONE) { PropertyIndex = InRecords[Record->FoldIndex]->PropertyIndex; } check(PropertyIndex >= 0 && PropertyIndex < InTotalPropertyCount); PropertyIndex = InTotalPropertyCount - 1 - PropertyIndex; uint32 PropertyEntry = PropertyIndex; if(!Record->bIsOnClass) { PropertyEntry |= ANIM_NODE_DATA_INSTANCE_DATA_FLAG; } const FAnimNodeStructData& AnimNodeStructData = NewAnimBlueprintClass->NodeTypeMap.FindChecked(Record->AnimNodeProperty->Struct); const int32 EntryIndex = AnimNodeStructData.GetPropertyIndex(Record->Property->GetFName()); NodeData.Entries[EntryIndex] = PropertyEntry; } };
2117 Вызывает BuildAnimNodeData(ConstantPropertyRecords, NumConstantProperties)
2118 Вызывает BuildAnimNodeData(MutablePropertyRecords, NumMutableProperties)
2120 Объявляет — const int32 NumNodes = AllocatedAnimNodeIndices.Num();
2123 Перебор — for(const TPair<UAnimGraphNode_Base*, int32>& GraphNodeIndexPair : AllocatedAnimNodeIndices)
2125   Объявляет — UAnimGraphNode_Base* AnimGraphNode = GraphNodeIndexPair.Key;
2126   Объявляет — const int32 NodeIndex = NumNodes - 1 - GraphNodeIndexPair.Value;
2127   Объявляет — FAnimNodeData& NodeData = NewAnimBlueprintClass->AnimNodeData[NodeIndex];
2128   Объявляет — UClass* ClassToUse = AnimGraphNode->GetBlueprintClassFromNode();
2129   Если (AnimGraphNode->InitialUpdateFunction.ResolveMember<UFunction>(ClassToUse))
2131     Вызывает NodeData.SetNodeFlags(EAnimNodeDataFlags::HasInitialUpdateFunction)
2133   Если (AnimGraphNode->UpdateFunction.ResolveMember<UFunction>(ClassToUse))
2135     Вызывает NodeData.SetNodeFlags(EAnimNodeDataFlags::HasUpdateFunction)
2137   Если (AnimGraphNode->BecomeRelevantFunction.ResolveMember<UFunction>(ClassToUse))
2139     Вызывает NodeData.SetNodeFlags(EAnimNodeDataFlags::HasBecomeRelevantFunction)
```

<a id="sym-996986"></a>

## FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords::__anona77d0f111702

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1902 · function

```
FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords::__anona77d0f111702(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& InRecord)
```

Лямбда AST · строки 1902–1909

```
1901 Захват лямбды — []
1903 Объявляет — FStructProperty* AnimGraphNodeProperty = InRecord->AnimGraphNode->GetFNodeProperty();
1905 Вызывает check(AnimGraphNodeProperty->GetOwner<UClass>() && InRecord->AnimGraphNode->GetClass()->IsChildOf(AnimGraphNodeProperty->GetOwner<UClass>()))
1906 Объявляет — const void* Node = AnimGraphNodeProperty->ContainerPtrToValuePtr<void>(InRecord->AnimGraphNode);
1907 Вызывает check(InRecord->Property->GetOwner<UStruct>() && AnimGraphNodeProperty->Struct->IsChildOf(InRecord->Property->GetOwner<UStruct>()))
1908 Возвращает InRecord->Property->ContainerPtrToValuePtr<void>(Node)
```

<a id="sym-996987"></a>

## FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords::__anona77d0f111802

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 1943 · function

```
FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords::__anona77d0f111802(TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>& InRecords, UScriptStruct* InStruct)
```

Лямбда AST · строки 1943–2025

```
1942 Захват лямбды — [this, NewAnimBlueprintClass]
1944 Объявляет — int32 PropertyIndex = 0;
1946 Если (InStruct)
1948   Объявляет — const UAnimationGraphSchema* AnimationGraphSchema = GetDefault<UAnimationGraphSchema>();
1949   Объявляет — FAnimBlueprintDebugData& AnimBlueprintDebugData = NewAnimBlueprintClass->GetAnimBlueprintDebugData();
1951   Перебор — for(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record : InRecords)
1954     Если (Record->FoldIndex == INDEX_NONE)
1956       Объявляет — FEdGraphPinType VariableType;
1957       Если (AnimationGraphSchema->ConvertPropertyToPinType(Record->Property, VariableType))
1960         Объявляет — TStringBuilder<64> PropertyNameStringBuilder;
1963         Вызывает PropertyNameStringBuilder.Append(TEXT("__"))
1967         Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Record->Property))
1969           Вызывает PropertyNameStringBuilder.Append(ObjectProperty->PropertyClass->GetName())
1971         Иначе
1973           Вызывает PropertyNameStringBuilder.Append(Record->Property->GetClass()->GetName())
1976         Объявляет — const FName PropertyName = FName(PropertyNameStringBuilder.ToString(), InRecords.Num() - 1 - PropertyIndex);
1977         Записывает в Record->GeneratedProperty значение CreateStructVariable(InStruct, PropertyName, VariableType)
1978         Если (Record->GeneratedProperty == nullptr)
1980           Вызывает MessageLog.Error(*FString::Printf(TEXT("Property %s on node @@ could not be patched into data area."), *Record->Property->GetName()), Record->AnimGraphNode)
1982         Иначе
1985           Вызывает Record->GeneratedProperty->SetPropertyFlags(Record->Property->GetPropertyFlags() & CPF_EditFixedSize)
1988           Вызывает Record->GeneratedProperty->SetPropertyFlags(CPF_BlueprintVisible)
1989           Записывает в Record->PropertyIndex значение PropertyIndex++
1993           Объявляет — UEdGraphNode* GraphNode = CastChecked<UEdGraphNode>(MessageLog.FindSourceObject(Record->AnimGraphNode));
1994           Если (GraphNode)
1996             Объявляет — UEdGraphPin* GraphPin = GraphNode->FindPin(Record->Property->GetName());
1997             Если (GraphPin)
2000               Вызывает AnimBlueprintDebugData.GraphPinToFoldedPropertyMap.Add(GraphPin, Record->GeneratedProperty)
2003               Перебор — for (UEdGraphPin* LinkedToPin : GraphPin->LinkedTo)
2005                 Вызывает AnimBlueprintDebugData.GraphPinToFoldedPropertyMap.Add(LinkedToPin, Record->GeneratedProperty)
2011       Иначе
2013         Вызывает MessageLog.Error(*FString::Printf(TEXT("Property %s on node @@ could not be patched into data area."), *Record->Property->GetName()), Record->AnimGraphNode)
2018   Если (InRecords.Num() > 0)
2020     Вызывает InStruct->StaticLink(true)
2024 Возвращает PropertyIndex
```

<a id="sym-996988"></a>

## FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords::__anona77d0f111902

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 2088 · function

```
FAnimBlueprintCompilerContext::ProcessFoldedPropertyRecords::__anona77d0f111902(const TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>& InRecords, int32 InTotalPropertyCount)
```

Лямбда AST · строки 2088–2115

```
2087 Захват лямбды — [this, &NewAnimBlueprintClass]
2089 Объявляет — const int32 NumNodes = AllocatedAnimNodeIndices.Num();
2091 Перебор — for(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record : InRecords)
2093   Объявляет — int32 NodeIndex = NumNodes - 1 - AllocatedAnimNodeIndices.FindChecked(Record->AnimGraphNode);
2095   Объявляет — FAnimNodeData& NodeData = NewAnimBlueprintClass->AnimNodeData[NodeIndex];
2097   Объявляет — int32 PropertyIndex = Record->PropertyIndex;
2098   Если (Record->FoldIndex != INDEX_NONE)
2100     Записывает в PropertyIndex значение InRecords[Record->FoldIndex]->PropertyIndex
2102   Вызывает check(PropertyIndex >= 0 && PropertyIndex < InTotalPropertyCount)
2103   Записывает в PropertyIndex значение InTotalPropertyCount - 1 - PropertyIndex
2105   Объявляет — uint32 PropertyEntry = PropertyIndex;
2106   Если (!Record->bIsOnClass)
2108     Обновляет PropertyEntry операцией |= с ANIM_NODE_DATA_INSTANCE_DATA_FLAG
2111   Объявляет — const FAnimNodeStructData& AnimNodeStructData = NewAnimBlueprintClass->NodeTypeMap.FindChecked(Record->AnimNodeProperty->Struct);
2112   Объявляет — const int32 EntryIndex = AnimNodeStructData.GetPropertyIndex(Record->Property->GetFName());
2113   Записывает в NodeData.Entries[EntryIndex] значение PropertyEntry
```

<a id="sym-996989"></a>

## FAnimBlueprintCompilerContext::IsAnimGraphNodeFolded

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 2144 · function

```
bool FAnimBlueprintCompilerContext::IsAnimGraphNodeFolded(UAnimGraphNode_Base * InNode) const
```

AST · строки 2144–2147

```
2146 Возвращает NodeToFoldedPropertyRecordMap.Find(InNode) != nullptr
```

<a id="sym-996990"></a>

## FAnimBlueprintCompilerContext::GetFoldedPropertyRecord

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 2149 · function

```
const IAnimBlueprintCompilationContext::FFoldedPropertyRecord * FAnimBlueprintCompilerContext::GetFoldedPropertyRecord(UAnimGraphNode_Base * InNode,FName InPropertyName) const
```

AST · строки 2149–2163

```
2151 Если (const TArray<TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>>* FoundRecordsPtr = NodeToFoldedPropertyRecordMap.Find(InNode))
2153   Перебор — for(const TSharedRef<IAnimBlueprintCompilationContext::FFoldedPropertyRecord>& Record : *FoundRecordsPtr)
2155     Если (Record->Property->GetFName() == InPropertyName)
2157       Возвращает &Record.Get()
2162 Возвращает nullptr
```

<a id="sym-996991"></a>

## FAnimBlueprintCompilerContext::PreCompileUpdateBlueprintOnLoad

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.cpp, строка 2165 · function

```
void FAnimBlueprintCompilerContext::PreCompileUpdateBlueprintOnLoad(UBlueprint * BP)
```

AST · строки 2165–2174

```
2167 Если (UAnimBlueprint* AnimBP = Cast<UAnimBlueprint>(BP))
2169   Если (AnimBP->GetLinkerCustomVersion(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::AnimBlueprintSubgraphFix)
2171     Вызывает AnimationEditorUtils::RegenerateSubGraphArrays(AnimBP)
```

<a id="sym-996992"></a>

## FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 55 · prototype

```
FAnimBlueprintCompilerContext::FAnimBlueprintCompilerContext(UAnimBlueprint * SourceSketch,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompileOptions)
```

[Разбор связанной реализации](symbols-0997.md#sym-996920)

<a id="sym-996993"></a>

## FAnimBlueprintCompilerContext::~FAnimBlueprintCompilerContext

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 56 · prototype

```
FAnimBlueprintCompilerContext::~FAnimBlueprintCompilerContext()
```

[Разбор связанной реализации](symbols-0997.md#sym-996923)

<a id="sym-996994"></a>

## FAnimBlueprintCompilerContext::CreateClassVariablesFromBlueprint

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 60 · prototype

```
void FAnimBlueprintCompilerContext::CreateClassVariablesFromBlueprint()
```

[Разбор связанной реализации](symbols-0997.md#sym-996926)

Комментарий исходника

```
Implementation of FKismetCompilerContext interface
```

<a id="sym-996995"></a>

## FAnimBlueprintCompilerContext::CreateSchema

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 61 · prototype

```
UEdGraphSchema_K2 * FAnimBlueprintCompilerContext::CreateSchema()
```

[Разбор связанной реализации](symbols-0997.md#sym-996928)

<a id="sym-996996"></a>

## FAnimBlueprintCompilerContext::MergeUbergraphPagesIn

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 62 · prototype

```
void FAnimBlueprintCompilerContext::MergeUbergraphPagesIn(UEdGraph * Ubergraph)
```

[Разбор связанной реализации](symbols-0997.md#sym-996951)

<a id="sym-996997"></a>

## FAnimBlueprintCompilerContext::ProcessOneFunctionGraph

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 63 · prototype

```
void FAnimBlueprintCompilerContext::ProcessOneFunctionGraph(UEdGraph * SourceGraph,bool bInternalFunction=false)
```

[Разбор связанной реализации](symbols-0997.md#sym-996955)

<a id="sym-996998"></a>

## FAnimBlueprintCompilerContext::SpawnNewClass

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 64 · prototype

```
void FAnimBlueprintCompilerContext::SpawnNewClass(const FString & NewClassName)
```

[Разбор связанной реализации](symbols-0997.md#sym-996960)

<a id="sym-996999"></a>

## FAnimBlueprintCompilerContext::OnNewClassSet

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 65 · prototype

```
void FAnimBlueprintCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * ClassToUse)
```

[Разбор связанной реализации](symbols-0997.md#sym-996963)

<a id="sym-997000"></a>

## FAnimBlueprintCompilerContext::OnPostCDOCompiled

Source/Editor/AnimGraph/Private/AnimBlueprintCompiler.h, строка 66 · prototype

```
void FAnimBlueprintCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-0997.md#sym-996962)

