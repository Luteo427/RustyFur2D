# Записи 228001–229000

[По модулям](README.md) · [Предыдущий том](symbols-0228.md) · [Следующий том](symbols-0230.md)

<a id="sym-228001"></a>

## UConversationContextHelpers::ReturnToLastClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 222 · function

```
FConversationTaskResult UConversationContextHelpers::ReturnToLastClientChoice(const FConversationContext & Context)
```

AST · строки 222–229

```
224 Ветка препроцессора — #if WITH_SERVER_CODE
225   Возвращает FConversationTaskResult::ReturnToLastClientChoice()
226   Ветка препроцессора — #else
227     Возвращает FConversationTaskResult()
```

<a id="sym-228002"></a>

## UConversationContextHelpers::ReturnToCurrentClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 231 · function

```
FConversationTaskResult UConversationContextHelpers::ReturnToCurrentClientChoice(const FConversationContext & Context)
```

AST · строки 231–238

```
233 Ветка препроцессора — #if WITH_SERVER_CODE
234   Возвращает FConversationTaskResult::ReturnToCurrentClientChoice()
235   Ветка препроцессора — #else
236     Возвращает FConversationTaskResult()
```

<a id="sym-228003"></a>

## UConversationContextHelpers::ReturnToConversationStart

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 240 · function

```
FConversationTaskResult UConversationContextHelpers::ReturnToConversationStart(const FConversationContext & Context)
```

AST · строки 240–247

```
242 Ветка препроцессора — #if WITH_SERVER_CODE
243   Возвращает FConversationTaskResult::ReturnToConversationStart()
244   Ветка препроцессора — #else
245     Возвращает FConversationTaskResult()
```

<a id="sym-228004"></a>

## UConversationContextHelpers::AbortConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 249 · function

```
FConversationTaskResult UConversationContextHelpers::AbortConversation(const FConversationContext & Context)
```

AST · строки 249–256

```
251 Ветка препроцессора — #if WITH_SERVER_CODE
252   Возвращает FConversationTaskResult::AbortConversation()
253   Ветка препроцессора — #else
254     Возвращает FConversationTaskResult()
```

<a id="sym-228005"></a>

## UConversationContextHelpers::CanConversationContinue

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 258 · function

```
bool UConversationContextHelpers::CanConversationContinue(const FConversationTaskResult & ConversationTasResult)
```

Возвращает результат ConversationTasResult.CanConversationContinue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ConversationTasResult.CanConversationContinue()
```

<a id="sym-228006"></a>

## UConversationContextHelpers::FindConversationComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationContext.cpp, строка 263 · function

```
UConversationParticipantComponent * UConversationContextHelpers::FindConversationComponent(AActor * Actor)
```

AST · строки 263–271

```
265 Если (Actor != nullptr)
267   Возвращает Actor->FindComponentByClass<UConversationParticipantComponent>()
270 Возвращает nullptr
```

<a id="sym-228007"></a>

## UConversationDatabase::UConversationDatabase

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 23 · function

```
UConversationDatabase::UConversationDatabase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-228008"></a>

## UConversationDatabase::PostDuplicate

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 29 · function

```
void UConversationDatabase::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 29–45

```
31 Вызывает Super::PostDuplicate(bDuplicateForPIE)
35 Перебор — for (UEdGraph* Graph : SourceGraphs)
37   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
39     Вызывает Node->CreateNewGuid()
```

<a id="sym-228009"></a>

## UConversationDatabase::GetDebugParticipantColor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 48 · function

```
FLinearColor UConversationDatabase::GetDebugParticipantColor(FGameplayTag ParticipantID) const
```

AST · строки 48–59

```
50 Перебор — for (const FCommonDialogueBankParticipant& Speaker : Speakers)
52   Если (Speaker.ParticipantName == ParticipantID)
54     Возвращает Speaker.NodeTint
58 Возвращает FLinearColor(0.15f, 0.15f, 0.15f)
```

<a id="sym-228010"></a>

## UConversationDatabase::PreSave

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 62 · function

```
void UConversationDatabase::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

Передаёт управление Super::PreSave с аргументами ObjectSaveContext. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-228011"></a>

## UConversationDatabase::IsDataValid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 67 · function

```
EDataValidationResult UConversationDatabase::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 67–119

```
69 Объявляет — EDataValidationResult SuperResult = Super::IsDataValid(Context);
71 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
72 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
74 Объявляет — FAssetRegistrySerializationOptions SaveOptions;
75 Вызывает AssetRegistry.InitializeSerializationOptions(SaveOptions)
77 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
79 Если (SaveOptions.bUseAssetRegistryTagsAllowListInsteadOfDenyList)
81   Объявляет — const TSet<FName>* CookedAssetTagsForConversations = SaveOptions.CookFilterlistTagsByClass.Find(UConversationDatabase::StaticClass()->GetClassPathName());
82   Если (CookedAssetTagsForConversations == nullptr || !CookedAssetTagsForConversations->Contains(GET_MEMBER_NAME_CHECKED(UConversationDatabase, EntryTags)))
84     Вызывает Context.AddError(FText::Format(LOCTEXT("Missing_EntryTags", "Missing from DefaultEngine.ini, {0}"), FText::FromString(TEXT("+CookedTagsWhitelist=(Class=ConversationDatabase,Tag=EntryTags)"))) )
88     Записывает в Result значение EDataValidationResult::Invalid
90   Если (CookedAssetTagsForConversations == nullptr || !CookedAssetTagsForConversations->Contains(GET_MEMBER_NAME_CHECKED(UConversationDatabase, ExitTags)))
92     Вызывает Context.AddError(FText::Format(LOCTEXT("Missing_ExitTags", "Missing from DefaultEngine.ini, {0}"), FText::FromString(TEXT("+CookedTagsWhitelist=(Class=ConversationDatabase,Tag=ExitTags)"))) )
96     Записывает в Result значение EDataValidationResult::Invalid
98   Если (CookedAssetTagsForConversations == nullptr || !CookedAssetTagsForConversations->Contains(GET_MEMBER_NAME_CHECKED(UConversationDatabase, InternalNodeIds)))
100     Вызывает Context.AddError(FText::Format(LOCTEXT("Missing_InternalNodeIds", "Missing from DefaultEngine.ini, {0}"), FText::FromString(TEXT("+CookedTagsWhitelist=(Class=ConversationDatabase,Tag=InternalNodeIds)"))) )
104     Записывает в Result значение EDataValidationResult::Invalid
106   Если (CookedAssetTagsForConversations == nullptr || !CookedAssetTagsForConversations->Contains(GET_MEMBER_NAME_CHECKED(UConversationDatabase, LinkedToNodeIds)))
108     Вызывает Context.AddError(FText::Format(LOCTEXT("Missing_LinkedToNodeIds", "Missing from DefaultEngine.ini, {0}"), FText::FromString(TEXT("+CookedTagsWhitelist=(Class=ConversationDatabase,Tag=LinkedToNodeIds)"))) )
112     Записывает в Result значение EDataValidationResult::Invalid
116 Объявляет — EDataValidationResult OutBoundResult = ValidateOutBoundConnections(Context);
118 Возвращает CombineDataValidationResults(SuperResult, CombineDataValidationResults(Result, OutBoundResult))
```

<a id="sym-228012"></a>

## UConversationDatabase::ValidateOutBoundConnections

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 121 · function

```
EDataValidationResult UConversationDatabase::ValidateOutBoundConnections(class FDataValidationContext & Context) const
```

AST · строки 121–146

```
123 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
124 Перебор — for (const TPair<FGuid, TObjectPtr<UConversationNode>>& Node : FullNodeMap)
126   Если (const UConversationNodeWithLinks* ConversationNode = Cast<UConversationNodeWithLinks>(Node.Value))
128     Перебор — for (const FGuid& OtherNodeGuid : ConversationNode->OutputConnections)
130       Если (const UConversationNodeWithLinks* OtherConversationNode = Cast<UConversationNodeWithLinks>(FullNodeMap[OtherNodeGuid]))
132         Объявляет — FText ErrorMessage;
133         Если (!ConversationNode->IsOutBoundConnectionAllowed(OtherConversationNode, ErrorMessage))
135           Вызывает Context.AddError(FText::Format(LOCTEXT("OutBoundConnectionError", "({0}) -> ({1}) : {2}"), ConversationNode->GetDisplayNameText(), OtherConversationNode->GetDisplayNameText(), ErrorMessage))
138           Записывает в Result значение EDataValidationResult::Invalid
145 Возвращает Result
```

<a id="sym-228013"></a>

## UConversationDatabase::GetGuidFromNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 150 · function

```
FGuid UConversationDatabase::GetGuidFromNode(const UConversationNode * NodeToFind) const
```

AST · строки 150–160

```
152 Перебор — for (const TPair<FGuid, TObjectPtr<UConversationNode>>& Node : FullNodeMap)
154   Если (Node.Value == NodeToFind)
156     Возвращает Node.Key
159 Возвращает FGuid()
```

<a id="sym-228014"></a>

## UConversationDatabase::GetSourceGraphNodeFromGuid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationDatabase.cpp, строка 162 · function

```
TObjectPtr<UEdGraphNode> UConversationDatabase::GetSourceGraphNodeFromGuid(FGuid NodeToFind) const
```

AST · строки 162–175

```
164 Перебор — for (const TObjectPtr<UEdGraph>& Graph : SourceGraphs)
166   Перебор — for (TObjectPtr<UEdGraphNode>& Node : Graph->Nodes)
168     Если (Node->NodeGuid == NodeToFind)
170       Возвращает Node
174 Возвращает TObjectPtr<UEdGraphNode>()
```

<a id="sym-228015"></a>

## UConversationEntryPointNode::GetIdentifier

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationEntryPointNode.cpp, строка 7 · function

```
FString UConversationEntryPointNode::GetIdentifier()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает FString()
```

<a id="sym-228016"></a>

## UE::ConversationCommon::Private::FindBranchOrderFromChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 25 · function

```
EConversationNodeBranchOrder UE::ConversationCommon::Private::FindBranchOrderFromChoice(const FConversationContext & Context,const FConversationChoiceReference & PreviousNode)
```

AST · строки 25–33

```
27 Если (const UConversationTaskNode* ConversationNode = Cast<UConversationTaskNode>(PreviousNode.NodeReference.TryToResolve(Context)))
29   Возвращает ConversationNode->BranchOrder
32 Возвращает EConversationNodeBranchOrder::Random
```

<a id="sym-228017"></a>

## UConversationInstance::UConversationInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 40 · function

```
UConversationInstance::UConversationInstance()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-228018"></a>

## UConversationInstance::GetWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 44 · function

```
UWorld * UConversationInstance::GetWorld() const
```

AST · строки 44–47

```
46 Возвращает GetTypedOuter<UWorld>()
```

<a id="sym-228019"></a>

## UConversationInstance::ServerRemoveParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 51 · function

```
void UConversationInstance::ServerRemoveParticipant(const FGameplayTag & ParticipantID,const FConversationParticipants & PreservedParticipants)
```

AST · строки 51–68

```
53 Цикл — for (auto It = Participants.List.CreateIterator(); It; ++It)
55   Если (It->ParticipantID == ParticipantID)
57     Если (UConversationParticipantComponent* OldParticipant = It->GetParticipantComponent())
59       Если (bConversationStarted)
61         Вызывает OldParticipant->ServerNotifyConversationEnded(this, PreservedParticipants)
64     Вызывает It.RemoveCurrent()
65     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-228020"></a>

## UConversationInstance::ServerAssignParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 70 · function

```
void UConversationInstance::ServerAssignParticipant(const FGameplayTag & ParticipantID,AActor * ParticipantActor)
```

AST · строки 70–96

```
72 Если (!ParticipantID.IsValid() || (ParticipantActor == nullptr))
74   Вызывает UE_LOGF(LogCommonConversationRuntime, Error, "AConversationInstance::ServerAssignParticipant(ID=%ls, Actor=%ls) passed bad arguments", *ParticipantID.ToString(), *GetPathNameSafe(ParticipantActor))
76   Завершает вызов без значения
79 Вызывает ServerRemoveParticipant(ParticipantID, Participants)
81 Объявляет — FConversationParticipantEntry NewEntry;
82 Записывает в NewEntry.ParticipantID значение ParticipantID
83 Записывает в NewEntry.Actor значение ParticipantActor
84 Вызывает Participants.List.Add(NewEntry)
86 Если (bConversationStarted)
88   Если (UConversationParticipantComponent* ParticipantComponent = NewEntry.GetParticipantComponent())
90     Вызывает ParticipantComponent->ServerNotifyConversationStarted(this, ParticipantID)
94 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Conversation %ls assigned participant ID=%ls to Actor=%ls", *GetName(), *ParticipantID.ToString(), *GetPathNameSafe(ParticipantActor))
```

<a id="sym-228021"></a>

## UConversationInstance::ServerStartConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 98 · function

```
void UConversationInstance::ServerStartConversation(const FGameplayTag & EntryPoint,const UConversationDatabase * Graph,const FString & EntryPointIdentifier)
```

AST · строки 98–153

```
100 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Conversation %ls starting at %ls with %d participants", *GetName(), *EntryPoint.ToString(), Participants.List.Num())
103 Вызывает ResetConversationProgress()
104 Записывает в StartingEntryGameplayTag значение EntryPoint
105 Записывает в ActiveConversationGraph значение Graph
107 Объявляет — UConversationRegistry* ConversationRegistry = UConversationRegistry::GetFromWorld(GetWorld());
109 Объявляет — TArray<FGuid> PotentialStartingPoints = ConversationRegistry->GetOutputLinkGUIDs(Graph, EntryPoint, EntryPointIdentifier);
110 Если (PotentialStartingPoints.Num() == 0)
112   Вызывает UE_LOGF(LogCommonConversationRuntime, Warning, "Entry point %ls did not exist or had no destination entries; conversation aborted", *EntryPoint.ToString())
113   Вызывает ServerAbortConversation()
114   Завершает вызов без значения
116 Иначе
118   Объявляет — TArray<FGuid> LegalStartingPoints = DetermineBranches(PotentialStartingPoints, EConversationRequirementResult::FailedButVisible);
120   Если (LegalStartingPoints.Num() == 0)
122     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "All branches from entry point %ls are disabled, conversation aborted", *EntryPoint.ToString())
123     Вызывает ServerAbortConversation()
124     Завершает вызов без значения
126   Иначе
128     Объявляет — const int32 StartingIndex = ChooseBranchIndex(EConversationNodeBranchOrder::Random, LegalStartingPoints.Num());
130     Объявляет — FConversationBranchPoint StartingPoint;
131     Записывает в StartingPoint.ClientChoice.ChoiceReference значение FConversationChoiceReference(LegalStartingPoints[StartingIndex])
133     Записывает в StartingBranchPoint значение StartingPoint
134     Записывает в CurrentBranchPoint значение StartingPoint
136     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Chosing branch index %d to %ls (of %d legal branches) from entry point %ls", StartingIndex, *CurrentBranchPoint.ClientChoice.ChoiceReference.ToString(), LegalStartingPoints.Num(), *EntryPoint.ToString())
141 Перебор — for (const FConversationParticipantEntry& ParticipantEntry : Participants.List)
143   Если (UConversationParticipantComponent* ParticipantComponent = ParticipantEntry.GetParticipantComponent())
145     Вызывает ParticipantComponent->ServerNotifyConversationStarted(this, ParticipantEntry.ParticipantID)
149 Записывает в bConversationStarted значение true
150 Вызывает OnAllParticipantsNotifiedOfStart.Broadcast(this)
152 Вызывает TryStartingConversation()
```

<a id="sym-228022"></a>

## UConversationInstance::AreAllParticipantsReadyToConverse

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 155 · function

```
bool UConversationInstance::AreAllParticipantsReadyToConverse() const
```

AST · строки 155–171

```
157 Объявляет — bool bEveryoneReady = true;
158 Перебор — for (const FConversationParticipantEntry& ParticipantEntry : Participants.List)
160   Если (UConversationParticipantComponent* ParticipantComponent = ParticipantEntry.GetParticipantComponent())
162     Если (!ParticipantComponent->ServerIsReadyToConverse())
164       Вызывает ParticipantComponent->ServerGetReadyToConverse()
165       Записывает в bEveryoneReady значение false
170 Возвращает bEveryoneReady
```

<a id="sym-228023"></a>

## UConversationInstance::TryStartingConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 173 · function

```
void UConversationInstance::TryStartingConversation()
```

AST · строки 173–211

```
176 Если (!bConversationStarted)
178   Завершает вызов без значения
181 Если (!AreAllParticipantsReadyToConverse())
183   Перебор — for (const FConversationParticipantEntry& ParticipantEntry : Participants.List)
185     Если (UConversationParticipantComponent* ParticipantComponent = ParticipantEntry.GetParticipantComponent())
187       Вызывает ParticipantComponent->OnParticipantReadyToConverseEvent.RemoveAll(this)
188       Вызывает ParticipantComponent->OnParticipantReadyToConverseEvent.AddWeakLambda(this, [this](UConversationParticipantComponent* ReadyComponent) { TryStartingConversation(); })
194 Иначе
197   Перебор — for (const FConversationParticipantEntry& ParticipantEntry : Participants.List)
199     Если (UConversationParticipantComponent* ParticipantComponent = ParticipantEntry.GetParticipantComponent())
201       Вызывает ParticipantComponent->OnParticipantReadyToConverseEvent.RemoveAll(this)
205   Вызывает ConversationRNG.Initialize(NAME_None)
207   Вызывает OnStarted()
209   Вызывает OnCurrentConversationNodeModified()
```

<a id="sym-228024"></a>

## UConversationInstance::TryStartingConversation::__anon8c7370480102

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 188 · function

```
UConversationInstance::TryStartingConversation::__anon8c7370480102(UConversationParticipantComponent* ReadyComponent)
```

Лямбда AST · строки 188–190

```
188 Захват лямбды — [this]
189 Вызывает TryStartingConversation()
```

<a id="sym-228025"></a>

## UConversationInstance::ServerAdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 213 · function

```
void UConversationInstance::ServerAdvanceConversation(const FAdvanceConversationRequest & InChoicePicked)
```

AST · строки 213–317

```
215 Если (bConversationStarted && GetCurrentChoiceReference().IsValid())
217   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "ServerAdvanceConversation is determining destinations from %ls", *GetCurrentChoiceReference().ToString())
219   Объявляет — TArray<FConversationBranchPoint> CandidateDestinations;
221   Объявляет — const FConversationContext ServerContext = FConversationContext::CreateServerContext(this, nullptr);
222   Объявляет — const UConversationChoiceNode* ChoiceNodePicked = nullptr;
224   Если (InChoicePicked.Choice != FConversationChoiceReference::Empty)
226     Если (const FConversationBranchPoint* BranchPoint = FindBranchPointFromClientChoice(InChoicePicked.Choice))
228       Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "User picked option %ls, going to try that", *BranchPoint->ClientChoice.ChoiceReference.ToString())
229       Записывает в CandidateDestinations значение { *BranchPoint }
231       Если (const UConversationTaskNode* TaskNode = BranchPoint->ClientChoice.TryToResolveChoiceNode<UConversationTaskNode>(ServerContext))
233         Перебор — for (const UConversationNode* SubNode : TaskNode->SubNodes)
235           Если (const UConversationChoiceNode* ChoiceNode = Cast<UConversationChoiceNode>(SubNode))
237             Записывает в ChoiceNodePicked значение ChoiceNode
238             Вызывает ChoiceNode->NotifyChoicePickedByUser(ServerContext, BranchPoint->ClientChoice)
239             Выходит из ближайшего цикла или switch — break;
244     Иначе
246       Вызывает OnInvalidBranchChoice(InChoicePicked)
247       Завершает вызов без значения
250   Иначе
252     Если (CurrentBranchPoints.Num() == 0 && ScopeStack.Num() > 0)
254       Вызывает ModifyCurrentConversationNode(ScopeStack.Top())
255       Завершает вызов без значения
258     Перебор — for (const FConversationBranchPoint& BranchPoint : CurrentBranchPoints)
260       Если (BranchPoint.ClientChoice.IsChoiceAvailable())
262         Вызывает CandidateDestinations.Add(BranchPoint)
268   Объявляет — TArray<FConversationBranchPoint> ValidDestinations;
270   Объявляет — FConversationContext Context = FConversationContext::CreateServerContext(this, nullptr);
271   Перебор — for (const FConversationBranchPoint& BranchPoint : CandidateDestinations)
273     Если (const UConversationTaskNode* TaskNode = BranchPoint.ClientChoice.TryToResolveChoiceNode<UConversationTaskNode>(Context))
275       Объявляет — EConversationRequirementResult Result = TaskNode->bIgnoreRequirementsWhileAdvancingConversations ? EConversationRequirementResult::Passed : TaskNode->CheckRequirements(Context);
276       Если (Result == EConversationRequirementResult::Passed)
278         Вызывает ValidDestinations.Add(BranchPoint)
281     Иначе
283       Вызывает ValidDestinations.Add(BranchPoint)
289   Если (ChoiceNodePicked)
291     Вызывает OnChoiceNodePickedByUser(ServerContext, ChoiceNodePicked, ValidDestinations)
294   Если (ValidDestinations.Num() == 0)
296     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "No available destinations from %ls, ending the conversation", *GetCurrentChoiceReference().ToString())
297     Вызывает ServerAbortConversation()
298     Завершает вызов без значения
300   Иначе
302     Объявляет — const FConversationChoiceReference& PreviousNode = GetCurrentChoiceReference();
303     Объявляет — const EConversationNodeBranchOrder BranchOrder = UE::ConversationCommon::Private::FindBranchOrderFromChoice(ServerContext, PreviousNode);
304     Объявляет — const int32 StartingIndex = ChooseBranchIndex(BranchOrder, ValidDestinations.Num());
305     Объявляет — const FConversationBranchPoint& TargetChoice = ValidDestinations[StartingIndex];
307     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Chosing destination index %d to %ls (of %d legal branches) from %ls using order %ls", StartingIndex, *TargetChoice.ClientChoice.ChoiceReference.ToString(), ValidDestinations.Num(), *PreviousNode.ToString(), *UEnum::GetValueAsString(BranchOrder))
310     Вызывает ModifyCurrentConversationNode(TargetChoice)
313 Иначе
315   Вызывает UE_LOGF(LogCommonConversationRuntime, Error, "ServerAdvanceConversation called when the conversation is not active")
```

<a id="sym-228026"></a>

## UConversationInstance::OnInvalidBranchChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 319 · function

```
void UConversationInstance::OnInvalidBranchChoice(const FAdvanceConversationRequest & InChoicePicked)
```

AST · строки 319–342

```
321 Если (ConversationInstanceCVars::bShouldAbortConversationOnInvalidChoice)
323   Вызывает UE_LOGF(LogCommonConversationRuntime, Error, "User picked option %ls but it's not a legal output, aborting", *InChoicePicked.ToString())
324   Вызывает ServerAbortConversation()
326 Иначе
328   Вызывает UE_LOGF(LogCommonConversationRuntime, Warning, "User picked option %ls but it's not a legal output, ignoring", *InChoicePicked.ToString())
331   Объявляет — FConversationContext Context = FConversationContext::CreateServerContext(this, nullptr);
332   Объявляет — const bool bForceClientRefresh = true;
334   Перебор — for (const FConversationParticipantEntry& ConversationParticipantEntry : GetParticipantListCopy())
336     Если (UConversationParticipantComponent* ParticipantComponent = ConversationParticipantEntry.GetParticipantComponent())
338       Вызывает ParticipantComponent->SendClientUpdatedChoices(Context, bForceClientRefresh)
```

<a id="sym-228027"></a>

## UConversationInstance::ServerAbortConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 344 · function

```
void UConversationInstance::ServerAbortConversation()
```

AST · строки 344–363

```
346 Если (bConversationStarted)
348   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Conversation aborted or finished")
350   Вызывает OnEnded()
352   Объявляет — const FConversationParticipants ParticipantsCopy = Participants;
353   Перебор — for (const FConversationParticipantEntry& ParticipantEntry : ParticipantsCopy.List)
355     Вызывает ServerRemoveParticipant(ParticipantEntry.ParticipantID, ParticipantsCopy)
357   Вызывает check(Participants.List.Num() == 0)
360 Вызывает ResetConversationProgress()
362 Записывает в bConversationStarted значение false
```

<a id="sym-228028"></a>

## UConversationInstance::PauseConversationAndSendClientChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 365 · function

```
void UConversationInstance::PauseConversationAndSendClientChoices(const FConversationContext & Context,const FClientConversationMessage & ClientMessage)
```

AST · строки 365–382

```
367 Объявляет — FClientConversationMessagePayload LastMessage = FClientConversationMessagePayload();
368 Записывает в LastMessage.Message значение ClientMessage
369 Записывает в LastMessage.Options значение CurrentUserChoices
370 Записывает в LastMessage.CurrentNode значение Context.GetCurrentNodeHandle()
371 Записывает в LastMessage.Participants значение GetParticipantsCopy()
373 Вызывает ClientBranchPoints.Add({ CurrentBranchPoint, ScopeStack })
375 Перебор — for (const FConversationParticipantEntry& KVP : LastMessage.Participants.List)
377   Если (UConversationParticipantComponent* ParticipantComponent = KVP.GetParticipantComponent())
379     Вызывает ParticipantComponent->SendClientConversationMessage(Context, LastMessage)
```

<a id="sym-228029"></a>

## UConversationInstance::ReturnToLastClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 384 · function

```
void UConversationInstance::ReturnToLastClientChoice(const FConversationContext & Context)
```

AST · строки 384–394

```
386 Если (ClientBranchPoints.Num() > 1)
388   Вызывает ClientBranchPoints.Pop()
390   Объявляет — const FCheckpoint& Checkpoint = ClientBranchPoints[ClientBranchPoints.Num() - 1];
391   Записывает в ScopeStack значение Checkpoint.ScopeStack
392   Вызывает ModifyCurrentConversationNode(Checkpoint.ClientBranchPoint)
```

<a id="sym-228030"></a>

## UConversationInstance::ReturnToCurrentClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 396 · function

```
void UConversationInstance::ReturnToCurrentClientChoice(const FConversationContext & Context)
```

AST · строки 396–408

```
398 Если (ClientBranchPoints.Num() > 0)
400   Объявляет — const FCheckpoint Checkpoint = ClientBranchPoints[ClientBranchPoints.Num() - 1];
403   Вызывает ClientBranchPoints.Pop()
405   Записывает в ScopeStack значение Checkpoint.ScopeStack
406   Вызывает ModifyCurrentConversationNode(Checkpoint.ClientBranchPoint)
```

<a id="sym-228031"></a>

## UConversationInstance::ReturnToStart

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 410 · function

```
void UConversationInstance::ReturnToStart(const FConversationContext & Context)
```

AST · строки 410–421

```
412 Объявляет — FGameplayTag EntryStartPointGameplayTagCache = StartingEntryGameplayTag;
413 Объявляет — FConversationBranchPoint StartingBranchPointCache = StartingBranchPoint;
415 Вызывает ResetConversationProgress()
417 Записывает в StartingEntryGameplayTag значение EntryStartPointGameplayTagCache
418 Записывает в StartingBranchPoint значение StartingBranchPointCache
420 Вызывает ModifyCurrentConversationNode(StartingBranchPoint)
```

<a id="sym-228032"></a>

## UConversationInstance::ModifyCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 423 · function

```
void UConversationInstance::ModifyCurrentConversationNode(const FConversationChoiceReference & NewChoice)
```

AST · строки 423–429

```
425 Объявляет — FConversationBranchPoint BranchPoint;
426 Записывает в BranchPoint.ClientChoice.ChoiceReference значение NewChoice
428 Вызывает ModifyCurrentConversationNode(BranchPoint)
```

<a id="sym-228033"></a>

## UConversationInstance::ModifyCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 431 · function

```
void UConversationInstance::ModifyCurrentConversationNode(const FConversationBranchPoint & NewBranchPoint)
```

AST · строки 431–440

```
433 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Modying Current Node From %ls To %ls", *NewBranchPoint.ClientChoice.ChoiceReference.ToString(), *GetCurrentChoiceReference().ToString())
436 Записывает в CurrentBranchPoint значение NewBranchPoint
437 Вызывает ScopeStack.Append(NewBranchPoint.ReturnScopeStack)
439 Вызывает OnCurrentConversationNodeModified()
```

<a id="sym-228034"></a>

## UConversationInstance::ServerRefreshConversationChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 442 · function

```
void UConversationInstance::ServerRefreshConversationChoices()
```

AST · строки 442–456

```
444 Объявляет — FConversationContext Context = FConversationContext::CreateServerContext(this, nullptr);
447 Вызывает UpdateNextChoices(Context)
449 Перебор — for (const FConversationParticipantEntry& KVP : GetParticipantListCopy())
451   Если (UConversationParticipantComponent* ParticipantComponent = KVP.GetParticipantComponent())
453     Вызывает ParticipantComponent->SendClientUpdatedChoices(Context)
```

<a id="sym-228035"></a>

## UConversationInstance::ServerRefreshTaskChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 458 · function

```
void UConversationInstance::ServerRefreshTaskChoiceData(const FConversationNodeHandle & Handle)
```

AST · строки 458–472

```
460 Объявляет — FConversationContext Context = FConversationContext::CreateServerContext(this, nullptr);
463 Вызывает UpdateNextChoices(Context)
465 Перебор — for (const FConversationParticipantEntry& KVP : GetParticipantListCopy())
467   Если (UConversationParticipantComponent* ParticipantComponent = KVP.GetParticipantComponent())
469     Вызывает ParticipantComponent->SendClientRefreshedTaskChoiceData(Handle, Context)
```

<a id="sym-228036"></a>

## UConversationInstance::ServerRefreshCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 474 · function

```
void UConversationInstance::ServerRefreshCurrentConversationNode()
```

Передаёт управление ProcessCurrentConversationNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает ProcessCurrentConversationNode()
```

<a id="sym-228037"></a>

## UConversationInstance::ResetConversationProgress

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 481 · function

```
void UConversationInstance::ResetConversationProgress()
```

AST · строки 481–489

```
483 Записывает в StartingEntryGameplayTag значение FGameplayTag()
484 Записывает в StartingBranchPoint значение FConversationBranchPoint()
485 Записывает в CurrentBranchPoint значение FConversationBranchPoint()
486 Вызывает CurrentBranchPoints.Reset()
487 Вызывает ClientBranchPoints.Reset()
488 Вызывает CurrentUserChoices.Reset()
```

<a id="sym-228038"></a>

## UConversationInstance::UpdateNextChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 491 · function

```
void UConversationInstance::UpdateNextChoices(const FConversationContext & Context)
```

AST · строки 491–506

```
493 Объявляет — TArray<FConversationBranchPoint> AllChoices;
495 Если (const UConversationTaskNode* TaskNode = Cast<UConversationTaskNode>(GetCurrentChoiceReference().NodeReference.TryToResolve(Context)))
497   Объявляет — FConversationContext ChoiceContext = Context.CreateChildContext(TaskNode);
498   Объявляет — FConversationBranchPointBuilder BranchBuilder;
500   Вызывает TaskNode->GenerateNextChoices(BranchBuilder, ChoiceContext)
502   Записывает в AllChoices значение BranchBuilder.GetBranches()
505 Вызывает SetNextChoices(AllChoices)
```

<a id="sym-228039"></a>

## UConversationInstance::SetNextChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 508 · function

```
void UConversationInstance::SetNextChoices(const TArray<FConversationBranchPoint> & InAllChoices)
```

AST · строки 508–532

```
510 Вызывает CurrentUserChoices.Reset()
511 Записывает в CurrentBranchPoints значение InAllChoices
513 Перебор — for (const FConversationBranchPoint& UserBranchPoint : CurrentBranchPoints)
515   Если (UserBranchPoint.ClientChoice.ChoiceType != EConversationChoiceType::ServerOnly)
517     Вызывает CurrentUserChoices.Add(UserBranchPoint.ClientChoice)
521 Если (CurrentBranchPoints.Num() > 0 || ScopeStack.Num() > 0)
523   Если (CurrentUserChoices.Num() == 0)
525     Объявляет — FClientConversationOptionEntry DefaultChoice;
526     Записывает в DefaultChoice.ChoiceReference значение FConversationChoiceReference::Empty
527     Записывает в DefaultChoice.ChoiceText значение NSLOCTEXT("ConversationInstance", "ConversationInstance_DefaultText", "Continue")
528     Записывает в DefaultChoice.ChoiceType значение EConversationChoiceType::UserChoiceAvailable
529     Вызывает CurrentUserChoices.Add(DefaultChoice)
```

<a id="sym-228040"></a>

## UConversationInstance::FindBranchPointFromClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 534 · function

```
const FConversationBranchPoint * UConversationInstance::FindBranchPointFromClientChoice(const FConversationChoiceReference & InChoice) const
```

AST · строки 534–543

```
536 Возвращает CurrentBranchPoints.FindByPredicate([&InChoice](const FConversationBranchPoint& InBranchPoint) { if (InBranchPoint.ClientChoice.ChoiceType != EConversationChoiceType::ServerOnly) { return InBranchPoint.ClientChoice == InChoice; } return false; })
```

<a id="sym-228041"></a>

## UConversationInstance::FindBranchPointFromClientChoice::__anon8c7370480202

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 536 · function

```
UConversationInstance::FindBranchPointFromClientChoice::__anon8c7370480202(const FConversationBranchPoint& InBranchPoint)
```

Лямбда AST · строки 536–542

```
536 Захват лямбды — [&InChoice]
537 Если (InBranchPoint.ClientChoice.ChoiceType != EConversationChoiceType::ServerOnly)
539   Возвращает InBranchPoint.ClientChoice == InChoice
541 Возвращает false
```

<a id="sym-228042"></a>

## UConversationInstance::DetermineBranches

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 547 · function

```
TArray<FGuid> UConversationInstance::DetermineBranches(const TArray<FGuid> & SourceList,EConversationRequirementResult MaximumRequirementResult)
```

AST · строки 547–569

```
549 Объявляет — FConversationContext Context = FConversationContext::CreateServerContext(this, nullptr);
551 Объявляет — TArray<FGuid> EnabledPaths;
552 Перебор — for (const FGuid& TestGUID : SourceList)
554   Объявляет — UConversationNode* TestNode = Context.GetConversationRegistry().GetRuntimeNodeFromGUID(TestGUID, ActiveConversationGraph.Get());
555   Если (UConversationTaskNode* TaskNode = Cast<UConversationTaskNode>(TestNode))
557     Объявляет — const EConversationRequirementResult RequirementResult = TaskNode->CheckRequirements(Context);
559     Если ((int64)RequirementResult <= (int64)MaximumRequirementResult)
561       Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "\t%ls is legal", *TestGUID.ToString())
562       Вызывает EnabledPaths.Add(TestGUID)
567 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "\t%d paths out of %d are legal", EnabledPaths.Num(), SourceList.Num())
568 Возвращает EnabledPaths
```

<a id="sym-228043"></a>

## UConversationInstance::OnCurrentConversationNodeModified

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 571 · function

```
void UConversationInstance::OnCurrentConversationNodeModified()
```

Передаёт управление ProcessCurrentConversationNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает ProcessCurrentConversationNode()
```

<a id="sym-228044"></a>

## UConversationInstance::ProcessCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 576 · function

```
void UConversationInstance::ProcessCurrentConversationNode()
```

AST · строки 576–641

```
578 Вызывает check(GetCurrentChoiceReference().IsValid())
580 Объявляет — FConversationContext AnonContext = FConversationContext::CreateServerContext(this, nullptr);
581 Объявляет — const UConversationNode* CurrentNode = GetCurrentChoiceReference().NodeReference.TryToResolve(AnonContext);
582 Если (const UConversationTaskNode* TaskNode = Cast<UConversationTaskNode>(CurrentNode))
584   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Executing task node %ls", *GetCurrentChoiceReference().ToString())
586   Объявляет — FConversationContext Context = AnonContext.CreateChildContext(TaskNode);
588   Объявляет — const FConversationTaskResult TaskResult = TaskNode->ExecuteTaskNodeWithSideEffects(Context);
590   Если (ScopeStack.Num() > 0 && ScopeStack.Top() == TaskNode->GetNodeGuid())
594     Вызывает ScopeStack.Pop()
598   Вызывает UpdateNextChoices(Context)
600   Если (TaskResult.GetType() == EConversationTaskResultType::AbortConversation)
602     Вызывает ServerAbortConversation()
604   Иначе
604     Если (TaskResult.GetType() == EConversationTaskResultType::AdvanceConversation)
606       Вызывает ServerAdvanceConversation(FAdvanceConversationRequest::Any)
608     Иначе
608       Если (TaskResult.GetType() == EConversationTaskResultType::AdvanceConversationWithChoice)
612         Вызывает ModifyCurrentConversationNode(TaskResult.GetChoice().Choice)
614       Иначе
614         Если (TaskResult.GetType() == EConversationTaskResultType::PauseConversationAndSendClientChoices)
616           Вызывает PauseConversationAndSendClientChoices(Context, TaskResult.GetMessage())
618         Иначе
618           Если (TaskResult.GetType() == EConversationTaskResultType::ReturnToLastClientChoice)
620             Вызывает ReturnToLastClientChoice(Context)
622           Иначе
622             Если (TaskResult.GetType() == EConversationTaskResultType::ReturnToCurrentClientChoice)
624               Вызывает ReturnToCurrentClientChoice(Context)
626             Иначе
626               Если (TaskResult.GetType() == EConversationTaskResultType::ReturnToConversationStart)
628                 Вызывает ReturnToStart(Context)
630               Иначе
632                 Вызывает ensureMsgf(false, TEXT("Invalid ResultType executing task node %s"), *GetCurrentChoiceReference().ToString())
635 Иначе
637   Вызывает UE_LOGF(LogCommonConversationRuntime, Error, "Ended up with no task node with ID %ls, aborting conversation", *GetCurrentChoiceReference().ToString())
639   Вызывает ServerAbortConversation()
```

<a id="sym-228045"></a>

## UConversationInstance::ChooseBranchIndex

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationInstance.cpp, строка 643 · function

```
int32 UConversationInstance::ChooseBranchIndex(EConversationNodeBranchOrder BranchOrder,int32 NumBranchIndices)
```

AST · строки 643–655

```
645 Выбор ветви — switch (BranchOrder)
647   Ветка EConversationNodeBranchOrder::LeftToRight
648     Возвращает 0
649   Ветка EConversationNodeBranchOrder::RightToLeft
650     Возвращает FMath::Max(NumBranchIndices - 1, 0)
651   Ветка EConversationNodeBranchOrder::Random
652   Ветка default
653     Возвращает ConversationRNG.RandRange(0, NumBranchIndices - 1)
```

<a id="sym-228046"></a>

## StartConversationShared

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationLibrary.cpp, строка 12 · function

```
UConversationInstance * StartConversationShared(const FGameplayTag & ConversationEntryTag,AActor * Instigator,const FGameplayTag & InstigatorTag,AActor * Target,const FGameplayTag & TargetTag,const TSubclassOf<UConversationInstance> ConversationInstanceClass,const UConversationDatabase * Graph,const FString & EntryPointIdentifier)
```

AST · строки 12–48

```
15 Ветка препроцессора — #if WITH_SERVER_CODE
16   Если (Instigator == nullptr || Target == nullptr || GEngine == nullptr)
18     Возвращает nullptr
21   Если (UWorld* World = GEngine->GetWorldFromContextObject(Instigator, EGetWorldErrorMode::LogAndReturnNull))
23     Объявляет — UClass* InstanceClass = ConversationInstanceClass;
24     Если (!InstanceClass)
26       Записывает в InstanceClass значение GetDefault<UConversationSettings>()->GetConversationInstanceClass()
27       Если (InstanceClass == nullptr)
29         Записывает в InstanceClass значение UConversationInstance::StaticClass()
32     Объявляет — UConversationInstance* ConversationInstance = NewObject<UConversationInstance>(World, InstanceClass);
33     Если (ensure(ConversationInstance))
35       Объявляет — FConversationContext Context = FConversationContext::CreateServerContext(ConversationInstance, nullptr);
37       Вызывает UConversationContextHelpers::MakeConversationParticipant(Context, Target, TargetTag)
38       Вызывает UConversationContextHelpers::MakeConversationParticipant(Context, Instigator, InstigatorTag)
40       Вызывает ConversationInstance->ServerStartConversation(ConversationEntryTag, Graph, EntryPointIdentifier)
43     Возвращает ConversationInstance
47 Возвращает nullptr
```

<a id="sym-228047"></a>

## UConversationLibrary::UConversationLibrary

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationLibrary.cpp, строка 53 · function

```
UConversationLibrary::UConversationLibrary()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-228048"></a>

## UConversationLibrary::StartConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationLibrary.cpp, строка 57 · function

```
UConversationInstance * UConversationLibrary::StartConversation(const FGameplayTag & ConversationEntryTag,AActor * Instigator,const FGameplayTag & InstigatorTag,AActor * Target,const FGameplayTag & TargetTag,const TSubclassOf<UConversationInstance> ConversationInstanceClass)
```

AST · строки 57–61

```
60 Возвращает StartConversationShared(ConversationEntryTag, Instigator, InstigatorTag, Target, TargetTag, ConversationInstanceClass, nullptr, FString())
```

<a id="sym-228049"></a>

## UConversationLibrary::StartConversationFromGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationLibrary.cpp, строка 63 · function

```
UConversationInstance * UConversationLibrary::StartConversationFromGraph(const FGameplayTag & ConversationEntryTag,AActor * Instigator,const FGameplayTag & InstigatorTag,AActor * Target,const FGameplayTag & TargetTag,const UConversationDatabase * Graph,const FString & EntryPointIdentifier)
```

AST · строки 63–67

```
66 Возвращает (Graph) ? StartConversationShared(ConversationEntryTag, Instigator, InstigatorTag, Target, TargetTag, nullptr, Graph, EntryPointIdentifier) : nullptr
```

<a id="sym-228050"></a>

## UConversationLinkNode::UConversationLinkNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationLinkNode.cpp, строка 12 · function

```
UConversationLinkNode::UConversationLinkNode()
```

AST · строки 12–17

```
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в bHasDynamicChoices значение true
```

<a id="sym-228051"></a>

## UConversationLinkNode::ExecuteTaskNode_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationLinkNode.cpp, строка 19 · function

```
FConversationTaskResult UConversationLinkNode::ExecuteTaskNode_Implementation(const FConversationContext & Context) const
```

Возвращает результат FConversationTaskResult::AdvanceConversation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FConversationTaskResult::AdvanceConversation()
```

<a id="sym-228052"></a>

## UConversationLinkNode::GatherChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationLinkNode.cpp, строка 24 · function

```
void UConversationLinkNode::GatherChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

AST · строки 24–36

```
26 Ветка препроцессора — #if WITH_SERVER_CODE
27   Объявляет — TArray<FGuid> PotentialStartingPoints = Context.GetConversationRegistry().GetOutputLinkGUIDs(RemoteEntryTag);
29   Если (PotentialStartingPoints.Num() > 0)
31     Объявляет — TArray<FGuid> LegalStartingPoints = Context.GetActiveConversation()->DetermineBranches(PotentialStartingPoints, EConversationRequirementResult::FailedButVisible);
32     Объявляет — FConversationContext ReturnScopeContext = Context.CreateReturnScopeContext(GetNodeGuid());
33     Вызывает UConversationTaskNode::GenerateChoicesForDestinations(BranchBuilder, ReturnScopeContext, LegalStartingPoints)
```

<a id="sym-228053"></a>

## FConversationMemory::FConversationTaskMemoryKey::FConversationTaskMemoryKey

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationMemory.cpp, строка 6 · function

```
FConversationMemory::FConversationTaskMemoryKey::FConversationTaskMemoryKey(const UConversationTaskNode & SourceTaskInstance,const UScriptStruct * TaskMemoryStructClass)
```

Границы Ctags · строки 6–13

```
11 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(SourceTaskInstanceKey))
12 Записывает в KeyHash значение HashCombine(KeyHash, GetTypeHash(TaskMemoryStructClassKey))
```

<a id="sym-228054"></a>

## FConversationMemory::FConversationTaskMemoryKey::GetTaskMemoryStruct

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationMemory.cpp, строка 15 · function

```
const UScriptStruct * FConversationMemory::FConversationTaskMemoryKey::GetTaskMemoryStruct() const
```

Границы Ctags · строки 15–19

```
17 Объявляет — const UObject* TaskMemoryStructClass = TaskMemoryStructClassKey.ResolveObjectPtr();
18 Возвращает Cast<UScriptStruct>(TaskMemoryStructClass)
```

<a id="sym-228055"></a>

## FConversationMemory::~FConversationMemory

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationMemory.cpp, строка 21 · function

```
FConversationMemory::~FConversationMemory()
```

AST · строки 21–30

```
23 Перебор — for (auto& TaskMemoryEntry : TaskMemory)
25   Если (const UScriptStruct* TaskMemoryType = TaskMemoryEntry.Key.GetTaskMemoryStruct())
27     Вызывает TaskMemoryType->DestroyStruct(TaskMemoryEntry.Value)
```

<a id="sym-228056"></a>

## FConversationMemory::GetTaskMemoryOfType

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationMemory.cpp, строка 32 · function

```
void * FConversationMemory::GetTaskMemoryOfType(const UConversationTaskNode & Task,const UScriptStruct * TaskMemoryStructType)
```

AST · строки 32–46

```
34 Объявляет — FConversationTaskMemoryKey TaskMemoryKey(Task, TaskMemoryStructType);
35 Объявляет — void** ExistingMemoryPtr = TaskMemory.Find(TaskMemoryKey);
36 Если (ExistingMemoryPtr == nullptr)
38   Объявляет — void* NewTaskMemory = TaskMemoryAllocator.Allocate(TaskMemoryStructType->GetStructureSize());
39   Вызывает TaskMemoryStructType->InitializeStruct(NewTaskMemory)
41   Вызывает TaskMemory.Add(TaskMemoryKey, NewTaskMemory)
42   Возвращает NewTaskMemory
45 Возвращает *ExistingMemoryPtr
```

<a id="sym-228057"></a>

## UConversationNode::UConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 17 · function

```
UConversationNode::UConversationNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–24

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в ParentNode значение nullptr
21 Ветка препроцессора — #if WITH_EDITORONLY_DATA
22   Записывает в bShowPropertyDetails значение true
```

<a id="sym-228058"></a>

## UConversationNode::GetWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 26 · function

```
UWorld * UConversationNode::GetWorld() const
```

AST · строки 26–47

```
28 Если (GetOuter() == nullptr)
30   Возвращает nullptr
33 Если (EvalWorldContextObj != nullptr)
35   Возвращает EvalWorldContextObj->GetWorld()
39 Если (Cast<UPackage>(GetOuter()) != nullptr)
42   Возвращает Cast<UWorld>(GetOuter()->GetOuter())
46 Возвращает GetOuter()->GetWorld()
```

<a id="sym-228059"></a>

## UConversationNode::InitializeNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 49 · function

```
void UConversationNode::InitializeNode(UConversationNode * InParentNode)
```

Выполняет присваивание ParentNode из InParentNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в ParentNode значение InParentNode
```

<a id="sym-228060"></a>

## UConversationNode::InitializeFromAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 54 · function

```
void UConversationNode::InitializeFromAsset(UConversationDatabase & Asset)
```

AST · строки 54–57

```
55 Пустое тело функции.
```

<a id="sym-228061"></a>

## UConversationNode::GetDisplayNameText

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 59 · function

```
FText UConversationNode::GetDisplayNameText() const
```

AST с фрагментами · строки 59–69

```
61 Возвращает NodeName.Len() ? FText::FromString(NodeName) : #if WITH_EDITOR GetClass()->GetDisplayNameText()
66 Операция — #else
67 Вызывает FText::FromName(GetClass()->GetFName())
68 Операция — #endif
```

<a id="sym-228062"></a>

## UConversationNode::GetRuntimeDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 71 · function

```
FText UConversationNode::GetRuntimeDescription(const UCommonDialogueConversation & OwnerComp,EConversationNodeDescriptionVerbosity Verbosity) const
```

AST · строки 71–81

```
73 Объявляет — TArray<FString> RuntimeValues;
74 Вызывает DescribeRuntimeValues(OwnerComp, Verbosity, RuntimeValues)
76 Возвращает FText::Format(LOCTEXT("NodeRuntimeDescription", "{0} [{1}]{2}"), GetDisplayNameText(), GetStaticDescription(), FText::FromString(FString::Join(RuntimeValues, TEXT(", "))) )
```

<a id="sym-228063"></a>

## UConversationNode::GetStaticDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 83 · function

```
FText UConversationNode::GetStaticDescription() const
```

AST · строки 83–100

```
85 Ветка препроцессора — #if WITH_EDITOR
86   Объявляет — UConversationNode* CDO = GetClass()->GetDefaultObject<UConversationNode>();
87   Если (ShowPropertyDetails() && CDO)
89     Объявляет — const UClass* StopAtClass = UConversationNode::StaticClass();
90     Объявляет — const FString PropertyDesc = BlueprintNodeHelpers::CollectPropertyDescription(this, StopAtClass, [this](FProperty* InTestProperty) { return ShouldHideProperty(InTestProperty); });
95     Возвращает FText::FromString(PropertyDesc)
99 Возвращает GetDisplayNameText()
```

<a id="sym-228064"></a>

## UConversationNode::GetStaticDescription::__anon048d1f190102

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 91 · function

```
UConversationNode::GetStaticDescription::__anon048d1f190102(FProperty* InTestProperty)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [this]
92 Возвращает ShouldHideProperty(InTestProperty)
```

<a id="sym-228065"></a>

## UConversationNode::ShouldHideProperty

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 103 · function

```
bool UConversationNode::ShouldHideProperty(FProperty * InTestProperty) const
```

AST · строки 103–122

```
105 Объявляет — const static FName HideInConversationMeta{ TEXT("HideInConversationNode") };
106 Если (InTestProperty->HasMetaData(HideInConversationMeta))
108   Возвращает true
111 Иначе
111   Если (FStructProperty* StructTestProperty = CastField<FStructProperty>(InTestProperty))
113     Возвращает StructTestProperty->Struct->HasMetaData(HideInConversationMeta)
116   Иначе
116     Если (FObjectPropertyBase* ObjectTestProperty = CastField<FObjectPropertyBase>(InTestProperty))
118       Возвращает ObjectTestProperty->PropertyClass->HasMetaData(HideInConversationMeta)
121 Возвращает false
```

<a id="sym-228066"></a>

## UConversationNode::DescribeRuntimeValues

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 125 · function

```
void UConversationNode::DescribeRuntimeValues(const UCommonDialogueConversation & OwnerComp,EConversationNodeDescriptionVerbosity Verbosity,TArray<FString> & Values) const
```

AST · строки 125–128

```
126 Пустое тело функции.
```

<a id="sym-228067"></a>

## UConversationNode::GetNodeIconName

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 131 · function

```
FName UConversationNode::GetNodeIconName() const
```

AST · строки 131–134

```
133 Возвращает NAME_None
```

<a id="sym-228068"></a>

## UConversationNode::GetDebugParticipantColor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationNode.cpp, строка 137 · function

```
FLinearColor UConversationNode::GetDebugParticipantColor(FGameplayTag ParticipantID) const
```

AST · строки 137–141

```
139 Объявляет — UConversationDatabase* Bank = CastChecked<UConversationDatabase>(GetOuter());
140 Возвращает Bank->GetDebugParticipantColor(ParticipantID)
```

<a id="sym-228069"></a>

## UConversationParticipantComponent::UConversationParticipantComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 15 · function

```
UConversationParticipantComponent::UConversationParticipantComponent()
```

Передаёт управление SetIsReplicatedByDefault с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает SetIsReplicatedByDefault(true)
```

<a id="sym-228070"></a>

## UConversationParticipantComponent::GetLifetimeReplicatedProps

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 20 · function

```
void UConversationParticipantComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 20–29

```
22 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
24 Объявляет — FDoRepLifetimeParams SharedParams;
25 Записывает в SharedParams.bIsPushBased значение true
27 Записывает в SharedParams.Condition значение COND_SkipOwner
28 Вызывает DOREPLIFETIME_WITH_PARAMS_FAST(UConversationParticipantComponent, ConversationsActive, SharedParams)
```

<a id="sym-228071"></a>

## UConversationParticipantComponent::ServerNotifyConversationStarted

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 33 · function

```
void UConversationParticipantComponent::ServerNotifyConversationStarted(UConversationInstance * Conversation,FGameplayTag AsParticipant)
```

AST · строки 33–61

```
35 Объявляет — AActor* Owner = GetOwner();
36 Если (Owner->GetLocalRole() == ROLE_Authority)
38   Вызывает check(Conversation)
39   Записывает в Auth_CurrentConversation значение Conversation
40   Вызывает Auth_Conversations.Add(Conversation)
44   Вызывает ClientUpdateParticipants(Auth_CurrentConversation->GetParticipantsCopy())
46   Объявляет — const int32 OldConversationsActive = ConversationsActive;
48   Операция — ConversationsActive++
49   Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UConversationParticipantComponent, ConversationsActive, this)
51   Если (OldConversationsActive == 0)
53     Вызывает OnRep_ConversationsActive(OldConversationsActive)
56   Вызывает OnServerConversationStarted(Conversation, AsParticipant)
57   Вызывает ClientStartConversation(Conversation->GetParticipantsCopy())
59   Вызывает ClientUpdateConversations(ConversationsActive)
```

<a id="sym-228072"></a>

## UConversationParticipantComponent::ServerNotifyConversationEnded

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 63 · function

```
void UConversationParticipantComponent::ServerNotifyConversationEnded(UConversationInstance * Conversation,const FConversationParticipants & PreservedParticipants)
```

AST · строки 63–99

```
65 Объявляет — AActor* Owner = GetOwner();
66 Если (Owner->GetLocalRole() == ROLE_Authority)
68   Вызывает check(Conversation)
70   Перебор — for (UConversationInstance* ConversationInstance : Auth_Conversations)
72     Если (Conversation == ConversationInstance)
74       Если (Conversation == Auth_CurrentConversation)
76         Записывает в Auth_CurrentConversation значение nullptr
79       Вызывает Auth_Conversations.Remove(Conversation)
81       Объявляет — const int32 OldConversationsActive = ConversationsActive;
82       Операция — ConversationsActive--
83       Вызывает MARK_PROPERTY_DIRTY_FROM_NAME(UConversationParticipantComponent, ConversationsActive, this)
85       Вызывает OnServerConversationEnded(Conversation)
86       Вызывает ClientExitConversation(PreservedParticipants)
88       Вызывает ClientUpdateConversations(ConversationsActive)
90       Если (ConversationsActive == 0)
92         Вызывает OnRep_ConversationsActive(OldConversationsActive)
95       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-228073"></a>

## UConversationParticipantComponent::ServerNotifyExecuteTaskAndSideEffects

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 101 · function

```
void UConversationParticipantComponent::ServerNotifyExecuteTaskAndSideEffects(const FConversationNodeHandle & Handle,const UConversationDatabase * Graph)
```

AST · строки 101–107

```
103 Если (GetOwner()->GetLocalRole() == ROLE_Authority)
105   Вызывает ClientExecuteTaskAndSideEffects(Handle, Graph)
```

<a id="sym-228074"></a>

## UConversationParticipantComponent::ServerForAllConversationsRefreshChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 109 · function

```
void UConversationParticipantComponent::ServerForAllConversationsRefreshChoices(UConversationInstance * IgnoreConversation)
```

AST · строки 109–123

```
111 Если (GetOwner()->GetLocalRole() == ROLE_Authority)
113   Перебор — for (UConversationInstance* Conversation : Auth_Conversations)
115     Если (Conversation == IgnoreConversation)
117       Переходит к следующей итерации — continue;
120     Вызывает Conversation->ServerRefreshConversationChoices()
```

<a id="sym-228075"></a>

## UConversationParticipantComponent::ServerGetReadyToConverse

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 125 · function

```
void UConversationParticipantComponent::ServerGetReadyToConverse()
```

AST · строки 125–127

```
126 Пустое тело функции.
```

<a id="sym-228076"></a>

## UConversationParticipantComponent::GetParticipantDisplayName

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 131 · function

```
FText UConversationParticipantComponent::GetParticipantDisplayName()
```

AST · строки 131–138

```
133 Если (AActor* Owner = GetOwner())
135   Возвращает FText::FromString(Owner->GetHumanReadableName())
137 Возвращает FText()
```

<a id="sym-228077"></a>

## UConversationParticipantComponent::GetCurrentNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 140 · function

```
FConversationNodeHandle UConversationParticipantComponent::GetCurrentNodeHandle() const
```

AST · строки 140–155

```
142 Если (GetOwner()->GetLocalRole() == ROLE_Authority)
144   Если (Auth_CurrentConversation)
146     Возвращает Auth_CurrentConversation->GetCurrentNodeHandle()
149 Иначе
151   Возвращает LastMessage.CurrentNode
154 Возвращает FConversationNodeHandle()
```

<a id="sym-228078"></a>

## UConversationParticipantComponent::GetParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 157 · function

```
const FConversationParticipantEntry * UConversationParticipantComponent::GetParticipant(const FGameplayTag & ParticipantTag) const
```

AST · строки 157–172

```
159 Если (GetOwner()->GetLocalRole() == ROLE_Authority)
161   Если (Auth_CurrentConversation)
163     Возвращает Auth_CurrentConversation->GetParticipant(ParticipantTag)
166 Иначе
168   Возвращает LastMessage.Participants.GetParticipant(ParticipantTag)
171 Возвращает nullptr
```

<a id="sym-228079"></a>

## UConversationParticipantComponent::GetParticipantActor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 174 · function

```
AActor * UConversationParticipantComponent::GetParticipantActor(const FGameplayTag & ParticipantTag) const
```

AST · строки 174–182

```
176 Если (const FConversationParticipantEntry* const ParticipantEntry = GetParticipant(ParticipantTag))
178   Возвращает ParticipantEntry->Actor
181 Возвращает nullptr
```

<a id="sym-228080"></a>

## UConversationParticipantComponent::GetOtherParticipantActors

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 184 · function

```
void UConversationParticipantComponent::GetOtherParticipantActors(TArray<AActor * > & OutParticipantActors) const
```

AST · строки 184–220

```
186 Объявляет — const TArray<FConversationParticipantEntry>* ConversationParticipantsPtr = nullptr;
188 Если (GetOwner()->GetLocalRole() == ROLE_Authority)
190   Если (Auth_CurrentConversation)
192     Записывает в ConversationParticipantsPtr значение &Auth_CurrentConversation->GetParticipantList()
195 Иначе
197   Записывает в ConversationParticipantsPtr значение &LastMessage.Participants.List
200 Если (ConversationParticipantsPtr == nullptr)
202   Завершает вызов без значения
205 Перебор — for (const FConversationParticipantEntry& ConversationParticipantEntry : *ConversationParticipantsPtr)
207   Если (ConversationParticipantEntry.GetParticipantComponent() == this)
210     Переходит к следующей итерации — continue;
213   Если (!IsValid(ConversationParticipantEntry.Actor))
215     Переходит к следующей итерации — continue;
218   Вызывает OutParticipantActors.Add(ConversationParticipantEntry.Actor)
```

<a id="sym-228081"></a>

## UConversationParticipantComponent::SendClientConversationMessage

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 222 · function

```
void UConversationParticipantComponent::SendClientConversationMessage(const FConversationContext & Context,const FClientConversationMessagePayload & Payload)
```

AST · строки 222–230

```
224 Ветка препроцессора — #if WITH_SERVER_CODE
225   Записывает в LastMessage значение Payload
228   Вызывает ClientUpdateConversation(LastMessage)
```

<a id="sym-228082"></a>

## UConversationParticipantComponent::ClientUpdateConversations_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 232 · function

```
void UConversationParticipantComponent::ClientUpdateConversations_Implementation(int32 InConversationsActive)
```

AST · строки 232–237

```
234 Объявляет — const int32 OldConversationsActive = ConversationsActive;
235 Записывает в ConversationsActive значение InConversationsActive
236 Вызывает OnRep_ConversationsActive(OldConversationsActive)
```

<a id="sym-228083"></a>

## UConversationParticipantComponent::SendClientUpdatedChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 239 · function

```
void UConversationParticipantComponent::SendClientUpdatedChoices(const FConversationContext & Context,bool bForcedRefresh)
```

AST · строки 239–249

```
241 Ветка препроцессора — #if WITH_SERVER_CODE
242   Объявляет — const TArray<FClientConversationOptionEntry> NewOptions = Context.GetActiveConversation()->GetCurrentUserConversationChoices();
243   Если (NewOptions != LastMessage.Options || bForcedRefresh)
245     Записывает в LastMessage.Options значение NewOptions
246     Вызывает ClientUpdateConversation(LastMessage)
```

<a id="sym-228084"></a>

## UConversationParticipantComponent::SendClientRefreshedTaskChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 251 · function

```
void UConversationParticipantComponent::SendClientRefreshedTaskChoiceData(const FConversationNodeHandle & Handle,const FConversationContext & Context)
```

AST · строки 251–281

```
253 Ветка препроцессора — #if WITH_SERVER_CODE
254   Объявляет — const TArray<FClientConversationOptionEntry> CurrentOptions = Context.GetActiveConversation()->GetCurrentUserConversationChoices();
256   Перебор — for (const FClientConversationOptionEntry& CurrentOption : CurrentOptions)
258     Если (CurrentOption.ChoiceReference.NodeReference == Handle)
260       Перебор — for (FClientConversationOptionEntry& LastOption : LastMessage.Options)
268         Если (LastOption.ChoiceReference.NodeReference == Handle && (LastOption.ExtraData != CurrentOption.ExtraData || LastOption.ChoiceReference.NodeParameters != CurrentOption.ChoiceReference.NodeParameters))
272           Записывает в LastOption.ExtraData значение CurrentOption.ExtraData
273           Записывает в LastOption.ChoiceReference.NodeParameters значение CurrentOption.ChoiceReference.NodeParameters
274           Вызывает ClientUpdateConversationTaskChoiceData(Handle, LastOption)
275           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-228085"></a>

## UConversationParticipantComponent::ClientUpdateConversation_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 283 · function

```
void UConversationParticipantComponent::ClientUpdateConversation_Implementation(const FClientConversationMessagePayload & Message)
```

AST · строки 283–297

```
285 Операция — ++MessageIndex
286 Записывает в LastMessage значение Message
288 Вызывает UE_LOGF(LogCommonConversationRuntime, Log, "ClientUpdateConversation: %ls", *Message.ToString())
290 Вызывает OnConversationUpdated(LastMessage)
292 Если (!bIsFirstConversationUpdateBroadcasted)
294   Записывает в bIsFirstConversationUpdateBroadcasted значение true
296 Вызывает ConversationUpdated.Broadcast(LastMessage)
```

<a id="sym-228086"></a>

## UConversationParticipantComponent::ClientUpdateConversationTaskChoiceData_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 299 · function

```
void UConversationParticipantComponent::ClientUpdateConversationTaskChoiceData_Implementation(FConversationNodeHandle Handle,const FClientConversationOptionEntry & OptionEntry)
```

AST · строки 299–313

```
301 Вызывает UE_LOGF(LogCommonConversationRuntime, Log, "ClientUpdateConversationTaskChoiceData :%ls", *Handle.ToString())
303 Перебор — for (FClientConversationOptionEntry& ExistingOption : LastMessage.Options)
305   Если (ExistingOption.ChoiceReference.NodeReference == Handle)
307     Записывает в ExistingOption.ExtraData значение OptionEntry.ExtraData
308     Записывает в ExistingOption.ChoiceReference.NodeParameters значение OptionEntry.ChoiceReference.NodeParameters
309     Вызывает ConversationTaskChoiceDataUpdated.Broadcast(Handle, OptionEntry)
310     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-228087"></a>

## UConversationParticipantComponent::ClientStartConversation_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 315 · function

```
void UConversationParticipantComponent::ClientStartConversation_Implementation(const FConversationParticipants & InParticipants)
```

AST · строки 315–321

```
317 Записывает в bIsFirstConversationUpdateBroadcasted значение false
318 Вызывает ConversationStarted.Broadcast()
320 Вызывает OnClientStartConversation(InParticipants)
```

<a id="sym-228088"></a>

## UConversationParticipantComponent::ClientExitConversation_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 323 · function

```
void UConversationParticipantComponent::ClientExitConversation_Implementation(const FConversationParticipants & InParticipants)
```

Передаёт управление OnClientExitConversation с аргументами InParticipants. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает OnClientExitConversation(InParticipants)
```

<a id="sym-228089"></a>

## UConversationParticipantComponent::IsInActiveConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 328 · function

```
bool UConversationParticipantComponent::IsInActiveConversation() const
```

AST · строки 328–336

```
330 Если (Auth_CurrentConversation)
332   Возвращает true
335 Возвращает ConversationsActive > 0
```

<a id="sym-228090"></a>

## UConversationParticipantComponent::RequestServerAdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 338 · function

```
void UConversationParticipantComponent::RequestServerAdvanceConversation(const FAdvanceConversationRequest & InChoicePicked)
```

Передаёт управление ServerAdvanceConversation с аргументами InChoicePicked. Сам вызов записан как отдельная инструкция.

AST · строки 338–342

```
341 Вызывает ServerAdvanceConversation(InChoicePicked)
```

<a id="sym-228091"></a>

## UConversationParticipantComponent::ServerAdvanceConversation_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 344 · function

```
void UConversationParticipantComponent::ServerAdvanceConversation_Implementation(const FAdvanceConversationRequest & InChoicePicked)
```

AST · строки 344–355

```
346 Ветка препроцессора — #if WITH_SERVER_CODE
347   Если (GetOwner()->GetLocalRole() == ROLE_Authority)
349     Если (Auth_CurrentConversation)
351       Вызывает Auth_CurrentConversation->ServerAdvanceConversation(InChoicePicked)
```

<a id="sym-228092"></a>

## UConversationParticipantComponent::ClientUpdateParticipants_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 357 · function

```
void UConversationParticipantComponent::ClientUpdateParticipants_Implementation(const FConversationParticipants & InParticipants)
```

Выполняет присваивание LastMessage.Participants из InParticipants. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в LastMessage.Participants значение InParticipants
```

<a id="sym-228093"></a>

## UConversationParticipantComponent::ClientExecuteTaskAndSideEffects_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 362 · function

```
void UConversationParticipantComponent::ClientExecuteTaskAndSideEffects_Implementation(FConversationNodeHandle Handle,const UConversationDatabase * Graph)
```

AST · строки 362–369

```
364 Если (const UConversationTaskNode* TaskNode = Cast<UConversationTaskNode>(Handle.TryToResolve_Slow(GetWorld(), Graph)))
366   Объявляет — FConversationContext ClientContext = FConversationContext::CreateClientContext(this, TaskNode);
367   Вызывает TaskNode->ExecuteTaskNodeWithSideEffects(ClientContext)
```

<a id="sym-228094"></a>

## UConversationParticipantComponent::OnRep_ConversationsActive

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 371 · function

```
void UConversationParticipantComponent::OnRep_ConversationsActive(int32 OldConversationsActive)
```

AST · строки 371–386

```
373 Объявляет — const bool bWasConversing = OldConversationsActive > 0;
374 Объявляет — const bool bIsConversing = ConversationsActive > 0;
376 Если (!bWasConversing && bIsConversing)
378   Вызывает OnEnterConversationState()
379   Вызывает ConversationStatusChanged.Broadcast(true)
381 Иначе
381   Если (bWasConversing && !bIsConversing)
383     Вызывает OnLeaveConversationState()
384     Вызывает ConversationStatusChanged.Broadcast(false)
```

<a id="sym-228095"></a>

## UConversationParticipantComponent::OnEnterConversationState

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 388 · function

```
void UConversationParticipantComponent::OnEnterConversationState()
```

AST · строки 388–391

```
390 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "[%ls]: %ls has entered the conversation state.", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(GetOwner()))
```

<a id="sym-228096"></a>

## UConversationParticipantComponent::OnServerConversationStarted

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 395 · function

```
void UConversationParticipantComponent::OnServerConversationStarted(UConversationInstance * Conversation,FGameplayTag AsParticipant)
```

AST · строки 395–398

```
396 Пустое тело функции.
```

<a id="sym-228097"></a>

## UConversationParticipantComponent::OnServerConversationEnded

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 400 · function

```
void UConversationParticipantComponent::OnServerConversationEnded(UConversationInstance * Conversation)
```

AST · строки 400–403

```
401 Пустое тело функции.
```

<a id="sym-228098"></a>

## UConversationParticipantComponent::OnLeaveConversationState

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 407 · function

```
void UConversationParticipantComponent::OnLeaveConversationState()
```

AST · строки 407–410

```
409 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "[%ls]: %ls has exited the conversation state.", ANSI_TO_TCHAR(__FUNCTION__), *GetNameSafe(GetOwner()))
```

<a id="sym-228099"></a>

## UConversationParticipantComponent::OnConversationUpdated

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 412 · function

```
void UConversationParticipantComponent::OnConversationUpdated(const FClientConversationMessagePayload & Message)
```

AST · строки 412–415

```
413 Пустое тело функции.
```

<a id="sym-228100"></a>

## UConversationParticipantComponent::OnClientStartConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 417 · function

```
void UConversationParticipantComponent::OnClientStartConversation(const FConversationParticipants & InParticipants)
```

AST · строки 417–420

```
418 Пустое тело функции.
```

<a id="sym-228101"></a>

## UConversationParticipantComponent::OnClientExitConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 422 · function

```
void UConversationParticipantComponent::OnClientExitConversation(const FConversationParticipants & InParticipants)
```

AST · строки 422–425

```
423 Пустое тело функции.
```

<a id="sym-228102"></a>

## UConversationParticipantComponent::ServerAbortAllConversations

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 429 · function

```
void UConversationParticipantComponent::ServerAbortAllConversations()
```

AST · строки 429–436

```
431 Объявляет — TArray<UConversationInstance*> Conversations = Auth_Conversations;
432 Перебор — for (UConversationInstance* Conversation : Conversations)
434   Вызывает Conversation->ServerAbortConversation()
```

<a id="sym-228103"></a>

## UConversationParticipantComponent::ServerForAllConversationsRefreshTaskChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationParticipantComponent.cpp, строка 441 · function

```
void UConversationParticipantComponent::ServerForAllConversationsRefreshTaskChoiceData(const FConversationNodeHandle & Handle,UConversationInstance * IgnoreConversation)
```

AST · строки 441–455

```
443 Если (GetOwner()->GetLocalRole() == ROLE_Authority)
445   Перебор — for (UConversationInstance* Conversation : Auth_Conversations)
447     Если (Conversation == IgnoreConversation)
449       Переходит к следующей итерации — continue;
452     Вызывает Conversation->ServerRefreshTaskChoiceData(Handle)
```

<a id="sym-228104"></a>

## FConversationsHandle::Create

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 18 · function

```
TSharedPtr<FConversationsHandle> FConversationsHandle::Create(const UConversationRegistry * InOwningRegistry,const TSharedPtr<FStreamableHandle> & InStreamableHandle,const TArray<FGameplayTag> & InEntryTags)
```

AST · строки 18–24

```
20 Объявляет — TSharedPtr<FConversationsHandle> ConversationsHandle = MakeShared<FConversationsHandle>(FPrivateToken{}, const_cast<UConversationRegistry*>(InOwningRegistry), InStreamableHandle, InEntryTags);
21 Вызывает ConversationsHandle->Initialize()
23 Возвращает ConversationsHandle
```

<a id="sym-228105"></a>

## FConversationsHandle::FConversationsHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 26 · function

```
FConversationsHandle::FConversationsHandle(FPrivateToken,UConversationRegistry * InOwningRegistry,const TSharedPtr<FStreamableHandle> & InStreamableHandle,const TArray<FGameplayTag> & InEntryTags)
```

AST · строки 26–31

```
27 Инициализирует — : StreamableHandle(InStreamableHandle) , ConversationEntryTags(InEntryTags) , OwningRegistryPtr(InOwningRegistry)
30 Пустое тело функции.
```

<a id="sym-228106"></a>

## FConversationsHandle::Initialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 33 · function

```
void FConversationsHandle::Initialize()
```

AST · строки 33–39

```
35 Если (UConversationRegistry* OwningRegistry = OwningRegistryPtr.Get())
37   Вызывает OwningRegistry->AvailableConversationsChanged.AddSP(this, &FConversationsHandle::HandleAvailableConversationsChanged)
```

<a id="sym-228107"></a>

## FConversationsHandle::HandleAvailableConversationsChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 41 · function

```
void FConversationsHandle::HandleAvailableConversationsChanged()
```

AST · строки 41–49

```
43 Если (const UConversationRegistry* OwningRegistry = OwningRegistryPtr.Get())
46   Объявляет — TSharedPtr<FConversationsHandle> TempConversation = OwningRegistry->LoadConversationsFor(ConversationEntryTags);
47   Записывает в StreamableHandle значение TempConversation->StreamableHandle
```

<a id="sym-228108"></a>

## FNetSerializeScriptStructCache_ConvVersion::InitForType

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 53 · function

```
void FNetSerializeScriptStructCache_ConvVersion::InitForType(UScriptStruct * InScriptStruct)
```

AST · строки 53–74

```
55 Вызывает ScriptStructsToIndex.Reset()
56 Вызывает IndexToScriptStructs.Reset()
60 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
62   Если (It->IsChildOf(InScriptStruct))
64     Вызывает IndexToScriptStructs.Add(*It)
68 Вызывает IndexToScriptStructs.Sort([](const UScriptStruct& A, const UScriptStruct& B) { return A.GetName().ToLower() > B.GetName().ToLower(); })
70 Цикл — for (int Index = 0; Index < IndexToScriptStructs.Num(); Index++)
72   Вызывает ScriptStructsToIndex.Add(IndexToScriptStructs[Index], Index)
```

<a id="sym-228109"></a>

## FNetSerializeScriptStructCache_ConvVersion::InitForType::__anonf1cd60ac0102

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 68 · function

```
FNetSerializeScriptStructCache_ConvVersion::InitForType::__anonf1cd60ac0102(const UScriptStruct& A, const UScriptStruct& B)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает A.GetName().ToLower() > B.GetName().ToLower()
```

<a id="sym-228110"></a>

## FNetSerializeScriptStructCache_ConvVersion::NetSerialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 76 · function

```
bool FNetSerializeScriptStructCache_ConvVersion::NetSerialize(FArchive & Ar,UScriptStruct * & Struct)
```

AST · строки 76–129

```
78 Если (Ar.IsSaving())
80   Если (int32* IndexPtr = ScriptStructsToIndex.Find(Struct))
82     Объявляет — int32 Index = *IndexPtr;
83     Если (Index <= 127)
85       Объявляет — int8 l = (int8)Index;
86       Вызывает Ar.SerializeBits(&l, 8)
99     Возвращает true
102   Вызывает UE_LOGF(LogCommonConversationRuntime, Error, "Could not find %ls in ScriptStructCache", *GetNameSafe(Struct))
103   Возвращает false
105 Иначе
107   Объявляет — uint8 Index = 0;
108   Вызывает Ar.SerializeBits(&Index, 8)
120   Если (IndexToScriptStructs.IsValidIndex(Index))
122     Записывает в Struct значение IndexToScriptStructs[Index]
123     Возвращает true
126   Вызывает UE_LOGF(LogCommonConversationRuntime, Error, "Could not script struct at idx %d", Index)
127   Возвращает false
```

<a id="sym-228111"></a>

## FConversationNodeHandle::TryToResolve_Slow

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 133 · function

```
const UConversationNode * FConversationNodeHandle::TryToResolve_Slow(UWorld * InWorld,const UConversationDatabase * Graph) const
```

AST · строки 133–140

```
135 Если (UConversationRegistry* Registry = UConversationRegistry::GetFromWorld(InWorld))
137   Возвращает Registry->TryGetRuntimeNodeFromGUID(NodeGUID, Graph)
139 Возвращает nullptr
```

<a id="sym-228112"></a>

## FConversationNodeHandle::TryToResolve

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 142 · function

```
const UConversationNode * FConversationNodeHandle::TryToResolve(const FConversationContext & Context) const
```

AST · строки 142–149

```
144 Если (UConversationInstance* Instance = Context.TryGetActiveConversation())
146   Возвращает Context.GetConversationRegistry().TryGetRuntimeNodeFromGUID(NodeGUID, Instance->GetActiveConversationGraph())
148 Возвращает Context.GetConversationRegistry().TryGetRuntimeNodeFromGUID(NodeGUID)
```

<a id="sym-228113"></a>

## UConversationRegistry::UConversationRegistry

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 151 · function

```
UConversationRegistry::UConversationRegistry()
```

AST · строки 151–154

```
153 Вызывает ConversationChoiceDataStructCache.InitForType(FConversationChoiceData::StaticStruct())
```

<a id="sym-228114"></a>

## UConversationRegistry::GetFromWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 156 · function

```
UConversationRegistry * UConversationRegistry::GetFromWorld(const UWorld * World)
```

AST · строки 156–159

```
158 Возвращает UWorld::GetSubsystem<UConversationRegistry>(World)
```

<a id="sym-228115"></a>

## UConversationRegistry::Initialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 161 · function

```
void UConversationRegistry::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 161–167

```
163 Вызывает Super::Initialize(Collection)
165 Вызывает UGameFeaturesSubsystem::Get().AddObserver(this, UGameFeaturesSubsystem::EObserverPluginStateUpdateMode::FutureOnly)
166 Вызывает GameFeatureStateModified()
```

<a id="sym-228116"></a>

## UConversationRegistry::Deinitialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 169 · function

```
void UConversationRegistry::Deinitialize()
```

AST · строки 169–177

```
171 Если (UGameFeaturesSubsystem* GameFeaturesSubsystem = GEngine ? GEngine->GetEngineSubsystem<UGameFeaturesSubsystem>() : nullptr)
173   Вызывает GameFeaturesSubsystem->RemoveObserver(this)
176 Вызывает Super::Deinitialize()
```

<a id="sym-228117"></a>

## UConversationRegistry::GameFeatureStateModified

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 179 · function

```
void UConversationRegistry::GameFeatureStateModified()
```

AST · строки 179–187

```
182 Если (bDependenciesBuilt)
184   Записывает в bDependenciesBuilt значение false
185   Вызывает BuildDependenciesGraph()
```

<a id="sym-228118"></a>

## UConversationRegistry::OnGameFeatureActivated

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 189 · function

```
void UConversationRegistry::OnGameFeatureActivated(const UGameFeatureData * GameFeatureData,const FString & PluginURL)
```

AST · строки 189–196

```
191 Если (bWaitForDependenciesGraphFlush)
193   Завершает вызов без значения
195 Вызывает GameFeatureStateModified()
```

<a id="sym-228119"></a>

## UConversationRegistry::OnGameFeatureDeactivating

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 198 · function

```
void UConversationRegistry::OnGameFeatureDeactivating(const UGameFeatureData * GameFeatureData,FGameFeatureDeactivatingContext & Context,const FString & PluginURL)
```

AST · строки 198–205

```
200 Если (bWaitForDependenciesGraphFlush)
202   Завершает вызов без значения
204 Вызывает GameFeatureStateModified()
```

<a id="sym-228120"></a>

## UConversationRegistry::GetRuntimeNodeFromGUID

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 207 · function

```
UConversationNode * UConversationRegistry::GetRuntimeNodeFromGUID(const FGuid & NodeGUID,const UConversationDatabase * Graph) const
```

AST · строки 207–219

```
210 Если (!NodeGUID.IsValid())
212   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::GetRuntimeNodeFromGUID - NodeGUID not valid")
213   Возвращает nullptr
216 Объявляет — UConversationNode* Node = TryGetRuntimeNodeFromGUID(NodeGUID, Graph);
217 Вызывает ensureMsgf(Node != nullptr, TEXT("Unexpected GetRuntimeNodeFromGUID(%s) Failed. Nodes Searched: %d"), *NodeGUID.ToString(), NodeGuidToConversation.Num())
218 Возвращает Node
```

<a id="sym-228121"></a>

## UConversationRegistry::TryGetRuntimeNodeFromGUID

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 221 · function

```
UConversationNode * UConversationRegistry::TryGetRuntimeNodeFromGUID(const FGuid & NodeGUID,const UConversationDatabase * Graph) const
```

AST · строки 221–239

```
223 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Start UConversationRegistry::GetRuntimeNodeFromGUID with NodeGUID: (%ls)", *NodeGUID.ToString())
225 Вызывает const_cast<UConversationRegistry*>(this)->BuildDependenciesGraph()
228 Если (!NodeGUID.IsValid())
230   Возвращает nullptr
233 Если (const UConversationDatabase* ConversationDB = Graph ? Graph : GetConversationFromNodeGUID(NodeGUID))
235   Возвращает ConversationDB->ReachableNodeMap.FindRef(NodeGUID)
238 Возвращает nullptr
```

<a id="sym-228122"></a>

## UConversationRegistry::GetEntryPointGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 241 · function

```
TArray<FGuid> UConversationRegistry::GetEntryPointGUIDs(const FGameplayTag & EntryPoint) const
```

AST · строки 241–246

```
243 Вызывает const_cast<UConversationRegistry*>(this)->BuildDependenciesGraph()
245 Возвращает EntryTagToEntryList.FindRef(EntryPoint)
```

<a id="sym-228123"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 248 · function

```
TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const FGameplayTag & EntryPoint) const
```

AST · строки 248–252

```
250 Объявляет — TArray<FGuid> SourceGUIDs = GetEntryPointGUIDs(EntryPoint);
251 Возвращает GetOutputLinkGUIDs(SourceGUIDs)
```

<a id="sym-228124"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 254 · function

```
TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const FGuid & SourceGUID) const
```

AST · строки 254–257

```
256 Возвращает GetOutputLinkGUIDs(TArray<FGuid>({ SourceGUID }))
```

<a id="sym-228125"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 259 · function

```
TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const TArray<FGuid> & SourceGUIDs) const
```

AST · строки 259–281

```
261 Вызывает const_cast<UConversationRegistry*>(this)->BuildDependenciesGraph()
263 Объявляет — TArray<FGuid> Result;
265 Перебор — for (const FGuid& SourceGUID : SourceGUIDs)
267   Если (const UConversationDatabase* SourceConversation = GetConversationFromNodeGUID(SourceGUID))
269     Объявляет — UConversationNode* SourceNode = SourceConversation->ReachableNodeMap.FindRef(SourceGUID);
270     Если (SourceNode)
272       Если (UConversationNodeWithLinks* SourceNodeWithLinks = CastChecked<UConversationNodeWithLinks>(SourceNode))
274         Вызывает Result.Append(SourceNodeWithLinks->OutputConnections)
280 Возвращает Result
```

<a id="sym-228126"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 283 · function

```
TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const UConversationDatabase * Graph,const FGameplayTag & EntryPoint,const FString & EntryIdentifier) const
```

AST · строки 283–312

```
285 Если (Graph == nullptr)
287   Возвращает GetOutputLinkGUIDs(EntryPoint)
290 Объявляет — TArray<FGuid> Result;
292 Перебор — for (const FConversationEntryList& Tag : Graph->EntryTags)
294   Если (Tag.EntryTag == EntryPoint && Tag.EntryIdentifier == EntryIdentifier)
296     Перебор — for (const FGuid& Destination : Tag.DestinationList)
298       Объявляет — UConversationNode* SourceNode = Graph->ReachableNodeMap.FindRef(Destination);
299       Если (SourceNode)
301         Если (UConversationNodeWithLinks* SourceNodeWithLinks = CastChecked<UConversationNodeWithLinks>(SourceNode))
303           Вызывает Result.Append(SourceNodeWithLinks->OutputConnections)
307     Выходит из ближайшего цикла или switch — break;
311 Возвращает Result
```

<a id="sym-228127"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 314 · function

```
TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const UConversationDatabase * Graph,const FGuid & SourceGUID) const
```

AST · строки 314–335

```
316 Если (Graph == nullptr)
318   Возвращает GetOutputLinkGUIDs(SourceGUID)
321 Вызывает const_cast<UConversationRegistry*>(this)->BuildDependenciesGraph()
323 Объявляет — TArray<FGuid> Result;
325 Объявляет — UConversationNode* SourceNode = Graph->ReachableNodeMap.FindRef(SourceGUID);
326 Если (SourceNode)
328   Если (UConversationNodeWithLinks* SourceNodeWithLinks = CastChecked<UConversationNodeWithLinks>(SourceNode))
330     Вызывает Result.Append(SourceNodeWithLinks->OutputConnections)
334 Возвращает Result
```

<a id="sym-228128"></a>

## UConversationRegistry::FlushBuildDependenciesGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 337 · function

```
void UConversationRegistry::FlushBuildDependenciesGraph()
```

AST · строки 337–344

```
339 Если (bWaitForDependenciesGraphFlush)
341   Вызывает GameFeatureStateModified()
342   Записывает в bWaitForDependenciesGraphFlush значение false
```

<a id="sym-228129"></a>

## UConversationRegistry::SetWaitDependenciesGraphToFlush

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 346 · function

```
void UConversationRegistry::SetWaitDependenciesGraphToFlush(bool bWaitToFlush)
```

Выполняет присваивание bWaitForDependenciesGraphFlush из bWaitToFlush. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в bWaitForDependenciesGraphFlush значение bWaitToFlush
```

<a id="sym-228130"></a>

## UConversationRegistry::GetConversationFromNodeGUID

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 351 · function

```
UConversationDatabase * UConversationRegistry::GetConversationFromNodeGUID(const FGuid & NodeGUID) const
```

AST · строки 351–367

```
353 Если (const FSoftObjectPath* ConversationPathPtr = NodeGuidToConversation.Find(NodeGUID))
355   Если (UConversationDatabase* ConversationDB = Cast<UConversationDatabase>(ConversationPathPtr->ResolveObject()))
357     Возвращает ConversationDB
360   Если (UConversationDatabase* ConversationDB = Cast<UConversationDatabase>(UAssetManager::GetStreamableManager().LoadSynchronous(*ConversationPathPtr, false)))
362     Возвращает ConversationDB
366 Возвращает nullptr
```

<a id="sym-228131"></a>

## UConversationRegistry::LoadConversationsFor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 369 · function

```
TSharedPtr<FConversationsHandle> UConversationRegistry::LoadConversationsFor(const FGameplayTag & ConversationEntryTag) const
```

AST · строки 369–372

```
371 Возвращает LoadConversationsFor(TArray<FGameplayTag>({ ConversationEntryTag }))
```

<a id="sym-228132"></a>

## UConversationRegistry::LoadConversationsFor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 374 · function

```
TSharedPtr<FConversationsHandle> UConversationRegistry::LoadConversationsFor(const TArray<FGameplayTag> & ConversationEntryTags) const
```

AST с фрагментами · строки 374–416

```
376 Вызывает const_cast<UConversationRegistry*>(this)->BuildDependenciesGraph()
378 Объявляет — TSet<FSoftObjectPath> ConversationsToLoad;
379 Перебор — for (const FGameplayTag& ConversationEntryTag : ConversationEntryTags)
381   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::LoadConversationsFor - ConversationEntryTag to find: %ls", *ConversationEntryTag.ToString())
383   Если (const TArray<FSoftObjectPath>* EntryConversations = EntryTagToConversations.Find(ConversationEntryTag))
385     Вызывает ConversationsToLoad.Append(*EntryConversations)
387     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::LoadConversationsFor - ConversationEntryTag that has been found: %ls", *ConversationEntryTag.ToString())
389     Перебор — for (const FSoftObjectPath& EntryConversation : *EntryConversations)
391       Фрагмент с неоднозначным синтаксисом — GetAllDependenciesForConversation(EntryConversation, OUT ConversationsToLoad)
391       Операция — ;
393       Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::LoadConversationsFor - Dependency found: %ls", *EntryConversation.ToString())
398 Если (ConversationsToLoad.Num() > 0)
400   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "LoadConversationsFor %ls %ls", *FString::JoinBy(ConversationEntryTags, TEXT(", "), [](const FGameplayTag& Tag) { return FString::Printf(TEXT("'%s'"), *Tag.ToString()); }), *FString::JoinBy(ConversationsToLoad, TEXT(", "), [](const FSoftObjectPath& SoftObjectPath) { return FString::Printf(TEXT("'%s'"), *SoftObjectPath.ToString()); }) )
405   Объявляет — TSharedPtr<FStreamableHandle> StreamableHandle = UAssetManager::Get().LoadAssetList(ConversationsToLoad.Array());
406   Возвращает FConversationsHandle::Create(this, StreamableHandle, ConversationEntryTags)
408 Иначе
410   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "LoadConversationsFor %ls - NO CONVERSATIONS FOUND", *FString::JoinBy(ConversationEntryTags, TEXT(", "), [](const FGameplayTag& Tag) { return FString::Printf(TEXT("'%s'"), *Tag.ToString()); }) )
415 Возвращает FConversationsHandle::Create(this, TSharedPtr<FStreamableHandle>(), ConversationEntryTags)
```

<a id="sym-228133"></a>

## UConversationRegistry::LoadConversationsFor::__anonf1cd60ac0202

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 401 · function

```
UConversationRegistry::LoadConversationsFor::__anonf1cd60ac0202(const FGameplayTag& Tag)
```

Лямбда AST · строки 401–401

```
401 Захват лямбды — []
401 Возвращает FString::Printf(TEXT("'%s'"), *Tag.ToString())
```

<a id="sym-228134"></a>

## UConversationRegistry::LoadConversationsFor::__anonf1cd60ac0302

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 402 · function

```
UConversationRegistry::LoadConversationsFor::__anonf1cd60ac0302(const FSoftObjectPath& SoftObjectPath)
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — []
402 Возвращает FString::Printf(TEXT("'%s'"), *SoftObjectPath.ToString())
```

<a id="sym-228135"></a>

## UConversationRegistry::LoadConversationsFor::__anonf1cd60ac0402

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 411 · function

```
UConversationRegistry::LoadConversationsFor::__anonf1cd60ac0402(const FGameplayTag& Tag)
```

Лямбда AST · строки 411–411

```
411 Захват лямбды — []
411 Возвращает FString::Printf(TEXT("'%s'"), *Tag.ToString())
```

<a id="sym-228136"></a>

## UConversationRegistry::GetPrimaryAssetIdsForEntryPoint

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 418 · function

```
TArray<FPrimaryAssetId> UConversationRegistry::GetPrimaryAssetIdsForEntryPoint(FGameplayTag EntryPoint) const
```

AST · строки 418–455

```
420 Вызывает const_cast<UConversationRegistry*>(this)->BuildDependenciesGraph()
422 Объявляет — TArray<FPrimaryAssetId> AssetsWithTheEntryPoint;
424 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Finding PrimaryAssetIds For EntryPoint [%ls] among %d", *EntryPoint.ToString(), EntryTagToConversations.Num())
426 Если (const TArray<FSoftObjectPath>* ConversationPaths = EntryTagToConversations.Find(EntryPoint))
428   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::GetPrimaryAssetIdsForEntryPoint - %d Conversation paths found", ConversationPaths->Num())
430   Объявляет — UAssetManager& AssetManager = UAssetManager::Get();
431   Перебор — for (const FSoftObjectPath& ConversationPath : *ConversationPaths)
433     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::GetPrimaryAssetIdsForEntryPoint - Found conversation path: %ls", *ConversationPath.ToString())
435     Объявляет — FPrimaryAssetId ConversationAssetId = AssetManager.GetPrimaryAssetIdForPath(ConversationPath);
436     Если (ensure(ConversationAssetId.IsValid()))
438       Вызывает AssetsWithTheEntryPoint.AddUnique(ConversationAssetId)
440       Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::GetPrimaryAssetIdsForEntryPoint - Valid conversation path added to AssetsWithTheEntryPoint: %ls", *ConversationAssetId.PrimaryAssetName.ToString())
442     Иначе
444       Вызывает UE_LOGF(LogCommonConversationRuntime, Error, "GetPrimaryAssetIdsForEntryPoint Invalid PrimaryAssetId for %ls", *ConversationPath.ToString())
449 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "For EntryPoint [%ls], Found [%ls]", *EntryPoint.ToString(), *FString::JoinBy(AssetsWithTheEntryPoint, TEXT(", "), [](const FPrimaryAssetId& PrimaryAssetId) { return PrimaryAssetId.ToString(); }) )
454 Возвращает AssetsWithTheEntryPoint
```

<a id="sym-228137"></a>

## UConversationRegistry::GetPrimaryAssetIdsForEntryPoint::__anonf1cd60ac0502

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 451 · function

```
UConversationRegistry::GetPrimaryAssetIdsForEntryPoint::__anonf1cd60ac0502(const FPrimaryAssetId& PrimaryAssetId)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — []
451 Возвращает PrimaryAssetId.ToString()
```

<a id="sym-228138"></a>

## UConversationRegistry::GetLinkedExitConversationEntryTags

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 457 · function

```
TArray<FGameplayTag> UConversationRegistry::GetLinkedExitConversationEntryTags(const UConversationDatabase * ConversationDatabase) const
```

AST · строки 457–464

```
459 Если (ConversationDatabase)
461   Возвращает ConversationDatabase->ExitTags.GetGameplayTagArray()
463 Возвращает {}
```

<a id="sym-228139"></a>

## UConversationRegistry::BuildDependenciesGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 466 · function

```
void UConversationRegistry::BuildDependenciesGraph()
```

AST · строки 466–598

```
468 Если (bDependenciesBuilt)
470   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "UConversationRegistry::BuildDependenciesGraph - Dependencies already built")
472   Завершает вызов без значения
475 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UConversationRegistry_BuildDependenciesGraph)
476 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Registry Building Graph")
478 Объявляет — TArray<FAssetData> AllActiveConversationAssets;
479 Вызывает UAssetManager::Get().GetPrimaryAssetDataList(FPrimaryAssetType(UConversationDatabase::StaticClass()->GetFName()), AllActiveConversationAssets)
482 Вызывает UGameFeaturesSubsystem::Get().FilterInactivePluginAssets(AllActiveConversationAssets)
486 Если (RuntimeDependencyGraph.Num() == AllActiveConversationAssets.Num())
488   Объявляет — bool ConversationAssetsChanged = false;
489   Перебор — for (const FAssetData& ConversationDataAsset : AllActiveConversationAssets)
491     Если (!RuntimeDependencyGraph.Contains(ConversationDataAsset.ToSoftObjectPath()))
493       Записывает в ConversationAssetsChanged значение true
494       Выходит из ближайшего цикла или switch — break;
501   Если (!ConversationAssetsChanged)
503     Записывает в bDependenciesBuilt значение true
504     Завершает вызов без значения
508 Вызывает RuntimeDependencyGraph.Reset()
509 Вызывает EntryTagToConversations.Reset()
510 Вызывает EntryTagToEntryList.Reset()
511 Вызывает NodeGuidToConversation.Reset()
513 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Building: Total Conversations %d, Old Conversations %d", AllActiveConversationAssets.Num(), RuntimeDependencyGraph.Num())
516 Перебор — for (const FAssetData& ConversationDataAsset : AllActiveConversationAssets)
518   Объявляет — const FString EntryTagsString = ConversationDataAsset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UConversationDatabase, EntryTags));
519   Если (!EntryTagsString.IsEmpty())
521     Объявляет — TArray<FConversationEntryList> EntryTags;
523     Объявляет — FArrayProperty* ArrayProperty = FindFProperty<FArrayProperty>(UConversationDatabase::StaticClass(), GET_MEMBER_NAME_CHECKED(UConversationDatabase, EntryTags));
524     Вызывает ArrayProperty->ImportText_Direct(*EntryTagsString, &EntryTags, nullptr, 0)
526     Перебор — for (const FConversationEntryList& Entry : EntryTags)
528       Вызывает EntryTagToConversations.FindOrAdd(Entry.EntryTag).Add(ConversationDataAsset.ToSoftObjectPath())
529       Вызывает EntryTagToEntryList.FindOrAdd(Entry.EntryTag).Append(Entry.DestinationList)
533   Объявляет — const FString InternalNodeIds = ConversationDataAsset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UConversationDatabase, InternalNodeIds));
534   Если (!InternalNodeIds.IsEmpty())
536     Объявляет — TArray<FGuid> NodeIds;
538     Объявляет — FArrayProperty* ArrayProperty = FindFProperty<FArrayProperty>(UConversationDatabase::StaticClass(), GET_MEMBER_NAME_CHECKED(UConversationDatabase, InternalNodeIds));
539     Вызывает ArrayProperty->ImportText_Direct(*InternalNodeIds, &NodeIds, nullptr, 0)
541     Перебор — for (FGuid& NodeId : NodeIds)
543       Если (const FSoftObjectPath* const ExistingEntry = NodeGuidToConversation.Find(NodeId); ensureAlwaysMsgf(ExistingEntry == nullptr, TEXT("Trying to register NodeId %s to %s, but it's already registered to %s"), *NodeId.ToString(), *ConversationDataAsset.ToSoftObjectPath().ToString(), *ExistingEntry->ToString()))
546         Вызывает NodeGuidToConversation.Add(NodeId, ConversationDataAsset.ToSoftObjectPath())
552 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Building: Total Entry Points %d", EntryTagToConversations.Num())
553 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Building: Total Nodes %d", NodeGuidToConversation.Num())
555 Перебор — for (const FAssetData& ConversationDataAsset : AllActiveConversationAssets)
557   Объявляет — const FString ExitTagsString = ConversationDataAsset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UConversationDatabase, ExitTags));
558   Если (!ExitTagsString.IsEmpty())
560     Объявляет — FGameplayTagContainer ExitTags;
561     Вызывает ExitTags.FromExportString(ExitTagsString)
563     Объявляет — TArray<FSoftObjectPath>& Conversations = RuntimeDependencyGraph.FindOrAdd(ConversationDataAsset.ToSoftObjectPath());
564     Перебор — for (const FGameplayTag& ExitTag : ExitTags)
566       Если (TArray<FSoftObjectPath>* Imported = EntryTagToConversations.Find(ExitTag))
568         Вызывает Conversations.Append(*Imported)
573   Объявляет — const FString LinkedToNodeIds = ConversationDataAsset.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UConversationDatabase, LinkedToNodeIds));
574   Если (!LinkedToNodeIds.IsEmpty())
576     Объявляет — TArray<FGuid> NodeIds;
578     Объявляет — FArrayProperty* ArrayProperty = FindFProperty<FArrayProperty>(UConversationDatabase::StaticClass(), GET_MEMBER_NAME_CHECKED(UConversationDatabase, LinkedToNodeIds));
579     Вызывает ArrayProperty->ImportText_Direct(*LinkedToNodeIds, &NodeIds, nullptr, 0)
585 Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Building: Runtime Dependency Graph")
586 Перебор — for (const auto& KVP : RuntimeDependencyGraph)
588   Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "Conversation: %ls", *KVP.Key.ToString())
589   Перебор — for (const FSoftObjectPath& Dependency : KVP.Value)
591     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "     Include: %ls", *Dependency.ToString())
595 Записывает в bDependenciesBuilt значение true
597 Вызывает AvailableConversationsChanged.Broadcast()
```

<a id="sym-228140"></a>

## UConversationRegistry::GetAllDependenciesForConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRegistry.cpp, строка 600 · function

```
void UConversationRegistry::GetAllDependenciesForConversation(const FSoftObjectPath & Parent,TSet<FSoftObjectPath> & OutConversationsToLoad) const
```

AST · строки 600–613

```
602 Если (const TArray<FSoftObjectPath>* Dependencies = RuntimeDependencyGraph.Find(Parent))
604   Перебор — for (const FSoftObjectPath& Dependency : *Dependencies)
606     Если (!OutConversationsToLoad.Contains(Dependency))
608       Вызывает OutConversationsToLoad.Add(Dependency)
609       Вызывает GetAllDependenciesForConversation(Dependency, OutConversationsToLoad)
```

<a id="sym-228141"></a>

## MergeRequirements

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRequirementNode.cpp, строка 7 · function

```
EConversationRequirementResult MergeRequirements(EConversationRequirementResult CurrentResult,EConversationRequirementResult MergeResult)
```

AST · строки 7–15

```
9 Если ((int64)MergeResult > (int64)CurrentResult)
11   Возвращает MergeResult
14 Возвращает CurrentResult
```

<a id="sym-228142"></a>

## UConversationRequirementNode::IsRequirementSatisfied_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationRequirementNode.cpp, строка 17 · function

```
EConversationRequirementResult UConversationRequirementNode::IsRequirementSatisfied_Implementation(const FConversationContext & Context) const
```

AST · строки 17–20

```
19 Возвращает EConversationRequirementResult::FailedAndHidden
```

<a id="sym-228143"></a>

## UConversationSettings::UConversationSettings

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationSettings.cpp, строка 7 · function

```
UConversationSettings::UConversationSettings()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-228144"></a>

## UConversationSideEffectNode::CauseSideEffect

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationSideEffectNode.cpp, строка 9 · function

```
void UConversationSideEffectNode::CauseSideEffect(const FConversationContext & Context) const
```

AST · строки 9–22

```
11 Объявляет — TGuardValue<decltype(EvalWorldContextObj)> Swapper(EvalWorldContextObj, Context.GetWorld());
13 Если (Context.IsServerContext())
15   Вызывает ServerCauseSideEffect(Context)
18 Если (Context.IsClientContext())
20   Вызывает ClientCauseSideEffect(Context)
```

<a id="sym-228145"></a>

## UConversationSideEffectNode::ServerCauseSideEffect_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationSideEffectNode.cpp, строка 24 · function

```
void UConversationSideEffectNode::ServerCauseSideEffect_Implementation(const FConversationContext & Context) const
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-228146"></a>

## UConversationSideEffectNode::ClientCauseSideEffect_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationSideEffectNode.cpp, строка 28 · function

```
void UConversationSideEffectNode::ClientCauseSideEffect_Implementation(const FConversationContext & Context) const
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-228147"></a>

## UConversationTaskNode::GetNodeIconName

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 17 · function

```
FName UConversationTaskNode::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FName("BTEditor.Graph.BTNode.Task.Icon")
```

<a id="sym-228148"></a>

## UConversationTaskNode::CheckRequirements

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 23 · function

```
EConversationRequirementResult UConversationTaskNode::CheckRequirements(const FConversationContext & InContext) const
```

AST · строки 23–77

```
25 Вызывает check(InContext.IsServerContext())
27 Объявляет — FConversationContext Context = InContext.CreateChildContext(this);
28 Объявляет — EConversationRequirementResult FinalRequirementResult = EConversationRequirementResult::Passed;
30 Объявляет — UWorld* World = Context.GetWorld();
37 Перебор — for (const UConversationNode* SubNode : SubNodes)
39   Если (const UConversationRequirementNode* RequirementNode = Cast<UConversationRequirementNode>(SubNode))
41     Объявляет — TGuardValue<decltype(RequirementNode->EvalWorldContextObj)> Swapper(RequirementNode->EvalWorldContextObj, World);
43     Объявляет — const EConversationRequirementResult RequirementResult = RequirementNode->IsRequirementSatisfied(Context);
45     Записывает в FinalRequirementResult значение MergeRequirements(FinalRequirementResult, RequirementResult)
47     Если (RequirementResult != EConversationRequirementResult::Passed)
49       Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "\tRequirement %ls %ls", *GetPathNameSafe(RequirementNode), *StaticEnum<EConversationRequirementResult>()->GetNameStringByValue((int64)RequirementResult))
52     Если (FinalRequirementResult == EConversationRequirementResult::FailedAndHidden)
55       Выходит из ближайшего цикла или switch — break;
60 Если (FinalRequirementResult != EConversationRequirementResult::FailedAndHidden)
64   Объявляет — TGuardValue<decltype(EvalWorldContextObj)> Swapper(EvalWorldContextObj, World);
66   Объявляет — const EConversationRequirementResult RequirementResult = IsRequirementSatisfied(Context);
67   Если (RequirementResult != EConversationRequirementResult::Passed)
69     Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "\tRequirement %ls %ls", *GetPathNameSafe(this), *StaticEnum<EConversationRequirementResult>()->GetNameStringByValue((int64)RequirementResult))
72   Записывает в FinalRequirementResult значение MergeRequirements(FinalRequirementResult, RequirementResult)
76 Возвращает FinalRequirementResult
```

<a id="sym-228149"></a>

## UConversationTaskNode::IsRequirementSatisfied_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 79 · function

```
EConversationRequirementResult UConversationTaskNode::IsRequirementSatisfied_Implementation(const FConversationContext & Context) const
```

AST · строки 79–82

```
81 Возвращает EConversationRequirementResult::Passed
```

<a id="sym-228150"></a>

## UConversationTaskNode::ExecuteTaskNode_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 84 · function

```
FConversationTaskResult UConversationTaskNode::ExecuteTaskNode_Implementation(const FConversationContext & Context) const
```

Возвращает результат FConversationTaskResult::AdvanceConversation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FConversationTaskResult::AdvanceConversation()
```

<a id="sym-228151"></a>

## UConversationTaskNode::ExecuteClientEffects_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 89 · function

```
void UConversationTaskNode::ExecuteClientEffects_Implementation(const FConversationContext & Context) const
```

AST · строки 89–92

```
90 Пустое тело функции.
```

<a id="sym-228152"></a>

## UConversationTaskNode::GetNodeBodyColor_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 94 · function

```
bool UConversationTaskNode::GetNodeBodyColor_Implementation(FLinearColor & BodyColor) const
```

AST · строки 94–102

```
96 Ветка препроцессора — #if WITH_EDITORONLY_DATA
97   Записывает в BodyColor значение DefaultNodeBodyColor
98   Ветка препроцессора — #else
99     Записывает в BodyColor значение FLinearColor::White
101 Возвращает false
```

<a id="sym-228153"></a>

## UConversationTaskNode::ExecuteTaskNodeWithSideEffects

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 104 · function

```
FConversationTaskResult UConversationTaskNode::ExecuteTaskNodeWithSideEffects(const FConversationContext & InContext) const
```

AST · строки 104–163

```
106 Вызывает ensure(InContext.GetTaskBeingConsidered() == this)
108 Объявляет — TGuardValue<decltype(EvalWorldContextObj)> Swapper(EvalWorldContextObj, InContext.GetWorld());
110 Объявляет — FConversationTaskResult Result(ForceInit);
112 Ветка препроцессора — #if WITH_SERVER_CODE
113   Если (InContext.IsServerContext())
115     Записывает в Result значение ExecuteTaskNode(InContext)
116     Вызывает ensureMsgf(Result.GetType() != EConversationTaskResultType::Invalid, TEXT("Conversation Node %s - Returned an Invalid result indicating no specific decision was made on how to continue."), *GetName())
119     Если (Result.CanConversationContinue())
121       Перебор — for (UConversationNode* SubNode : SubNodes)
123         Если (UConversationSideEffectNode* SideEffectNode = Cast<UConversationSideEffectNode>(SubNode))
125           Вызывает UE_LOGF(LogCommonConversationRuntime, Verbose, "\tRunning side effect %ls", *GetPathNameSafe(SideEffectNode))
126           Вызывает SideEffectNode->CauseSideEffect(InContext)
130       Объявляет — const UConversationDatabase* Graph = nullptr;
131       Если (const UConversationInstance* Conversation = InContext.GetActiveConversation())
133         Записывает в Graph значение Conversation->GetActiveConversationGraph()
136       Объявляет — FConversationParticipants Participants = InContext.GetParticipantsCopy();
137       Перебор — for (const FConversationParticipantEntry& ParticipantEntry : Participants.List)
139         Если (UConversationParticipantComponent* Component = ParticipantEntry.GetParticipantComponent())
142           Вызывает Component->ServerNotifyExecuteTaskAndSideEffects(InContext.GetCurrentNodeHandle(), Graph)
149 Если (InContext.IsClientContext())
151   Вызывает ExecuteClientEffects(InContext)
153   Перебор — for (UConversationSubNode* SubNode : SubNodes)
155     Если (UConversationSideEffectNode* SideEffect = Cast<UConversationSideEffectNode>(SubNode))
157       Вызывает SideEffect->CauseSideEffect(InContext)
162 Возвращает Result
```

<a id="sym-228154"></a>

## UConversationTaskNode::GenerateChoicesForDestinations

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 165 · function

```
void UConversationTaskNode::GenerateChoicesForDestinations(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & InContext,const TArray<FGuid> & CandidateDestinations)
```

AST · строки 165–205

```
167 Вызывает check(InContext.IsServerContext())
169 Объявляет — UWorld* World = InContext.GetWorld();
170 Объявляет — const UConversationDatabase* Graph = nullptr;
171 Если (const UConversationInstance* Conversation = InContext.GetActiveConversation())
173   Записывает в Graph значение Conversation->GetActiveConversationGraph()
176 Перебор — for (const FGuid& DestinationGUID : CandidateDestinations)
178   Если (UConversationTaskNode* DestinationTaskNode = Cast<UConversationTaskNode>(InContext.GetConversationRegistry().GetRuntimeNodeFromGUID(DestinationGUID, Graph)))
180     Объявляет — TGuardValue<decltype(DestinationTaskNode->EvalWorldContextObj)> Swapper(DestinationTaskNode->EvalWorldContextObj, World);
182     Объявляет — FConversationContext DestinationContext = InContext.CreateChildContext(DestinationTaskNode);
184     Объявляет — const int32 StartingNumber = BranchBuilder.Num();
186     Вызывает DestinationTaskNode->GatherChoices(BranchBuilder, DestinationContext)
191     Если (BranchBuilder.Num() == StartingNumber)
193       Объявляет — const EConversationRequirementResult RequirementResult = DestinationTaskNode->CheckRequirements(InContext);
195       Если (RequirementResult == EConversationRequirementResult::Passed)
197         Объявляет — FClientConversationOptionEntry DefaultChoice;
198         Записывает в DefaultChoice.ChoiceReference.NodeReference значение DestinationGUID
199         Записывает в DefaultChoice.ChoiceType значение EConversationChoiceType::ServerOnly
200         Вызывает BranchBuilder.AddChoice(DestinationContext, MoveTemp(DefaultChoice))
```

<a id="sym-228155"></a>

## UConversationTaskNode::GenerateNextChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 207 · function

```
void UConversationTaskNode::GenerateNextChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

AST · строки 207–215

```
209 Если (const UConversationInstance* Conversation = Context.GetActiveConversation())
211   Объявляет — const TArray<FGuid> CandidateDestinations = Context.GetConversationRegistry().GetOutputLinkGUIDs(Conversation->GetActiveConversationGraph(), { Conversation->GetCurrentChoiceReference().NodeReference.NodeGUID });
213   Вызывает UConversationTaskNode::GenerateChoicesForDestinations(BranchBuilder, Context, CandidateDestinations)
```

<a id="sym-228156"></a>

## UConversationTaskNode::GatherChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 217 · function

```
void UConversationTaskNode::GatherChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

AST · строки 217–221

```
219 Вызывает GatherStaticChoices(BranchBuilder, Context)
220 Вызывает GatherDynamicChoices(BranchBuilder, Context)
```

<a id="sym-228157"></a>

## UConversationTaskNode::GatherStaticChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 223 · function

```
void UConversationTaskNode::GatherStaticChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & InContext) const
```

AST · строки 223–250

```
225 Объявляет — UWorld* World = InContext.GetWorld();
227 Объявляет — const EConversationRequirementResult RequirementResult = CheckRequirements(InContext);
229 Если (RequirementResult < EConversationRequirementResult::FailedAndHidden)
231   Перебор — for (UConversationNode* DestinationSubNode : SubNodes)
233     Если (UConversationChoiceNode* DestinationChoiceNode = Cast<UConversationChoiceNode>(DestinationSubNode))
235       Объявляет — TGuardValue<decltype(DestinationChoiceNode->EvalWorldContextObj)> DestinationSwapper(DestinationChoiceNode->EvalWorldContextObj, World);
237       Объявляет — FClientConversationOptionEntry Choice;
238       Вызывает Choice.SetChoiceAvailable(RequirementResult == EConversationRequirementResult::Passed)
239       Если (DestinationChoiceNode->GenerateChoice(InContext, Choice))
243         Вызывает GatherStaticExtraData(InContext, Choice.ExtraData)
245         Вызывает BranchBuilder.AddChoice(InContext, MoveTemp(Choice))
```

<a id="sym-228158"></a>

## UConversationTaskNode::GatherStaticExtraData_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 252 · function

```
void UConversationTaskNode::GatherStaticExtraData_Implementation(const FConversationContext & Context,TArray<FConversationNodeParameterPair> & InOutExtraData) const
```

AST · строки 252–255

```
253 Пустое тело функции.
```

<a id="sym-228159"></a>

## UConversationTaskNode::GatherDynamicChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTaskNode.cpp, строка 257 · function

```
void UConversationTaskNode::GatherDynamicChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & InContext) const
```

AST · строки 257–260

```
258 Пустое тело функции.
```

<a id="sym-228160"></a>

## FConversationChoiceDataDeleter::operator ()

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 13 · function

```
void FConversationChoiceDataDeleter::operator ()(FConversationChoiceData * Object) const
```

AST · строки 13–20

```
15 Вызывает check(Object)
16 Объявляет — UScriptStruct* ScriptStruct = Object->GetScriptStruct();
17 Вызывает check(ScriptStruct)
18 Вызывает ScriptStruct->DestroyStruct(Object)
19 Вызывает FMemory::Free(Object)
```

<a id="sym-228161"></a>

## FConversationChoiceDataHandle::NetSerialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 25 · function

```
bool FConversationChoiceDataHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–119

```
27 Возвращает false
```

<a id="sym-228162"></a>

## LexToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 123 · function

```
FString LexToString(const TArray<FConversationNodeParameterPair> & InParameters)
```

AST · строки 123–149

```
125 Если (InParameters.Num() > 0)
127   Объявляет — TStringBuilder<256> MapString;
128   Вызывает MapString.Append(TEXT("{ "))
129   Объявляет — bool bFirst = true;
130   Перебор — for (const FConversationNodeParameterPair& Entry : InParameters)
132     Если (!bFirst)
134       Вызывает MapString.Append(TEXT(", "))
137     Записывает в bFirst значение false
139     Вызывает MapString.Append(Entry.Name)
140     Вызывает MapString.Append(TEXT(": "))
141     Вызывает MapString.Append(Entry.Value)
143   Вызывает MapString.Append(TEXT("}"))
145   Возвращает MapString.ToString()
148 Возвращает FString()
```

<a id="sym-228163"></a>

## FConversationChoiceReference::ToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 153 · function

```
FString FConversationChoiceReference::ToString() const
```

AST · строки 153–156

```
155 Возвращает FString::Printf(TEXT("(Node=%s, Params=%s)"), *NodeReference.ToString(), *LexToString(NodeParameters))
```

<a id="sym-228164"></a>

## FAdvanceConversationRequest::ToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 162 · function

```
FString FAdvanceConversationRequest::ToString() const
```

AST · строки 162–165

```
164 Возвращает FString::Printf(TEXT("(Choice=%s, UserParams=%s)"), *Choice.ToString(), *LexToString(UserParameters))
```

<a id="sym-228165"></a>

## FClientConversationOptionEntry::ToAdvanceConversationRequest

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 169 · function

```
FAdvanceConversationRequest FClientConversationOptionEntry::ToAdvanceConversationRequest(const TArray<FConversationNodeParameterPair> & InUserParameters) const
```

AST · строки 169–176

```
171 Объявляет — FAdvanceConversationRequest Request;
172 Записывает в Request.Choice значение ChoiceReference
173 Записывает в Request.UserParameters значение InUserParameters
175 Возвращает Request
```

<a id="sym-228166"></a>

## FConversationBranchPointBuilder::AddChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 180 · function

```
void FConversationBranchPointBuilder::AddChoice(const FConversationContext & InContext,FClientConversationOptionEntry && InChoice)
```

AST · строки 180–191

```
182 Объявляет — FConversationBranchPoint BranchPoint;
183 Записывает в BranchPoint.ClientChoice значение MoveTemp(InChoice)
184 Если (!BranchPoint.ClientChoice.ChoiceReference.NodeReference.IsValid())
186   Записывает в BranchPoint.ClientChoice.ChoiceReference.NodeReference значение InContext.GetTaskBeingConsidered()->GetNodeGuid()
188 Записывает в BranchPoint.ReturnScopeStack значение InContext.GetReturnScopeStack()
190 Вызывает BranchPoints.Add(MoveTemp(BranchPoint))
```

<a id="sym-228167"></a>

## FConversationParticipants::GetParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 195 · function

```
const FConversationParticipantEntry * FConversationParticipants::GetParticipant(FGameplayTag ParticipantID) const
```

AST · строки 195–205

```
197 Перебор — for (const FConversationParticipantEntry& Entry : List)
199   Если (Entry.ParticipantID == ParticipantID)
201     Возвращает &Entry
204 Возвращает nullptr
```

<a id="sym-228168"></a>

## FConversationParticipants::GetParticipantComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 207 · function

```
UConversationParticipantComponent * FConversationParticipants::GetParticipantComponent(FGameplayTag ParticipantID) const
```

AST · строки 207–214

```
209 Если (const FConversationParticipantEntry* Entry = GetParticipant(ParticipantID))
211   Возвращает Entry->GetParticipantComponent()
213 Возвращает nullptr
```

<a id="sym-228169"></a>

## FConversationParticipants::Contains

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Private/ConversationTypes.cpp, строка 216 · function

```
bool FConversationParticipants::Contains(AActor * PotentialParticipant) const
```

AST · строки 216–227

```
218 Перебор — for (const FConversationParticipantEntry& Entry : List)
220   Если (Entry.Actor == PotentialParticipant)
222     Возвращает true
226 Возвращает false
```

<a id="sym-228170"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/CommonConversationRuntimeLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCommonConversationRuntime,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-228171"></a>

## FCommonConversationRuntimeModule::StartupModule

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/CommonConversationRuntimeModule.h, строка 12 · prototype

```
void FCommonConversationRuntimeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227980)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-228172"></a>

## FCommonConversationRuntimeModule::ShutdownModule

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/CommonConversationRuntimeModule.h, строка 13 · prototype

```
void FCommonConversationRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0228.md#sym-227981)

<a id="sym-228173"></a>

## UConversationChoiceNode::GetHideChoiceClassName

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationChoiceNode.h, строка 30 · function

```
bool UConversationChoiceNode::GetHideChoiceClassName() const
```

AST · строки 30–30

```
30 Возвращает bHideChoiceClassName
```

<a id="sym-228174"></a>

## UConversationChoiceNode::GenerateChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationChoiceNode.h, строка 32 · prototype

```
UE_API bool UConversationChoiceNode::GenerateChoice(const FConversationContext & Context,FClientConversationOptionEntry & ChoiceEntry) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227982)

<a id="sym-228175"></a>

## UConversationChoiceNode::NotifyChoicePickedByUser

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationChoiceNode.h, строка 34 · prototype

```
UE_API void UConversationChoiceNode::NotifyChoicePickedByUser(const FConversationContext & InContext,const FClientConversationOptionEntry & InClientChoice) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227984)

<a id="sym-228176"></a>

## UConversationChoiceNode::FillChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationChoiceNode.h, строка 38 · prototype

```
UE_API void UConversationChoiceNode::FillChoice(const FConversationContext & Context,FClientConversationOptionEntry & ChoiceEntry) const
```

Явное объявление · строки 38–38

```
38 Событие UConversationChoiceNode::FillChoice допускает переопределение в Blueprint. Нативная точка реализации — FillChoice_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0228.md#sym-227983)

<a id="sym-228177"></a>

## FConversationTaskResult::AbortConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 75 · function

```
FConversationTaskResult FConversationTaskResult::AbortConversation()
```

AST · строки 75–78

```
77 Возвращает FConversationTaskResult(EConversationTaskResultType::AbortConversation, FAdvanceConversationRequest(), FClientConversationMessage())
```

<a id="sym-228178"></a>

## FConversationTaskResult::AdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 80 · function

```
FConversationTaskResult FConversationTaskResult::AdvanceConversation()
```

AST · строки 80–83

```
82 Возвращает FConversationTaskResult(EConversationTaskResultType::AdvanceConversation, FAdvanceConversationRequest(), FClientConversationMessage())
```

<a id="sym-228179"></a>

## FConversationTaskResult::AdvanceConversationWithChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 85 · function

```
FConversationTaskResult FConversationTaskResult::AdvanceConversationWithChoice(const FAdvanceConversationRequest & InAdvanceToChoice)
```

AST · строки 85–88

```
87 Возвращает FConversationTaskResult(EConversationTaskResultType::AdvanceConversationWithChoice, InAdvanceToChoice, FClientConversationMessage())
```

<a id="sym-228180"></a>

## FConversationTaskResult::PauseConversationAndSendClientChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 90 · function

```
FConversationTaskResult FConversationTaskResult::PauseConversationAndSendClientChoices(const FClientConversationMessage & InMessage)
```

AST · строки 90–93

```
92 Возвращает FConversationTaskResult(EConversationTaskResultType::PauseConversationAndSendClientChoices, FAdvanceConversationRequest(), InMessage)
```

<a id="sym-228181"></a>

## FConversationTaskResult::ReturnToLastClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 95 · function

```
FConversationTaskResult FConversationTaskResult::ReturnToLastClientChoice()
```

AST · строки 95–98

```
97 Возвращает FConversationTaskResult(EConversationTaskResultType::ReturnToLastClientChoice, FAdvanceConversationRequest(), FClientConversationMessage())
```

<a id="sym-228182"></a>

## FConversationTaskResult::ReturnToCurrentClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 100 · function

```
FConversationTaskResult FConversationTaskResult::ReturnToCurrentClientChoice()
```

AST · строки 100–103

```
102 Возвращает FConversationTaskResult(EConversationTaskResultType::ReturnToCurrentClientChoice, FAdvanceConversationRequest(), FClientConversationMessage())
```

<a id="sym-228183"></a>

## FConversationTaskResult::ReturnToConversationStart

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 105 · function

```
FConversationTaskResult FConversationTaskResult::ReturnToConversationStart()
```

AST · строки 105–108

```
107 Возвращает FConversationTaskResult(EConversationTaskResultType::ReturnToConversationStart, FAdvanceConversationRequest(), FClientConversationMessage())
```

<a id="sym-228184"></a>

## FConversationTaskResult::GetType

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 110 · function

```
EConversationTaskResultType FConversationTaskResult::GetType() const
```

AST · строки 110–110

```
110 Возвращает Type
```

<a id="sym-228185"></a>

## FConversationTaskResult::GetChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 111 · function

```
const FAdvanceConversationRequest & FConversationTaskResult::GetChoice() const
```

Границы Ctags · строки 111–111

```
111 Вызывает ensure(Type == EConversationTaskResultType::AdvanceConversationWithChoice)
111 Возвращает AdvanceToChoice
```

<a id="sym-228186"></a>

## FConversationTaskResult::GetMessage

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 112 · function

```
const FClientConversationMessage & FConversationTaskResult::GetMessage() const
```

Границы Ctags · строки 112–112

```
112 Вызывает ensure(Type == EConversationTaskResultType::PauseConversationAndSendClientChoices)
112 Возвращает Message
```

<a id="sym-228187"></a>

## FConversationTaskResult::CanConversationContinue

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 114 · function

```
bool FConversationTaskResult::CanConversationContinue() const
```

AST · строки 114–117

```
116 Возвращает !(Type == EConversationTaskResultType::Invalid || Type == EConversationTaskResultType::AbortConversation)
```

<a id="sym-228188"></a>

## FConversationTaskResult::FConversationTaskResult

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 120 · function

```
FConversationTaskResult::FConversationTaskResult()
```

AST · строки 120–120

```
120 Инициализирует — : Type(EConversationTaskResultType::Invalid)
120 Пустое тело функции.
```

<a id="sym-228189"></a>

## FConversationTaskResult::FConversationTaskResult

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 127 · function

```
FConversationTaskResult::FConversationTaskResult(EForceInit)
```

AST · строки 127–130

```
128 Инициализирует — : Type(EConversationTaskResultType::Invalid)
129 Пустое тело функции.
```

<a id="sym-228190"></a>

## FConversationTaskResult::FConversationTaskResult

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 133 · function

```
FConversationTaskResult::FConversationTaskResult(EConversationTaskResultType InType,const FAdvanceConversationRequest & InAdvanceToChoice,const FClientConversationMessage & InMessage)
```

AST · строки 133–138

```
134 Инициализирует — : Type(InType) , AdvanceToChoice(InAdvanceToChoice) , Message(InMessage)
137 Пустое тело функции.
```

<a id="sym-228191"></a>

## FConversationContext::CreateServerContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 170 · prototype

```
UE_API FConversationContext FConversationContext::CreateServerContext(UConversationInstance * InActiveConversation,const UConversationTaskNode * InTaskBeingConsidered)
```

[Разбор связанной реализации](symbols-0228.md#sym-227985)

<a id="sym-228192"></a>

## FConversationContext::CreateClientContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 171 · prototype

```
UE_API FConversationContext FConversationContext::CreateClientContext(UConversationParticipantComponent * InParticipantComponent,const UConversationTaskNode * InTaskBeingConsidered)
```

[Разбор связанной реализации](symbols-0228.md#sym-227986)

<a id="sym-228193"></a>

## FConversationContext::CreateChildContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 173 · prototype

```
UE_API FConversationContext FConversationContext::CreateChildContext(const UConversationTaskNode * NewTaskBeingConsidered) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227987)

<a id="sym-228194"></a>

## FConversationContext::CreateReturnScopeContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 174 · prototype

```
UE_API FConversationContext FConversationContext::CreateReturnScopeContext(const FConversationNodeHandle & NewReturnScope) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227988)

<a id="sym-228195"></a>

## FConversationContext::GetWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 176 · prototype

```
UE_API UWorld * FConversationContext::GetWorld() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227989)

<a id="sym-228196"></a>

## FConversationContext::GetCurrentNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 178 · prototype

```
UE_API FConversationNodeHandle FConversationContext::GetCurrentNodeHandle() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227990)

<a id="sym-228197"></a>

## FConversationContext::GetConversationRegistry

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 180 · function

```
UConversationRegistry & FConversationContext::GetConversationRegistry() const
```

Границы Ctags с фрагментами · строки 180–180

```
180 Операция — check(ConversationRegistry) return *ConversationRegistry
```

<a id="sym-228198"></a>

## FConversationContext::GetActiveConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 182 · function

```
UConversationInstance * FConversationContext::GetActiveConversation() const
```

AST · строки 182–182

```
182 Вызывает ensure(IsServerContext())
182 Возвращает ActiveConversation
```

<a id="sym-228199"></a>

## FConversationContext::TryGetActiveConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 183 · function

```
UConversationInstance * FConversationContext::TryGetActiveConversation() const
```

AST · строки 183–183

```
183 Возвращает IsServerContext() ? ActiveConversation : nullptr
```

<a id="sym-228200"></a>

## FConversationContext::GetTaskBeingConsidered

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 185 · function

```
const UConversationTaskNode * FConversationContext::GetTaskBeingConsidered() const
```

AST · строки 185–185

```
185 Возвращает TaskBeingConsidered
```

<a id="sym-228201"></a>

## FConversationContext::GetReturnScopeStack

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 187 · function

```
const TArray<FConversationNodeHandle> & FConversationContext::GetReturnScopeStack() const
```

Границы Ctags · строки 187–187

```
187 Возвращает ReturnScopeStack
```

<a id="sym-228202"></a>

## FConversationContext::GetParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 189 · prototype

```
UE_API const FConversationParticipantEntry * FConversationContext::GetParticipant(const FGameplayTag & ParticipantTag) const
```

[Разбор связанной реализации](symbols-0228.md#sym-227992)

<a id="sym-228203"></a>

## FConversationContext::GetParticipantComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 191 · function

```
UConversationParticipantComponent * FConversationContext::GetParticipantComponent(const FGameplayTag & ParticipantTag) const
```

AST · строки 191–199

```
193 Если (const FConversationParticipantEntry* Participant = GetParticipant(ParticipantTag))
195   Возвращает Participant->GetParticipantComponent()
198 Возвращает nullptr
```

<a id="sym-228204"></a>

## FConversationContext::GetParticipantActor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 201 · function

```
AActor * FConversationContext::GetParticipantActor(const FGameplayTag & ParticipantTag) const
```

AST · строки 201–209

```
203 Если (const FConversationParticipantEntry* Participant = GetParticipant(ParticipantTag))
205   Возвращает Participant->Actor
208 Возвращает nullptr
```

<a id="sym-228205"></a>

## FConversationContext::GetParticipantsCopy

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 211 · prototype

```
UE_API FConversationParticipants FConversationContext::GetParticipantsCopy() const
```

[Разбор связанной реализации](symbols-0228.md#sym-227991)

<a id="sym-228206"></a>

## FConversationContext::IsServerContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 213 · function

```
bool FConversationContext::IsServerContext() const
```

AST · строки 213–213

```
213 Возвращает bServer_PRIVATE
```

<a id="sym-228207"></a>

## FConversationContext::IsClientContext

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 214 · function

```
bool FConversationContext::IsClientContext() const
```

AST · строки 214–214

```
214 Возвращает bClient_PRIVATE
```

<a id="sym-228208"></a>

## UConversationContextHelpers::GetConversationInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 253 · prototype

```
UE_API UConversationInstance * UConversationContextHelpers::GetConversationInstance(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0228.md#sym-227993)

Комментарий исходника

```
Returns the conversation instance object associated with the conversation context provided, or nullptr if not valid
```

<a id="sym-228209"></a>

## UConversationContextHelpers::GetCurrentConversationNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 257 · prototype

```
UE_API FConversationNodeHandle UConversationContextHelpers::GetCurrentConversationNodeHandle(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0228.md#sym-227996)

Комментарий исходника

```
Returns the FConversationNodeHandle of the conversation instance associated with this context, or a handle with an invalid FGuid if not possible
```

<a id="sym-228210"></a>

## UConversationContextHelpers::MakeConversationParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 264 · prototype

```
UE_API void UConversationContextHelpers::MakeConversationParticipant(const FConversationContext & Context,AActor * ParticipantActor,FGameplayTag ParticipantTag)
```

[Разбор связанной реализации](symbols-0228.md#sym-227997)

Комментарий исходника

```
Registers an actor as part of the conversation, that actor doesn't need to have the UConversationParticipantComponent
it won't be added though.
```

<a id="sym-228211"></a>

## UConversationContextHelpers::AdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 270 · prototype

```
UE_API FConversationTaskResult UConversationContextHelpers::AdvanceConversation(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0228.md#sym-227998)

Комментарий исходника

```
Constructs and returns a FConversationTaskResult configured with EConversationTaskResultType::AdvanceConversation
```

<a id="sym-228212"></a>

## UConversationContextHelpers::AdvanceConversationWithChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 274 · prototype

```
UE_API FConversationTaskResult UConversationContextHelpers::AdvanceConversationWithChoice(const FConversationContext & Context,const FAdvanceConversationRequest & Choice)
```

[Разбор связанной реализации](symbols-0228.md#sym-227999)

Комментарий исходника

```
Constructs and returns a FConversationTaskResult configured with EConversationTaskResultType::AdvanceConversationWithChoice
```

<a id="sym-228213"></a>

## UConversationContextHelpers::PauseConversationAndSendClientChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 278 · prototype

```
UE_API FConversationTaskResult UConversationContextHelpers::PauseConversationAndSendClientChoices(const FConversationContext & Context,const FClientConversationMessage & Message)
```

[Разбор связанной реализации](symbols-0228.md#sym-228000)

Комментарий исходника

```
Constructs and returns a FConversationTaskResult configured with EConversationTaskResultType::PauseConversationAndSendClientChoices
```

<a id="sym-228214"></a>

## UConversationContextHelpers::ReturnToLastClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 282 · prototype

```
UE_API FConversationTaskResult UConversationContextHelpers::ReturnToLastClientChoice(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228001)

Комментарий исходника

```
Constructs and returns a FConversationTaskResult configured with EConversationTaskResultType::ReturnToLastClientChoice
```

<a id="sym-228215"></a>

## UConversationContextHelpers::ReturnToCurrentClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 286 · prototype

```
UE_API FConversationTaskResult UConversationContextHelpers::ReturnToCurrentClientChoice(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228002)

Комментарий исходника

```
Constructs and returns a FConversationTaskResult configured with EConversationTaskResultType::ReturnToCurrentClientChoice
```

<a id="sym-228216"></a>

## UConversationContextHelpers::ReturnToConversationStart

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 290 · prototype

```
UE_API FConversationTaskResult UConversationContextHelpers::ReturnToConversationStart(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228003)

Комментарий исходника

```
Constructs and returns a FConversationTaskResult configured with EConversationTaskResultType::ReturnToConversationStart
```

<a id="sym-228217"></a>

## UConversationContextHelpers::AbortConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 294 · prototype

```
UE_API FConversationTaskResult UConversationContextHelpers::AbortConversation(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228004)

Комментарий исходника

```
Constructs and returns a FConversationTaskResult configured with EConversationTaskResultType::AbortConversation
```

<a id="sym-228218"></a>

## UConversationContextHelpers::CanConversationContinue

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 301 · prototype

```
UE_API bool UConversationContextHelpers::CanConversationContinue(const FConversationTaskResult & ConversationTasResult)
```

[Разбор связанной реализации](symbols-0229.md#sym-228005)

Комментарий исходника

```
Checks the provided task result against any which would end the conversation e.g. EConversationTaskResultType::Invalid 
or EConversationTaskResultType::AbortConversation
```

<a id="sym-228219"></a>

## UConversationContextHelpers::GetConversationParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 308 · prototype

```
UE_API UConversationParticipantComponent * UConversationContextHelpers::GetConversationParticipant(const FConversationContext & Context,FGameplayTag ParticipantTag)
```

[Разбор связанной реализации](symbols-0228.md#sym-227994)

Комментарий исходника

```
Returns the conversation participant component belonging to the participant indicated by 'ParticipantTag', or nullptr if not found
```

<a id="sym-228220"></a>

## UConversationContextHelpers::GetConversationParticipantActor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 312 · prototype

```
UE_API AActor * UConversationContextHelpers::GetConversationParticipantActor(const FConversationContext & Context,FGameplayTag ParticipantTag)
```

[Разбор связанной реализации](symbols-0228.md#sym-227995)

Комментарий исходника

```
Returns the conversation participant actor indicated by 'ParticipantTag', or nullptr if not found
```

<a id="sym-228221"></a>

## UConversationContextHelpers::FindConversationComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationContext.h, строка 316 · prototype

```
UE_API UConversationParticipantComponent * UConversationContextHelpers::FindConversationComponent(AActor * Actor)
```

[Разбор связанной реализации](symbols-0229.md#sym-228006)

Комментарий исходника

```
Wrapper to find and return any UConversationParticipantComponent belonging to the provided parameter actor
```

<a id="sym-228222"></a>

## UConversationDatabase::UConversationDatabase

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 79 · prototype

```
UE_API UConversationDatabase::UConversationDatabase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0229.md#sym-228007)

<a id="sym-228223"></a>

## UConversationDatabase::PostDuplicate

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 82 · prototype

```
UE_API void UConversationDatabase::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0229.md#sym-228008)

<a id="sym-228224"></a>

## UConversationDatabase::IsDataValid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 83 · prototype

```
UE_API EDataValidationResult UConversationDatabase::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228011)

<a id="sym-228225"></a>

## UConversationDatabase::ValidateOutBoundConnections

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 84 · prototype

```
UE_API EDataValidationResult UConversationDatabase::ValidateOutBoundConnections(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228012)

<a id="sym-228226"></a>

## UConversationDatabase::PreSave

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 85 · prototype

```
UE_API void UConversationDatabase::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0229.md#sym-228010)

<a id="sym-228227"></a>

## UConversationDatabase::GetFullNodeMap

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 87 · function

```
const TMap<FGuid,TObjectPtr<UConversationNode>> & UConversationDatabase::GetFullNodeMap() const
```

Границы Ctags · строки 87–87

```
87 Возвращает FullNodeMap
```

<a id="sym-228228"></a>

## UConversationDatabase::IsNodeReachable

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 90 · function

```
bool UConversationDatabase::IsNodeReachable(const FGuid & NodeGUID) const
```

Возвращает результат ReachableNodeMap.Contains с аргументами NodeGUID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает ReachableNodeMap.Contains(NodeGUID)
```

<a id="sym-228229"></a>

## UConversationDatabase::GetDebugParticipantColor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 92 · prototype

```
UE_API FLinearColor UConversationDatabase::GetDebugParticipantColor(FGameplayTag ParticipantID) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228009)

<a id="sym-228230"></a>

## UConversationDatabase::GetGuidFromNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 137 · prototype

```
UE_API FGuid UConversationDatabase::GetGuidFromNode(const UConversationNode * NodeToFind) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228013)

<a id="sym-228231"></a>

## UConversationDatabase::GetSourceGraphNodeFromGuid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationDatabase.h, строка 138 · prototype

```
UE_API TObjectPtr<class UEdGraphNode> UConversationDatabase::GetSourceGraphNodeFromGuid(FGuid NodeToFind) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228014)

<a id="sym-228232"></a>

## UConversationEntryPointNode::GetIdentifier

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationEntryPointNode.h, строка 21 · prototype

```
UE_API FString UConversationEntryPointNode::GetIdentifier()
```

[Разбор связанной реализации](symbols-0229.md#sym-228015)

<a id="sym-228233"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAllParticipantsNotifiedOfStartEvent,UConversationInstance *,ConversationInstance)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAllParticipantsNotifiedOfStartEvent,UConversationInstance *,ConversationInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-228234"></a>

## UConversationInstance::DECLARE_EVENT_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 36 · prototype

```
UConversationInstance::DECLARE_EVENT_OneParam(UConversationInstance,FOnAllParticipantsNotifiedOfStartEvent,UConversationInstance *)
```

Явное объявление · строки 36–36

```
Объявляет событие. Аргументы объявления — (UConversationInstance,FOnAllParticipantsNotifiedOfStartEvent,UConversationInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-228235"></a>

## UConversationInstance::UConversationInstance

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 40 · prototype

```
UE_API UConversationInstance::UConversationInstance()
```

[Разбор связанной реализации](symbols-0229.md#sym-228017)

<a id="sym-228236"></a>

## UConversationInstance::GetWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 42 · prototype

```
UE_API UWorld * UConversationInstance::GetWorld() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228018)

<a id="sym-228237"></a>

## UConversationInstance::ServerRemoveParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 47 · prototype

```
UE_API void UConversationInstance::ServerRemoveParticipant(const FGameplayTag & ParticipantID,const FConversationParticipants & PreservedParticipants)
```

[Разбор связанной реализации](symbols-0229.md#sym-228019)

Комментарий исходника

```
Should be called with a copy of the conversation participants before any removals happen, that way clients can properly respond to the end of their respective conversations
with an accurate account of who was in that conversation.
```

<a id="sym-228238"></a>

## UConversationInstance::ServerAssignParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 49 · prototype

```
UE_API void UConversationInstance::ServerAssignParticipant(const FGameplayTag & ParticipantID,AActor * ParticipantActor)
```

[Разбор связанной реализации](symbols-0229.md#sym-228020)

<a id="sym-228239"></a>

## UConversationInstance::ServerStartConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 51 · prototype

```
UE_API void UConversationInstance::ServerStartConversation(const FGameplayTag & EntryPoint,const UConversationDatabase * Graph=nullptr,const FString & EntryPointIdentifier=FString ())
```

[Разбор связанной реализации](symbols-0229.md#sym-228021)

<a id="sym-228240"></a>

## UConversationInstance::ServerAdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 53 · prototype

```
UE_API void UConversationInstance::ServerAdvanceConversation(const FAdvanceConversationRequest & InChoicePicked)
```

[Разбор связанной реализации](symbols-0229.md#sym-228025)

<a id="sym-228241"></a>

## UConversationInstance::OnInvalidBranchChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 55 · prototype

```
UE_API void UConversationInstance::OnInvalidBranchChoice(const FAdvanceConversationRequest & InChoicePicked)
```

[Разбор связанной реализации](symbols-0229.md#sym-228026)

<a id="sym-228242"></a>

## UConversationInstance::ServerAbortConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 57 · prototype

```
UE_API void UConversationInstance::ServerAbortConversation()
```

[Разбор связанной реализации](symbols-0229.md#sym-228027)

<a id="sym-228243"></a>

## UConversationInstance::ServerRefreshConversationChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 59 · prototype

```
UE_API void UConversationInstance::ServerRefreshConversationChoices()
```

[Разбор связанной реализации](symbols-0229.md#sym-228034)

<a id="sym-228244"></a>

## UConversationInstance::ServerRefreshTaskChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 61 · prototype

```
UE_API void UConversationInstance::ServerRefreshTaskChoiceData(const FConversationNodeHandle & Handle)
```

[Разбор связанной реализации](symbols-0229.md#sym-228035)

<a id="sym-228245"></a>

## UConversationInstance::ServerRefreshCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 65 · prototype

```
UE_API void UConversationInstance::ServerRefreshCurrentConversationNode()
```

[Разбор связанной реализации](symbols-0229.md#sym-228036)

Комментарий исходника

```
Attempts to process the current conversation node again - only useful in very specific circumstances where you'd want to re-run the current node
without having to deal with conversation flow changes.
```

<a id="sym-228246"></a>

## UConversationInstance::GetInstanceMemory

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 71 · function

```
FConversationMemory & UConversationInstance::GetInstanceMemory()
```

Границы Ctags · строки 71–71

```
71 Возвращает InstanceMemory
```

<a id="sym-228247"></a>

## UConversationInstance::DetermineBranches

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 73 · prototype

```
UE_API TArray<FGuid> UConversationInstance::DetermineBranches(const TArray<FGuid> & SourceList,EConversationRequirementResult MaximumRequirementResult=EConversationRequirementResult::Passed)
```

[Разбор связанной реализации](symbols-0229.md#sym-228042)

<a id="sym-228248"></a>

## UConversationInstance::GetParticipantListCopy

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 77 · function

```
TArray<FConversationParticipantEntry> UConversationInstance::GetParticipantListCopy() const
```

AST · строки 77–80

```
79 Возвращает Participants.List
```

<a id="sym-228249"></a>

## UConversationInstance::GetParticipantList

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 82 · function

```
const TArray<FConversationParticipantEntry> & UConversationInstance::GetParticipantList() const
```

Границы Ctags · строки 82–85

```
84 Возвращает Participants.List
```

<a id="sym-228250"></a>

## UConversationInstance::GetParticipantsCopy

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 87 · function

```
FConversationParticipants UConversationInstance::GetParticipantsCopy() const
```

AST · строки 87–90

```
89 Возвращает Participants
```

<a id="sym-228251"></a>

## UConversationInstance::GetParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 92 · function

```
const FConversationParticipantEntry * UConversationInstance::GetParticipant(FGameplayTag ParticipantID) const
```

Возвращает результат Participants.GetParticipant с аргументами ParticipantID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Participants.GetParticipant(ParticipantID)
```

<a id="sym-228252"></a>

## UConversationInstance::GetParticipantComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 97 · function

```
UConversationParticipantComponent * UConversationInstance::GetParticipantComponent(FGameplayTag ParticipantID) const
```

Возвращает результат Participants.GetParticipantComponent с аргументами ParticipantID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Participants.GetParticipantComponent(ParticipantID)
```

<a id="sym-228253"></a>

## UConversationInstance::GetActiveConversationGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 102 · function

```
const UConversationDatabase * UConversationInstance::GetActiveConversationGraph() const
```

Возвращает результат ActiveConversationGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает ActiveConversationGraph.Get()
```

<a id="sym-228254"></a>

## UConversationInstance::GetCurrentNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 107 · function

```
const FConversationNodeHandle & UConversationInstance::GetCurrentNodeHandle() const
```

Возвращает результат CurrentBranchPoint.GetNodeHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 107–107

```
107 Возвращает CurrentBranchPoint.GetNodeHandle()
```

<a id="sym-228255"></a>

## UConversationInstance::GetCurrentChoiceReference

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 108 · function

```
const FConversationChoiceReference & UConversationInstance::GetCurrentChoiceReference() const
```

Границы Ctags · строки 108–108

```
108 Возвращает CurrentBranchPoint.ClientChoice.ChoiceReference
```

<a id="sym-228256"></a>

## UConversationInstance::GetCurrentUserConversationChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 109 · function

```
const TArray<FClientConversationOptionEntry> & UConversationInstance::GetCurrentUserConversationChoices() const
```

Границы Ctags · строки 109–109

```
109 Возвращает CurrentUserChoices
```

<a id="sym-228257"></a>

## UConversationInstance::OnStarted

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 112 · function

```
void UConversationInstance::OnStarted()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-228258"></a>

## UConversationInstance::OnEnded

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 113 · function

```
void UConversationInstance::OnEnded()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-228259"></a>

## UConversationInstance::ModifyCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 116 · prototype

```
UE_API void UConversationInstance::ModifyCurrentConversationNode(const FConversationChoiceReference & NewChoice)
```

[Разбор связанной реализации](symbols-0229.md#sym-228032)

<a id="sym-228260"></a>

## UConversationInstance::ModifyCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 117 · prototype

```
UE_API void UConversationInstance::ModifyCurrentConversationNode(const FConversationBranchPoint & NewBranchPoint)
```

[Разбор связанной реализации](symbols-0229.md#sym-228033)

<a id="sym-228261"></a>

## UConversationInstance::ReturnToLastClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 118 · prototype

```
UE_API void UConversationInstance::ReturnToLastClientChoice(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228029)

<a id="sym-228262"></a>

## UConversationInstance::ReturnToCurrentClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 119 · prototype

```
UE_API void UConversationInstance::ReturnToCurrentClientChoice(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228030)

<a id="sym-228263"></a>

## UConversationInstance::ReturnToStart

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 120 · prototype

```
UE_API void UConversationInstance::ReturnToStart(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228031)

<a id="sym-228264"></a>

## UConversationInstance::PauseConversationAndSendClientChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 121 · prototype

```
UE_API void UConversationInstance::PauseConversationAndSendClientChoices(const FConversationContext & Context,const FClientConversationMessage & ClientMessage)
```

[Разбор связанной реализации](symbols-0229.md#sym-228028)

<a id="sym-228265"></a>

## UConversationInstance::OnChoiceNodePickedByUser

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 122 · function

```
void UConversationInstance::OnChoiceNodePickedByUser(const FConversationContext & Context,const UConversationChoiceNode * ChoiceNode,const TArray<FConversationBranchPoint> & ValidDestinations)
```

Границы Ctags · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-228266"></a>

## UConversationInstance::AreAllParticipantsReadyToConverse

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 126 · prototype

```
UE_API bool UConversationInstance::AreAllParticipantsReadyToConverse() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228022)

<a id="sym-228267"></a>

## UConversationInstance::TryStartingConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 127 · prototype

```
UE_API void UConversationInstance::TryStartingConversation()
```

[Разбор связанной реализации](symbols-0229.md#sym-228023)

<a id="sym-228268"></a>

## UConversationInstance::GetCurrentBranchPoint

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 129 · function

```
const FConversationBranchPoint & UConversationInstance::GetCurrentBranchPoint() const
```

Границы Ctags · строки 129–129

```
129 Возвращает CurrentBranchPoint
```

<a id="sym-228269"></a>

## UConversationInstance::ResetConversationProgress

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 131 · prototype

```
UE_API void UConversationInstance::ResetConversationProgress()
```

[Разбор связанной реализации](symbols-0229.md#sym-228037)

<a id="sym-228270"></a>

## UConversationInstance::UpdateNextChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 132 · prototype

```
UE_API void UConversationInstance::UpdateNextChoices(const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228038)

<a id="sym-228271"></a>

## UConversationInstance::SetNextChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 133 · prototype

```
UE_API void UConversationInstance::SetNextChoices(const TArray<FConversationBranchPoint> & InAllChoices)
```

[Разбор связанной реализации](symbols-0229.md#sym-228039)

<a id="sym-228272"></a>

## UConversationInstance::FindBranchPointFromClientChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 134 · prototype

```
UE_API const FConversationBranchPoint * UConversationInstance::FindBranchPointFromClientChoice(const FConversationChoiceReference & InChoice) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228040)

<a id="sym-228273"></a>

## UConversationInstance::OnCurrentConversationNodeModified

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 137 · prototype

```
UE_API void UConversationInstance::OnCurrentConversationNodeModified()
```

[Разбор связанной реализации](symbols-0229.md#sym-228043)

<a id="sym-228274"></a>

## UConversationInstance::ProcessCurrentConversationNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 139 · prototype

```
UE_API void UConversationInstance::ProcessCurrentConversationNode()
```

[Разбор связанной реализации](symbols-0229.md#sym-228044)

<a id="sym-228275"></a>

## UConversationInstance::ChooseBranchIndex

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 142 · prototype

```
UE_API int32 UConversationInstance::ChooseBranchIndex(EConversationNodeBranchOrder BranchOrder,int32 NumBranchIndices)
```

[Разбор связанной реализации](symbols-0229.md#sym-228045)

Комментарий исходника

```
Chooses the next branch index. Called when the conversation advanced and the user did not select a choice
```

<a id="sym-228276"></a>

## UConversationInstance::GetCurrentChoiceTags

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 146 · function

```
const FGameplayTagContainer & UConversationInstance::GetCurrentChoiceTags() const
```

Границы Ctags · строки 146–146

```
146 Возвращает CurrentBranchPoint.ClientChoice.ChoiceTags
```

<a id="sym-228277"></a>

## UConversationInstance::HasConversationStarted

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationInstance.h, строка 185 · function

```
const bool UConversationInstance::HasConversationStarted() const
```

AST · строки 185–185

```
185 Возвращает bConversationStarted
```

<a id="sym-228278"></a>

## UConversationLibrary::UConversationLibrary

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationLibrary.h, строка 25 · prototype

```
UE_API UConversationLibrary::UConversationLibrary()
```

[Разбор связанной реализации](symbols-0229.md#sym-228047)

<a id="sym-228279"></a>

## UConversationLibrary::StartConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationLibrary.h, строка 28 · prototype

```
UE_API UConversationInstance * UConversationLibrary::StartConversation(const FGameplayTag & ConversationEntryTag,AActor * Instigator,const FGameplayTag & InstigatorTag,AActor * Target,const FGameplayTag & TargetTag,const TSubclassOf<UConversationInstance> ConversationInstanceClass={})
```

[Разбор связанной реализации](symbols-0229.md#sym-228048)

<a id="sym-228280"></a>

## UConversationLibrary::StartConversationFromGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationLibrary.h, строка 32 · prototype

```
UE_API UConversationInstance * UConversationLibrary::StartConversationFromGraph(const FGameplayTag & ConversationEntryTag,AActor * Instigator,const FGameplayTag & InstigatorTag,AActor * Target,const FGameplayTag & TargetTag,const UConversationDatabase * Graph,const FString & EntryPointIdentifier=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228049)

<a id="sym-228281"></a>

## UConversationLinkNode::UConversationLinkNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationLinkNode.h, строка 18 · prototype

```
UE_API UConversationLinkNode::UConversationLinkNode()
```

[Разбор связанной реализации](symbols-0229.md#sym-228050)

<a id="sym-228282"></a>

## UConversationLinkNode::GetRemoteEntryTag

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationLinkNode.h, строка 20 · function

```
FGameplayTag UConversationLinkNode::GetRemoteEntryTag() const
```

AST · строки 20–20

```
20 Возвращает RemoteEntryTag
```

<a id="sym-228283"></a>

## UConversationLinkNode::ExecuteTaskNode_Implementation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationLinkNode.h, строка 23 · prototype

```
UE_API FConversationTaskResult UConversationLinkNode::ExecuteTaskNode_Implementation(const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228051)

<a id="sym-228284"></a>

## UConversationLinkNode::GatherChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationLinkNode.h, строка 24 · prototype

```
UE_API void UConversationLinkNode::GatherChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228052)

<a id="sym-228285"></a>

## FConversationMemory::FConversationMemory

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 19 · function

```
FConversationMemory::FConversationMemory()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-228286"></a>

## FConversationMemory::~FConversationMemory

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 20 · prototype

```
UE_API FConversationMemory::~FConversationMemory()
```

[Разбор связанной реализации](symbols-0229.md#sym-228055)

<a id="sym-228287"></a>

## FConversationMemory::GetTaskMemoryOfType

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 23 · prototype

```
UE_API void * FConversationMemory::GetTaskMemoryOfType(const UConversationTaskNode & Task,const UScriptStruct * TaskMemoryStructType)
```

[Разбор связанной реализации](symbols-0229.md#sym-228056)

Комментарий исходника

```
NOTE: It is not valid for your memory struct to store a RAW UObject*, this data is not scanned for garbage collection.
```

<a id="sym-228288"></a>

## FConversationMemory::GetTaskMemory

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 27 · function

```
TStructTaskMemory * FConversationMemory::GetTaskMemory(const UConversationTaskNode & Task)
```

AST · строки 27–30

```
29 Возвращает static_cast<TStructTaskMemory*>(GetTaskMemoryOfType(Task, TStructTaskMemory::StaticStruct()))
```

<a id="sym-228289"></a>

## FConversationMemory::FConversationTaskMemoryKey::FConversationTaskMemoryKey

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 36 · prototype

```
FConversationMemory::FConversationTaskMemoryKey::FConversationTaskMemoryKey(const UConversationTaskNode & SourceTaskInstance,const UScriptStruct * TaskMemoryStructClass)
```

[Разбор связанной реализации](symbols-0229.md#sym-228053)

<a id="sym-228290"></a>

## FConversationMemory::FConversationTaskMemoryKey::GetTaskMemoryStruct

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 38 · prototype

```
const UScriptStruct * FConversationMemory::FConversationTaskMemoryKey::GetTaskMemoryStruct() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228054)

<a id="sym-228291"></a>

## FConversationMemory::FConversationTaskMemoryKey::operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 40 · function

```
bool FConversationMemory::FConversationTaskMemoryKey::operator ==(const FConversationTaskMemoryKey & Rhs) const
```

AST · строки 40–40

```
40 Возвращает SourceTaskInstanceKey == Rhs.SourceTaskInstanceKey && TaskMemoryStructClassKey == Rhs.TaskMemoryStructClassKey
```

<a id="sym-228292"></a>

## FConversationMemory::GetTypeHash

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 41 · function

```
uint32 FConversationMemory::GetTypeHash(const FConversationTaskMemoryKey & Key)
```

AST · строки 41–41

```
41 Возвращает Key.KeyHash
```

<a id="sym-228293"></a>

## FConversationMemory::FTaskMemoryAllocator::FTaskMemoryAllocator

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 55 · function

```
FConversationMemory::FTaskMemoryAllocator::FTaskMemoryAllocator()
```

AST · строки 55–58

```
56 Инициализирует — : SlabSize(16384)
57 Пустое тело функции.
```

<a id="sym-228294"></a>

## FConversationMemory::FTaskMemoryAllocator::~FTaskMemoryAllocator

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 60 · function

```
FConversationMemory::FTaskMemoryAllocator::~FTaskMemoryAllocator()
```

AST · строки 60–66

```
62 Перебор — for (void* Slab : Slabs)
64   Вызывает FMemory::Free(Slab)
```

<a id="sym-228295"></a>

## FConversationMemory::FTaskMemoryAllocator::Allocate

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationMemory.h, строка 68 · function

```
void * FConversationMemory::FTaskMemoryAllocator::Allocate(uint64 Size)
```

AST · строки 68–82

```
70 Объявляет — uint64 AllocationSize = Align(Size, 16);
71 Если (!CurrentSlab || CurrentSlabAllocatedSize + AllocationSize > SlabSize)
73   Обновляет TotalAllocatedSize операцией += с SlabSize
74   Объявляет — void* Allocation = FMemory::Malloc(SlabSize, 16);
75   Записывает в CurrentSlab значение reinterpret_cast<uint8*>(Allocation)
76   Записывает в CurrentSlabAllocatedSize значение 0
77   Вызывает Slabs.Add(CurrentSlab)
79 Объявляет — void* Allocation = CurrentSlab + CurrentSlabAllocatedSize;
80 Обновляет CurrentSlabAllocatedSize операцией += с AllocationSize
81 Возвращает Allocation
```

<a id="sym-228296"></a>

## FConversationNodeHandle::FConversationNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 39 · function

```
FConversationNodeHandle::FConversationNodeHandle()
```

AST · строки 39–39

```
39 Инициализирует — : NodeGUID(0, 0, 0, 0)
39 Пустое тело функции.
```

<a id="sym-228297"></a>

## FConversationNodeHandle::FConversationNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 40 · function

```
FConversationNodeHandle::FConversationNodeHandle(const FGuid & InNodeGUID)
```

AST · строки 40–40

```
40 Инициализирует — : NodeGUID(InNodeGUID)
40 Пустое тело функции.
```

<a id="sym-228298"></a>

## FConversationNodeHandle::IsValid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 45 · function

```
bool FConversationNodeHandle::IsValid() const
```

Возвращает результат NodeGUID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает NodeGUID.IsValid()
```

<a id="sym-228299"></a>

## FConversationNodeHandle::ToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 46 · function

```
FString FConversationNodeHandle::ToString() const
```

Возвращает результат NodeGUID.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает NodeGUID.ToString()
```

<a id="sym-228300"></a>

## FConversationNodeHandle::Invalidate

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 47 · function

```
void FConversationNodeHandle::Invalidate()
```

Передаёт управление NodeGUID.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает NodeGUID.Invalidate()
```

<a id="sym-228301"></a>

## FConversationNodeHandle::operator =

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 49 · function

```
FConversationNodeHandle & FConversationNodeHandle::operator =(const FGuid & InNodeGUID)
```

Границы Ctags · строки 49–53

```
51 Записывает в NodeGUID значение InNodeGUID
52 Возвращает *this
```

<a id="sym-228302"></a>

## FConversationNodeHandle::operator FGuid&

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 55 · function

```
FConversationNodeHandle::operator FGuid&()
```

Границы Ctags · строки 55–55

```
55 Возвращает NodeGUID
```

<a id="sym-228303"></a>

## FConversationNodeHandle::operator FGuid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 56 · function

```
FConversationNodeHandle::operator FGuid() const
```

Границы Ctags · строки 56–56

```
56 Возвращает NodeGUID
```

<a id="sym-228304"></a>

## FConversationNodeHandle::TryToResolve

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 62 · prototype

```
UE_API const UConversationNode * FConversationNodeHandle::TryToResolve(const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228112)

Комментарий исходника

```
Tries to resolve the node, this may fail, the guid might be bogus, or the node might not be
in memory.
```

<a id="sym-228305"></a>

## FConversationNodeHandle::TryToResolve_Slow

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 63 · prototype

```
UE_API const UConversationNode * FConversationNodeHandle::TryToResolve_Slow(UWorld * InWorld,const UConversationDatabase * Graph=nullptr) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228111)

<a id="sym-228306"></a>

## operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 66 · function

```
bool operator ==(const FConversationNodeHandle & Lhs,const FConversationNodeHandle & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.NodeGUID и правого операнда Rhs.NodeGUID.

AST · строки 66–66

```
66 Возвращает Lhs.NodeGUID == Rhs.NodeGUID
```

<a id="sym-228307"></a>

## operator !=

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 67 · function

```
bool operator !=(const FConversationNodeHandle & Lhs,const FConversationNodeHandle & Rhs)
```

AST · строки 67–67

```
67 Возвращает !(Lhs == Rhs)
```

<a id="sym-228308"></a>

## UConversationNode::GetWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 77 · prototype

```
UE_API UWorld * UConversationNode::GetWorld() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228058)

<a id="sym-228309"></a>

## UConversationNode::InitializeNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 80 · prototype

```
UE_API void UConversationNode::InitializeNode(UConversationNode * InParentNode)
```

[Разбор связанной реализации](symbols-0229.md#sym-228059)

Комментарий исходника

```
fill in data about tree structure
```

<a id="sym-228310"></a>

## UConversationNode::InitializeFromAsset

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 83 · prototype

```
UE_API void UConversationNode::InitializeFromAsset(UConversationDatabase & Asset)
```

[Разбор связанной реализации](symbols-0229.md#sym-228060)

Комментарий исходника

```
initialize any asset related data
```

<a id="sym-228311"></a>

## UConversationNode::DescribeRuntimeValues

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 86 · prototype

```
UE_API void UConversationNode::DescribeRuntimeValues(const UCommonDialogueConversation & OwnerComp,EConversationNodeDescriptionVerbosity Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228066)

Комментарий исходника

```
gathers description of all runtime parameters
```

<a id="sym-228312"></a>

## UConversationNode::GetParentNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 89 · function

```
UConversationNode * UConversationNode::GetParentNode() const
```

AST · строки 89–89

```
89 Возвращает ParentNode
```

<a id="sym-228313"></a>

## UConversationNode::GetDisplayNameText

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 92 · prototype

```
UE_API FText UConversationNode::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228061)

Комментарий исходника

```
@return name of node
```

<a id="sym-228314"></a>

## UConversationNode::GetRuntimeDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 95 · prototype

```
UE_API FText UConversationNode::GetRuntimeDescription(const UCommonDialogueConversation & OwnerComp,EConversationNodeDescriptionVerbosity Verbosity) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228062)

Комментарий исходника

```
@return string containing description of this node instance with all relevant runtime values
```

<a id="sym-228315"></a>

## UConversationNode::GetStaticDescription

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 98 · prototype

```
UE_API FText UConversationNode::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228063)

Комментарий исходника

```
@return string containing description of this node with all setup values
```

<a id="sym-228316"></a>

## UConversationNode::GetNodeGuid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 101 · function

```
FGuid UConversationNode::GetNodeGuid() const
```

AST · строки 101–101

```
101 Возвращает Compiled_NodeGUID
```

<a id="sym-228317"></a>

## UConversationNode::GetNodeIconName

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 105 · prototype

```
UE_API FName UConversationNode::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228067)

Комментарий исходника

```
Get the name of the icon used to display this node in the editor
```

<a id="sym-228318"></a>

## UConversationNode::OnNodeCreated

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 108 · function

```
void UConversationNode::OnNodeCreated()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-228319"></a>

## UConversationNode::ShowPropertyEditors

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 110 · function

```
bool UConversationNode::ShowPropertyEditors() const
```

AST · строки 110–113

```
112 Возвращает bShowPropertyEditors
```

<a id="sym-228320"></a>

## UConversationNode::ShowPropertyDetails

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 115 · function

```
bool UConversationNode::ShowPropertyDetails() const
```

AST · строки 115–123

```
117 Если (bShowPropertyEditors)
119   Возвращает false
122 Возвращает bShowPropertyDetails
```

<a id="sym-228321"></a>

## UConversationNode::GetDebugParticipantColor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 128 · prototype

```
UE_API FLinearColor UConversationNode::GetDebugParticipantColor(FGameplayTag ParticipantID) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228068)

<a id="sym-228322"></a>

## UConversationNode::ShouldHideProperty

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 132 · prototype

```
UE_API bool UConversationNode::ShouldHideProperty(FProperty * InTestProperty) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228065)

Комментарий исходника

```
@return true if this property should be hidden in static description, false if should be shown
```

<a id="sym-228323"></a>

## UConversationNodeWithLinks::IsOutBoundConnectionAllowed

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationNode.h, строка 180 · function

```
bool UConversationNodeWithLinks::IsOutBoundConnectionAllowed(const UConversationNodeWithLinks * OtherNode,FText & OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-228324"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnConversationStatusChanged,bool,bIsInConversation)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConversationStatusChanged,bool,bIsInConversation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-228325"></a>

## UConversationParticipantComponent::UConversationParticipantComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 27 · prototype

```
UE_API UConversationParticipantComponent::UConversationParticipantComponent()
```

[Разбор связанной реализации](symbols-0229.md#sym-228069)

<a id="sym-228326"></a>

## UConversationParticipantComponent::DECLARE_EVENT_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 30 · prototype

```
UConversationParticipantComponent::DECLARE_EVENT_OneParam(UConversationParticipantComponent,FConversationStatusChangedEvent,bool)
```

Явное объявление · строки 30–30

```
Объявляет событие. Аргументы объявления — (UConversationParticipantComponent,FConversationStatusChangedEvent,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-228327"></a>

## UConversationParticipantComponent::DECLARE_EVENT

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 33 · prototype

```
UConversationParticipantComponent::DECLARE_EVENT(UConversationParticipantComponent,FConversationStartedEvent)
```

Явное объявление · строки 33–33

```
Объявляет событие. Аргументы объявления — (UConversationParticipantComponent,FConversationStartedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-228328"></a>

## UConversationParticipantComponent::DECLARE_EVENT_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 36 · prototype

```
UConversationParticipantComponent::DECLARE_EVENT_OneParam(UConversationParticipantComponent,FConversationUpdatedEvent,const FClientConversationMessagePayload &)
```

Явное объявление · строки 36–36

```
Объявляет событие. Аргументы объявления — (UConversationParticipantComponent,FConversationUpdatedEvent,const FClientConversationMessagePayload &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-228329"></a>

## UConversationParticipantComponent::DECLARE_EVENT_TwoParams

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 39 · prototype

```
UConversationParticipantComponent::DECLARE_EVENT_TwoParams(UConversationParticipantComponent,FConversationTaskChoiceDataUpdatedEvent,const FConversationNodeHandle &,const FClientConversationOptionEntry &)
```

Явное объявление · строки 39–39

```
Объявляет событие. Аргументы объявления — (UConversationParticipantComponent,FConversationTaskChoiceDataUpdatedEvent,const FConversationNodeHandle &,const FClientConversationOptionEntry &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-228330"></a>

## UConversationParticipantComponent::SendClientConversationMessage

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 43 · prototype

```
UE_API void UConversationParticipantComponent::SendClientConversationMessage(const FConversationContext & Context,const FClientConversationMessagePayload & Payload)
```

[Разбор связанной реализации](symbols-0229.md#sym-228081)

<a id="sym-228331"></a>

## UConversationParticipantComponent::SendClientUpdatedChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 44 · prototype

```
UE_API void UConversationParticipantComponent::SendClientUpdatedChoices(const FConversationContext & Context,const bool bForcedRefresh=false)
```

[Разбор связанной реализации](symbols-0229.md#sym-228083)

<a id="sym-228332"></a>

## UConversationParticipantComponent::SendClientRefreshedTaskChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 45 · prototype

```
UE_API void UConversationParticipantComponent::SendClientRefreshedTaskChoiceData(const FConversationNodeHandle & Handle,const FConversationContext & Context)
```

[Разбор связанной реализации](symbols-0229.md#sym-228084)

<a id="sym-228333"></a>

## UConversationParticipantComponent::RequestServerAdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 48 · prototype

```
UE_API void UConversationParticipantComponent::RequestServerAdvanceConversation(const FAdvanceConversationRequest & InChoicePicked)
```

[Разбор связанной реализации](symbols-0229.md#sym-228090)

<a id="sym-228334"></a>

## UConversationParticipantComponent::ServerNotifyConversationStarted

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 51 · prototype

```
UE_API void UConversationParticipantComponent::ServerNotifyConversationStarted(UConversationInstance * Conversation,FGameplayTag AsParticipant)
```

[Разбор связанной реализации](symbols-0229.md#sym-228071)

<a id="sym-228335"></a>

## UConversationParticipantComponent::ServerNotifyConversationEnded

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 52 · prototype

```
UE_API void UConversationParticipantComponent::ServerNotifyConversationEnded(UConversationInstance * Conversation,const FConversationParticipants & PreservedParticipants)
```

[Разбор связанной реализации](symbols-0229.md#sym-228072)

<a id="sym-228336"></a>

## UConversationParticipantComponent::ServerNotifyExecuteTaskAndSideEffects

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 53 · prototype

```
UE_API void UConversationParticipantComponent::ServerNotifyExecuteTaskAndSideEffects(const FConversationNodeHandle & Handle,const UConversationDatabase * Graph=nullptr)
```

[Разбор связанной реализации](symbols-0229.md#sym-228073)

<a id="sym-228337"></a>

## UConversationParticipantComponent::ServerForAllConversationsRefreshChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 54 · prototype

```
UE_API void UConversationParticipantComponent::ServerForAllConversationsRefreshChoices(UConversationInstance * IgnoreConversation=nullptr)
```

[Разбор связанной реализации](symbols-0229.md#sym-228074)

<a id="sym-228338"></a>

## UConversationParticipantComponent::ServerForAllConversationsRefreshTaskChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 55 · prototype

```
UE_API void UConversationParticipantComponent::ServerForAllConversationsRefreshTaskChoiceData(const FConversationNodeHandle & Handle,UConversationInstance * IgnoreConversation)
```

[Разбор связанной реализации](symbols-0229.md#sym-228103)

<a id="sym-228339"></a>

## UConversationParticipantComponent::ServerIsReadyToConverse

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 58 · function

```
bool UConversationParticipantComponent::ServerIsReadyToConverse() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-228340"></a>

## UConversationParticipantComponent::ServerGetReadyToConverse

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 61 · prototype

```
UE_API void UConversationParticipantComponent::ServerGetReadyToConverse()
```

[Разбор связанной реализации](symbols-0229.md#sym-228075)

Комментарий исходника

```
Ask to this actor to change is state to be able to start a conversation
```

<a id="sym-228341"></a>

## UConversationParticipantComponent::ServerAbortAllConversations

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 64 · prototype

```
UE_API void UConversationParticipantComponent::ServerAbortAllConversations()
```

[Разбор связанной реализации](symbols-0229.md#sym-228102)

Комментарий исходника

```
Ask this actor to abort all active conversations
```

<a id="sym-228342"></a>

## UConversationParticipantComponent::GetParticipantMemory

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 66 · function

```
FConversationMemory & UConversationParticipantComponent::GetParticipantMemory()
```

Границы Ctags · строки 66–66

```
66 Возвращает ParticipantMemory
```

<a id="sym-228343"></a>

## UConversationParticipantComponent::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 68 · prototype

```
UConversationParticipantComponent::DECLARE_MULTICAST_DELEGATE_OneParam(FParticipantReadyToConverse,UConversationParticipantComponent *)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FParticipantReadyToConverse,UConversationParticipantComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-228344"></a>

## UConversationParticipantComponent::GetParticipantDisplayName

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 74 · prototype

```
UE_API FText UConversationParticipantComponent::GetParticipantDisplayName()
```

[Разбор связанной реализации](symbols-0229.md#sym-228076)

<a id="sym-228345"></a>

## UConversationParticipantComponent::IsInActiveConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 77 · prototype

```
UE_API bool UConversationParticipantComponent::IsInActiveConversation() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228089)

<a id="sym-228346"></a>

## UConversationParticipantComponent::GetCurrentNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 81 · prototype

```
UE_API FConversationNodeHandle UConversationParticipantComponent::GetCurrentNodeHandle() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228077)

<a id="sym-228347"></a>

## UConversationParticipantComponent::GetParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 83 · prototype

```
UE_API const FConversationParticipantEntry * UConversationParticipantComponent::GetParticipant(const FGameplayTag & ParticipantTag) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228078)

<a id="sym-228348"></a>

## UConversationParticipantComponent::GetParticipantActor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 86 · prototype

```
UE_API AActor * UConversationParticipantComponent::GetParticipantActor(const FGameplayTag & ParticipantTag) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228079)

<a id="sym-228349"></a>

## UConversationParticipantComponent::GetOtherParticipantActors

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 89 · prototype

```
UE_API void UConversationParticipantComponent::GetOtherParticipantActors(TArray<AActor * > & OutParticipantActors) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228080)

<a id="sym-228350"></a>

## UConversationParticipantComponent::ServerAdvanceConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 93 · prototype

```
UE_API void UConversationParticipantComponent::ServerAdvanceConversation(const FAdvanceConversationRequest & InChoicePicked)
```

Явное объявление · строки 93–93

```
93 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerAdvanceConversation_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228091)

<a id="sym-228351"></a>

## UConversationParticipantComponent::ClientUpdateParticipants

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 96 · prototype

```
UE_API void UConversationParticipantComponent::ClientUpdateParticipants(const FConversationParticipants & InParticipants)
```

Явное объявление · строки 96–96

```
96 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdateParticipants_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228092)

<a id="sym-228352"></a>

## UConversationParticipantComponent::ClientExecuteTaskAndSideEffects

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 99 · prototype

```
UE_API void UConversationParticipantComponent::ClientExecuteTaskAndSideEffects(FConversationNodeHandle Handle,const UConversationDatabase * Graph=nullptr)
```

Явное объявление · строки 99–99

```
99 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientExecuteTaskAndSideEffects_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228093)

<a id="sym-228353"></a>

## UConversationParticipantComponent::ClientUpdateConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 102 · prototype

```
UE_API void UConversationParticipantComponent::ClientUpdateConversation(const FClientConversationMessagePayload & Message)
```

Явное объявление · строки 102–102

```
102 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdateConversation_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228085)

<a id="sym-228354"></a>

## UConversationParticipantComponent::ClientUpdateConversationTaskChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 105 · prototype

```
UE_API void UConversationParticipantComponent::ClientUpdateConversationTaskChoiceData(FConversationNodeHandle Handle,const FClientConversationOptionEntry & OptionEntry)
```

Явное объявление · строки 105–105

```
105 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdateConversationTaskChoiceData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228086)

<a id="sym-228355"></a>

## UConversationParticipantComponent::ClientUpdateConversations

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 108 · prototype

```
UE_API void UConversationParticipantComponent::ClientUpdateConversations(int32 InConversationsActive)
```

Явное объявление · строки 108–108

```
108 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientUpdateConversations_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228082)

<a id="sym-228356"></a>

## UConversationParticipantComponent::ClientStartConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 111 · prototype

```
UE_API void UConversationParticipantComponent::ClientStartConversation(const FConversationParticipants & InParticipants)
```

Явное объявление · строки 111–111

```
111 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientStartConversation_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228087)

<a id="sym-228357"></a>

## UConversationParticipantComponent::ClientExitConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 114 · prototype

```
UE_API void UConversationParticipantComponent::ClientExitConversation(const FConversationParticipants & InParticipants)
```

Явное объявление · строки 114–114

```
114 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientExitConversation_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0229.md#sym-228088)

<a id="sym-228358"></a>

## UConversationParticipantComponent::OnRep_ConversationsActive

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 118 · prototype

```
UE_API void UConversationParticipantComponent::OnRep_ConversationsActive(int32 OldConversationsActive)
```

[Разбор связанной реализации](symbols-0229.md#sym-228094)

<a id="sym-228359"></a>

## UConversationParticipantComponent::OnEnterConversationState

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 120 · prototype

```
UE_API void UConversationParticipantComponent::OnEnterConversationState()
```

[Разбор связанной реализации](symbols-0229.md#sym-228095)

<a id="sym-228360"></a>

## UConversationParticipantComponent::OnLeaveConversationState

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 121 · prototype

```
UE_API void UConversationParticipantComponent::OnLeaveConversationState()
```

[Разбор связанной реализации](symbols-0229.md#sym-228098)

<a id="sym-228361"></a>

## UConversationParticipantComponent::OnConversationUpdated

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 122 · prototype

```
UE_API void UConversationParticipantComponent::OnConversationUpdated(const FClientConversationMessagePayload & Message)
```

[Разбор связанной реализации](symbols-0229.md#sym-228099)

<a id="sym-228362"></a>

## UConversationParticipantComponent::OnClientStartConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 124 · prototype

```
UE_API void UConversationParticipantComponent::OnClientStartConversation(const FConversationParticipants & InParticipants)
```

[Разбор связанной реализации](symbols-0229.md#sym-228100)

<a id="sym-228363"></a>

## UConversationParticipantComponent::OnClientExitConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 125 · prototype

```
UE_API void UConversationParticipantComponent::OnClientExitConversation(const FConversationParticipants & InParticipants)
```

[Разбор связанной реализации](symbols-0229.md#sym-228101)

<a id="sym-228364"></a>

## UConversationParticipantComponent::OnServerConversationStarted

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 128 · prototype

```
UE_API void UConversationParticipantComponent::OnServerConversationStarted(UConversationInstance * Conversation,FGameplayTag AsParticipant)
```

[Разбор связанной реализации](symbols-0229.md#sym-228096)

<a id="sym-228365"></a>

## UConversationParticipantComponent::OnServerConversationEnded

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 129 · prototype

```
UE_API void UConversationParticipantComponent::OnServerConversationEnded(UConversationInstance * Conversation)
```

[Разбор связанной реализации](symbols-0229.md#sym-228097)

<a id="sym-228366"></a>

## UConversationParticipantComponent::GetCurrentConversationForAuthority

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 133 · function

```
UConversationInstance * UConversationParticipantComponent::GetCurrentConversationForAuthority() const
```

AST · строки 133–133

```
133 Возвращает Auth_CurrentConversation
```

<a id="sym-228367"></a>

## UConversationParticipantComponent::GetConversationsForAuthority

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 134 · function

```
const TArray<UConversationInstance * > & UConversationParticipantComponent::GetConversationsForAuthority() const
```

Границы Ctags · строки 134–134

```
134 Возвращает Auth_Conversations
```

<a id="sym-228368"></a>

## UConversationParticipantComponent::GetConversationsActive

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 140 · function

```
int32 UConversationParticipantComponent::GetConversationsActive() const
```

AST · строки 140–140

```
140 Возвращает ConversationsActive
```

<a id="sym-228369"></a>

## UConversationParticipantComponent::GetLastMessage

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 143 · function

```
const FClientConversationMessagePayload & UConversationParticipantComponent::GetLastMessage() const
```

Границы Ctags · строки 143–143

```
143 Возвращает LastMessage
```

<a id="sym-228370"></a>

## UConversationParticipantComponent::GetLastMessageIndex

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 146 · function

```
const int32 UConversationParticipantComponent::GetLastMessageIndex() const
```

AST · строки 146–146

```
146 Возвращает MessageIndex
```

<a id="sym-228371"></a>

## UConversationParticipantComponent::GetIsFirstConversationUpdateBroadcasted

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationParticipantComponent.h, строка 148 · function

```
bool UConversationParticipantComponent::GetIsFirstConversationUpdateBroadcasted() const
```

AST · строки 148–148

```
148 Возвращает bIsFirstConversationUpdateBroadcasted
```

<a id="sym-228372"></a>

## FNetSerializeScriptStructCache_ConvVersion::InitForType

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 27 · prototype

```
UE_API void FNetSerializeScriptStructCache_ConvVersion::InitForType(UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0229.md#sym-228108)

<a id="sym-228373"></a>

## FNetSerializeScriptStructCache_ConvVersion::NetSerialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 30 · prototype

```
UE_API bool FNetSerializeScriptStructCache_ConvVersion::NetSerialize(FArchive & Ar,UScriptStruct * & Struct)
```

[Разбор связанной реализации](symbols-0229.md#sym-228110)

Комментарий исходника

```
Serializes reference to given script struct (must be in the cache)
```

<a id="sym-228374"></a>

## FConversationsHandle::Create

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 47 · prototype

```
UE_API TSharedPtr<FConversationsHandle> FConversationsHandle::Create(const UConversationRegistry * InOwningRegistry,const TSharedPtr<FStreamableHandle> & InStreamableHandle,const TArray<FGameplayTag> & InEntryTags)
```

[Разбор связанной реализации](symbols-0229.md#sym-228104)

<a id="sym-228375"></a>

## FConversationsHandle::FPrivateToken::FPrivateToken

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 51 · prototype

```
FConversationsHandle::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-228376"></a>

## FConversationsHandle::FConversationsHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 54 · prototype

```
UE_API FConversationsHandle::FConversationsHandle(FPrivateToken,UConversationRegistry * InOwningRegistry,const TSharedPtr<FStreamableHandle> & InStreamableHandle,const TArray<FGameplayTag> & InEntryTags)
```

[Разбор связанной реализации](symbols-0229.md#sym-228105)

<a id="sym-228377"></a>

## FConversationsHandle::Initialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 57 · prototype

```
void FConversationsHandle::Initialize()
```

[Разбор связанной реализации](symbols-0229.md#sym-228106)

<a id="sym-228378"></a>

## FConversationsHandle::HandleAvailableConversationsChanged

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 58 · prototype

```
void FConversationsHandle::HandleAvailableConversationsChanged()
```

[Разбор связанной реализации](symbols-0229.md#sym-228107)

<a id="sym-228379"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 67 · prototype

```
DECLARE_MULTICAST_DELEGATE(FAvailableConversationsChangedEvent)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FAvailableConversationsChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-228380"></a>

## UConversationRegistry::UConversationRegistry

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 78 · prototype

```
UE_API UConversationRegistry::UConversationRegistry()
```

[Разбор связанной реализации](symbols-0229.md#sym-228113)

<a id="sym-228381"></a>

## UConversationRegistry::GetFromWorld

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 80 · prototype

```
UE_API UConversationRegistry * UConversationRegistry::GetFromWorld(const UWorld * World)
```

[Разбор связанной реализации](symbols-0229.md#sym-228114)

<a id="sym-228382"></a>

## UConversationRegistry::Initialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 83 · prototype

```
UE_API void UConversationRegistry::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0229.md#sym-228115)

Комментарий исходника

```
UWorldSubsystem Begin
```

<a id="sym-228383"></a>

## UConversationRegistry::Deinitialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 84 · prototype

```
UE_API void UConversationRegistry::Deinitialize()
```

[Разбор связанной реализации](symbols-0229.md#sym-228116)

<a id="sym-228384"></a>

## UConversationRegistry::GetRuntimeNodeFromGUID

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 87 · prototype

```
UE_API UConversationNode * UConversationRegistry::GetRuntimeNodeFromGUID(const FGuid & NodeGUID,const UConversationDatabase * Graph=nullptr) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228120)

<a id="sym-228385"></a>

## UConversationRegistry::TryGetRuntimeNodeFromGUID

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 88 · prototype

```
UE_API UConversationNode * UConversationRegistry::TryGetRuntimeNodeFromGUID(const FGuid & NodeGUID,const UConversationDatabase * Graph=nullptr) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228121)

<a id="sym-228386"></a>

## UConversationRegistry::GetEntryPointGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 89 · prototype

```
UE_API TArray<FGuid> UConversationRegistry::GetEntryPointGUIDs(const FGameplayTag & EntryPoint) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228122)

<a id="sym-228387"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 91 · prototype

```
UE_API TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const FGameplayTag & EntryPoint) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228123)

<a id="sym-228388"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 92 · prototype

```
UE_API TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const FGuid & SourceGUID) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228124)

<a id="sym-228389"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 93 · prototype

```
UE_API TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const TArray<FGuid> & SourceGUIDs) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228125)

<a id="sym-228390"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 94 · prototype

```
UE_API TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const UConversationDatabase * Graph,const FGameplayTag & EntryPoint,const FString & EntryIdentifier) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228126)

<a id="sym-228391"></a>

## UConversationRegistry::GetOutputLinkGUIDs

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 95 · prototype

```
UE_API TArray<FGuid> UConversationRegistry::GetOutputLinkGUIDs(const UConversationDatabase * Graph,const FGuid & SourceGUID) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228127)

<a id="sym-228392"></a>

## UConversationRegistry::LoadConversationsFor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 97 · prototype

```
UE_API TSharedPtr<FConversationsHandle> UConversationRegistry::LoadConversationsFor(const FGameplayTag & ConversationEntryTag) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228131)

<a id="sym-228393"></a>

## UConversationRegistry::LoadConversationsFor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 98 · prototype

```
UE_API TSharedPtr<FConversationsHandle> UConversationRegistry::LoadConversationsFor(const TArray<FGameplayTag> & ConversationEntryTags) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228132)

<a id="sym-228394"></a>

## UConversationRegistry::GetPrimaryAssetIdsForEntryPoint

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 100 · prototype

```
UE_API TArray<FPrimaryAssetId> UConversationRegistry::GetPrimaryAssetIdsForEntryPoint(FGameplayTag EntryPoint) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228136)

<a id="sym-228395"></a>

## UConversationRegistry::GetLinkedExitConversationEntryTags

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 103 · prototype

```
UE_API TArray<FGameplayTag> UConversationRegistry::GetLinkedExitConversationEntryTags(const UConversationDatabase * ConversationDatabase) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228138)

Комментарий исходника

```
If a conversation database links to other conversaton assets, the tags of those conversations can be obtained here
```

<a id="sym-228396"></a>

## UConversationRegistry::FlushBuildDependenciesGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 110 · prototype

```
UE_API void UConversationRegistry::FlushBuildDependenciesGraph()
```

[Разбор связанной реализации](symbols-0229.md#sym-228128)

<a id="sym-228397"></a>

## UConversationRegistry::SetWaitDependenciesGraphToFlush

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 111 · prototype

```
UE_API void UConversationRegistry::SetWaitDependenciesGraphToFlush(bool bWaitToFlush)
```

[Разбор связанной реализации](symbols-0229.md#sym-228129)

<a id="sym-228398"></a>

## UConversationRegistry::GetConversationFromNodeGUID

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 114 · prototype

```
UConversationDatabase * UConversationRegistry::GetConversationFromNodeGUID(const FGuid & NodeGUID) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228130)

<a id="sym-228399"></a>

## UConversationRegistry::BuildDependenciesGraph

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 116 · prototype

```
void UConversationRegistry::BuildDependenciesGraph()
```

[Разбор связанной реализации](symbols-0229.md#sym-228139)

<a id="sym-228400"></a>

## UConversationRegistry::GetAllDependenciesForConversation

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 117 · prototype

```
void UConversationRegistry::GetAllDependenciesForConversation(const FSoftObjectPath & Parent,TSet<FSoftObjectPath> & OutConversationsToLoad) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228140)

<a id="sym-228401"></a>

## UConversationRegistry::GameFeatureStateModified

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 119 · prototype

```
void UConversationRegistry::GameFeatureStateModified()
```

[Разбор связанной реализации](symbols-0229.md#sym-228117)

<a id="sym-228402"></a>

## UConversationRegistry::OnGameFeatureActivated

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 121 · prototype

```
UE_API void UConversationRegistry::OnGameFeatureActivated(const UGameFeatureData * GameFeatureData,const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0229.md#sym-228118)

<a id="sym-228403"></a>

## UConversationRegistry::OnGameFeatureDeactivating

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRegistry.h, строка 123 · prototype

```
UE_API void UConversationRegistry::OnGameFeatureDeactivating(const UGameFeatureData * GameFeatureData,FGameFeatureDeactivatingContext & Context,const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0229.md#sym-228119)

<a id="sym-228404"></a>

## MergeRequirements

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRequirementNode.h, строка 24 · prototype

```
EConversationRequirementResult MergeRequirements(EConversationRequirementResult CurrentResult,EConversationRequirementResult MergeResult)
```

[Разбор связанной реализации](symbols-0229.md#sym-228141)

<a id="sym-228405"></a>

## UConversationRequirementNode::IsRequirementSatisfied

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationRequirementNode.h, строка 37 · prototype

```
UE_API EConversationRequirementResult UConversationRequirementNode::IsRequirementSatisfied(const FConversationContext & Context) const
```

Явное объявление · строки 37–37

```
37 Событие UConversationRequirementNode::IsRequirementSatisfied допускает переопределение в Blueprint. Нативная точка реализации — IsRequirementSatisfied_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228142)

<a id="sym-228406"></a>

## UConversationSettings::UConversationSettings

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationSettings.h, строка 22 · prototype

```
UE_API UConversationSettings::UConversationSettings()
```

[Разбор связанной реализации](symbols-0229.md#sym-228143)

<a id="sym-228407"></a>

## UConversationSettings::GetConversationInstanceClass

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationSettings.h, строка 24 · function

```
UClass * UConversationSettings::GetConversationInstanceClass() const
```

Возвращает результат ConversationInstanceClass.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает ConversationInstanceClass.LoadSynchronous()
```

<a id="sym-228408"></a>

## UConversationSideEffectNode::CauseSideEffect

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationSideEffectNode.h, строка 26 · prototype

```
UE_API void UConversationSideEffectNode::CauseSideEffect(const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228144)

Комментарий исходника

```
Called by the client and server code executes the side effect.
```

<a id="sym-228409"></a>

## UConversationSideEffectNode::ServerCauseSideEffect

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationSideEffectNode.h, строка 30 · prototype

```
UE_API void UConversationSideEffectNode::ServerCauseSideEffect(const FConversationContext & Context) const
```

Явное объявление · строки 30–30

```
30 Событие UConversationSideEffectNode::ServerCauseSideEffect допускает переопределение в Blueprint. Нативная точка реализации — ServerCauseSideEffect_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228145)

<a id="sym-228410"></a>

## UConversationSideEffectNode::ClientCauseSideEffect

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationSideEffectNode.h, строка 33 · prototype

```
UE_API void UConversationSideEffectNode::ClientCauseSideEffect(const FConversationContext & Context) const
```

Явное объявление · строки 33–33

```
33 Событие UConversationSideEffectNode::ClientCauseSideEffect допускает переопределение в Blueprint. Нативная точка реализации — ClientCauseSideEffect_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228146)

<a id="sym-228411"></a>

## UConversationTaskNode::GetNodeBodyColor

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 82 · prototype

```
UE_API bool UConversationTaskNode::GetNodeBodyColor(FLinearColor & BodyColor) const
```

Явное объявление · строки 82–82

```
82 Событие UConversationTaskNode::GetNodeBodyColor допускает переопределение в Blueprint. Нативная точка реализации — GetNodeBodyColor_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228152)

<a id="sym-228412"></a>

## UConversationTaskNode::ExecuteTaskNodeWithSideEffects

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 86 · prototype

```
UE_API FConversationTaskResult UConversationTaskNode::ExecuteTaskNodeWithSideEffects(const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228153)

Комментарий исходника

```
@TODO: CONVERSATION: Comment me
```

<a id="sym-228413"></a>

## UConversationTaskNode::GetNodeIconName

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 90 · prototype

```
UE_API FName UConversationTaskNode::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228147)

<a id="sym-228414"></a>

## UConversationTaskNode::CheckRequirements

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 97 · prototype

```
UE_API EConversationRequirementResult UConversationTaskNode::CheckRequirements(const FConversationContext & InContext) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228148)

Комментарий исходника

```
Returns the highest priority EConversationRequirementResult, so Passed, having the least priority
and FailedHidden having the highest priority.
```

<a id="sym-228415"></a>

## UConversationTaskNode::GenerateChoicesForDestinations

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 99 · prototype

```
UE_API void UConversationTaskNode::GenerateChoicesForDestinations(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & InContext,const TArray<FGuid> & CandidateDestinations)
```

[Разбор связанной реализации](symbols-0229.md#sym-228154)

<a id="sym-228416"></a>

## UConversationTaskNode::GenerateNextChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 103 · prototype

```
UE_API void UConversationTaskNode::GenerateNextChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228155)

Комментарий исходника

```
Generates this task nodes' next possible conversation chioces. Default behavior handles finding static destination node choices and dynamic choices
generated by the node, but this can be overriden if more custom behavior is desired for a specific task node.
```

<a id="sym-228417"></a>

## UConversationTaskNode::IsRequirementSatisfied

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 107 · prototype

```
UE_API EConversationRequirementResult UConversationTaskNode::IsRequirementSatisfied(const FConversationContext & Context) const
```

Явное объявление · строки 107–107

```
107 Событие UConversationTaskNode::IsRequirementSatisfied допускает переопределение в Blueprint. Нативная точка реализации — IsRequirementSatisfied_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228149)

<a id="sym-228418"></a>

## UConversationTaskNode::ExecuteTaskNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 110 · prototype

```
UE_API FConversationTaskResult UConversationTaskNode::ExecuteTaskNode(const FConversationContext & Context) const
```

Явное объявление · строки 110–110

```
110 Событие UConversationTaskNode::ExecuteTaskNode допускает переопределение в Blueprint. Нативная точка реализации — ExecuteTaskNode_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228150)

<a id="sym-228419"></a>

## UConversationTaskNode::ExecuteClientEffects

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 113 · prototype

```
UE_API void UConversationTaskNode::ExecuteClientEffects(const FConversationContext & Context) const
```

Явное объявление · строки 113–113

```
113 Событие UConversationTaskNode::ExecuteClientEffects допускает переопределение в Blueprint. Нативная точка реализации — ExecuteClientEffects_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228151)

<a id="sym-228420"></a>

## UConversationTaskNode::GatherStaticExtraData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 116 · prototype

```
UE_API void UConversationTaskNode::GatherStaticExtraData(const FConversationContext & Context,TArray<FConversationNodeParameterPair> & InOutExtraData) const
```

Явное объявление · строки 116–116

```
116 Событие UConversationTaskNode::GatherStaticExtraData допускает переопределение в Blueprint. Нативная точка реализации — GatherStaticExtraData_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0229.md#sym-228158)

<a id="sym-228421"></a>

## UConversationTaskNode::GatherChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 118 · prototype

```
UE_API void UConversationTaskNode::GatherChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228156)

<a id="sym-228422"></a>

## UConversationTaskNode::GatherStaticChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 120 · prototype

```
UE_API void UConversationTaskNode::GatherStaticChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228157)

<a id="sym-228423"></a>

## UConversationTaskNode::GatherDynamicChoices

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTaskNode.h, строка 121 · prototype

```
UE_API void UConversationTaskNode::GatherDynamicChoices(FConversationBranchPointBuilder & BranchBuilder,const FConversationContext & Context) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228159)

<a id="sym-228424"></a>

## FConversationChoiceData::FConversationChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 24 · function

```
FConversationChoiceData::FConversationChoiceData()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-228425"></a>

## FConversationChoiceData::~FConversationChoiceData

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 25 · prototype

```
FConversationChoiceData::~FConversationChoiceData()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-228426"></a>

## FConversationChoiceData::GetScriptStruct

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 27 · function

```
UScriptStruct * FConversationChoiceData::GetScriptStruct() const
```

Возвращает результат FConversationChoiceData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FConversationChoiceData::StaticStruct()
```

<a id="sym-228427"></a>

## FConversationChoiceDataHandle::FConversationChoiceDataHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 52 · function

```
FConversationChoiceDataHandle::FConversationChoiceDataHandle()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-228428"></a>

## FConversationChoiceDataHandle::FConversationChoiceDataHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 53 · function

```
FConversationChoiceDataHandle::FConversationChoiceDataHandle(FConversationChoiceData * DataPtr)
```

AST · строки 53–56

```
55 Вызывает Data.Add(TSharedPtr<FConversationChoiceData>(DataPtr))
```

<a id="sym-228429"></a>

## FConversationChoiceDataHandle::FConversationChoiceDataHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 58 · function

```
FConversationChoiceDataHandle::FConversationChoiceDataHandle(FConversationChoiceDataHandle && Other)
```

AST · строки 58–58

```
58 Инициализирует — : Data(MoveTemp(Other.Data))
58 Пустое тело функции.
```

<a id="sym-228430"></a>

## FConversationChoiceDataHandle::FConversationChoiceDataHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 59 · function

```
FConversationChoiceDataHandle::FConversationChoiceDataHandle(const FConversationChoiceDataHandle & Other)
```

AST · строки 59–59

```
59 Инициализирует — : Data(Other.Data)
59 Пустое тело функции.
```

<a id="sym-228431"></a>

## FConversationChoiceDataHandle::operator =

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 61 · function

```
FConversationChoiceDataHandle & FConversationChoiceDataHandle::operator =(FConversationChoiceDataHandle && Other)
```

Границы Ctags · строки 61–61

```
61 Записывает в Data значение MoveTemp(Other.Data)
61 Возвращает *this
```

<a id="sym-228432"></a>

## FConversationChoiceDataHandle::operator =

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 62 · function

```
FConversationChoiceDataHandle & FConversationChoiceDataHandle::operator =(const FConversationChoiceDataHandle & Other)
```

Границы Ctags · строки 62–62

```
62 Записывает в Data значение Other.Data
62 Возвращает *this
```

<a id="sym-228433"></a>

## FConversationChoiceDataHandle::Clear

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 65 · function

```
void FConversationChoiceDataHandle::Clear()
```

Передаёт управление Data.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Data.Reset()
```

<a id="sym-228434"></a>

## FConversationChoiceDataHandle::Num

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 71 · function

```
int32 FConversationChoiceDataHandle::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Data.Num()
```

<a id="sym-228435"></a>

## FConversationChoiceDataHandle::IsValid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 77 · function

```
bool FConversationChoiceDataHandle::IsValid(int32 Index) const
```

AST · строки 77–80

```
79 Возвращает (Index < Data.Num() && Data[Index].IsValid())
```

<a id="sym-228436"></a>

## FConversationChoiceDataHandle::Get

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 83 · function

```
const FConversationChoiceData * FConversationChoiceDataHandle::Get(int32 Index) const
```

AST · строки 83–86

```
85 Возвращает IsValid(Index) ? Data[Index].Get() : nullptr
```

<a id="sym-228437"></a>

## FConversationChoiceDataHandle::Get

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 89 · function

```
FConversationChoiceData * FConversationChoiceDataHandle::Get(int32 Index)
```

AST · строки 89–92

```
91 Возвращает IsValid(Index) ? Data[Index].Get() : nullptr
```

<a id="sym-228438"></a>

## FConversationChoiceDataHandle::Add

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 95 · function

```
void FConversationChoiceDataHandle::Add(FConversationChoiceData * DataPtr)
```

AST · строки 95–98

```
97 Вызывает Data.Add(TSharedPtr<FConversationChoiceData>(DataPtr))
```

<a id="sym-228439"></a>

## FConversationChoiceDataHandle::Append

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 101 · function

```
void FConversationChoiceDataHandle::Append(const FConversationChoiceDataHandle & OtherHandle)
```

Передаёт управление Data.Append с аргументами OtherHandle.Data. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Data.Append(OtherHandle.Data)
```

<a id="sym-228440"></a>

## FConversationChoiceDataHandle::NetSerialize

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 107 · prototype

```
UE_API bool FConversationChoiceDataHandle::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0229.md#sym-228161)

Комментарий исходника

```
Serialize for networking, handles polymorphism
```

<a id="sym-228441"></a>

## FConversationChoiceDataHandle::operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 110 · function

```
bool FConversationChoiceDataHandle::operator ==(const FConversationChoiceDataHandle & Other) const
```

AST · строки 110–129

```
113 Если (Data.Num() != Other.Data.Num())
115   Возвращает false
117 Цикл — for (int32 i = 0; i < Data.Num(); ++i)
119   Если (Data[i].IsValid() != Other.Data[i].IsValid())
121     Возвращает false
123   Если (Data[i].Get() != Other.Data[i].Get())
125     Возвращает false
128 Возвращает true
```

<a id="sym-228442"></a>

## FConversationChoiceDataHandle::operator !=

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 132 · function

```
bool FConversationChoiceDataHandle::operator !=(const FConversationChoiceDataHandle & Other) const
```

AST · строки 132–135

```
134 Возвращает !(FConversationChoiceDataHandle::operator==(Other))
```

<a id="sym-228443"></a>

## FConversationParticipantEntry::GetParticipantComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 166 · function

```
TParticipantComponentClass * FConversationParticipantEntry::GetParticipantComponent() const
```

AST · строки 166–169

```
168 Возвращает Actor ? Actor->FindComponentByClass<TParticipantComponentClass>() : nullptr
```

<a id="sym-228444"></a>

## FConversationParticipants::GetParticipant

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 182 · prototype

```
UE_API const FConversationParticipantEntry * FConversationParticipants::GetParticipant(FGameplayTag ParticipantID) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228167)

<a id="sym-228445"></a>

## FConversationParticipants::GetParticipantComponent

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 184 · prototype

```
UE_API UConversationParticipantComponent * FConversationParticipants::GetParticipantComponent(FGameplayTag ParticipantID) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228168)

<a id="sym-228446"></a>

## FConversationParticipants::Contains

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 186 · prototype

```
UE_API bool FConversationParticipants::Contains(AActor * PotentialParticipant) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228169)

<a id="sym-228447"></a>

## FConversationNodeParameterPair::FConversationNodeParameterPair

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 200 · function

```
FConversationNodeParameterPair::FConversationNodeParameterPair()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-228448"></a>

## FConversationNodeParameterPair::FConversationNodeParameterPair

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 201 · function

```
FConversationNodeParameterPair::FConversationNodeParameterPair(const FString & InName,const FString & InValue)
```

AST · строки 201–201

```
201 Инициализирует — : Name(InName), Value(InValue)
201 Пустое тело функции.
```

<a id="sym-228449"></a>

## operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 210 · function

```
bool operator ==(const FConversationNodeParameterPair & Lhs,const FConversationNodeParameterPair & Rhs)
```

AST · строки 210–210

```
210 Возвращает Lhs.Name == Rhs.Name && Lhs.Value == Rhs.Value
```

<a id="sym-228450"></a>

## operator !=

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 211 · function

```
bool operator !=(const FConversationNodeParameterPair & Lhs,const FConversationNodeParameterPair & Rhs)
```

AST · строки 211–211

```
211 Возвращает !(Lhs == Rhs)
```

<a id="sym-228451"></a>

## FConversationChoiceReference::FConversationChoiceReference

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 234 · function

```
FConversationChoiceReference::FConversationChoiceReference()
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-228452"></a>

## FConversationChoiceReference::FConversationChoiceReference

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 235 · function

```
FConversationChoiceReference::FConversationChoiceReference(const FGuid & InNodeGUID)
```

AST · строки 235–235

```
235 Инициализирует — : NodeReference(InNodeGUID)
235 Пустое тело функции.
```

<a id="sym-228453"></a>

## FConversationChoiceReference::IsValid

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 249 · function

```
bool FConversationChoiceReference::IsValid() const
```

Возвращает результат NodeReference.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает NodeReference.IsValid()
```

<a id="sym-228454"></a>

## FConversationChoiceReference::ToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 251 · prototype

```
UE_API FString FConversationChoiceReference::ToString() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228163)

<a id="sym-228455"></a>

## operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 254 · function

```
bool operator ==(const FConversationChoiceReference & Lhs,const FConversationChoiceReference & Rhs)
```

AST · строки 254–254

```
254 Возвращает Lhs.NodeReference == Rhs.NodeReference && Lhs.NodeParameters == Rhs.NodeParameters
```

<a id="sym-228456"></a>

## operator !=

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 255 · function

```
bool operator !=(const FConversationChoiceReference & Lhs,const FConversationChoiceReference & Rhs)
```

AST · строки 255–255

```
255 Возвращает !(Lhs == Rhs)
```

<a id="sym-228457"></a>

## FAdvanceConversationRequest::FAdvanceConversationRequest

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 267 · function

```
FAdvanceConversationRequest::FAdvanceConversationRequest()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-228458"></a>

## FAdvanceConversationRequest::FAdvanceConversationRequest

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 268 · function

```
FAdvanceConversationRequest::FAdvanceConversationRequest(const FConversationChoiceReference & InChoice)
```

AST · строки 268–268

```
268 Инициализирует — : Choice(InChoice)
268 Пустое тело функции.
```

<a id="sym-228459"></a>

## FAdvanceConversationRequest::ToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 271 · prototype

```
UE_API FString FAdvanceConversationRequest::ToString() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228164)

<a id="sym-228460"></a>

## FClientConversationOptionEntry::TryToResolveChoiceNode

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 333 · function

```
const TConversationNodeClass * FClientConversationOptionEntry::TryToResolveChoiceNode(const FConversationContext & Context) const
```

AST · строки 333–336

```
335 Возвращает Cast<TConversationNodeClass>(ChoiceReference.NodeReference.TryToResolve(Context))
```

<a id="sym-228461"></a>

## FClientConversationOptionEntry::TryToResolveChoiceNode_Slow

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 339 · function

```
const TConversationNodeClass * FClientConversationOptionEntry::TryToResolveChoiceNode_Slow(UWorld * InWorld,const UConversationDatabase * Graph=nullptr) const
```

AST · строки 339–342

```
341 Возвращает Cast<TConversationNodeClass>(ChoiceReference.NodeReference.TryToResolve_Slow(InWorld, Graph))
```

<a id="sym-228462"></a>

## FClientConversationOptionEntry::SetChoiceAvailable

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 344 · function

```
void FClientConversationOptionEntry::SetChoiceAvailable(bool bIsAvailable)
```

AST · строки 344–344

```
344 Записывает в ChoiceType значение bIsAvailable ? EConversationChoiceType::UserChoiceAvailable : EConversationChoiceType::UserChoiceUnavailable
```

<a id="sym-228463"></a>

## FClientConversationOptionEntry::IsChoiceAvailable

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 345 · function

```
bool FClientConversationOptionEntry::IsChoiceAvailable() const
```

Результат определяет оператор != для левого операнда ChoiceType и правого операнда EConversationChoiceType::UserChoiceUnavailable.

AST · строки 345–345

```
345 Возвращает ChoiceType != EConversationChoiceType::UserChoiceUnavailable
```

<a id="sym-228464"></a>

## FClientConversationOptionEntry::ToChoiceReference

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 347 · function

```
const FConversationChoiceReference & FClientConversationOptionEntry::ToChoiceReference() const
```

Границы Ctags · строки 347–347

```
347 Возвращает ChoiceReference
```

<a id="sym-228465"></a>

## FClientConversationOptionEntry::ToAdvanceConversationRequest

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 348 · prototype

```
UE_API FAdvanceConversationRequest FClientConversationOptionEntry::ToAdvanceConversationRequest(const TArray<FConversationNodeParameterPair> & InUserParameters=TArray<FConversationNodeParameterPair> ()) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228165)

<a id="sym-228466"></a>

## FClientConversationOptionEntry::GetChoiceDataForKey

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 350 · function

```
FString FClientConversationOptionEntry::GetChoiceDataForKey(const FString & ParamKey) const
```

AST · строки 350–365

```
352 Объявляет — const FConversationNodeParameterPair* NodeParameter = ChoiceReference.NodeParameters.FindByPredicate([=](const FConversationNodeParameterPair& Pair) { return Pair.Name.Equals(ParamKey, ESearchCase::IgnoreCase); });
353 Если (NodeParameter)
355   Возвращает NodeParameter->Value
358 Объявляет — const FConversationNodeParameterPair* ExtraDataParameter = ExtraData.FindByPredicate([=](const FConversationNodeParameterPair& Pair) { return Pair.Name.Equals(ParamKey, ESearchCase::IgnoreCase); });
359 Если (ExtraDataParameter)
361   Возвращает ExtraDataParameter->Value
364 Возвращает TEXT("")
```

<a id="sym-228467"></a>

## FClientConversationOptionEntry::GetChoiceDataForKey::__anondffaf1910202

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 352 · function

```
FClientConversationOptionEntry::GetChoiceDataForKey::__anondffaf1910202(const FConversationNodeParameterPair& Pair)
```

Лямбда AST · строки 352–352

```
352 Захват лямбды — [=]
352 Возвращает Pair.Name.Equals(ParamKey, ESearchCase::IgnoreCase)
```

<a id="sym-228468"></a>

## FClientConversationOptionEntry::GetChoiceDataForKey::__anondffaf1910302

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 358 · function

```
FClientConversationOptionEntry::GetChoiceDataForKey::__anondffaf1910302(const FConversationNodeParameterPair& Pair)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — [=]
358 Возвращает Pair.Name.Equals(ParamKey, ESearchCase::IgnoreCase)
```

<a id="sym-228469"></a>

## operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 368 · function

```
bool operator ==(const FClientConversationOptionEntry & Lhs,const FClientConversationOptionEntry & Rhs)
```

AST · строки 368–368

```
368 Возвращает Lhs.ChoiceText.IdenticalTo(Rhs.ChoiceText, ETextIdenticalModeFlags::DeepCompare | ETextIdenticalModeFlags::LexicalCompareInvariants) && Lhs.ChoiceTags == Rhs.ChoiceTags && Lhs.ChoiceType == Rhs.ChoiceType && Lhs.ChoiceReference == Rhs.ChoiceReference && Lhs.ExtraData == Rhs.ExtraData
```

<a id="sym-228470"></a>

## operator !=

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 369 · function

```
bool operator !=(const FClientConversationOptionEntry & Lhs,const FClientConversationOptionEntry & Rhs)
```

AST · строки 369–369

```
369 Возвращает !(Lhs == Rhs)
```

<a id="sym-228471"></a>

## operator ==

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 371 · function

```
bool operator ==(const FClientConversationOptionEntry & Lhs,const FConversationChoiceReference & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.ChoiceReference и правого операнда Rhs.

AST · строки 371–371

```
371 Возвращает Lhs.ChoiceReference == Rhs
```

<a id="sym-228472"></a>

## operator !=

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 372 · function

```
bool operator !=(const FClientConversationOptionEntry & Lhs,const FConversationChoiceReference & Rhs)
```

AST · строки 372–372

```
372 Возвращает !(Lhs == Rhs)
```

<a id="sym-228473"></a>

## FConversationBranchPoint::FConversationBranchPoint

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 390 · function

```
FConversationBranchPoint::FConversationBranchPoint()
```

AST · строки 390–390

```
390 Пустое тело функции.
```

<a id="sym-228474"></a>

## FConversationBranchPoint::FConversationBranchPoint

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 391 · function

```
FConversationBranchPoint::FConversationBranchPoint(const FClientConversationOptionEntry & InClientChoice)
```

AST · строки 391–391

```
391 Инициализирует — : ClientChoice(InClientChoice)
391 Пустое тело функции.
```

<a id="sym-228475"></a>

## FConversationBranchPoint::FConversationBranchPoint

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 392 · function

```
FConversationBranchPoint::FConversationBranchPoint(FClientConversationOptionEntry && InClientChoice)
```

AST · строки 392–392

```
392 Инициализирует — : ClientChoice(MoveTemp(InClientChoice))
392 Пустое тело функции.
```

<a id="sym-228476"></a>

## FConversationBranchPoint::GetNodeHandle

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 394 · function

```
const FConversationNodeHandle & FConversationBranchPoint::GetNodeHandle() const
```

Границы Ctags · строки 394–394

```
394 Возвращает ClientChoice.ChoiceReference.NodeReference
```

<a id="sym-228477"></a>

## FConversationBranchPointBuilder::AddChoice

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 407 · prototype

```
UE_API void FConversationBranchPointBuilder::AddChoice(const FConversationContext & InContext,FClientConversationOptionEntry && InChoice)
```

[Разбор связанной реализации](symbols-0229.md#sym-228166)

<a id="sym-228478"></a>

## FConversationBranchPointBuilder::Num

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 409 · function

```
int32 FConversationBranchPointBuilder::Num() const
```

Возвращает результат BranchPoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–409

```
409 Возвращает BranchPoints.Num()
```

<a id="sym-228479"></a>

## FConversationBranchPointBuilder::GetBranches

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 410 · function

```
const TArray<FConversationBranchPoint> & FConversationBranchPointBuilder::GetBranches() const
```

Границы Ctags · строки 410–410

```
410 Возвращает BranchPoints
```

<a id="sym-228480"></a>

## FClientConversationMessage::ToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 440 · function

```
FString FClientConversationMessage::ToString() const
```

Возвращает результат Text.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–440

```
440 Возвращает Text.ToString()
```

<a id="sym-228481"></a>

## FClientConversationMessagePayload::ToString

Plugins/Experimental/CommonConversation/Source/CommonConversationRuntime/Public/ConversationTypes.h, строка 467 · function

```
FString FClientConversationMessagePayload::ToString() const
```

Возвращает результат Message.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–467

```
467 Возвращает Message.ToString()
```

<a id="sym-228482"></a>

## FControlFlow::FControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 16 · function

```
FControlFlow::FControlFlow(const FString & FlowDebugName)
```

AST · строки 16–27

```
18 Если (FlowDebugName.IsEmpty())
20   Записывает в DebugName значение FString::Format(TEXT("ControlFlow_{0}"), { FString::FormatAsNumber(UnnamedControlFlowCounter) })
21   Операция — UnnamedControlFlowCounter++
23 Иначе
25   Записывает в DebugName значение FlowDebugName
```

<a id="sym-228483"></a>

## FControlFlow::ExecuteNextNodeInQueue

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 29 · function

```
void FControlFlow::ExecuteNextNodeInQueue()
```

AST · строки 29–41

```
31 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls (ExecuteNextInQueue)", *GetFlowPath().Append(DebugName))
33 Записывает в CurrentNode значение FlowQueue[0]
34 Если (Activity)
36   Вызывает Activity->Update(*CurrentNode->GetNodeName())
39 Вызывает FlowQueue.RemoveAt(0)
40 Вызывает CurrentNode->Execute()
```

<a id="sym-228484"></a>

## FControlFlow::ExecuteNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 43 · function

```
void FControlFlow::ExecuteNode(TSharedRef<FControlFlowNode_SelfCompleting> SelfCompletingNode)
```

AST · строки 43–66

```
46 Если (SelfCompletingNode->Process.IsBound())
48   Вызывает SelfCompletingNode->Process.Execute()
50 Иначе
52   Записывает в SelfCompletingNode->bWasBoundOnExecution значение false
55 Если (SelfCompletingNode->HasCancelBeenRequested())
57   Вызывает FlowQueue.Reset()
59   Вызывает BroadcastCancellation()
60   Вызывает FControlFlowStatics::HandleControlFlowFinishedNotification()
62 Иначе
64   Вызывает SelfCompletingNode->ContinueFlow()
```

<a id="sym-228485"></a>

## FControlFlow::BroadcastCancellation

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 68 · function

```
void FControlFlow::BroadcastCancellation()
```

AST · строки 68–72

```
70 Вызывает OnFlowCancelledDelegate.Broadcast()
71 Вызывает OnCancelledDelegate_Internal.ExecuteIfBound()
```

<a id="sym-228486"></a>

## FControlFlow::HandleControlFlowNodeCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 74 · function

```
void FControlFlow::HandleControlFlowNodeCompleted(const TSharedRef<const FControlFlowNode> & NodeCompleted)
```

AST · строки 74–152

```
76 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls%ls(x%d).%ls (FlowControlNodeCompleted)", *GetFlowPath(), *DebugName, GetRepeatedFlowCount(), *NodeCompleted->GetNodeName())
78 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
79   Если (bProfilerEventStarted)
81     Вызывает FCpuProfilerTrace::OutputEndEvent()
82     Записывает в bProfilerEventStarted значение false
86 Вызывает SubFlowStack_ForDebugging.Add(SharedThis(this))
88 Если (ensureMsgf(CurrentNode.IsValid(), TEXT("CurrentNode isn't valid when handling control flow node (%s) being completed.  This will likely become a static_assert/compile-error"), *NodeCompleted->GetNodeName() ) && ensureMsgf(&NodeCompleted.Get() == CurrentNode.Get(), TEXT("NodeCompleted (%s) does not match the current node (%s).  This will likely become a static_assert/compile-error"), *NodeCompleted->GetNodeName(), *CurrentNode->GetNodeName() ) )
96   Если (!NodeCompleted->bWasBoundOnExecution)
98     Вызывает OnNodeWasNotBoundedOnExecution_Internal.ExecuteIfBound()
101   Объявляет — const bool bCancelRequested = !bInterpretCancelledNodeAsComplete && NodeCompleted->HasCancelBeenRequested();
102   Вызывает CurrentNode.Reset()
103   Вызывает CurrentlyRunningTask.Reset()
105   Если (FlowQueue.Num() > 0)
107     Если (!ensure(SubFlowStack_ForDebugging.Num() < MAX_FLOW_LOOPS))
109       Вызывает UE_LOGF(LogControlFlows, Error, "ControlFlow - Hit maximum Flow loops. Is there an infinite recursion somewhere?")
111     Иначе
113       Если (bCancelRequested)
115         Записывает в CurrentNode значение FlowQueue[0]
116         Если (Activity)
117           Вызывает Activity->Update(*CurrentNode->GetNodeName())
119         Вызывает FlowQueue.RemoveAt(0)
123         Вызывает CurrentNode->CancelFlow()
125       Иначе
127         Записывает в bBroadcastingStepComplete значение true
128         Вызывает OnStepCompletedDelegate.Broadcast()
129         Записывает в bBroadcastingStepComplete значение false
130         Вызывает ExecuteNextNodeInQueue()
134   Иначе
136     Если (bCancelRequested)
138       Вызывает BroadcastCancellation()
140     Иначе
142       Вызывает OnStepCompletedDelegate.Broadcast()
143       Вызывает OnFlowCompleteDelegate.Broadcast()
144       Вызывает OnCompleteDelegate_Internal.ExecuteIfBound()
147     Вызывает FControlFlowStatics::HandleControlFlowFinishedNotification()
151 Вызывает SubFlowStack_ForDebugging.Pop()
```

<a id="sym-228487"></a>

## FControlFlow::GetFlowPath

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 154 · function

```
FString FControlFlow::GetFlowPath() const
```

AST · строки 154–184

```
156 Объявляет — static FString DuplicateFlowFormat = TEXT("{0}(x{1}).");
158 Объявляет — FString FlowPath;
160 Объявляет — int32 DuplicateCount = 0;
162 Цикл — for (int32 StackIndex = 0; StackIndex < SubFlowStack_ForDebugging.Num() - 1; ++StackIndex)
164   Объявляет — int32 NextInStackIndex = StackIndex + 1;
166   Если (SubFlowStack_ForDebugging[StackIndex] == SubFlowStack_ForDebugging[NextInStackIndex])
168     Операция — ++DuplicateCount
170     Если (NextInStackIndex == SubFlowStack_ForDebugging.Num())
172       Вызывает FlowPath.Append(FString::Format(*DuplicateFlowFormat, { SubFlowStack_ForDebugging[StackIndex]->DebugName , FString::FromInt(DuplicateCount + 1) }))
175   Иначе
177     Вызывает FlowPath.Append(FString::Format(*DuplicateFlowFormat, { SubFlowStack_ForDebugging[StackIndex]->DebugName , FString::FromInt(DuplicateCount + 1) }))
179     Записывает в DuplicateCount значение 0
183 Возвращает FlowPath
```

<a id="sym-228488"></a>

## FControlFlow::GetRepeatedFlowCount

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 186 · function

```
int32 FControlFlow::GetRepeatedFlowCount() const
```

AST · строки 186–203

```
188 Объявляет — int32 FlowCount = 0;
190 Цикл — for (int32 StackIndex = SubFlowStack_ForDebugging.Num() - 1; StackIndex > -1; --StackIndex)
192   Если (SubFlowStack_ForDebugging[StackIndex] == SharedThis(this))
194     Операция — ++FlowCount
196   Иначе
198     Выходит из ближайшего цикла или switch — break;
202 Возвращает FlowCount
```

<a id="sym-228489"></a>

## FControlFlow::LogNodeExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 205 · function

```
void FControlFlow::LogNodeExecution(const FControlFlowNode & NodeExecuted)
```

AST · строки 205–208

```
207 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls%ls(x%d).%ls", *GetFlowPath(), *DebugName, GetRepeatedFlowCount(), *NodeExecuted.GetNodeName())
```

<a id="sym-228490"></a>

## FControlFlow::ExecuteFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 210 · function

```
void FControlFlow::ExecuteFlow()
```

AST · строки 210–242

```
212 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls (ExecuteFlow)", *DebugName)
214 Если (ensureAlwaysMsgf(!CurrentNode.IsValid(), TEXT("Flow is already running! Or perhaps there are multiple instances of owning class? All flows should have a unique ID.")))
216   Если (!ensure(SubFlowStack_ForDebugging.Num() < MAX_FLOW_LOOPS))
218     Вызывает UE_LOGF(LogControlFlows, Error, "ControlFlow - Hit maximum Flow loops. Is there an infinite recursion somewhere?")
220   Иначе
222     Вызывает FControlFlowStatics::HandleControlFlowStartedNotification(AsShared())
224     Вызывает SubFlowStack_ForDebugging.Add(SharedThis(this))
225     Если (FlowQueue.Num() > 0)
227       Вызывает ExecuteNextNodeInQueue()
229     Иначе
232       Вызывает OnFlowCompleteDelegate.Broadcast()
233       Вызывает OnExecutedWithoutAnyNodesDelegate_Internal.ExecuteIfBound()
234       Вызывает FControlFlowStatics::HandleControlFlowFinishedNotification()
237     Вызывает SubFlowStack_ForDebugging.Pop()
241 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls (ExecuteFlow Completed)", *DebugName)
```

<a id="sym-228491"></a>

## FControlFlow::Reset

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 244 · function

```
void FControlFlow::Reset()
```

AST · строки 244–257

```
246 Если (CurrentNode.IsValid())
251 Вызывает CurrentNode.Reset()
252 Вызывает CurrentlyRunningTask.Reset()
253 Вызывает FlowQueue.Reset()
254 Вызывает SubFlowStack_ForDebugging.Reset()
255 Записывает в UnnamedNodeCounter значение 0
256 Записывает в UnnamedBranchCounter значение 0
```

<a id="sym-228492"></a>

## FControlFlow::IsRunning

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 259 · function

```
bool FControlFlow::IsRunning() const
```

AST · строки 259–262

```
261 Возвращает CurrentNode.IsValid() || bBroadcastingStepComplete
```

<a id="sym-228493"></a>

## FControlFlow::CancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 264 · function

```
void FControlFlow::CancelFlow()
```

AST · строки 264–275

```
266 Если (CurrentNode.IsValid())
268   Вызывает CurrentNode->CancelFlow()
270 Иначе
272   Вызывает BroadcastCancellation()
273   Вызывает FControlFlowStatics::HandleControlFlowFinishedNotification()
```

<a id="sym-228494"></a>

## FControlFlow::SetCancelledNodeAsComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 277 · function

```
FControlFlow & FControlFlow::SetCancelledNodeAsComplete(bool bCancelledNodeIsComplete)
```

Границы Ctags · строки 277–281

```
279 Записывает в bInterpretCancelledNodeAsComplete значение bCancelledNodeIsComplete
280 Возвращает *this
```

<a id="sym-228495"></a>

## FControlFlow::FormatOrGetNewNodeDebugName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 283 · function

```
FString FControlFlow::FormatOrGetNewNodeDebugName(const FString & FlowNodeDebugName)
```

AST · строки 283–292

```
285 Если (FlowNodeDebugName.IsEmpty())
287   Операция — UnnamedNodeCounter++
288   Возвращает FString::Format(TEXT("UnnamedNode_{0}"), { FString::FromInt(UnnamedNodeCounter - 1) })
291 Возвращает FlowNodeDebugName
```

<a id="sym-228496"></a>

## FControlFlow::GetCurrentStepDebugName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 294 · function

```
TOptional<FString> FControlFlow::GetCurrentStepDebugName() const
```

AST · строки 294–307

```
296 Если (CurrentNode.IsValid())
298   Если (CurrentlyRunningTask.IsValid())
300     Возвращает CurrentlyRunningTask->GetNodeName()
303   Возвращает CurrentNode->GetNodeName()
306 Возвращает TOptional<FString>()
```

<a id="sym-228497"></a>

## FControlFlow::GetTrackedActivity

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 309 · function

```
TSharedPtr<FTrackedActivity> FControlFlow::GetTrackedActivity() const
```

AST · строки 309–312

```
311 Возвращает Activity
```

<a id="sym-228498"></a>

## FControlFlow::QueueDelay

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 314 · function

```
FControlFlow & FControlFlow::QueueDelay(const float InSeconds,const FString & NodeName)
```

Границы Ctags · строки 314–347

```
316 Вызывает QueueWait(NodeName).BindLambda([InSeconds](FControlFlowNodeRef FlowHandle) { TSharedRef<FControlFlow> OwningFlow = FlowHandle->Parent.Pin().ToSharedRef(); // If we already had a 0.0f delay this tick, add the delta time of this tick to the delay const float AdditionalDelay = (InSeconds == 0.0f && OwningFlow->LastZeroSecondDelay.Key == FApp::GetCurrentTime()) ? OwningFlow->LastZeroSecondDelay.Value : 0.0f; const float SecondsToDelay = InSeconds + AdditionalDelay; FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([FlowHandle, bIsZeroSecondDelay = SecondsToDelay == 0.0f](float DeltaTime) { if (FlowHandle->Parent.IsValid() && !FlowHandle->HasCancelBeenRequested()) { // Notify ALL parents of 0.0f delay if (bIsZeroSecondDelay) { TSharedPtr<FControlFlow> FlowIter = FlowHandle->Parent.Pin().ToSharedRef(); while (FlowIter.IsValid()) { FlowIter->LastZeroSecondDelay = { FApp::GetCurrentTime(), DeltaTime }; FlowIter = FlowIter->ParentFlow.IsValid() ? FlowIter->ParentFlow.Pin() : nullptr; } } FlowHandle->ContinueFlow(); } return false; }), SecondsToDelay); })
346 Возвращает *this
```

<a id="sym-228499"></a>

## FControlFlow::QueueDelay::__anon0ea87ebd0102

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 317 · function

```
FControlFlow::QueueDelay::__anon0ea87ebd0102(FControlFlowNodeRef FlowHandle)
```

Лямбда AST · строки 317–344

```
316 Захват лямбды — [InSeconds]
318 Объявляет — TSharedRef<FControlFlow> OwningFlow = FlowHandle->Parent.Pin().ToSharedRef();
321 Объявляет — const float AdditionalDelay = (InSeconds == 0.0f && OwningFlow->LastZeroSecondDelay.Key == FApp::GetCurrentTime()) ? OwningFlow->LastZeroSecondDelay.Value : 0.0f;
322 Объявляет — const float SecondsToDelay = InSeconds + AdditionalDelay;
324 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([FlowHandle, bIsZeroSecondDelay = SecondsToDelay == 0.0f](float DeltaTime) { if (FlowHandle->Parent.IsValid() && !FlowHandle->HasCancelBeenRequested()) { // Notify ALL parents of 0.0f delay if (bIsZeroSecondDelay) { TSharedPtr<FControlFlow> FlowIter = FlowHandle->Parent.Pin().ToSharedRef(); while (FlowIter.IsValid()) { FlowIter->LastZeroSecondDelay = { FApp::GetCurrentTime(), DeltaTime }; FlowIter = FlowIter->ParentFlow.IsValid() ? FlowIter->ParentFlow.Pin() : nullptr; } } FlowHandle->ContinueFlow(); } return false; }), SecondsToDelay)
```

<a id="sym-228500"></a>

## FControlFlow::QueueDelay::__anon0ea87ebd0102::__anon0ea87ebd0202

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 325 · function

```
FControlFlow::QueueDelay::__anon0ea87ebd0102::__anon0ea87ebd0202(float DeltaTime)
```

Лямбда AST · строки 325–343

```
324 Захват лямбды — [FlowHandle, bIsZeroSecondDelay = SecondsToDelay == 0.0f]
326 Если (FlowHandle->Parent.IsValid() && !FlowHandle->HasCancelBeenRequested())
329   Если (bIsZeroSecondDelay)
331     Объявляет — TSharedPtr<FControlFlow> FlowIter = FlowHandle->Parent.Pin().ToSharedRef();
332     Цикл с условием — while (FlowIter.IsValid())
334       Записывает в FlowIter->LastZeroSecondDelay значение { FApp::GetCurrentTime(), DeltaTime }
336       Записывает в FlowIter значение FlowIter->ParentFlow.IsValid() ? FlowIter->ParentFlow.Pin() : nullptr
340   Вызывает FlowHandle->ContinueFlow()
342 Возвращает false
```

<a id="sym-228501"></a>

## FControlFlow::QueueSetCancelledNodeAsComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 349 · function

```
FControlFlow & FControlFlow::QueueSetCancelledNodeAsComplete(const bool bCancelledNodeIsComplete,const FString & NodeName)
```

Границы Ctags · строки 349–357

```
351 Вызывает QueueFunction(NodeName).BindSPLambda(this, [this, bCancelledNodeIsComplete]() { this->SetCancelledNodeAsComplete(bCancelledNodeIsComplete); })
356 Возвращает *this
```

<a id="sym-228502"></a>

## FControlFlow::QueueSetCancelledNodeAsComplete::__anon0ea87ebd0302

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 352 · function

```
FControlFlow::QueueSetCancelledNodeAsComplete::__anon0ea87ebd0302()
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — [this, bCancelledNodeIsComplete]
353 Вызывает this->SetCancelledNodeAsComplete(bCancelledNodeIsComplete)
```

<a id="sym-228503"></a>

## FControlFlow::TrackActivities

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 359 · function

```
FControlFlow & FControlFlow::TrackActivities(TSharedPtr<FTrackedActivity> InActivity)
```

Границы Ctags · строки 359–365

```
361 Если (!InActivity)
362   Записывает в InActivity значение MakeShared<FTrackedActivity>(*DebugName, TEXT(""))
363 Записывает в Activity значение InActivity
364 Возвращает *this
```

<a id="sym-228504"></a>

## FControlFlow::QueueFunction

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 367 · function

```
FSimpleDelegate & FControlFlow::QueueFunction(const FString & FlowNodeDebugName)
```

Границы Ctags · строки 367–373

```
369 Объявляет — TSharedRef<FControlFlowNode_SelfCompleting> NewNode = MakeShared<FControlFlowNode_SelfCompleting>(SharedThis(this), FormatOrGetNewNodeDebugName(FlowNodeDebugName));
370 Вызывает FlowQueue.Add(NewNode)
372 Возвращает NewNode->Process
```

<a id="sym-228505"></a>

## FControlFlow::QueueWait

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 375 · function

```
FControlFlowWaitDelegate & FControlFlow::QueueWait(const FString & FlowNodeDebugName)
```

Границы Ctags · строки 375–381

```
377 Объявляет — TSharedRef<FControlFlowNode_RequiresCallback> NewNode = MakeShared<FControlFlowNode_RequiresCallback>(SharedThis(this), FormatOrGetNewNodeDebugName(FlowNodeDebugName));
378 Вызывает FlowQueue.Add(NewNode)
380 Возвращает NewNode->Process
```

<a id="sym-228506"></a>

## FControlFlow::QueueControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 383 · function

```
FControlFlowPopulator & FControlFlow::QueueControlFlow(const FString & TaskName,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 383–398

```
385 Объявляет — TSharedRef<FControlFlowSimpleSubTask> NewTask = MakeShared<FControlFlowSimpleSubTask>(TaskName);
386 Объявляет — TSharedRef<FControlFlowNode_Task> NewNode = MakeShared<FControlFlowNode_Task>(SharedThis(this), NewTask, FormatOrGetNewNodeDebugName(FlowNodeDebugName));
388 Записывает в NewTask->GetTaskFlow()->ParentFlow значение AsWeak()
390 Вызывает NewTask->SetOwningNode(NewNode)
391 Записывает в NewTask->GetTaskFlow()->Activity значение Activity
392 Вызывает NewNode->OnExecute().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeExecuted)
393 Вызывает NewNode->OnCancelRequested().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeCancelled)
395 Вызывает FlowQueue.Add(NewNode)
397 Возвращает NewTask->GetTaskPopulator()
```

<a id="sym-228507"></a>

## FControlFlow::QueueControlFlowBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 400 · function

```
FControlFlowBranchDefiner & FControlFlow::QueueControlFlowBranch(const FString & TaskName,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 400–413

```
402 Объявляет — TSharedRef<FControlFlowTask_Branch> NewTask = MakeShared<FControlFlowTask_Branch>(TaskName);
403 Объявляет — TSharedRef<FControlFlowNode_Task> NewNode = MakeShared<FControlFlowNode_Task>(SharedThis(this), NewTask, FormatOrGetNewNodeDebugName(FlowNodeDebugName));
405 Вызывает NewTask->SetOwningNode(NewNode)
406 Записывает в NewTask->Activity значение Activity
407 Вызывает NewNode->OnExecute().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeExecuted)
408 Вызывает NewNode->OnCancelRequested().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeCancelled)
410 Вызывает FlowQueue.Add(NewNode)
412 Возвращает NewTask->GetDelegate()
```

<a id="sym-228508"></a>

## FControlFlow::QueueConcurrentFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 415 · function

```
FConcurrentFlowsDefiner & FControlFlow::QueueConcurrentFlows(const FString & TaskName,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 415–427

```
417 Объявляет — TSharedRef<FControlFlowTask_ConcurrentFlows> NewTask = MakeShared<FControlFlowTask_ConcurrentFlows>(TaskName);
418 Объявляет — TSharedRef<FControlFlowNode_Task> NewNode = MakeShared<FControlFlowNode_Task>(SharedThis(this), NewTask, FormatOrGetNewNodeDebugName(FlowNodeDebugName));
420 Вызывает NewTask->SetOwningNode(NewNode)
421 Вызывает NewNode->OnExecute().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeExecuted)
422 Вызывает NewNode->OnCancelRequested().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeCancelled)
424 Вызывает FlowQueue.Add(NewNode)
426 Возвращает NewTask->GetDelegate()
```

<a id="sym-228509"></a>

## FControlFlow::QueueConditionalLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 429 · function

```
FControlFlowConditionalLoopDefiner & FControlFlow::QueueConditionalLoop(const FString & TaskName,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 429–441

```
431 Объявляет — TSharedRef<FControlFlowTask_ConditionalLoop> NewTask = MakeShared<FControlFlowTask_ConditionalLoop>(TaskName);
432 Объявляет — TSharedRef<FControlFlowNode_Task> NewNode = MakeShared<FControlFlowNode_Task>(SharedThis(this), NewTask, FormatOrGetNewNodeDebugName(FlowNodeDebugName));
434 Вызывает NewTask->SetOwningNode(NewNode)
435 Вызывает NewNode->OnExecute().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeExecuted)
436 Вызывает NewNode->OnCancelRequested().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeCancelled)
438 Вызывает FlowQueue.Add(NewNode)
440 Возвращает NewTask->GetDelegate()
```

<a id="sym-228510"></a>

## FControlFlow::QueueBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 443 · function

```
TSharedRef<FControlFlowTask_BranchLegacy> FControlFlow::QueueBranch(FControlFlowBranchDecider_Legacy & BranchDecider,const FString & TaskName,const FString & FlowNodeDebugName)
```

AST · строки 443–457

```
445 Вызывает ensureAlwaysMsgf(false, TEXT("Deprecated. Use 'QueueControlFlowBranch'"))
447 Объявляет — TSharedRef<FControlFlowTask_BranchLegacy> NewTask = MakeShared<FControlFlowTask_BranchLegacy>(BranchDecider, TaskName);
448 Объявляет — TSharedRef<FControlFlowNode_Task> NewNode = MakeShared<FControlFlowNode_Task>(SharedThis(this), NewTask, FormatOrGetNewNodeDebugName(FlowNodeDebugName));
450 Вызывает NewTask->SetOwningNode(NewNode)
451 Вызывает NewNode->OnExecute().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeExecuted)
452 Вызывает NewNode->OnCancelRequested().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeCancelled)
454 Вызывает FlowQueue.Add(NewNode)
456 Возвращает NewTask
```

<a id="sym-228511"></a>

## FControlFlow::QueueLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 459 · function

```
FControlFlowPopulator & FControlFlow::QueueLoop(FControlFlowLoopComplete & LoopCompleteDelgate,const FString & TaskName,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 459–474

```
461 Объявляет — TSharedRef<FControlFlowTask_LoopDeprecated> NewTask = MakeShared<FControlFlowTask_LoopDeprecated>(LoopCompleteDelgate, TaskName);
462 Объявляет — TSharedRef<FControlFlowNode_Task> NewNode = MakeShared<FControlFlowNode_Task>(SharedThis(this), NewTask, FormatOrGetNewNodeDebugName(FlowNodeDebugName));
464 Записывает в NewTask->GetTaskFlow()->ParentFlow значение AsWeak()
466 Вызывает NewTask->SetOwningNode(NewNode)
467 Записывает в NewTask->GetTaskFlow()->Activity значение Activity
468 Вызывает NewNode->OnExecute().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeExecuted)
469 Вызывает NewNode->OnCancelRequested().BindSP(SharedThis(this), &FControlFlow::HandleTaskNodeCancelled)
471 Вызывает FlowQueue.Add(NewNode)
473 Возвращает NewTask->GetTaskPopulator()
```

<a id="sym-228512"></a>

## FControlFlow::HandleTaskNodeExecuted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 476 · function

```
void FControlFlow::HandleTaskNodeExecuted(TSharedRef<FControlFlowNode_Task> TaskNode)
```

AST · строки 476–494

```
478 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls%ls (ExecuteTask)", *GetFlowPath(), *DebugName)
480 Если (ensure(CurrentNode.IsValid() && CurrentNode == TaskNode && !CurrentlyRunningTask.IsValid()))
482   Записывает в CurrentlyRunningTask значение TaskNode
483   Записывает в CurrentNode значение CurrentlyRunningTask
484   Если (Activity)
486     Вызывает Activity->Update(*TaskNode->GetFlowTask()->DebugName)
489   Вызывает TaskNode->GetFlowTask()->OnComplete().BindSP(SharedThis(this), &FControlFlow::HandleOnTaskComplete)
490   Вызывает TaskNode->GetFlowTask()->OnCancelled().BindSP(SharedThis(this), &FControlFlow::HandleOnTaskCancelled)
492   Вызывает TaskNode->GetFlowTask()->Execute()
```

<a id="sym-228513"></a>

## FControlFlow::HandleTaskNodeCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 496 · function

```
void FControlFlow::HandleTaskNodeCancelled(TSharedRef<FControlFlowNode_Task> TaskNode)
```

AST · строки 496–504

```
498 Записывает в CurrentlyRunningTask значение TaskNode
500 Вызывает TaskNode->GetFlowTask()->OnComplete().BindSP(SharedThis(this), &FControlFlow::HandleOnTaskComplete)
501 Вызывает TaskNode->GetFlowTask()->OnCancelled().BindSP(SharedThis(this), &FControlFlow::HandleOnTaskCancelled)
503 Вызывает TaskNode->GetFlowTask()->Cancel()
```

<a id="sym-228514"></a>

## FControlFlow::HandleOnTaskComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 506 · function

```
void FControlFlow::HandleOnTaskComplete()
```

AST · строки 506–514

```
508 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls%ls (TaskComplete)", *GetFlowPath(), *DebugName)
510 Если (CurrentlyRunningTask.IsValid())
512   Вызывает CurrentlyRunningTask->ContinueFlow()
```

<a id="sym-228515"></a>

## FControlFlow::HandleOnTaskCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlow.cpp, строка 516 · function

```
void FControlFlow::HandleOnTaskCancelled()
```

AST · строки 516–524

```
518 Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Cancelling %ls%ls (TaskCancelled)", *GetFlowPath(), *DebugName)
520 Если (CurrentlyRunningTask.IsValid())
522   Вызывает CurrentlyRunningTask->CompleteCancelFlow()
```

<a id="sym-228516"></a>

## FConcurrencySubFlowContainer::FConcurrencySubFlowContainer

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 11 · function

```
FConcurrencySubFlowContainer::FConcurrencySubFlowContainer(const FString & InDebugName)
```

AST · строки 11–13

```
12 Инициализирует — : SubFlow(MakeShared<FControlFlow>(InDebugName))
13 Пустое тело функции.
```

<a id="sym-228517"></a>

## FConcurrencySubFlowContainer::HasBeenExecuted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 15 · function

```
bool FConcurrencySubFlowContainer::HasBeenExecuted() const
```

AST · строки 15–18

```
17 Возвращает bHasBeenExecuted
```

<a id="sym-228518"></a>

## FConcurrencySubFlowContainer::HasBeenCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 20 · function

```
bool FConcurrencySubFlowContainer::HasBeenCancelled() const
```

AST · строки 20–23

```
22 Возвращает bHasBeenCancelled
```

<a id="sym-228519"></a>

## FConcurrencySubFlowContainer::IsCompleteOrCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 25 · function

```
bool FConcurrencySubFlowContainer::IsCompleteOrCancelled() const
```

AST · строки 25–29

```
27 Объявляет — const bool bIsComplete = HasBeenExecuted() && !SubFlow->IsRunning();
28 Возвращает bIsComplete || HasBeenCancelled()
```

<a id="sym-228520"></a>

## FConcurrencySubFlowContainer::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 31 · function

```
void FConcurrencySubFlowContainer::Execute(TWeakPtr<FConcurrentControlFlows::FParallelFlowLock> InFlowLock)
```

AST · строки 31–41

```
33 Вызывает UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlowContainer - Executing %ls", *GetDebugName())
35 Если (ensureAlways(!IsCompleteOrCancelled()))
37   Записывает в ParallelFlowLock значение InFlowLock.IsValid() ? InFlowLock.Pin() : nullptr
38   Записывает в bHasBeenExecuted значение true
39   Вызывает SubFlow->ExecuteFlow()
```

<a id="sym-228521"></a>

## FConcurrencySubFlowContainer::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 43 · function

```
void FConcurrencySubFlowContainer::Cancel()
```

AST · строки 43–52

```
45 Вызывает UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlowContainer - Cancelling %ls", *GetDebugName())
47 Записывает в bHasBeenCancelled значение true
48 Если (SubFlow->IsRunning())
50   Вызывает SubFlow->CancelFlow()
```

<a id="sym-228522"></a>

## FConcurrencySubFlowContainer::OnComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 54 · function

```
FSimpleDelegate & FConcurrencySubFlowContainer::OnComplete()
```

Границы Ctags · строки 54–57

```
56 Возвращает SubFlow->OnCompleteDelegate_Internal
```

<a id="sym-228523"></a>

## FConcurrencySubFlowContainer::OnExecutedWithoutAnyNodes

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 59 · function

```
FSimpleDelegate & FConcurrencySubFlowContainer::OnExecutedWithoutAnyNodes()
```

Границы Ctags · строки 59–62

```
61 Возвращает SubFlow->OnExecutedWithoutAnyNodesDelegate_Internal
```

<a id="sym-228524"></a>

## FConcurrencySubFlowContainer::OnCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 64 · function

```
FSimpleDelegate & FConcurrencySubFlowContainer::OnCancelled()
```

Границы Ctags · строки 64–67

```
66 Возвращает SubFlow->OnCancelledDelegate_Internal
```

<a id="sym-228525"></a>

## FConcurrencySubFlowContainer::GetDebugName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 69 · function

```
const FString & FConcurrencySubFlowContainer::GetDebugName()
```

Возвращает результат SubFlow->GetDebugName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–72

```
71 Возвращает SubFlow->GetDebugName()
```

<a id="sym-228526"></a>

## FConcurrencySubFlowContainer::GetControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 74 · function

```
TSharedRef<FControlFlow> FConcurrencySubFlowContainer::GetControlFlow() const
```

AST · строки 74–77

```
76 Возвращает SubFlow
```

<a id="sym-228527"></a>

## FConcurrentControlFlows::AddOrGetFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 81 · function

```
FControlFlow & FConcurrentControlFlows::AddOrGetFlow(int32 InIdentifier,const FString & DebugSubFlowName)
```

Границы Ctags · строки 81–105

```
83 Если (TSharedRef<FConcurrencySubFlowContainer>* ExistingFlow = ConcurrentFlows.Find(InIdentifier))
85   Возвращает (*ExistingFlow)->GetControlFlow().Get()
87 Иначе
89   Объявляет — static int32 UnnamedControlConcurrencyFlowCounter = 0;
90   Объявляет — const FString& DebugNameToUse = DebugSubFlowName.IsEmpty() ? FString::Format(TEXT("UnnamedConcurrencySubFlow_{0}"), { (UnnamedControlConcurrencyFlowCounter++) }) : DebugSubFlowName;
92   Объявляет — TSharedRef<FConcurrencySubFlowContainer> NewConcurrentFlow = MakeShared<FConcurrencySubFlowContainer>(DebugNameToUse);
94   Вызывает check(OwningTask.IsValid())
96   Записывает в NewConcurrentFlow->GetControlFlow()->ParentFlow значение OwningTask.Pin()->GetOwningFlowForTaskNode()
98   Вызывает NewConcurrentFlow->OnComplete().BindSP(SharedThis(this), &FConcurrentControlFlows::HandleConcurrentFlowDone, InIdentifier, true)
99   Вызывает NewConcurrentFlow->OnExecutedWithoutAnyNodes().BindSP(SharedThis(this), &FConcurrentControlFlows::HandleConcurrentFlowDone, InIdentifier, true)
100   Вызывает NewConcurrentFlow->OnCancelled().BindSP(SharedThis(this), &FConcurrentControlFlows::HandleConcurrentFlowDone, InIdentifier, false)
102   Вызывает ConcurrentFlows.Add(InIdentifier, NewConcurrentFlow)
103   Возвращает NewConcurrentFlow->GetControlFlow().Get()
```

<a id="sym-228528"></a>

## FConcurrentControlFlows::SetExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 107 · function

```
FConcurrentControlFlows & FConcurrentControlFlows::SetExecution(const EConcurrentExecution InBehavior)
```

Границы Ctags · строки 107–111

```
109 Записывает в ExecutionBehavior значение InBehavior
110 Возвращает *this
```

<a id="sym-228529"></a>

## FConcurrentControlFlows::AddOrGetProng

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 113 · function

```
FControlFlow & FConcurrentControlFlows::AddOrGetProng(int32 InIdentifier,const FString & DebugSubFlowName)
```

Возвращает результат AddOrGetFlow с аргументами InIdentifier, DebugSubFlowName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–116

```
115 Возвращает AddOrGetFlow(InIdentifier, DebugSubFlowName)
```

<a id="sym-228530"></a>

## FConcurrentControlFlows::AreAllSubFlowsCompletedOrCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 118 · function

```
bool FConcurrentControlFlows::AreAllSubFlowsCompletedOrCancelled() const
```

AST · строки 118–129

```
120 Перебор — for (const TPair<int32, TSharedRef<FConcurrencySubFlowContainer>>& PairIt : ConcurrentFlows)
122   Если (!PairIt.Value->IsCompleteOrCancelled())
124     Возвращает false
128 Возвращает true
```

<a id="sym-228531"></a>

## FConcurrentControlFlows::HasAnySubFlowBeenExecuted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 131 · function

```
bool FConcurrentControlFlows::HasAnySubFlowBeenExecuted() const
```

AST · строки 131–142

```
133 Перебор — for (const TPair<int32, TSharedRef<FConcurrencySubFlowContainer>>& PairIt : ConcurrentFlows)
135   Если (PairIt.Value->HasBeenExecuted())
137     Возвращает true
141 Возвращает false
```

<a id="sym-228532"></a>

## FConcurrentControlFlows::HandleConcurrentFlowDone

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 144 · function

```
void FConcurrentControlFlows::HandleConcurrentFlowDone(int32 FlowIndex,const bool bCompleted)
```

AST · строки 144–158

```
146 Вызывает check(ConcurrentFlows.Contains(FlowIndex))
148 Вызывает UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlow %ls: %ls", bCompleted ? TEXT("Finished") : TEXT("Cancelled"), *ConcurrentFlows[FlowIndex]->GetDebugName())
150 Если (ExecutionBehavior == EConcurrentExecution::Parallel)
152   Вызывает ConcurrentFlows[FlowIndex].Get().ParallelFlowLock.Reset()
154 Иначе
154   Если (!bCancelAllHasBegun)
156     Вызывает CheckToBroadcastComplete()
```

<a id="sym-228533"></a>

## FConcurrentControlFlows::CheckToBroadcastComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 160 · function

```
void FConcurrentControlFlows::CheckToBroadcastComplete()
```

AST · строки 160–177

```
162 Если (GetConcurrencyBehavior().GetContinueCondition() == FConcurrentControlFlowBehavior::EContinueConditions::Default)
164   Если (AreAllSubFlowsCompletedOrCancelled())
166     Вызывает OnConcurrencyCompleted.ExecuteIfBound()
168   Иначе
170     Вызывает UE_LOGF(LogControlFlows, Verbose, "Other flows are still running")
173 Иначе
175   Вызывает checkf(false, TEXT("Unhandled Continue Condition"))
```

<a id="sym-228534"></a>

## FConcurrentControlFlows::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 179 · function

```
void FConcurrentControlFlows::Execute()
```

AST · строки 179–250

```
181 Вызывает ensureAlwaysMsgf(!this->HasAnySubFlowBeenExecuted(), TEXT("Did you call ExecuteFlow() on a SubFlow? Do not do this! You only need to call ExecuteFlow once per FControlFlowStatics::Create!"))
183 Если (ConcurrentFlows.Num() == 0)
185   Вызывает OnAllCompleted()
186   Завершает вызов без значения
189 Объявляет — TArray<TSharedRef<FConcurrencySubFlowContainer>> FlowsToExecute;
190 Перебор — for (const TPair<int32, TSharedRef<FConcurrencySubFlowContainer>>& PairIt : ConcurrentFlows)
192   Вызывает FlowsToExecute.Add(PairIt.Value)
193   Записывает в PairIt.Value->GetControlFlow()->LastZeroSecondDelay значение OwningTask.Pin()->GetOwningFlowForTaskNode().Pin()->LastZeroSecondDelay
196 Если (ExecutionBehavior == EConcurrentExecution::Parallel)
198   Записывает в ParallelFlowLock значение MakeShared<FConcurrentControlFlows::FParallelFlowLock, ESPMode::ThreadSafe>()
200   Вызывает ParallelFor(FlowsToExecute.Num(), [this, &FlowsToExecute](int32 Index) { UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlow::Execute - Executing Subflow %ls", *FlowsToExecute[Index]->GetDebugName()); FlowsToExecute[Index]->Execute(ParallelFlowLock); })
206   Если (ParallelFlowLock.IsUnique())
208     Вызывает ensure(AreAllSubFlowsCompletedOrCancelled())
209     Вызывает CheckToBroadcastComplete()
211   Иначе
213     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float) { if (ParallelFlowLock.IsUnique()) { ensure(AreAllSubFlowsCompletedOrCancelled()); CheckToBroadcastComplete(); return false; } else { return true; } }), 0.0f)
228 Иначе
230   Если (ExecutionBehavior == EConcurrentExecution::Random)
232     Цикл — for (int32 Idx = 0; Idx < FlowsToExecute.Num(); ++Idx)
234       Вызывает Swap(FlowsToExecute[Idx], FlowsToExecute[FMath::RandRange(0, FlowsToExecute.Num() - 1)])
238   Перебор — for (const TSharedRef<FConcurrencySubFlowContainer>& Flow : FlowsToExecute)
240     Вызывает UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlow::Execute - Executing Subflow %ls", *Flow->GetDebugName())
242     Вызывает Flow->Execute(nullptr)
244     Если (bCancelAllHasBegun)
246       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-228535"></a>

## FConcurrentControlFlows::Execute::__anon6aa2ac480102

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 201 · function

```
FConcurrentControlFlows::Execute::__anon6aa2ac480102(int32 Index)
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [this, &FlowsToExecute]
202 Вызывает UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlow::Execute - Executing Subflow %ls", *FlowsToExecute[Index]->GetDebugName())
203 Вызывает FlowsToExecute[Index]->Execute(ParallelFlowLock)
```

<a id="sym-228536"></a>

## FConcurrentControlFlows::Execute::__anon6aa2ac480202

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 214 · function

```
FConcurrentControlFlows::Execute::__anon6aa2ac480202(float)
```

Лямбда AST · строки 214–225

```
213 Захват лямбды — [this]
215 Если (ParallelFlowLock.IsUnique())
217   Вызывает ensure(AreAllSubFlowsCompletedOrCancelled())
218   Вызывает CheckToBroadcastComplete()
219   Возвращает false
221 Иначе
223   Возвращает true
```

<a id="sym-228537"></a>

## FConcurrentControlFlows::CancelAll

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 252 · function

```
void FConcurrentControlFlows::CancelAll()
```

AST · строки 252–269

```
254 Если (!bCancelAllHasBegun)
256   Вызывает UE_LOGF(LogControlFlows, Verbose, "FConcurrentControlFlows::CancelAll() called")
258   Записывает в bCancelAllHasBegun значение true
260   Перебор — for (TPair<int32, TSharedRef<FConcurrencySubFlowContainer>>& PairIt : ConcurrentFlows)
262     Вызывает UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlow::Cancel All - Cancelling Subflow %ls", *PairIt.Value->GetDebugName())
264     Вызывает PairIt.Value->Cancel()
267   Вызывает OnAllCancelled()
```

<a id="sym-228538"></a>

## FConcurrentControlFlows::OnAllCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 271 · function

```
void FConcurrentControlFlows::OnAllCompleted()
```

AST · строки 271–277

```
273 Вызывает UE_LOGF(LogControlFlows, Verbose, "ConcurrentControlFlow::OnAllCompleted()")
275 Вызывает ConcurrentFlows.Reset()
276 Вызывает OnConcurrencyCompleted.ExecuteIfBound()
```

<a id="sym-228539"></a>

## FConcurrentControlFlows::OnAllCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 279 · function

```
void FConcurrentControlFlows::OnAllCancelled()
```

AST · строки 279–283

```
281 Вызывает ConcurrentFlows.Reset()
282 Вызывает OnConcurrencyCancelled.ExecuteIfBound()
```

<a id="sym-228540"></a>

## FConcurrentControlFlows::GetConcurrencyBehavior

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConcurrency.cpp, строка 285 · function

```
FConcurrentControlFlowBehavior FConcurrentControlFlows::GetConcurrencyBehavior() const
```

Возвращает результат FConcurrentControlFlowBehavior без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает FConcurrentControlFlowBehavior()
```

<a id="sym-228541"></a>

## FConditionalLoop::FConditionalLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConditionalLoop.cpp, строка 6 · function

```
FConditionalLoop::FConditionalLoop()
```

AST · строки 6–8

```
7 Инициализирует — : FlowLoop(MakeShared<FControlFlow>())
8 Пустое тело функции.
```

<a id="sym-228542"></a>

## FConditionalLoop::SetCheckConditionFirst

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConditionalLoop.cpp, строка 10 · function

```
FControlFlow & FConditionalLoop::SetCheckConditionFirst(bool bInValue)
```

Границы Ctags · строки 10–14

```
12 Вызывает CheckConditionalFirst.Emplace(bInValue)
13 Возвращает FlowLoop.Get()
```

<a id="sym-228543"></a>

## FConditionalLoop::ExecuteAtLeastOnce

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConditionalLoop.cpp, строка 16 · function

```
FControlFlow & FConditionalLoop::ExecuteAtLeastOnce()
```

Возвращает результат SetCheckConditionFirst с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–19

```
18 Возвращает SetCheckConditionFirst(false)
```

<a id="sym-228544"></a>

## FConditionalLoop::CheckConditionFirst

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConditionalLoop.cpp, строка 21 · function

```
FControlFlow & FConditionalLoop::CheckConditionFirst()
```

Возвращает результат SetCheckConditionFirst с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–24

```
23 Возвращает SetCheckConditionFirst(true)
```

<a id="sym-228545"></a>

## FConditionalLoop::RunLoopFirst

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowConditionalLoop.cpp, строка 26 · function

```
FControlFlow & FConditionalLoop::RunLoopFirst()
```

Возвращает результат SetCheckConditionFirst с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–29

```
28 Возвращает SetCheckConditionFirst(false)
```

<a id="sym-228546"></a>

## FControlFlowStatics::GetNewlyCreatedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 7 · function

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetNewlyCreatedFlows()
```

Границы Ctags · строки 7–10

```
9 Возвращает Get().NewlyCreatedFlows
```

<a id="sym-228547"></a>

## FControlFlowStatics::GetPersistentFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 12 · function

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetPersistentFlows()
```

Границы Ctags · строки 12–15

```
14 Возвращает Get().PersistentFlows
```

<a id="sym-228548"></a>

## FControlFlowStatics::GetExecutingFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 17 · function

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetExecutingFlows()
```

Границы Ctags · строки 17–20

```
19 Возвращает Get().ExecutingFlows
```

<a id="sym-228549"></a>

## FControlFlowStatics::GetFinishedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 22 · function

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetFinishedFlows()
```

Границы Ctags · строки 22–25

```
24 Возвращает Get().FinishedFlows
```

<a id="sym-228550"></a>

## FControlFlowStatics::HandleControlFlowStartedNotification

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 27 · function

```
void FControlFlowStatics::HandleControlFlowStartedNotification(TSharedRef<const FControlFlow> InFlow)
```

AST · строки 27–45

```
29 Объявляет — TArray<TSharedRef<FControlFlowContainerBase>>& NewFlows = GetNewlyCreatedFlows();
30 Цикл — for (size_t Idx = 0; Idx < NewFlows.Num(); ++Idx)
32   Если (ensure(UE::Private::OwningObjectIsValid(NewFlows[Idx])))
34     Если (InFlow == NewFlows[Idx]->GetControlFlow())
36       Вызывает GetExecutingFlows().Add(NewFlows[Idx])
40   Вызывает NewFlows.RemoveAtSwap(Idx)
41   Операция — --Idx
44 Вызывает CheckForInvalidFlows()
```

<a id="sym-228551"></a>

## FControlFlowStatics::CheckNewlyCreatedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 47 · function

```
void FControlFlowStatics::CheckNewlyCreatedFlows()
```

AST · строки 47–53

```
49 Если (!Get().NextFrameCheckForExecution.IsValid())
51   Записывает в Get().NextFrameCheckForExecution значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&FControlFlowStatics::IterateThroughNewlyCreatedFlows))
```

<a id="sym-228552"></a>

## FControlFlowStatics::CheckForInvalidFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 55 · function

```
void FControlFlowStatics::CheckForInvalidFlows()
```

AST · строки 55–61

```
57 Если (!Get().NextFrameCheckForFlowCleanup.IsValid())
59   Записывает в Get().NextFrameCheckForFlowCleanup значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateStatic(&FControlFlowStatics::IterateForInvalidFlows))
```

<a id="sym-228553"></a>

## FControlFlowStatics::IterateThroughNewlyCreatedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 63 · function

```
bool FControlFlowStatics::IterateThroughNewlyCreatedFlows(float DeltaTime)
```

AST · строки 63–95

```
65 Вызывает Get().NextFrameCheckForExecution.Reset()
66 Объявляет — TArray<TSharedRef<FControlFlowContainerBase>>& NewFlows = GetNewlyCreatedFlows();
67 Цикл — for (size_t Idx = 0; Idx < NewFlows.Num(); ++Idx)
69   Если (ensureAlways(UE::Private::OwningObjectIsValid(NewFlows[Idx])))
71     Объявляет — TSharedRef<FControlFlow> NewFlow = NewFlows[Idx]->GetControlFlow();
72     Если (ensureAlwaysMsgf(NewFlow->IsRunning(), TEXT("Call to execute after queue-ing your steps to avoid this ensure. We will fire the flow 1 frame late to hopefully not cause anything from breaking. Flow:%s"), *NewFlow->GetDebugName()))
74       Вызывает GetExecutingFlows().Add(NewFlows[Idx])
76     Иначе
78       Если (ensureAlwaysMsgf(NewFlow->NumInQueue() > 0, TEXT("We should never have a newly created flow with no steps. Flow:%s"), *NewFlow->GetDebugName()))
80         Вызывает NewFlow->ExecuteFlow()
81         Вызывает GetExecutingFlows().Add(NewFlows[Idx])
83       Иначе
85         Вызывает GetFinishedFlows().Add(NewFlows[Idx])
86         Вызывает CheckForInvalidFlows()
92 Вызывает NewFlows.Reset()
94 Возвращает false
```

<a id="sym-228554"></a>

## FControlFlowStatics::IterateForInvalidFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 97 · function

```
bool FControlFlowStatics::IterateForInvalidFlows(float DeltaTime)
```

AST · строки 97–168

```
99 Вызывает Get().NextFrameCheckForFlowCleanup.Reset()
102 Объявляет — TArray<TSharedRef<FControlFlowContainerBase>>& Persistent = GetPersistentFlows();
103 Цикл — for (size_t Idx = 0; Idx < Persistent.Num(); ++Idx)
105   Если (UE::Private::OwningObjectIsValid(Persistent[Idx]))
107     Объявляет — TSharedRef<FControlFlow> PersistentFlow = Persistent[Idx]->GetControlFlow();
108     Если (PersistentFlow->IsRunning())
110       Вызывает GetExecutingFlows().Add(Persistent[Idx])
111       Вызывает Persistent.RemoveAtSwap(Idx)
112       Операция — --Idx
115   Иначе
117     Вызывает Persistent.RemoveAtSwap(Idx)
118     Операция — --Idx
125 Объявляет — TArray<TSharedRef<FControlFlowContainerBase>>& Executing = GetExecutingFlows();
126 Цикл — for (size_t Idx = 0; Idx < Executing.Num(); ++Idx)
128   Если (UE::Private::OwningObjectIsValid(Executing[Idx]))
130     Объявляет — TSharedRef<FControlFlow> ExecutingFlow = Executing[Idx]->GetControlFlow();
131     Если (!ExecutingFlow->IsRunning() && ensureAlways(ExecutingFlow->NumInQueue() == 0))
133       Записывает в Executing[Idx]->GetControlFlow()->Activity значение nullptr
134       Вызывает GetFinishedFlows().Add(Executing[Idx])
135       Вызывает Executing.RemoveAtSwap(Idx)
136       Операция — --Idx
139   Иначе
141     Записывает в Executing[Idx]->GetControlFlow()->Activity значение nullptr
142     Вызывает Executing.RemoveAtSwap(Idx)
143     Операция — --Idx
150 Объявляет — TArray<TSharedRef<FControlFlowContainerBase>>& Completed = GetFinishedFlows();
151 Цикл — for (size_t Idx = 0; Idx < Completed.Num(); ++Idx)
153   Если (!UE::Private::OwningObjectIsValid(Completed[Idx]))
155     Вызывает UE_LOGF(LogControlFlows, Warning, "Owning Object for completed flow is not valid!")
158   Объявляет — TSharedRef<FControlFlow> CompletedFlow = Completed[Idx]->GetControlFlow();
160   Вызывает ensureAlwaysMsgf(!CompletedFlow->IsRunning() && CompletedFlow->NumInQueue() == 0, TEXT("Completed Flow (%s) still has items in it's queue"), *CompletedFlow->GetDebugName())
162   Вызывает Completed.RemoveAtSwap(Idx)
163   Операция — --Idx
167 Возвращает false
```

<a id="sym-228555"></a>

## FControlFlowStatics::Get

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowManager.cpp, строка 170 · function

```
FControlFlowStatics & FControlFlowStatics::Get()
```

Границы Ctags · строки 170–174

```
172 Объявляет — static TUniquePtr<FControlFlowStatics> Singleton = MakeUnique<FControlFlowStatics>();
173 Возвращает *Singleton
```

<a id="sym-228556"></a>

## FControlFlowNode::FControlFlowNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 9 · function

```
FControlFlowNode::FControlFlowNode()
```

AST · строки 9–13

```
10 Инициализирует — : Parent(nullptr)
11 Пустое тело функции.
```

<a id="sym-228557"></a>

## FControlFlowNode::FControlFlowNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 15 · function

```
FControlFlowNode::FControlFlowNode(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName)
```

AST · строки 15–18

```
16 Инициализирует — : Parent(ControlFlowParent) , NodeName(FlowNodeDebugName)
18 Пустое тело функции.
```

<a id="sym-228558"></a>

## FControlFlowNode::~FControlFlowNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 20 · function

```
FControlFlowNode::~FControlFlowNode()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-228559"></a>

## FControlFlowNode::ContinueFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 23 · function

```
void FControlFlowNode::ContinueFlow()
```

AST · строки 23–30

```
25 Объявляет — TSharedPtr<FControlFlow> PinnedParent = Parent.Pin();
26 Если (ensure(PinnedParent))
28   Вызывает PinnedParent->HandleControlFlowNodeCompleted(SharedThis(this))
```

<a id="sym-228560"></a>

## FControlFlowNode::CancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 32 · function

```
void FControlFlowNode::CancelFlow()
```

AST · строки 32–40

```
34 Объявляет — TSharedPtr<FControlFlow> PinnedParent = Parent.Pin();
35 Если (ensure(PinnedParent))
37   Записывает в bCancelled значение true
38   Вызывает PinnedParent->HandleControlFlowNodeCompleted(SharedThis(this))
```

<a id="sym-228561"></a>

## FControlFlowNode::GetTrackedActivity

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 42 · function

```
TSharedPtr<FTrackedActivity> FControlFlowNode::GetTrackedActivity() const
```

AST · строки 42–50

```
44 Объявляет — TSharedPtr<FControlFlow> PinnedParent = Parent.Pin();
45 Если (ensure(PinnedParent))
47   Возвращает PinnedParent->GetTrackedActivity()
49 Возвращает nullptr
```

<a id="sym-228562"></a>

## FControlFlowNode::LogExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 52 · function

```
void FControlFlowNode::LogExecution()
```

AST · строки 52–59

```
54 Объявляет — TSharedPtr<FControlFlow> PinnedParent = Parent.Pin();
55 Если (ensure(PinnedParent))
57   Вызывает PinnedParent->LogNodeExecution(*this)
```

<a id="sym-228563"></a>

## FControlFlowNode::GetNodeName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 61 · function

```
FString FControlFlowNode::GetNodeName() const
```

AST · строки 61–64

```
63 Возвращает NodeName
```

<a id="sym-228564"></a>

## FControlFlowNode::SetProfilerEventStarted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 66 · function

```
void FControlFlowNode::SetProfilerEventStarted()
```

AST · строки 66–73

```
68 Объявляет — TSharedPtr<FControlFlow> PinnedParent = Parent.Pin();
69 Если (ensure(PinnedParent))
71   Вызывает PinnedParent->SetProfilerEventStarted()
```

<a id="sym-228565"></a>

## FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 77 · function

```
FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName)
```

AST · строки 77–80

```
78 Инициализирует — : FControlFlowNode(ControlFlowParent, FlowNodeDebugName)
79 Пустое тело функции.
```

<a id="sym-228566"></a>

## FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 82 · function

```
FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName,const FSimpleDelegate & InCallback)
```

AST · строки 82–87

```
83 Инициализирует — : FControlFlowNode(ControlFlowParent, FlowNodeDebugName) , Process(InCallback)
85 Пустое тело функции.
```

<a id="sym-228567"></a>

## FControlFlowNode_SelfCompleting::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 89 · function

```
void FControlFlowNode_SelfCompleting::Execute()
```

AST · строки 89–98

```
91 Вызывает LogExecution()
93 Объявляет — TSharedPtr<FControlFlow> PinnedParent = Parent.Pin();
94 Если (ensureAlways(PinnedParent))
96   Вызывает PinnedParent->ExecuteNode(SharedThis(this))
```

<a id="sym-228568"></a>

## FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 102 · function

```
FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName)
```

AST · строки 102–105

```
103 Инициализирует — : FControlFlowNode(ControlFlowParent, FlowNodeDebugName)
104 Пустое тело функции.
```

<a id="sym-228569"></a>

## FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 107 · function

```
FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName,const FControlFlowWaitDelegate & InCallback)
```

AST · строки 107–111

```
108 Инициализирует — : FControlFlowNode(ControlFlowParent, FlowNodeDebugName) , Process(InCallback)
110 Пустое тело функции.
```

<a id="sym-228570"></a>

## FControlFlowNode_RequiresCallback::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 113 · function

```
void FControlFlowNode_RequiresCallback::Execute()
```

AST · строки 113–132

```
115 Вызывает LogExecution()
117 Если (Process.IsBound())
119   Объявляет — TSharedPtr<FControlFlow> PinnedParent = Parent.Pin();
120   Если (ensureAlways(PinnedParent))
122     Вызывает UE_LOGF(LogControlFlows, Verbose, "ControlFlow - Executing %ls.%ls -  Waiting On Callback", *(PinnedParent->GetFlowPath().Append(PinnedParent->GetDebugName())), *NodeName)
125   Вызывает Process.Execute(SharedThis(this))
127 Иначе
129   Записывает в bWasBoundOnExecution значение false
130   Вызывает ContinueFlow()
```

<a id="sym-228571"></a>

## FControlFlowNode_Task::FControlFlowNode_Task

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 136 · function

```
FControlFlowNode_Task::FControlFlowNode_Task(TSharedRef<FControlFlow> ControlFlowParent,TSharedRef<FControlFlowSubTaskBase> ControlFlowTask,const FString & FlowNodeDebugName)
```

AST · строки 136–140

```
137 Инициализирует — : FControlFlowNode(ControlFlowParent, FlowNodeDebugName) , FlowTask(ControlFlowTask)
139 Пустое тело функции.
```

<a id="sym-228572"></a>

## FControlFlowNode_Task::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 142 · function

```
void FControlFlowNode_Task::Execute()
```

AST · строки 142–155

```
144 Вызывает LogExecution()
146 Если (OnExecuteDelegate.IsBound())
148   Вызывает OnExecuteDelegate.Execute(SharedThis(this))
150 Иначе
152   Записывает в bWasBoundOnExecution значение false
153   Вызывает ContinueFlow()
```

<a id="sym-228573"></a>

## FControlFlowNode_Task::CancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 157 · function

```
void FControlFlowNode_Task::CancelFlow()
```

AST · строки 157–161

```
159 Записывает в bCancelled значение true
160 Вызывает OnCancelRequestedDelegate.ExecuteIfBound(SharedThis(this))
```

<a id="sym-228574"></a>

## FControlFlowNode_Task::GetNodeName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 163 · function

```
FString FControlFlowNode_Task::GetNodeName() const
```

AST · строки 163–167

```
165 Объявляет — const FString& TaskName = GetFlowTask()->GetTaskName();
166 Возвращает TaskName.IsEmpty() ? NodeName : TaskName
```

<a id="sym-228575"></a>

## FControlFlowNode_Task::CompleteCancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowNode.cpp, строка 169 · function

```
void FControlFlowNode_Task::CompleteCancelFlow()
```

Передаёт управление FControlFlowNode::CancelFlow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает FControlFlowNode::CancelFlow()
```

<a id="sym-228576"></a>

## FControlFlowSubTaskBase::FControlFlowSubTaskBase

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 12 · function

```
FControlFlowSubTaskBase::FControlFlowSubTaskBase(const FString & TaskName)
```

AST · строки 12–16

```
13 Инициализирует — : DebugName(TaskName)
14 Пустое тело функции.
```

<a id="sym-228577"></a>

## FControlFlowSubTaskBase::GetOwningFlowForTaskNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 18 · function

```
TWeakPtr<FControlFlow> FControlFlowSubTaskBase::GetOwningFlowForTaskNode() const
```

AST · строки 18–21

```
20 Возвращает ensureAlways(OwningNode.IsValid()) ? OwningNode.Pin()->Parent : nullptr
```

<a id="sym-228578"></a>

## FControlFlowSubTaskBase::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 23 · function

```
void FControlFlowSubTaskBase::Execute()
```

Передаёт управление TaskCompleteCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает TaskCompleteCallback.ExecuteIfBound()
```

<a id="sym-228579"></a>

## FControlFlowSubTaskBase::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 28 · function

```
void FControlFlowSubTaskBase::Cancel()
```

Передаёт управление TaskCancelledCallback.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает TaskCancelledCallback.ExecuteIfBound()
```

<a id="sym-228580"></a>

## FControlFlowTask_BranchLegacy::FControlFlowTask_BranchLegacy

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 37 · function

```
FControlFlowTask_BranchLegacy::FControlFlowTask_BranchLegacy(FControlFlowBranchDecider_Legacy & BranchDecider,const FString & TaskName)
```

AST · строки 37–42

```
38 Инициализирует — : FControlFlowSubTaskBase(TaskName) , BranchDelegate(BranchDecider)
40 Пустое тело функции.
```

<a id="sym-228581"></a>

## FControlFlowTask_BranchLegacy::QueueFunction

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 44 · function

```
FSimpleDelegate & FControlFlowTask_BranchLegacy::QueueFunction(int32 BranchIndex,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 44–47

```
46 Возвращает GetOrAddBranch(BranchIndex)->QueueFunction(FlowNodeDebugName)
```

<a id="sym-228582"></a>

## FControlFlowTask_BranchLegacy::QueueWait

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 49 · function

```
FControlFlowWaitDelegate & FControlFlowTask_BranchLegacy::QueueWait(int32 BranchIndex,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 49–52

```
51 Возвращает GetOrAddBranch(BranchIndex)->QueueWait(FlowNodeDebugName)
```

<a id="sym-228583"></a>

## FControlFlowTask_BranchLegacy::QueueControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 54 · function

```
FControlFlowPopulator & FControlFlowTask_BranchLegacy::QueueControlFlow(int32 BranchIndex,const FString & TaskName,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 54–57

```
56 Возвращает GetOrAddBranch(BranchIndex)->QueueControlFlow(TaskName, FlowNodeDebugName)
```

<a id="sym-228584"></a>

## FControlFlowTask_BranchLegacy::QueueBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 59 · function

```
TSharedRef<FControlFlowTask_BranchLegacy> FControlFlowTask_BranchLegacy::QueueBranch(int32 BranchIndex,FControlFlowBranchDecider_Legacy & BranchDecider,const FString & TaskName,const FString & FlowNodeDebugName)
```

AST · строки 59–62

```
61 Возвращает GetOrAddBranch(BranchIndex)->QueueBranch(BranchDecider, TaskName, FlowNodeDebugName)
```

<a id="sym-228585"></a>

## FControlFlowTask_BranchLegacy::QueueLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 64 · function

```
FControlFlowPopulator & FControlFlowTask_BranchLegacy::QueueLoop(int32 BranchIndex,FControlFlowLoopComplete & LoopCompleteDelgate,const FString & TaskName,const FString & FlowNodeDebugName)
```

Границы Ctags · строки 64–67

```
66 Возвращает GetOrAddBranch(BranchIndex)->QueueLoop(LoopCompleteDelgate, TaskName, FlowNodeDebugName)
```

<a id="sym-228586"></a>

## FControlFlowTask_BranchLegacy::HandleBranchCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 69 · function

```
void FControlFlowTask_BranchLegacy::HandleBranchCompleted()
```

AST · строки 69–74

```
71 Вызывает Branches.Reset()
73 Вызывает OnComplete().ExecuteIfBound()
```

<a id="sym-228587"></a>

## FControlFlowTask_BranchLegacy::HandleBranchCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 76 · function

```
void FControlFlowTask_BranchLegacy::HandleBranchCancelled()
```

AST · строки 76–81

```
78 Вызывает Branches.Reset()
80 Вызывает OnCancelled().ExecuteIfBound()
```

<a id="sym-228588"></a>

## FControlFlowTask_BranchLegacy::GetOrAddBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 83 · function

```
TSharedRef<FControlFlow> FControlFlowTask_BranchLegacy::GetOrAddBranch(int32 BranchIndex)
```

AST · строки 83–95

```
85 Если (!Branches.Contains(BranchIndex))
87   Объявляет — TSharedRef<FControlFlow> NewBranchFlow = MakeShared<FControlFlow>();
89   Записывает в NewBranchFlow->ParentFlow значение GetOwningFlowForTaskNode()
91   Вызывает Branches.Add(BranchIndex, NewBranchFlow)
94 Возвращает Branches[BranchIndex]
```

<a id="sym-228589"></a>

## FControlFlowTask_BranchLegacy::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 97 · function

```
void FControlFlowTask_BranchLegacy::Execute()
```

AST · строки 97–117

```
99 Если (BranchDelegate.IsBound())
101   Записывает в SelectedBranch значение BranchDelegate.Execute()
103   Объявляет — TSharedRef<FControlFlow> FlowToExecute = GetOrAddBranch(*SelectedBranch);
105   Записывает в FlowToExecute->LastZeroSecondDelay значение GetOwningFlowForTaskNode().Pin()->LastZeroSecondDelay
107   Вызывает FlowToExecute->OnCompleteDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_BranchLegacy::HandleBranchCompleted)
108   Вызывает FlowToExecute->OnExecutedWithoutAnyNodesDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_BranchLegacy::HandleBranchCompleted)
109   Вызывает FlowToExecute->OnCancelledDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_BranchLegacy::HandleBranchCancelled)
111   Вызывает FlowToExecute->ExecuteFlow()
113 Иначе
115   Вызывает HandleBranchCompleted()
```

<a id="sym-228590"></a>

## FControlFlowTask_BranchLegacy::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 119 · function

```
void FControlFlowTask_BranchLegacy::Cancel()
```

AST · строки 119–129

```
121 Если (ensureAlways(SelectedBranch.IsSet()) && Branches.Contains(*SelectedBranch) && Branches[*SelectedBranch]->IsRunning())
123   Вызывает Branches[*SelectedBranch]->CancelFlow()
125 Иначе
127   Вызывает HandleBranchCancelled()
```

<a id="sym-228591"></a>

## FControlFlowSimpleSubTask::FControlFlowSimpleSubTask

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 135 · function

```
FControlFlowSimpleSubTask::FControlFlowSimpleSubTask(const FString & TaskName)
```

AST · строки 135–139

```
136 Инициализирует — : FControlFlowSubTaskBase(TaskName) , TaskFlow(MakeShared<FControlFlow>(TaskName))
138 Пустое тело функции.
```

<a id="sym-228592"></a>

## FControlFlowSimpleSubTask::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 141 · function

```
void FControlFlowSimpleSubTask::Execute()
```

AST · строки 141–163

```
143 Если (TaskPopulator.IsBound() && GetTaskFlow().IsValid())
145   Записывает в GetTaskFlow()->LastZeroSecondDelay значение GetOwningFlowForTaskNode().Pin()->LastZeroSecondDelay
147   Вызывает GetTaskFlow()->OnCompleteDelegate_Internal.BindSP(SharedThis(this), &FControlFlowSimpleSubTask::CompletedSubTask)
148   Вызывает GetTaskFlow()->OnExecutedWithoutAnyNodesDelegate_Internal.BindSP(SharedThis(this), &FControlFlowSimpleSubTask::CompletedSubTask)
149   Вызывает GetTaskFlow()->OnCancelledDelegate_Internal.BindSP(SharedThis(this), &FControlFlowSimpleSubTask::CancelledSubTask)
151   Вызывает TaskPopulator.Execute(GetTaskFlow().ToSharedRef())
153   Вызывает ensureAlwaysMsgf(!GetTaskFlow()->IsRunning(), TEXT("Did you call ExecuteFlow() on a SubFlow? You don't need to."))
155   Вызывает GetTaskFlow()->ExecuteFlow()
157 Иначе
159   Вызывает UE_LOGF(LogControlFlows, Error, "ControlFlow - Executed Sub Task (%ls) without proper set up", *GetTaskName())
161   Вызывает CompletedSubTask()
```

<a id="sym-228593"></a>

## FControlFlowSimpleSubTask::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 165 · function

```
void FControlFlowSimpleSubTask::Cancel()
```

AST · строки 165–175

```
167 Если (GetTaskFlow().IsValid() && GetTaskFlow()->IsRunning())
169   Вызывает GetTaskFlow()->CancelFlow()
171 Иначе
173   Вызывает CancelledSubTask()
```

<a id="sym-228594"></a>

## FControlFlowSimpleSubTask::CompletedSubTask

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 177 · function

```
void FControlFlowSimpleSubTask::CompletedSubTask()
```

AST · строки 177–180

```
179 Вызывает OnComplete().ExecuteIfBound()
```

<a id="sym-228595"></a>

## FControlFlowSimpleSubTask::CancelledSubTask

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 182 · function

```
void FControlFlowSimpleSubTask::CancelledSubTask()
```

AST · строки 182–185

```
184 Вызывает OnCancelled().ExecuteIfBound()
```

<a id="sym-228596"></a>

## FControlFlowTask_LoopDeprecated::FControlFlowTask_LoopDeprecated

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 191 · function

```
FControlFlowTask_LoopDeprecated::FControlFlowTask_LoopDeprecated(FControlFlowLoopComplete & TaskCompleteDelegate,const FString & TaskName)
```

AST · строки 191–194

```
192 Инициализирует — : FControlFlowSimpleSubTask(TaskName) , TaskCompleteDecider(TaskCompleteDelegate)
194 Пустое тело функции.
```

<a id="sym-228597"></a>

## FControlFlowTask_LoopDeprecated::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 196 · function

```
void FControlFlowTask_LoopDeprecated::Execute()
```

AST · строки 196–223

```
198 Если (GetTaskPopulator().IsBound() && TaskCompleteDecider.IsBound() && GetTaskFlow().IsValid())
200   Если (TaskCompleteDecider.Execute())
202     Вызывает CompletedLoop()
204   Иначе
206     Записывает в GetTaskFlow()->LastZeroSecondDelay значение GetOwningFlowForTaskNode().Pin()->LastZeroSecondDelay
208     Вызывает GetTaskFlow()->OnCompleteDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_LoopDeprecated::CompletedLoop)
209     Вызывает GetTaskFlow()->OnExecutedWithoutAnyNodesDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_LoopDeprecated::CompletedLoop)
210     Вызывает GetTaskFlow()->OnCancelledDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_LoopDeprecated::CancelledLoop)
212     Вызывает GetTaskPopulator().Execute(GetTaskFlow().ToSharedRef())
214     Вызывает GetTaskFlow()->ExecuteFlow()
217 Иначе
219   Вызывает UE_LOGF(LogControlFlows, Error, "ControlFlow - Executed Loop (%ls) without proper bound delegates", *GetTaskName())
221   Вызывает CompletedLoop()
```

<a id="sym-228598"></a>

## FControlFlowTask_LoopDeprecated::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 225 · function

```
void FControlFlowTask_LoopDeprecated::Cancel()
```

AST · строки 225–235

```
227 Если (GetTaskFlow().IsValid() && GetTaskFlow()->IsRunning())
229   Вызывает GetTaskFlow()->CancelFlow()
231 Иначе
233   Вызывает CancelledLoop()
```

<a id="sym-228599"></a>

## FControlFlowTask_LoopDeprecated::CompletedLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 237 · function

```
void FControlFlowTask_LoopDeprecated::CompletedLoop()
```

AST · строки 237–247

```
239 Если (TaskCompleteDecider.IsBound() && !TaskCompleteDecider.Execute())
241   Вызывает Execute()
243 Иначе
245   Вызывает OnComplete().ExecuteIfBound()
```

<a id="sym-228600"></a>

## FControlFlowTask_LoopDeprecated::CancelledLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 249 · function

```
void FControlFlowTask_LoopDeprecated::CancelledLoop()
```

AST · строки 249–252

```
251 Вызывает OnCancelled().ExecuteIfBound()
```

<a id="sym-228601"></a>

## FControlFlowTask_Branch::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 258 · function

```
void FControlFlowTask_Branch::Execute()
```

AST · строки 258–291

```
260 Если (ensureAlways(BranchDelegate.IsBound() && !SelectedBranchFlow.IsValid()))
262   Объявляет — TSharedRef<FControlFlowBranch> BranchDefinitions = MakeShared<FControlFlowBranch>();
263   Объявляет — int32 SelectedBranchKey = BranchDelegate.Execute(BranchDefinitions);
265   Если (ensureAlwaysMsgf(BranchDefinitions->Contains(SelectedBranchKey), TEXT("You've returned a Branch Key that doesn't exist!")))
267     Записывает в SelectedBranchFlow значение BranchDefinitions->FindChecked(SelectedBranchKey)
269     Записывает в SelectedBranchFlow->ParentFlow значение GetOwningFlowForTaskNode()
270     Записывает в SelectedBranchFlow->LastZeroSecondDelay значение GetOwningFlowForTaskNode().Pin()->LastZeroSecondDelay
272     Записывает в SelectedBranchFlow->Activity значение Activity
274     Вызывает SelectedBranchFlow->OnCompleteDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_Branch::HandleBranchCompleted)
275     Вызывает SelectedBranchFlow->OnExecutedWithoutAnyNodesDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_Branch::HandleBranchCompleted)
276     Вызывает SelectedBranchFlow->OnCancelledDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_Branch::HandleBranchCancelled)
278     Вызывает ensureAlwaysMsgf(!BranchDefinitions->IsAnyBranchRunning(), TEXT("Did you call ExecuteFlow() on a Branch? Do not do this! You only need to call ExecuteFlow once per FControlFlowStatics::Create!"))
280     Вызывает SelectedBranchFlow->ExecuteFlow()
282   Иначе
284     Вызывает HandleBranchCompleted()
287 Иначе
289   Вызывает HandleBranchCompleted()
```

<a id="sym-228602"></a>

## FControlFlowTask_Branch::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 293 · function

```
void FControlFlowTask_Branch::Cancel()
```

AST · строки 293–303

```
295 Если (SelectedBranchFlow.IsValid() && ensureAlways(SelectedBranchFlow->IsRunning()))
297   Вызывает SelectedBranchFlow->CancelFlow()
299 Иначе
301   Вызывает HandleBranchCancelled()
```

<a id="sym-228603"></a>

## FControlFlowTask_Branch::HandleBranchCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 305 · function

```
void FControlFlowTask_Branch::HandleBranchCompleted()
```

AST · строки 305–315

```
307 Вызывает SelectedBranchFlow.Reset()
309 Если (BranchDelegate.IsBound())
311   Вызывает BranchDelegate.Unbind()
314 Вызывает OnComplete().ExecuteIfBound()
```

<a id="sym-228604"></a>

## FControlFlowTask_Branch::HandleBranchCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 317 · function

```
void FControlFlowTask_Branch::HandleBranchCancelled()
```

AST · строки 317–327

```
319 Вызывает SelectedBranchFlow.Reset()
321 Если (BranchDelegate.IsBound())
323   Вызывает BranchDelegate.Unbind()
326 Вызывает OnCancelled().ExecuteIfBound()
```

<a id="sym-228605"></a>

## FControlFlowTask_ConcurrentFlows::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 333 · function

```
void FControlFlowTask_ConcurrentFlows::Execute()
```

AST · строки 333–350

```
335 Если (ensureAlways(ConcurrentFlowDelegate.IsBound() && !ConcurrentFlows.IsValid()))
337   Записывает в ConcurrentFlows значение MakeShared<FConcurrentControlFlows>()
338   Записывает в ConcurrentFlows->OwningTask значение AsWeak()
340   Вызывает ConcurrentFlows->OnConcurrencyCompleted.BindSP(SharedThis(this), &FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCompleted)
341   Вызывает ConcurrentFlows->OnConcurrencyCancelled.BindSP(SharedThis(this), &FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCancelled)
343   Вызывает ConcurrentFlowDelegate.Execute(ConcurrentFlows.ToSharedRef())
344   Вызывает ConcurrentFlows->Execute()
346 Иначе
348   Вызывает HandleConcurrentFlowsCompleted()
```

<a id="sym-228606"></a>

## FControlFlowTask_ConcurrentFlows::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 352 · function

```
void FControlFlowTask_ConcurrentFlows::Cancel()
```

AST · строки 352–362

```
354 Если (ConcurrentFlows.IsValid())
356   Вызывает ConcurrentFlows->CancelAll()
358 Иначе
360   Вызывает HandleConcurrentFlowsCancelled()
```

<a id="sym-228607"></a>

## FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 364 · function

```
void FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCompleted()
```

AST · строки 364–372

```
366 Если (ConcurrentFlowDelegate.IsBound())
368   Вызывает ConcurrentFlowDelegate.Unbind()
371 Вызывает OnComplete().ExecuteIfBound()
```

<a id="sym-228608"></a>

## FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask.cpp, строка 374 · function

```
void FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCancelled()
```

AST · строки 374–382

```
376 Если (ConcurrentFlowDelegate.IsBound())
378   Вызывает ConcurrentFlowDelegate.Unbind()
381 Вызывает OnCancelled().ExecuteIfBound()
```

<a id="sym-228609"></a>

## FControlFlowTask_ConditionalLoop::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask_Loop.cpp, строка 8 · function

```
void FControlFlowTask_ConditionalLoop::Execute()
```

AST · строки 8–52

```
10 Если (!bStopLoopingOnUnboundedDelegate && ensureAlways(ConditionalLoopDelegate.IsBound() && !ConditionalLoop.IsValid()))
12   Записывает в ConditionalLoop значение MakeShared<FConditionalLoop>()
14   Записывает в ConditionalLoop->FlowLoop->ParentFlow значение GetOwningFlowForTaskNode()
16   Вызывает ConditionalLoop->FlowLoop->OnCompleteDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_ConditionalLoop::HandleLoopCompleted)
17   Вызывает ConditionalLoop->FlowLoop->OnExecutedWithoutAnyNodesDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_ConditionalLoop::HandleLoopCompleted)
18   Вызывает ConditionalLoop->FlowLoop->OnCancelledDelegate_Internal.BindSP(SharedThis(this), &FControlFlowTask_ConditionalLoop::HandleLoopCancelled)
19   Вызывает ConditionalLoop->FlowLoop->OnNodeWasNotBoundedOnExecution_Internal.BindSP(SharedThis(this), &FControlFlowTask_ConditionalLoop::HandleOnNodeWasNotBoundedOnExecution)
21   Объявляет — const EConditionalLoopResult InitialConditionalValue = ConditionalLoopDelegate.Execute(ConditionalLoop.ToSharedRef());
23   Если (ConditionalLoop->FlowLoop->IsRunning())
25     Вызывает ensureAlwaysMsgf(false, TEXT("Did you call ExecuteFlow() on a Loop? Do not do this! You only need to call ExecuteFlow once per FControlFlowStatics::Create!"))
27   Иначе
29     Если (ensureAlwaysMsgf(ConditionalLoop->CheckConditionalFirst.IsSet(), TEXT("Unused Coonditional Loop Handle. Will skip this step.")))
31       Записывает в bHandleUsed значение true
32       Если (ConditionalLoop->CheckConditionalFirst.GetValue())
34         Вызывает Helper_ConditionalCheck(InitialConditionalValue)
36       Иначе
38         Записывает в ConditionalLoop->FlowLoop->LastZeroSecondDelay значение GetOwningFlowForTaskNode().Pin()->LastZeroSecondDelay
39         Вызывает ConditionalLoop->FlowLoop->ExecuteFlow()
42     Иначе
44       Вызывает OnComplete().ExecuteIfBound()
48 Иначе
50   Вызывает OnComplete().ExecuteIfBound()
```

<a id="sym-228610"></a>

## FControlFlowTask_ConditionalLoop::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask_Loop.cpp, строка 54 · function

```
void FControlFlowTask_ConditionalLoop::Cancel()
```

AST · строки 54–64

```
56 Если (ConditionalLoop.IsValid() && ConditionalLoop->FlowLoop->IsRunning())
58   Вызывает ConditionalLoop->FlowLoop->CancelFlow()
60 Иначе
62   Вызывает HandleLoopCancelled()
```

<a id="sym-228611"></a>

## FControlFlowTask_ConditionalLoop::Helper_ConditionalCheck

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask_Loop.cpp, строка 65 · function

```
void FControlFlowTask_ConditionalLoop::Helper_ConditionalCheck(const EConditionalLoopResult InCondition) const
```

AST · строки 65–81

```
67 Если (InCondition == EConditionalLoopResult::RunLoop)
69   Записывает в ConditionalLoop->FlowLoop->LastZeroSecondDelay значение GetOwningFlowForTaskNode().Pin()->LastZeroSecondDelay
70   Вызывает ConditionalLoop->FlowLoop->ExecuteFlow()
72 Иначе
72   Если (InCondition == EConditionalLoopResult::LoopFinished)
74     Вызывает OnComplete().ExecuteIfBound()
76   Иначе
78     Вызывает ensureAlwaysMsgf(false, TEXT("Unhandled Enum value"))
79     Вызывает OnComplete().ExecuteIfBound()
```

<a id="sym-228612"></a>

## FControlFlowTask_ConditionalLoop::HandleLoopCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask_Loop.cpp, строка 83 · function

```
void FControlFlowTask_ConditionalLoop::HandleLoopCompleted()
```

AST · строки 83–91

```
85 Вызывает ensureMsgf(bHandleUsed, TEXT("Did you call ExecuteFlow() on a Loop? Do not do this! This can cause a stack overflow!"))
87 Если (!bStopLoopingOnUnboundedDelegate && ensureAlways(ConditionalLoopDelegate.IsBound() && ConditionalLoop.IsValid()))
89   Вызывает Helper_ConditionalCheck(ConditionalLoopDelegate.Execute(ConditionalLoop.ToSharedRef()))
```

<a id="sym-228613"></a>

## FControlFlowTask_ConditionalLoop::HandleLoopCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask_Loop.cpp, строка 93 · function

```
void FControlFlowTask_ConditionalLoop::HandleLoopCancelled()
```

AST · строки 93–96

```
95 Вызывает OnCancelled().ExecuteIfBound()
```

<a id="sym-228614"></a>

## FControlFlowTask_ConditionalLoop::HandleOnNodeWasNotBoundedOnExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlowTask_Loop.cpp, строка 98 · function

```
void FControlFlowTask_ConditionalLoop::HandleOnNodeWasNotBoundedOnExecution()
```

AST · строки 98–102

```
100 Вызывает UE_LOGF(LogControlFlows, Warning, "[Conditional Loop: %ls] %ls", ANSI_TO_TCHAR(__FUNCTION__), *GetTaskName())
101 Записывает в bStopLoopingOnUnboundedDelegate значение true
```

<a id="sym-228615"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlows.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogControlFlows)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-228616"></a>

## FControlFlowsModule::StartupModule

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlows.cpp, строка 10 · function

```
void FControlFlowsModule::StartupModule()
```

AST · строки 10–13

```
11 Пустое тело функции.
```

<a id="sym-228617"></a>

## FControlFlowsModule::ShutdownModule

Plugins/Experimental/ControlFlows/Source/ControlFlows/Private/ControlFlows.cpp, строка 15 · function

```
void FControlFlowsModule::ShutdownModule()
```

AST · строки 15–19

```
16 Пустое тело функции.
```

<a id="sym-228618"></a>

## FControlFlow::FControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 127 · prototype

```
FControlFlow::FControlFlow(const FString & FlowDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228482)

<a id="sym-228619"></a>

## FControlFlow::ExecuteFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 131 · prototype

```
void FControlFlow::ExecuteFlow()
```

[Разбор связанной реализации](symbols-0229.md#sym-228490)

Комментарий исходника

```
This needs to be called, otherwise nothing will happen!! Call after you finish adding functions to the queue. Calling with an empty queue is safe.
```

<a id="sym-228620"></a>

## FControlFlow::Reset

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 132 · prototype

```
void FControlFlow::Reset()
```

[Разбор связанной реализации](symbols-0229.md#sym-228491)

<a id="sym-228621"></a>

## FControlFlow::IsRunning

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 133 · prototype

```
bool FControlFlow::IsRunning() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228492)

<a id="sym-228622"></a>

## FControlFlow::NumInQueue

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 134 · function

```
size_t FControlFlow::NumInQueue() const
```

Возвращает результат FlowQueue.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает FlowQueue.Num()
```

<a id="sym-228623"></a>

## FControlFlow::OnNodeComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 136 · function

```
FSimpleMulticastDelegate & FControlFlow::OnNodeComplete() const
```

Границы Ctags · строки 136–136

```
136 Возвращает OnStepCompletedDelegate
```

<a id="sym-228624"></a>

## FControlFlow::OnFlowComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 137 · function

```
FSimpleMulticastDelegate & FControlFlow::OnFlowComplete() const
```

Границы Ctags · строки 137–137

```
137 Возвращает OnFlowCompleteDelegate
```

<a id="sym-228625"></a>

## FControlFlow::OnFlowCancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 138 · function

```
FSimpleMulticastDelegate & FControlFlow::OnFlowCancel() const
```

Границы Ctags · строки 138–138

```
138 Возвращает OnFlowCancelledDelegate
```

<a id="sym-228626"></a>

## FControlFlow::CancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 141 · prototype

```
void FControlFlow::CancelFlow()
```

[Разбор связанной реализации](symbols-0229.md#sym-228493)

Комментарий исходника

```
Will cancel ALL flows, both child ControlFlows and ControlFlows who owns this Flow. You've been warned.
```

<a id="sym-228627"></a>

## FControlFlow::SetCancelledNodeAsComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 143 · prototype

```
FControlFlow & FControlFlow::SetCancelledNodeAsComplete(bool bCancelledNodeIsComplete)
```

[Разбор связанной реализации](symbols-0229.md#sym-228494)

<a id="sym-228628"></a>

## FControlFlow::GetCurrentStepDebugName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 145 · prototype

```
TOptional<FString> FControlFlow::GetCurrentStepDebugName() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228496)

<a id="sym-228629"></a>

## FControlFlow::GetTrackedActivity

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 147 · prototype

```
TSharedPtr<FTrackedActivity> FControlFlow::GetTrackedActivity() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228497)

<a id="sym-228630"></a>

## FControlFlow::QueueDelay

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 150 · prototype

```
FControlFlow & FControlFlow::QueueDelay(const float InSeconds,const FString & NodeName=FString ())
```

[Разбор связанной реализации](symbols-0229.md#sym-228498)

<a id="sym-228631"></a>

## FControlFlow::QueueSetCancelledNodeAsComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 151 · prototype

```
FControlFlow & FControlFlow::QueueSetCancelledNodeAsComplete(const bool bCancelledNodeIsComplete,const FString & NodeName=FString ())
```

[Разбор связанной реализации](symbols-0229.md#sym-228501)

<a id="sym-228632"></a>

## FControlFlow::QueueStep

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 154 · function

```
FControlFlow & FControlFlow::QueueStep(const FString & NodeName,ArgsT...Params)
```

Границы Ctags · строки 154–158

```
156 Вызывает QueueStep_Internal(FormatOrGetNewNodeDebugName(NodeName), Params...)
157 Возвращает *this
```

<a id="sym-228633"></a>

## FControlFlow::QueueStep

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 161 · function

```
FControlFlow & FControlFlow::QueueStep(const TCHAR * NodeName,ArgsT...Params)
```

Границы Ctags · строки 161–165

```
163 Вызывает QueueStep_Internal(FormatOrGetNewNodeDebugName(NodeName), Params...)
164 Возвращает *this
```

<a id="sym-228634"></a>

## FControlFlow::QueueStep

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 168 · function

```
FControlFlow & FControlFlow::QueueStep(const char * NodeName,ArgsT...Params)
```

Границы Ctags · строки 168–172

```
170 Вызывает QueueStep_Internal(FormatOrGetNewNodeDebugName(NodeName), Params...)
171 Возвращает *this
```

<a id="sym-228635"></a>

## FControlFlow::QueueStep

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 175 · function

```
FControlFlow & FControlFlow::QueueStep(ArgsT...Params)
```

Границы Ctags · строки 175–179

```
177 Вызывает QueueStep_Internal(FormatOrGetNewNodeDebugName(), Params...)
178 Возвращает *this
```

<a id="sym-228636"></a>

## FControlFlow::Loop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 183 · function

```
FControlFlow & FControlFlow::Loop(FunctionT InLoopLambda,ArgsT...Params)
```

Границы Ctags · строки 183–187

```
185 Вызывает QueueConditionalLoop(FormatOrGetNewNodeDebugName()).BindLambda(InLoopLambda, Params...)
186 Возвращает *this
```

<a id="sym-228637"></a>

## FControlFlow::SwitchFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 190 · function

```
FControlFlow & FControlFlow::SwitchFlow(ArgsT...Args)
```

Возвращает результат BranchFlow с аргументами Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 190–193

```
192 Возвращает BranchFlow(Args...)
```

<a id="sym-228638"></a>

## FControlFlow::BranchFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 196 · function

```
FControlFlow & FControlFlow::BranchFlow(FunctionT InBranchLambda,ArgsT...Params)
```

Границы Ctags · строки 196–200

```
198 Вызывает QueueControlFlowBranch(FormatOrGetNewNodeDebugName()).BindLambda(InBranchLambda, Params...)
199 Возвращает *this
```

<a id="sym-228639"></a>

## FControlFlow::SplitFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 203 · function

```
FControlFlow & FControlFlow::SplitFlow(ArgsT...Args)
```

Возвращает результат ForkFlow с аргументами Args.... Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 203–206

```
205 Возвращает ForkFlow(Args...)
```

<a id="sym-228640"></a>

## FControlFlow::ForkFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 209 · function

```
FControlFlow & FControlFlow::ForkFlow(FunctionT InForkLambda,ArgsT...Params)
```

Границы Ctags · строки 209–213

```
211 Вызывает QueueConcurrentFlows(FormatOrGetNewNodeDebugName()).BindLambda(InForkLambda, Params...)
212 Возвращает *this
```

<a id="sym-228641"></a>

## FControlFlow::TrackActivities

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 215 · prototype

```
FControlFlow & FControlFlow::TrackActivities(TSharedPtr<FTrackedActivity> InActivity=nullptr)
```

[Разбор связанной реализации](symbols-0229.md#sym-228503)

<a id="sym-228642"></a>

## FControlFlow::QueueFunction

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 218 · prototype

```
FSimpleDelegate & FControlFlow::QueueFunction(const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228504)

<a id="sym-228643"></a>

## FControlFlow::QueueWait

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 219 · prototype

```
FControlFlowWaitDelegate & FControlFlow::QueueWait(const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228505)

<a id="sym-228644"></a>

## FControlFlow::QueueControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 220 · prototype

```
FControlFlowPopulator & FControlFlow::QueueControlFlow(const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228506)

<a id="sym-228645"></a>

## FControlFlow::QueueControlFlowBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 221 · prototype

```
FControlFlowBranchDefiner & FControlFlow::QueueControlFlowBranch(const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228507)

<a id="sym-228646"></a>

## FControlFlow::QueueConcurrentFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 222 · prototype

```
FConcurrentFlowsDefiner & FControlFlow::QueueConcurrentFlows(const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228508)

<a id="sym-228647"></a>

## FControlFlow::QueueConditionalLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 223 · prototype

```
FControlFlowConditionalLoopDefiner & FControlFlow::QueueConditionalLoop(const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228509)

<a id="sym-228648"></a>

## FControlFlow::QueueStep_Internal

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 227 · function

```
void FControlFlow::QueueStep_Internal(const FString & InDebugName,TSharedRef<BindingObjectT> InBindingObject,PayloadParamsT...Params)
```

Передаёт управление QueueStep_Internal_TSharedFromThis с аргументами InDebugName, InBindingObject, Params.... Сам вызов записан как отдельная инструкция.

AST · строки 227–232

```
231 Вызывает QueueStep_Internal_TSharedFromThis(InDebugName, InBindingObject, Params...)
```

<a id="sym-228649"></a>

## FControlFlow::QueueStep_Internal

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 235 · function

```
void FControlFlow::QueueStep_Internal(const FString & InDebugName,BindingObjectT * InBindingObject,ArgsT...Params)
```

AST · строки 235–238

```
237 Вызывает QueueStep_Internal_DeduceBindingObject<BindingObjectT>(InDebugName, InBindingObject, Params...)
```

<a id="sym-228650"></a>

## FControlFlow::QueueStep_Internal_DeduceBindingObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 242 · function

```
void FControlFlow::QueueStep_Internal_DeduceBindingObject(const FString & InDebugName,typename TEnableIf<IsDerivedFromSharedFromThis<BindingObjectClassT> (),BindingObjectClassT * >::Type InBindingObject,ArgsT...Params)
```

AST · строки 242–248

```
244 Если (InBindingObject->DoesSharedInstanceExist())
246   Вызывает QueueStep_Internal_TSharedFromThis(InDebugName, StaticCastSharedRef<BindingObjectClassT>(InBindingObject->AsShared()), Params...)
```

<a id="sym-228651"></a>

## FControlFlow::QueueStep_Internal_DeduceBindingObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 251 · function

```
void FControlFlow::QueueStep_Internal_DeduceBindingObject(const FString & InDebugName,typename TEnableIf<TIsDerivedFrom<BindingObjectClassT,UObject>::IsDerived,BindingObjectClassT * >::Type InBindingObject,ArgsT...Params)
```

AST · строки 251–254

```
253 Вызывает QueueStep_Internal_UObject<BindingObjectClassT>(InDebugName, InBindingObject, Params...)
```

<a id="sym-228652"></a>

## FControlFlow::QueueStep_Internal_TSharedFromThis

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 259 · function

```
void FControlFlow::QueueStep_Internal_TSharedFromThis(const FString & InDebugName,TSharedRef<BindingObjectClassT> InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,EConditionalLoopResult (TSharedRef<FConditionalLoop>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 259–262

```
261 Вызывает QueueConditionalLoop(InDebugName).BindSP(InBindingObject, InFunction, Params...)
```

<a id="sym-228653"></a>

## FControlFlow::QueueStep_Internal_TSharedFromThis

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 265 · function

```
void FControlFlow::QueueStep_Internal_TSharedFromThis(const FString & InDebugName,TSharedRef<BindingObjectClassT> InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (TSharedRef<FConcurrentControlFlows>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 265–268

```
267 Вызывает QueueConcurrentFlows(InDebugName).BindSP(InBindingObject, InFunction, Params...)
```

<a id="sym-228654"></a>

## FControlFlow::QueueStep_Internal_TSharedFromThis

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 271 · function

```
void FControlFlow::QueueStep_Internal_TSharedFromThis(const FString & InDebugName,TSharedRef<BindingObjectClassT> InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,int32 (TSharedRef<FControlFlowBranch>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 271–274

```
273 Вызывает QueueControlFlowBranch(InDebugName).BindSP(InBindingObject, InFunction, Params...)
```

<a id="sym-228655"></a>

## FControlFlow::QueueStep_Internal_TSharedFromThis

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 277 · function

```
void FControlFlow::QueueStep_Internal_TSharedFromThis(const FString & InDebugName,TSharedRef<BindingObjectClassT> InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (FControlFlowNodeRef,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 277–280

```
279 Вызывает QueueWait(InDebugName).BindSP(InBindingObject, InFunction, Params...)
```

<a id="sym-228656"></a>

## FControlFlow::QueueStep_Internal_TSharedFromThis

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 283 · function

```
void FControlFlow::QueueStep_Internal_TSharedFromThis(const FString & InDebugName,TSharedRef<BindingObjectClassT> InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (TSharedRef<FControlFlow>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 283–286

```
285 Вызывает QueueControlFlow(InDebugName).BindSP(InBindingObject, InFunction, Params...)
```

<a id="sym-228657"></a>

## FControlFlow::QueueStep_Internal_TSharedFromThis

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 289 · function

```
void FControlFlow::QueueStep_Internal_TSharedFromThis(const FString & InDebugName,TSharedRef<BindingObjectClassT> InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 289–292

```
291 Вызывает QueueFunction(InDebugName).BindSP(InBindingObject, InFunction, Params...)
```

<a id="sym-228658"></a>

## FControlFlow::QueueStep_Internal_UObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 297 · function

```
void FControlFlow::QueueStep_Internal_UObject(const FString & InDebugName,BindingObjectClassT * InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,EConditionalLoopResult (TSharedRef<FConditionalLoop>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 297–300

```
299 Вызывает QueueConditionalLoop(InDebugName).BindUObject(InBindingObject, InFunction, Params...)
```

<a id="sym-228659"></a>

## FControlFlow::QueueStep_Internal_UObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 303 · function

```
void FControlFlow::QueueStep_Internal_UObject(const FString & InDebugName,BindingObjectClassT * InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (TSharedRef<FConcurrentControlFlows>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 303–306

```
305 Вызывает QueueConcurrentFlows(InDebugName).BindUObject(InBindingObject, InFunction, Params...)
```

<a id="sym-228660"></a>

## FControlFlow::QueueStep_Internal_UObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 309 · function

```
void FControlFlow::QueueStep_Internal_UObject(const FString & InDebugName,BindingObjectClassT * InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,int32 (TSharedRef<FControlFlowBranch>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 309–312

```
311 Вызывает QueueControlFlowBranch(InDebugName).BindUObject(InBindingObject, InFunction, Params...)
```

<a id="sym-228661"></a>

## FControlFlow::QueueStep_Internal_UObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 315 · function

```
void FControlFlow::QueueStep_Internal_UObject(const FString & InDebugName,BindingObjectClassT * InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (FControlFlowNodeRef,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 315–318

```
317 Вызывает QueueWait(InDebugName).BindUObject(InBindingObject, InFunction, Params...)
```

<a id="sym-228662"></a>

## FControlFlow::QueueStep_Internal_UObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 321 · function

```
void FControlFlow::QueueStep_Internal_UObject(const FString & InDebugName,BindingObjectClassT * InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (TSharedRef<FControlFlow>,PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 321–324

```
323 Вызывает QueueControlFlow(InDebugName).BindUObject(InBindingObject, InFunction, Params...)
```

<a id="sym-228663"></a>

## FControlFlow::QueueStep_Internal_UObject

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 327 · function

```
void FControlFlow::QueueStep_Internal_UObject(const FString & InDebugName,BindingObjectClassT * InBindingObject,typename TMemFunPtrType<false,BindingObjectClassT,void (PayloadParamsT...)>::Type InFunction,PayloadParamsT...Params)
```

AST · строки 327–330

```
329 Вызывает QueueFunction(InDebugName).BindUObject(InBindingObject, InFunction, Params...)
```

<a id="sym-228664"></a>

## FControlFlow::QueueBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 347 · prototype

```
TSharedRef<FControlFlowTask_BranchLegacy> FControlFlow::QueueBranch(FControlFlowBranchDecider_Legacy & BranchDecider,const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228510)

Комментарий исходника

```
Both of these implementations are deprecated
```

<a id="sym-228665"></a>

## FControlFlow::QueueLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 348 · prototype

```
FControlFlowPopulator & FControlFlow::QueueLoop(FControlFlowLoopComplete & LoopCompleteDelgate,const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228511)

<a id="sym-228666"></a>

## FControlFlow::SetProfilerEventStarted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 351 · function

```
void FControlFlow::SetProfilerEventStarted()
```

AST · строки 351–351

```
351 Вызывает ensureMsgf(!bProfilerEventStarted, TEXT("Started a new control flow profiler event before previous step completed."))
351 Записывает в bProfilerEventStarted значение true
```

<a id="sym-228667"></a>

## FControlFlow::HandleControlFlowNodeCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 353 · prototype

```
void FControlFlow::HandleControlFlowNodeCompleted(const TSharedRef<const FControlFlowNode> & NodeCompleted)
```

[Разбор связанной реализации](symbols-0229.md#sym-228486)

<a id="sym-228668"></a>

## FControlFlow::ExecuteNextNodeInQueue

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 365 · prototype

```
void FControlFlow::ExecuteNextNodeInQueue()
```

[Разбор связанной реализации](symbols-0229.md#sym-228483)

<a id="sym-228669"></a>

## FControlFlow::ExecuteNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 367 · prototype

```
void FControlFlow::ExecuteNode(TSharedRef<FControlFlowNode_SelfCompleting> SelfCompletingNode)
```

[Разбор связанной реализации](symbols-0229.md#sym-228484)

<a id="sym-228670"></a>

## FControlFlow::HandleTaskNodeExecuted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 369 · prototype

```
void FControlFlow::HandleTaskNodeExecuted(TSharedRef<FControlFlowNode_Task> TaskNode)
```

[Разбор связанной реализации](symbols-0229.md#sym-228512)

<a id="sym-228671"></a>

## FControlFlow::HandleTaskNodeCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 370 · prototype

```
void FControlFlow::HandleTaskNodeCancelled(TSharedRef<FControlFlowNode_Task> TaskNode)
```

[Разбор связанной реализации](symbols-0229.md#sym-228513)

<a id="sym-228672"></a>

## FControlFlow::HandleOnTaskComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 372 · prototype

```
void FControlFlow::HandleOnTaskComplete()
```

[Разбор связанной реализации](symbols-0229.md#sym-228514)

<a id="sym-228673"></a>

## FControlFlow::HandleOnTaskCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 373 · prototype

```
void FControlFlow::HandleOnTaskCancelled()
```

[Разбор связанной реализации](symbols-0229.md#sym-228515)

<a id="sym-228674"></a>

## FControlFlow::BroadcastCancellation

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 375 · prototype

```
void FControlFlow::BroadcastCancellation()
```

[Разбор связанной реализации](symbols-0229.md#sym-228485)

<a id="sym-228675"></a>

## FControlFlow::LogNodeExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 378 · prototype

```
void FControlFlow::LogNodeExecution(const FControlFlowNode & NodeExecuted)
```

[Разбор связанной реализации](symbols-0229.md#sym-228489)

<a id="sym-228676"></a>

## FControlFlow::GetFlowPath

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 380 · prototype

```
FString FControlFlow::GetFlowPath() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228487)

<a id="sym-228677"></a>

## FControlFlow::GetRepeatedFlowCount

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 382 · prototype

```
int32 FControlFlow::GetRepeatedFlowCount() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228488)

<a id="sym-228678"></a>

## FControlFlow::GetDebugName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 385 · function

```
const FString & FControlFlow::GetDebugName() const
```

Границы Ctags · строки 385–385

```
385 Возвращает DebugName
```

<a id="sym-228679"></a>

## FControlFlow::FormatOrGetNewNodeDebugName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlow.h, строка 388 · prototype

```
FString FControlFlow::FormatOrGetNewNodeDebugName(const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228495)

<a id="sym-228680"></a>

## FControlFlowBranch::AddOrGetBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowBranch.h, строка 12 · function

```
FControlFlow & FControlFlowBranch::AddOrGetBranch(const int32 & InKey,const FString & DebugBranchName=TEXT (""))
```

Границы Ctags · строки 12–26

```
14 Если (TSharedRef<FControlFlow>* ExistingBranch = Branches.Find(InKey))
16   Возвращает ExistingBranch->Get()
18 Иначе
20   Объявляет — const FString& DebugNameToUse = DebugBranchName.IsEmpty() ? FString::Format(TEXT("UnnamedBranch_{0}"), { (UnnamedControlFlowBranchCounter++) }) : DebugBranchName;
21   Объявляет — TSharedRef<FControlFlow> NewControlFlow = MakeShared<FControlFlow>(DebugNameToUse);
23   Вызывает Branches.Add(InKey, NewControlFlow)
24   Возвращает NewControlFlow.Get()
```

<a id="sym-228681"></a>

## FControlFlowBranch::Contains

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowBranch.h, строка 28 · function

```
bool FControlFlowBranch::Contains(const int32 & Key) const
```

Возвращает результат Branches.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Branches.Contains(Key)
```

<a id="sym-228682"></a>

## FControlFlowBranch::FindChecked

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowBranch.h, строка 29 · function

```
TSharedRef<FControlFlow> & FControlFlowBranch::FindChecked(const int32 & Key)
```

Возвращает результат Branches.FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает Branches.FindChecked(Key)
```

<a id="sym-228683"></a>

## FControlFlowBranch::IsAnyBranchRunning

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowBranch.h, строка 31 · function

```
bool FControlFlowBranch::IsAnyBranchRunning() const
```

AST · строки 31–42

```
33 Перебор — for (TPair<int32, TSharedRef<FControlFlow>> BranchPair : Branches)
35   Если (BranchPair.Value->IsRunning())
37     Возвращает true
41 Возвращает false
```

<a id="sym-228684"></a>

## FConcurrentControlFlows::AddOrGetProng

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 25 · prototype

```
FControlFlow & FConcurrentControlFlows::AddOrGetProng(int32 InIdentifier,const FString & DebugSubFlowName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228529)

<a id="sym-228685"></a>

## FConcurrentControlFlows::AddOrGetFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 26 · prototype

```
FControlFlow & FConcurrentControlFlows::AddOrGetFlow(int32 InIdentifier,const FString & DebugSubFlowName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228527)

<a id="sym-228686"></a>

## FConcurrentControlFlows::SetExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 28 · prototype

```
FConcurrentControlFlows & FConcurrentControlFlows::SetExecution(const EConcurrentExecution InBehavior)
```

[Разбор связанной реализации](symbols-0229.md#sym-228528)

<a id="sym-228687"></a>

## FConcurrentControlFlows::AreAllSubFlowsCompletedOrCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 36 · prototype

```
bool FConcurrentControlFlows::AreAllSubFlowsCompletedOrCancelled() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228530)

<a id="sym-228688"></a>

## FConcurrentControlFlows::HasAnySubFlowBeenExecuted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 37 · prototype

```
bool FConcurrentControlFlows::HasAnySubFlowBeenExecuted() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228531)

<a id="sym-228689"></a>

## FConcurrentControlFlows::HandleConcurrentFlowDone

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 39 · prototype

```
void FConcurrentControlFlows::HandleConcurrentFlowDone(int32 FlowIndex,const bool bCompleted)
```

[Разбор связанной реализации](symbols-0229.md#sym-228532)

<a id="sym-228690"></a>

## FConcurrentControlFlows::CheckToBroadcastComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 41 · prototype

```
void FConcurrentControlFlows::CheckToBroadcastComplete()
```

[Разбор связанной реализации](symbols-0229.md#sym-228533)

<a id="sym-228691"></a>

## FConcurrentControlFlows::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 43 · prototype

```
void FConcurrentControlFlows::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228534)

<a id="sym-228692"></a>

## FConcurrentControlFlows::CancelAll

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 44 · prototype

```
void FConcurrentControlFlows::CancelAll()
```

[Разбор связанной реализации](symbols-0229.md#sym-228537)

<a id="sym-228693"></a>

## FConcurrentControlFlows::OnAllCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 46 · prototype

```
void FConcurrentControlFlows::OnAllCompleted()
```

[Разбор связанной реализации](symbols-0229.md#sym-228538)

<a id="sym-228694"></a>

## FConcurrentControlFlows::OnAllCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 47 · prototype

```
void FConcurrentControlFlows::OnAllCancelled()
```

[Разбор связанной реализации](symbols-0229.md#sym-228539)

<a id="sym-228695"></a>

## FConcurrentControlFlows::GetConcurrencyBehavior

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 60 · prototype

```
FConcurrentControlFlowBehavior FConcurrentControlFlows::GetConcurrencyBehavior() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228540)

<a id="sym-228696"></a>

## FConcurrencySubFlowContainer::FConcurrencySubFlowContainer

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 65 · prototype

```
FConcurrencySubFlowContainer::FConcurrencySubFlowContainer(const FString & InDebugName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228516)

<a id="sym-228697"></a>

## FConcurrencySubFlowContainer::HasBeenExecuted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 70 · prototype

```
bool FConcurrencySubFlowContainer::HasBeenExecuted() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228517)

<a id="sym-228698"></a>

## FConcurrencySubFlowContainer::HasBeenCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 71 · prototype

```
bool FConcurrencySubFlowContainer::HasBeenCancelled() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228518)

<a id="sym-228699"></a>

## FConcurrencySubFlowContainer::IsCompleteOrCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 72 · prototype

```
bool FConcurrencySubFlowContainer::IsCompleteOrCancelled() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228519)

<a id="sym-228700"></a>

## FConcurrencySubFlowContainer::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 74 · prototype

```
void FConcurrencySubFlowContainer::Execute(TWeakPtr<FConcurrentControlFlows::FParallelFlowLock> InFlowLock)
```

[Разбор связанной реализации](symbols-0229.md#sym-228520)

<a id="sym-228701"></a>

## FConcurrencySubFlowContainer::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 75 · prototype

```
void FConcurrencySubFlowContainer::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228521)

<a id="sym-228702"></a>

## FConcurrencySubFlowContainer::OnComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 76 · prototype

```
FSimpleDelegate & FConcurrencySubFlowContainer::OnComplete()
```

[Разбор связанной реализации](symbols-0229.md#sym-228522)

<a id="sym-228703"></a>

## FConcurrencySubFlowContainer::OnExecutedWithoutAnyNodes

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 77 · prototype

```
FSimpleDelegate & FConcurrencySubFlowContainer::OnExecutedWithoutAnyNodes()
```

[Разбор связанной реализации](symbols-0229.md#sym-228523)

<a id="sym-228704"></a>

## FConcurrencySubFlowContainer::OnCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 78 · prototype

```
FSimpleDelegate & FConcurrencySubFlowContainer::OnCancelled()
```

[Разбор связанной реализации](symbols-0229.md#sym-228524)

<a id="sym-228705"></a>

## FConcurrencySubFlowContainer::GetDebugName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 79 · prototype

```
const FString & FConcurrencySubFlowContainer::GetDebugName()
```

[Разбор связанной реализации](symbols-0229.md#sym-228525)

<a id="sym-228706"></a>

## FConcurrencySubFlowContainer::GetControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 81 · prototype

```
TSharedRef<FControlFlow> FConcurrencySubFlowContainer::GetControlFlow() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228526)

<a id="sym-228707"></a>

## FConcurrentControlFlowBehavior::GetContinueCondition

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConcurrency.h, строка 115 · function

```
EContinueConditions FConcurrentControlFlowBehavior::GetContinueCondition() const
```

AST · строки 115–115

```
115 Возвращает EContinueConditions::Default
```

<a id="sym-228708"></a>

## FConditionalLoop::FConditionalLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConditionalLoop.h, строка 14 · prototype

```
FConditionalLoop::FConditionalLoop()
```

[Разбор связанной реализации](symbols-0229.md#sym-228541)

<a id="sym-228709"></a>

## FConditionalLoop::CheckConditionFirst

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConditionalLoop.h, строка 16 · prototype

```
FControlFlow & FConditionalLoop::CheckConditionFirst()
```

[Разбор связанной реализации](symbols-0229.md#sym-228544)

<a id="sym-228710"></a>

## FConditionalLoop::RunLoopFirst

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConditionalLoop.h, строка 17 · prototype

```
FControlFlow & FConditionalLoop::RunLoopFirst()
```

[Разбор связанной реализации](symbols-0229.md#sym-228545)

<a id="sym-228711"></a>

## FConditionalLoop::ExecuteAtLeastOnce

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConditionalLoop.h, строка 18 · prototype

```
FControlFlow & FConditionalLoop::ExecuteAtLeastOnce()
```

[Разбор связанной реализации](symbols-0229.md#sym-228543)

<a id="sym-228712"></a>

## FConditionalLoop::SetCheckConditionFirst

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowConditionalLoop.h, строка 19 · prototype

```
FControlFlow & FConditionalLoop::SetCheckConditionFirst(bool bInValue)
```

[Разбор связанной реализации](symbols-0229.md#sym-228542)

<a id="sym-228713"></a>

## UE::Private::OwningObjectIsValid

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 15 · prototype

```
bool UE::Private::OwningObjectIsValid(TSharedRef<const FControlFlowContainerBase> InFlowContainer)
```

[Разбор связанной реализации](symbols-0229.md#sym-228725)

<a id="sym-228714"></a>

## FControlFlowContainerBase::FControlFlowContainerBase

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 25 · prototype

```
FControlFlowContainerBase::FControlFlowContainerBase()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-228715"></a>

## FControlFlowContainerBase::~FControlFlowContainerBase

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 26 · prototype

```
FControlFlowContainerBase::~FControlFlowContainerBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-228716"></a>

## FControlFlowContainerBase::FControlFlowContainerBase

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 28 · function

```
FControlFlowContainerBase::FControlFlowContainerBase(TSharedRef<FControlFlow> InFlow,const FString & FlowId)
```

AST · строки 28–32

```
29 Инициализирует — : ControlFlow(InFlow), FlowName(FlowId)
31 Вызывает checkf(FlowName.Len() > 0, TEXT("All Flows need a non-empty ID!"))
```

<a id="sym-228717"></a>

## FControlFlowContainerBase::OwningObjectEqualTo

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 35 · prototype

```
bool FControlFlowContainerBase::OwningObjectEqualTo(const void * InObject) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-228718"></a>

## FControlFlowContainerBase::GetFlowName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 37 · function

```
const FString & FControlFlowContainerBase::GetFlowName() const
```

Границы Ctags · строки 37–37

```
37 Возвращает FlowName
```

<a id="sym-228719"></a>

## FControlFlowContainerBase::GetControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 39 · function

```
TSharedRef<FControlFlow> FControlFlowContainerBase::GetControlFlow() const
```

AST · строки 39–39

```
39 Возвращает ControlFlow
```

<a id="sym-228720"></a>

## FControlFlowContainerBase::OwningObjectIsValid

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 42 · prototype

```
bool FControlFlowContainerBase::OwningObjectIsValid() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-228721"></a>

## TControlFlowContainer::TControlFlowContainer

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 55 · prototype

```
TControlFlowContainer::TControlFlowContainer()
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-228722"></a>

## TControlFlowContainer::TControlFlowContainer

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 56 · function

```
TControlFlowContainer::TControlFlowContainer(T * InOwner,TSharedRef<FControlFlow> InFlow,const FString & FlowId)
```

AST · строки 56–59

```
57 Инициализирует — : FControlFlowContainerBase(InFlow, FlowId) , OwningObject(InOwner)
59 Пустое тело функции.
```

<a id="sym-228723"></a>

## TControlFlowContainer::OwningObjectEqualTo

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 62 · function

```
bool TControlFlowContainer::OwningObjectEqualTo(const void * InObject) const
```

AST · строки 62–65

```
64 Возвращает InObject != nullptr && OwningObject.IsValid() && OwningObject.Pin().Get() == InObject
```

<a id="sym-228724"></a>

## TControlFlowContainer::OwningObjectIsValid

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 67 · function

```
bool TControlFlowContainer::OwningObjectIsValid() const
```

Возвращает результат OwningObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает OwningObject.IsValid()
```

<a id="sym-228725"></a>

## UE::Private::OwningObjectIsValid

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowContainer.h, строка 78 · function

```
bool UE::Private::OwningObjectIsValid(TSharedRef<const FControlFlowContainerBase> InFlowContainer)
```

Возвращает результат InFlowContainer->OwningObjectIsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает InFlowContainer->OwningObjectIsValid()
```

<a id="sym-228726"></a>

## FControlFlowStatics::Create

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 16 · function

```
FControlFlow & FControlFlowStatics::Create(OwningObjectT * OwningObject,const FString & FlowId)
```

Границы Ctags · строки 16–27

```
18 Вызывает ensureMsgf(FlowId.Len() > 0, TEXT("All Flows need a non-empty ID!"))
20 Объявляет — FControlFlow* AlreadyExistedFlow = Find(OwningObject, FlowId);
21 Если (!ensureMsgf(!AlreadyExistedFlow, TEXT("Flow already exists! All flows should have a unique ID. If there are multiple instances of the owning object, that might cause this! You can call MakeShared<FControlFlow> instead of using FControlFlowStatics!")))
23   Вызывает AlreadyExistedFlow->Reset()
26 Возвращает AlreadyExistedFlow ? *AlreadyExistedFlow : Create_Internal(OwningObject, FlowId, false)
```

<a id="sym-228727"></a>

## FControlFlowStatics::StopFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 31 · function

```
void FControlFlowStatics::StopFlow(OwningObjectT * OwningObject,const FString & FlowId)
```

AST · строки 31–40

```
33 Объявляет — FControlFlow* FlowToStop = Find(OwningObject, FlowId);
34 Если (ensureMsgf(FlowToStop && FlowToStop->IsRunning(), TEXT("Called to stop flow when it doesn't exist or not running!")))
36   Вызывает FlowToStop->CancelFlow()
38   Вызывает CheckForInvalidFlows()
```

<a id="sym-228728"></a>

## FControlFlowStatics::Find

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 44 · function

```
FControlFlow * FControlFlowStatics::Find(OwningObjectT * OwningObject,const FString & FlowId)
```

AST · строки 44–52

```
46 Объявляет — TSharedPtr<FControlFlow> FoundFlow = Find_Internal(OwningObject, FlowId, GetNewlyCreatedFlows());
47 Если (!FoundFlow.IsValid())
47   Записывает в FoundFlow значение Find_Internal(OwningObject, FlowId, GetExecutingFlows())
48 Если (!FoundFlow.IsValid())
48   Записывает в FoundFlow значение Find_Internal(OwningObject, FlowId, GetFinishedFlows())
49 Если (!FoundFlow.IsValid())
49   Записывает в FoundFlow значение Find_Internal(OwningObject, FlowId, GetPersistentFlows())
51 Возвращает FoundFlow.Get()
```

<a id="sym-228729"></a>

## FControlFlowStatics::FindOrCreate

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 56 · function

```
FControlFlow & FControlFlowStatics::FindOrCreate(OwningObjectT * OwningObject,const FString & FlowId,bool bResetIfFound=false)
```

Границы Ctags · строки 56–65

```
58 Объявляет — FControlFlow* AlreadyExistedFlow = Find(OwningObject, FlowId);
59 Если (AlreadyExistedFlow && bResetIfFound)
61   Вызывает AlreadyExistedFlow->Reset()
64 Возвращает AlreadyExistedFlow ? *AlreadyExistedFlow : Create_Internal(OwningObject, FlowId, true)
```

<a id="sym-228730"></a>

## FControlFlowStatics::IsRunning

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 69 · function

```
bool FControlFlowStatics::IsRunning(OwningObjectT * OwningObject,const FString & FlowId)
```

AST · строки 69–73

```
71 Объявляет — FControlFlow* FoundFlow = Find(OwningObject, FlowId);
72 Возвращает FoundFlow && FoundFlow->IsRunning()
```

<a id="sym-228731"></a>

## FControlFlowStatics::GetNewlyCreatedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 77 · prototype

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetNewlyCreatedFlows()
```

[Разбор связанной реализации](symbols-0229.md#sym-228546)

Комментарий исходника

```
These flows will be checked the next frame to make sure they are executed. If they are not, it will execute the flow and remove from this array.
```

<a id="sym-228732"></a>

## FControlFlowStatics::GetPersistentFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 80 · prototype

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetPersistentFlows()
```

[Разбор связанной реализации](symbols-0229.md#sym-228547)

Комментарий исходника

```
These flows will not be checked the next frame, and will be moved to executing when we find ourselves executing.
```

<a id="sym-228733"></a>

## FControlFlowStatics::GetExecutingFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 83 · prototype

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetExecutingFlows()
```

[Разбор связанной реализации](symbols-0229.md#sym-228548)

Комментарий исходника

```
Flows that are actively running.
```

<a id="sym-228734"></a>

## FControlFlowStatics::GetFinishedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 86 · prototype

```
TArray<TSharedRef<FControlFlowContainerBase>> & FControlFlowStatics::GetFinishedFlows()
```

[Разбор связанной реализации](symbols-0229.md#sym-228549)

Комментарий исходника

```
Final Array that flows are moved to before being deleted.
```

<a id="sym-228735"></a>

## FControlFlowStatics::Create_Internal

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 90 · function

```
FControlFlow & FControlFlowStatics::Create_Internal(OwningObjectT * OwningObject,const FString & FlowId,bool bIsPersistent)
```

Границы Ctags · строки 90–110

```
92 Вызывает checkf(OwningObject, TEXT("Invalid Object!"))
94 Объявляет — TSharedRef<TControlFlowContainer<OwningObjectT>> NewContainer = MakeShared<TControlFlowContainer<OwningObjectT>>(OwningObject, MakeShared<FControlFlow>(FlowId), FlowId);
96 Если (bIsPersistent)
98   Вызывает GetPersistentFlows().Add(NewContainer)
100 Иначе
102   Вызывает GetNewlyCreatedFlows().Add(NewContainer)
105 Вызывает NewContainer->GetControlFlow()->Reset()
107 Вызывает CheckNewlyCreatedFlows()
109 Возвращает NewContainer->GetControlFlow().Get()
```

<a id="sym-228736"></a>

## FControlFlowStatics::Find_Internal

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 114 · function

```
TSharedPtr<FControlFlow> FControlFlowStatics::Find_Internal(OwningObjectT * OwningObject,const FString & FlowId,TArray<TSharedRef<FControlFlowContainerBase>> & InArray)
```

AST · строки 114–135

```
116 Если (ensure(OwningObject))
118   Перебор — for (TSharedRef<FControlFlowContainerBase> ControlFlowContainer : InArray)
120     Если (UE::Private::OwningObjectIsValid(ControlFlowContainer))
122       Если (ControlFlowContainer->GetFlowName() == FlowId && ControlFlowContainer->OwningObjectEqualTo(OwningObject))
124         Возвращает ControlFlowContainer->GetControlFlow()
127     Иначе
129       Вызывает CheckForInvalidFlows()
134 Возвращает nullptr
```

<a id="sym-228737"></a>

## FControlFlowStatics::HandleControlFlowStartedNotification

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 140 · prototype

```
void FControlFlowStatics::HandleControlFlowStartedNotification(TSharedRef<const FControlFlow> InFlow)
```

[Разбор связанной реализации](symbols-0229.md#sym-228550)

<a id="sym-228738"></a>

## FControlFlowStatics::HandleControlFlowFinishedNotification

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 141 · function

```
void FControlFlowStatics::HandleControlFlowFinishedNotification()
```

Передаёт управление CheckForInvalidFlows без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–141

```
141 Вызывает CheckForInvalidFlows()
```

<a id="sym-228739"></a>

## FControlFlowStatics::CheckNewlyCreatedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 144 · prototype

```
void FControlFlowStatics::CheckNewlyCreatedFlows()
```

[Разбор связанной реализации](symbols-0229.md#sym-228551)

<a id="sym-228740"></a>

## FControlFlowStatics::CheckForInvalidFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 145 · prototype

```
void FControlFlowStatics::CheckForInvalidFlows()
```

[Разбор связанной реализации](symbols-0229.md#sym-228552)

<a id="sym-228741"></a>

## FControlFlowStatics::IterateThroughNewlyCreatedFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 148 · prototype

```
bool FControlFlowStatics::IterateThroughNewlyCreatedFlows(float DeltaTime)
```

[Разбор связанной реализации](symbols-0229.md#sym-228553)

<a id="sym-228742"></a>

## FControlFlowStatics::IterateForInvalidFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 149 · prototype

```
bool FControlFlowStatics::IterateForInvalidFlows(float DeltaTime)
```

[Разбор связанной реализации](symbols-0229.md#sym-228554)

<a id="sym-228743"></a>

## FControlFlowStatics::Get

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowManager.h, строка 152 · prototype

```
FControlFlowStatics & FControlFlowStatics::Get()
```

[Разбор связанной реализации](symbols-0229.md#sym-228555)

<a id="sym-228744"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FControlFlowWaitDelegate,FControlFlowNodeRef)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FControlFlowWaitDelegate,FControlFlowNodeRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-228745"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(EConditionalLoopResult,FControlFlowConditionalLoopDefiner,TSharedRef<FConditionalLoop>)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (EConditionalLoopResult,FControlFlowConditionalLoopDefiner,TSharedRef<FConditionalLoop>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-228746"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 36 · prototype

```
DECLARE_DELEGATE_OneParam(FConcurrentFlowsDefiner,TSharedRef<FConcurrentControlFlows>)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FConcurrentFlowsDefiner,TSharedRef<FConcurrentControlFlows>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-228747"></a>

## FControlFlowNode::FControlFlowNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 41 · prototype

```
FControlFlowNode::FControlFlowNode()
```

[Разбор связанной реализации](symbols-0229.md#sym-228556)

<a id="sym-228748"></a>

## FControlFlowNode::FControlFlowNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 42 · prototype

```
FControlFlowNode::FControlFlowNode(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228557)

<a id="sym-228749"></a>

## FControlFlowNode::~FControlFlowNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 44 · prototype

```
FControlFlowNode::~FControlFlowNode()
```

[Разбор связанной реализации](symbols-0229.md#sym-228558)

<a id="sym-228750"></a>

## FControlFlowNode::ContinueFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 46 · prototype

```
void FControlFlowNode::ContinueFlow()
```

[Разбор связанной реализации](symbols-0229.md#sym-228559)

<a id="sym-228751"></a>

## FControlFlowNode::CancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 47 · prototype

```
void FControlFlowNode::CancelFlow()
```

[Разбор связанной реализации](symbols-0229.md#sym-228560)

<a id="sym-228752"></a>

## FControlFlowNode::GetTrackedActivity

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 49 · prototype

```
TSharedPtr<FTrackedActivity> FControlFlowNode::GetTrackedActivity() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228561)

<a id="sym-228753"></a>

## FControlFlowNode::HasCancelBeenRequested

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 51 · function

```
bool FControlFlowNode::HasCancelBeenRequested() const
```

AST · строки 51–51

```
51 Возвращает bCancelled
```

<a id="sym-228754"></a>

## FControlFlowNode::GetNodeName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 53 · prototype

```
FString FControlFlowNode::GetNodeName() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228563)

<a id="sym-228755"></a>

## FControlFlowNode::SetProfilerEventStarted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 55 · prototype

```
void FControlFlowNode::SetProfilerEventStarted()
```

[Разбор связанной реализации](symbols-0229.md#sym-228564)

<a id="sym-228756"></a>

## FControlFlowNode::GetParent

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 57 · function

```
const TWeakPtr<FControlFlow> & FControlFlowNode::GetParent() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Parent
```

<a id="sym-228757"></a>

## FControlFlowNode::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 63 · function

```
void FControlFlowNode::Execute()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-228758"></a>

## FControlFlowNode::LogExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 65 · prototype

```
void FControlFlowNode::LogExecution()
```

[Разбор связанной реализации](symbols-0229.md#sym-228562)

<a id="sym-228759"></a>

## FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 76 · prototype

```
FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228568)

<a id="sym-228760"></a>

## FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 77 · prototype

```
FControlFlowNode_RequiresCallback::FControlFlowNode_RequiresCallback(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName,const FControlFlowWaitDelegate & InCallback)
```

[Разбор связанной реализации](symbols-0229.md#sym-228569)

<a id="sym-228761"></a>

## FControlFlowNode_RequiresCallback::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 80 · prototype

```
void FControlFlowNode_RequiresCallback::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228570)

<a id="sym-228762"></a>

## FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 91 · prototype

```
FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228565)

<a id="sym-228763"></a>

## FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 92 · prototype

```
FControlFlowNode_SelfCompleting::FControlFlowNode_SelfCompleting(TSharedRef<FControlFlow> ControlFlowParent,const FString & FlowNodeDebugName,const FSimpleDelegate & InCallback)
```

[Разбор связанной реализации](symbols-0229.md#sym-228566)

<a id="sym-228764"></a>

## FControlFlowNode_SelfCompleting::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 95 · prototype

```
void FControlFlowNode_SelfCompleting::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228567)

<a id="sym-228765"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 103 · prototype

```
DECLARE_DELEGATE_OneParam(FContolFlowTaskEvent,TSharedRef<FControlFlowNode_Task>)
```

Явное объявление · строки 103–103

```
Объявляет одноадресный делегат. Аргументы объявления — (FContolFlowTaskEvent,TSharedRef<FControlFlowNode_Task>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-228766"></a>

## FControlFlowNode_Task::FControlFlowNode_Task

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 108 · prototype

```
FControlFlowNode_Task::FControlFlowNode_Task(TSharedRef<FControlFlow> ControlFlowParent,TSharedRef<FControlFlowSubTaskBase> ControlFlowTask,const FString & FlowNodeDebugName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228571)

<a id="sym-228767"></a>

## FControlFlowNode_Task::CancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 111 · prototype

```
void FControlFlowNode_Task::CancelFlow()
```

[Разбор связанной реализации](symbols-0229.md#sym-228573)

<a id="sym-228768"></a>

## FControlFlowNode_Task::OnExecute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 116 · function

```
FContolFlowTaskEvent & FControlFlowNode_Task::OnExecute() const
```

Границы Ctags · строки 116–116

```
116 Возвращает OnExecuteDelegate
```

<a id="sym-228769"></a>

## FControlFlowNode_Task::OnCancelRequested

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 117 · function

```
FContolFlowTaskEvent & FControlFlowNode_Task::OnCancelRequested() const
```

Границы Ctags · строки 117–117

```
117 Возвращает OnCancelRequestedDelegate
```

<a id="sym-228770"></a>

## FControlFlowNode_Task::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 119 · prototype

```
void FControlFlowNode_Task::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228572)

<a id="sym-228771"></a>

## FControlFlowNode_Task::GetNodeName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 120 · prototype

```
FString FControlFlowNode_Task::GetNodeName() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228574)

<a id="sym-228772"></a>

## FControlFlowNode_Task::CompleteCancelFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 121 · prototype

```
void FControlFlowNode_Task::CompleteCancelFlow()
```

[Разбор связанной реализации](symbols-0229.md#sym-228575)

<a id="sym-228773"></a>

## FControlFlowNode_Task::GetFlowTask

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowNode.h, строка 123 · function

```
TSharedRef<FControlFlowSubTaskBase> FControlFlowNode_Task::GetFlowTask() const
```

AST · строки 123–123

```
123 Возвращает FlowTask
```

<a id="sym-228774"></a>

## FControlFlowSubTaskBase::FControlFlowSubTaskBase

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 11 · function

```
FControlFlowSubTaskBase::FControlFlowSubTaskBase()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-228775"></a>

## FControlFlowSubTaskBase::FControlFlowSubTaskBase

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 12 · prototype

```
FControlFlowSubTaskBase::FControlFlowSubTaskBase(const FString & TaskName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228576)

<a id="sym-228776"></a>

## FControlFlowSubTaskBase::~FControlFlowSubTaskBase

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 14 · prototype

```
FControlFlowSubTaskBase::~FControlFlowSubTaskBase()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-228777"></a>

## FControlFlowSubTaskBase::GetTaskName

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 16 · function

```
const FString & FControlFlowSubTaskBase::GetTaskName() const
```

Границы Ctags · строки 16–16

```
16 Возвращает DebugName
```

<a id="sym-228778"></a>

## FControlFlowSubTaskBase::SetOwningNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 17 · function

```
void FControlFlowSubTaskBase::SetOwningNode(TSharedRef<FControlFlowNode_Task> InNode)
```

Выполняет присваивание OwningNode из InNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–17

```
17 Записывает в OwningNode значение InNode
```

<a id="sym-228779"></a>

## FControlFlowSubTaskBase::GetOwningFlowForTaskNode

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 18 · prototype

```
TWeakPtr<FControlFlow> FControlFlowSubTaskBase::GetOwningFlowForTaskNode() const
```

[Разбор связанной реализации](symbols-0229.md#sym-228577)

<a id="sym-228780"></a>

## FControlFlowSubTaskBase::OnComplete

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 23 · function

```
FSimpleDelegate & FControlFlowSubTaskBase::OnComplete() const
```

Границы Ctags · строки 23–23

```
23 Возвращает TaskCompleteCallback
```

<a id="sym-228781"></a>

## FControlFlowSubTaskBase::OnCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 24 · function

```
FSimpleDelegate & FControlFlowSubTaskBase::OnCancelled() const
```

Границы Ctags · строки 24–24

```
24 Возвращает TaskCancelledCallback
```

<a id="sym-228782"></a>

## FControlFlowSubTaskBase::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 26 · prototype

```
void FControlFlowSubTaskBase::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228578)

<a id="sym-228783"></a>

## FControlFlowSubTaskBase::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 27 · prototype

```
void FControlFlowSubTaskBase::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228579)

<a id="sym-228784"></a>

## FControlFlowSimpleSubTask::FControlFlowSimpleSubTask

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 44 · prototype

```
FControlFlowSimpleSubTask::FControlFlowSimpleSubTask(const FString & TaskName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228591)

<a id="sym-228785"></a>

## FControlFlowSimpleSubTask::GetTaskPopulator

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 49 · function

```
FControlFlowPopulator & FControlFlowSimpleSubTask::GetTaskPopulator() const
```

Границы Ctags · строки 49–49

```
49 Возвращает TaskPopulator
```

<a id="sym-228786"></a>

## FControlFlowSimpleSubTask::GetTaskFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 51 · function

```
TSharedPtr<FControlFlow> FControlFlowSimpleSubTask::GetTaskFlow() const
```

AST · строки 51–51

```
51 Возвращает TaskFlow
```

<a id="sym-228787"></a>

## FControlFlowSimpleSubTask::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 53 · prototype

```
void FControlFlowSimpleSubTask::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228592)

<a id="sym-228788"></a>

## FControlFlowSimpleSubTask::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 54 · prototype

```
void FControlFlowSimpleSubTask::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228593)

<a id="sym-228789"></a>

## FControlFlowSimpleSubTask::CompletedSubTask

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 57 · prototype

```
void FControlFlowSimpleSubTask::CompletedSubTask()
```

[Разбор связанной реализации](symbols-0229.md#sym-228594)

<a id="sym-228790"></a>

## FControlFlowSimpleSubTask::CancelledSubTask

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 58 · prototype

```
void FControlFlowSimpleSubTask::CancelledSubTask()
```

[Разбор связанной реализации](symbols-0229.md#sym-228595)

<a id="sym-228791"></a>

## FControlFlowTask_LoopDeprecated::FControlFlowTask_LoopDeprecated

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 71 · prototype

```
FControlFlowTask_LoopDeprecated::FControlFlowTask_LoopDeprecated(FControlFlowLoopComplete & TaskCompleteDelegate,const FString & TaskName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228596)

<a id="sym-228792"></a>

## FControlFlowTask_LoopDeprecated::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 75 · prototype

```
void FControlFlowTask_LoopDeprecated::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228597)

<a id="sym-228793"></a>

## FControlFlowTask_LoopDeprecated::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 76 · prototype

```
void FControlFlowTask_LoopDeprecated::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228598)

<a id="sym-228794"></a>

## FControlFlowTask_LoopDeprecated::CompletedLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 79 · prototype

```
void FControlFlowTask_LoopDeprecated::CompletedLoop()
```

[Разбор связанной реализации](symbols-0229.md#sym-228599)

<a id="sym-228795"></a>

## FControlFlowTask_LoopDeprecated::CancelledLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 80 · prototype

```
void FControlFlowTask_LoopDeprecated::CancelledLoop()
```

[Разбор связанной реализации](symbols-0229.md#sym-228600)

<a id="sym-228796"></a>

## FControlFlowTask_BranchLegacy::FControlFlowTask_BranchLegacy

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 90 · prototype

```
FControlFlowTask_BranchLegacy::FControlFlowTask_BranchLegacy(FControlFlowBranchDecider_Legacy & BranchDecider,const FString & TaskName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228580)

<a id="sym-228797"></a>

## FControlFlowTask_BranchLegacy::QueueFunction

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 93 · prototype

```
FSimpleDelegate & FControlFlowTask_BranchLegacy::QueueFunction(int32 BranchIndex,const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228581)

Комментарий исходника

```
Returns a delegate for easier syntax to bind a function for the flow to execute and then move on
```

<a id="sym-228798"></a>

## FControlFlowTask_BranchLegacy::QueueWait

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 96 · prototype

```
FControlFlowWaitDelegate & FControlFlowTask_BranchLegacy::QueueWait(int32 BranchIndex,const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228582)

Комментарий исходника

```
The flow will execute this function where the bound function takes in a ControlFlowNode. The Flow will pause until ControlFlowNode->CompleteExecution() is called.
```

<a id="sym-228799"></a>

## FControlFlowTask_BranchLegacy::QueueControlFlow

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 99 · prototype

```
FControlFlowPopulator & FControlFlowTask_BranchLegacy::QueueControlFlow(int32 BranchIndex,const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228583)

Комментарий исходника

```
Allows you to break up your flow into Smaller Tasks to help organize your flow. The flow will execute the FControlFlowPopulator only once
```

<a id="sym-228800"></a>

## FControlFlowTask_BranchLegacy::QueueBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 102 · prototype

```
TSharedRef<FControlFlowTask_BranchLegacy> FControlFlowTask_BranchLegacy::QueueBranch(int32 BranchIndex,FControlFlowBranchDecider_Legacy & BranchDecider,const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228584)

Комментарий исходника

```
Adds a branch to your flow. The flow will use FControlFlowBranchDecider to determine which flow branch to execute
```

<a id="sym-228801"></a>

## FControlFlowTask_BranchLegacy::QueueLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 105 · prototype

```
FControlFlowPopulator & FControlFlowTask_BranchLegacy::QueueLoop(int32 BranchIndex,FControlFlowLoopComplete & LoopCompleteDelgate,const FString & TaskName=TEXT (""),const FString & FlowNodeDebugName=TEXT (""))
```

[Разбор связанной реализации](symbols-0229.md#sym-228585)

Комментарий исходника

```
Adds a Loop to your flow. The flow will use FControlFlowLoopComplete - if this returns false, the flow will execute FControlFlowPopulator until true is returned
```

<a id="sym-228802"></a>

## FControlFlowTask_BranchLegacy::QueueStep

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 108 · function

```
void FControlFlowTask_BranchLegacy::QueueStep(int32 BranchIndex,VarTypes...Vars)
```

AST · строки 108–111

```
110 Вызывает GetOrAddBranch(BranchIndex)->QueueStep(Vars...)
```

<a id="sym-228803"></a>

## FControlFlowTask_BranchLegacy::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 116 · prototype

```
void FControlFlowTask_BranchLegacy::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228589)

<a id="sym-228804"></a>

## FControlFlowTask_BranchLegacy::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 117 · prototype

```
void FControlFlowTask_BranchLegacy::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228590)

<a id="sym-228805"></a>

## FControlFlowTask_BranchLegacy::HandleBranchCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 120 · prototype

```
void FControlFlowTask_BranchLegacy::HandleBranchCompleted()
```

[Разбор связанной реализации](symbols-0229.md#sym-228586)

<a id="sym-228806"></a>

## FControlFlowTask_BranchLegacy::HandleBranchCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 121 · prototype

```
void FControlFlowTask_BranchLegacy::HandleBranchCancelled()
```

[Разбор связанной реализации](symbols-0229.md#sym-228587)

<a id="sym-228807"></a>

## FControlFlowTask_BranchLegacy::GetOrAddBranch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 123 · prototype

```
TSharedRef<FControlFlow> FControlFlowTask_BranchLegacy::GetOrAddBranch(int32 BranchIndex)
```

[Разбор связанной реализации](symbols-0229.md#sym-228588)

<a id="sym-228808"></a>

## FControlFlowTask_Branch::FControlFlowTask_Branch

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 140 · function

```
FControlFlowTask_Branch::FControlFlowTask_Branch(const FString & TaskName)
```

AST · строки 140–142

```
141 Инициализирует — : FControlFlowSubTaskBase(TaskName)
142 Пустое тело функции.
```

<a id="sym-228809"></a>

## FControlFlowTask_Branch::GetDelegate

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 144 · function

```
FControlFlowBranchDefiner & FControlFlowTask_Branch::GetDelegate()
```

Границы Ctags · строки 144–144

```
144 Возвращает BranchDelegate
```

<a id="sym-228810"></a>

## FControlFlowTask_Branch::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 149 · prototype

```
void FControlFlowTask_Branch::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228601)

<a id="sym-228811"></a>

## FControlFlowTask_Branch::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 150 · prototype

```
void FControlFlowTask_Branch::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228602)

<a id="sym-228812"></a>

## FControlFlowTask_Branch::HandleBranchCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 154 · prototype

```
void FControlFlowTask_Branch::HandleBranchCompleted()
```

[Разбор связанной реализации](symbols-0229.md#sym-228603)

<a id="sym-228813"></a>

## FControlFlowTask_Branch::HandleBranchCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 155 · prototype

```
void FControlFlowTask_Branch::HandleBranchCancelled()
```

[Разбор связанной реализации](symbols-0229.md#sym-228604)

<a id="sym-228814"></a>

## FControlFlowTask_ConcurrentFlows::FControlFlowTask_ConcurrentFlows

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 169 · function

```
FControlFlowTask_ConcurrentFlows::FControlFlowTask_ConcurrentFlows(const FString & TaskName)
```

AST · строки 169–171

```
170 Инициализирует — : FControlFlowSubTaskBase(TaskName)
171 Пустое тело функции.
```

<a id="sym-228815"></a>

## FControlFlowTask_ConcurrentFlows::GetDelegate

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 173 · function

```
FConcurrentFlowsDefiner & FControlFlowTask_ConcurrentFlows::GetDelegate()
```

Границы Ctags · строки 173–173

```
173 Возвращает ConcurrentFlowDelegate
```

<a id="sym-228816"></a>

## FControlFlowTask_ConcurrentFlows::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 176 · prototype

```
void FControlFlowTask_ConcurrentFlows::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228605)

<a id="sym-228817"></a>

## FControlFlowTask_ConcurrentFlows::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 177 · prototype

```
void FControlFlowTask_ConcurrentFlows::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228606)

<a id="sym-228818"></a>

## FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 181 · prototype

```
void FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCompleted()
```

[Разбор связанной реализации](symbols-0229.md#sym-228607)

<a id="sym-228819"></a>

## FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask.h, строка 182 · prototype

```
void FControlFlowTask_ConcurrentFlows::HandleConcurrentFlowsCancelled()
```

[Разбор связанной реализации](symbols-0229.md#sym-228608)

<a id="sym-228820"></a>

## FControlFlowTask_ConditionalLoop::FControlFlowTask_ConditionalLoop

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 13 · function

```
FControlFlowTask_ConditionalLoop::FControlFlowTask_ConditionalLoop(const FString & TaskName)
```

AST · строки 13–15

```
14 Инициализирует — : FControlFlowSubTaskBase(TaskName)
15 Пустое тело функции.
```

<a id="sym-228821"></a>

## FControlFlowTask_ConditionalLoop::GetDelegate

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 17 · function

```
FControlFlowConditionalLoopDefiner & FControlFlowTask_ConditionalLoop::GetDelegate()
```

Границы Ctags · строки 17–17

```
17 Возвращает ConditionalLoopDelegate
```

<a id="sym-228822"></a>

## FControlFlowTask_ConditionalLoop::Execute

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 21 · prototype

```
void FControlFlowTask_ConditionalLoop::Execute()
```

[Разбор связанной реализации](symbols-0229.md#sym-228609)

<a id="sym-228823"></a>

## FControlFlowTask_ConditionalLoop::Cancel

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 22 · prototype

```
void FControlFlowTask_ConditionalLoop::Cancel()
```

[Разбор связанной реализации](symbols-0229.md#sym-228610)

<a id="sym-228824"></a>

## FControlFlowTask_ConditionalLoop::Helper_ConditionalCheck

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 25 · prototype

```
void FControlFlowTask_ConditionalLoop::Helper_ConditionalCheck(const EConditionalLoopResult InCondition) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228611)

<a id="sym-228825"></a>

## FControlFlowTask_ConditionalLoop::HandleLoopCompleted

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 27 · prototype

```
void FControlFlowTask_ConditionalLoop::HandleLoopCompleted()
```

[Разбор связанной реализации](symbols-0229.md#sym-228612)

<a id="sym-228826"></a>

## FControlFlowTask_ConditionalLoop::HandleLoopCancelled

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 28 · prototype

```
void FControlFlowTask_ConditionalLoop::HandleLoopCancelled()
```

[Разбор связанной реализации](symbols-0229.md#sym-228613)

<a id="sym-228827"></a>

## FControlFlowTask_ConditionalLoop::HandleOnNodeWasNotBoundedOnExecution

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlowTask_Loop.h, строка 29 · prototype

```
void FControlFlowTask_ConditionalLoop::HandleOnNodeWasNotBoundedOnExecution()
```

[Разбор связанной реализации](symbols-0229.md#sym-228614)

<a id="sym-228828"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlows.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogControlFlows,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-228829"></a>

## FControlFlowsModule::StartupModule

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlows.h, строка 15 · prototype

```
void FControlFlowsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0229.md#sym-228616)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-228830"></a>

## FControlFlowsModule::ShutdownModule

Plugins/Experimental/ControlFlows/Source/ControlFlows/Public/ControlFlows.h, строка 16 · prototype

```
void FControlFlowsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0229.md#sym-228617)

<a id="sym-228831"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/ControlRigDynamicsModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogControlRigDynamics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-228832"></a>

## FControlRigDynamicsModule::StartupModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/ControlRigDynamicsModule.cpp, строка 21 · function

```
void FControlRigDynamicsModule::StartupModule()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-228833"></a>

## FControlRigDynamicsModule::ShutdownModule

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/ControlRigDynamicsModule.cpp, строка 26 · function

```
void FControlRigDynamicsModule::ShutdownModule()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-228834"></a>

## FRigDynamicsColliderComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsColliderComponent.cpp, строка 8 · function

```
void FRigDynamicsColliderComponent::Save(FArchive & Ar)
```

AST · строки 8–14

```
10 Вызывает Ar.UsingCustomVersion(FRigDynamicsObjectVersion::GUID)
12 Вызывает FRigBaseComponent::Save(Ar)
13 Операция — Ar << Shapes
```

<a id="sym-228835"></a>

## FRigDynamicsColliderComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsColliderComponent.cpp, строка 17 · function

```
void FRigDynamicsColliderComponent::Load(FArchive & Ar)
```

AST · строки 17–31

```
19 Вызывает FRigBaseComponent::Load(Ar)
21 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::HelperStructs)
23   Операция — Ar << Shapes
25 Иначе
27   Операция — Ar << Shapes.Boxes
28   Операция — Ar << Shapes.Capsules
29   Операция — Ar << Shapes.Planes
```

<a id="sym-228836"></a>

## FRigUnit_SpawnDynamicsCollider_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsColliderExecution.cpp, строка 14 · function

```
FRigUnit_SpawnDynamicsCollider_Execute()
```

AST · строки 14–48

```
16 Если (!ExecuteContext.Hierarchy)
18   Завершает вызов без значения
20 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
22   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsCollider can only be used during Setup"))
23   Завершает вызов без значения
26 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
28   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
30   Записывает в DynamicsColliderComponentKey значение Controller->AddComponent( FRigDynamicsColliderComponent::StaticStruct(), ColliderComponentName, Owner)
32   Если (DynamicsColliderComponentKey.IsValid())
34     Если (FRigDynamicsColliderComponent* Component = GetCollider(*ExecuteContext.Hierarchy, DynamicsColliderComponentKey))
37       Записывает в Component->Shapes.Boxes значение Shapes.Boxes
38       Записывает в Component->Shapes.Capsules значение Shapes.Capsules
39       Записывает в Component->Shapes.Planes значение Shapes.Planes
42     Если (FRigDynamicsSolverComponent* Solver = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
44       Вызывает Solver->Colliders.Add(DynamicsColliderComponentKey)
```

<a id="sym-228837"></a>

## FRigUnit_GetDynamicsColliderExists_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsColliderExecution.cpp, строка 51 · function

```
FRigUnit_GetDynamicsColliderExists_Execute()
```

AST · строки 51–58

```
53 Если (!ExecuteContext.Hierarchy)
55   Завершает вызов без значения
57 Записывает в bExists значение GetCollider(*ExecuteContext.Hierarchy, DynamicsColliderComponentKey) != nullptr
```

<a id="sym-228838"></a>

## FRigUnit_HierarchySetDynamicsColliderShapes_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsColliderExecution.cpp, строка 61 · function

```
FRigUnit_HierarchySetDynamicsColliderShapes_Execute()
```

AST · строки 61–78

```
63 Если (!ExecuteContext.Hierarchy)
65   Завершает вызов без значения
67 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
69   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR( TEXT("SetDynamicsColliderShapes can only be used during Setup; " "use the per-shape Set nodes (by Name) at runtime."))
72   Завершает вызов без значения
74 Если (FRigDynamicsColliderComponent* Component = GetCollider(*ExecuteContext.Hierarchy, DynamicsColliderComponentKey))
76   Записывает в Component->Shapes значение Shapes
```

<a id="sym-228839"></a>

## FRigUnit_HierarchyGetDynamicsColliderShapes_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsColliderExecution.cpp, строка 81 · function

```
FRigUnit_HierarchyGetDynamicsColliderShapes_Execute()
```

AST · строки 81–92

```
83 Если (!ExecuteContext.Hierarchy)
85   Завершает вызов без значения
87 Если (const FRigDynamicsColliderComponent* Component = GetCollider(*ExecuteContext.Hierarchy, DynamicsColliderComponentKey))
90   Записывает в Shapes значение Component->Shapes
```

<a id="sym-228840"></a>

## FRigDynamicsConeLimitComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConeLimitComponent.cpp, строка 8 · function

```
void FRigDynamicsConeLimitComponent::Serialize(FArchive & Ar)
```

AST · строки 8–16

```
10 Операция — Ar << GrandparentComponentKey
11 Операция — Ar << ParentComponentKey
12 Операция — Ar << ChildComponentKey
13 Операция — Ar << Strength
14 Операция — Ar << DampingRatio
15 Операция — Ar << Angle
```

<a id="sym-228841"></a>

## FRigDynamicsConeLimitComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConeLimitComponent.cpp, строка 19 · function

```
void FRigDynamicsConeLimitComponent::Save(FArchive & Ar)
```

AST · строки 19–24

```
21 Вызывает Ar.UsingCustomVersion(FRigDynamicsObjectVersion::GUID)
22 Вызывает FRigBaseComponent::Save(Ar)
23 Вызывает Serialize(Ar)
```

<a id="sym-228842"></a>

## FRigDynamicsConeLimitComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConeLimitComponent.cpp, строка 27 · function

```
void FRigDynamicsConeLimitComponent::Load(FArchive & Ar)
```

AST · строки 27–31

```
29 Вызывает FRigBaseComponent::Load(Ar)
30 Вызывает Serialize(Ar)
```

<a id="sym-228843"></a>

## FRigUnit_SpawnDynamicsConeLimit_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConeLimitExecution.cpp, строка 42 · function

```
FRigUnit_SpawnDynamicsConeLimit_Execute()
```

AST · строки 42–79

```
44 Если (!ExecuteContext.Hierarchy)
46   Завершает вызов без значения
48 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
50   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsConeLimit can only be used during Setup"))
51   Завершает вызов без значения
54 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
56   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
58   Записывает в DynamicsConeLimitComponentKey значение Controller->AddComponent( FRigDynamicsConeLimitComponent::StaticStruct(), ConeLimitComponentName, Owner)
60   Если (DynamicsConeLimitComponentKey.IsValid())
62     Если (FRigDynamicsConeLimitComponent* Component = GetConeLimit(*ExecuteContext.Hierarchy, DynamicsConeLimitComponentKey))
65       Записывает в Component->GrandparentComponentKey значение GrandparentComponentKey
66       Записывает в Component->ParentComponentKey значение ParentComponentKey
67       Записывает в Component->ChildComponentKey значение ChildComponentKey
68       Записывает в Component->Strength значение Strength
69       Записывает в Component->DampingRatio значение DampingRatio
70       Записывает в Component->Angle значение Angle
73     Если (FRigDynamicsSolverComponent* Solver = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
75       Вызывает Solver->ConeLimits.Add(DynamicsConeLimitComponentKey)
```

<a id="sym-228844"></a>

## FRigUnit_GetDynamicsConeLimitExists_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConeLimitExecution.cpp, строка 82 · function

```
FRigUnit_GetDynamicsConeLimitExists_Execute()
```

AST · строки 82–89

```
84 Если (!ExecuteContext.Hierarchy)
86   Завершает вызов без значения
88 Записывает в bExists значение GetConeLimit(*ExecuteContext.Hierarchy, DynamicsConeLimitComponentKey) != nullptr
```

<a id="sym-228845"></a>

## FRigDynamicsConfinerComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerComponent.cpp, строка 8 · function

```
void FRigDynamicsConfinerComponent::Save(FArchive & Ar)
```

AST · строки 8–15

```
10 Вызывает Ar.UsingCustomVersion(FRigDynamicsObjectVersion::GUID)
12 Вызывает FRigBaseComponent::Save(Ar)
13 Операция — Ar << Shapes
14 Операция — Ar << Strength
```

<a id="sym-228846"></a>

## FRigDynamicsConfinerComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerComponent.cpp, строка 18 · function

```
void FRigDynamicsConfinerComponent::Load(FArchive & Ar)
```

AST · строки 18–24

```
20 Вызывает FRigBaseComponent::Load(Ar)
22 Операция — Ar << Shapes
23 Операция — Ar << Strength
```

<a id="sym-228847"></a>

## FRigUnit_SpawnDynamicsConfiner_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerExecution.cpp, строка 14 · function

```
FRigUnit_SpawnDynamicsConfiner_Execute()
```

AST · строки 14–65

```
16 Если (!ExecuteContext.Hierarchy)
18   Завершает вызов без значения
20 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
22   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsConfiner can only be used during Setup"))
23   Завершает вызов без значения
26 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
28   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
30   Записывает в DynamicsConfinerComponentKey значение Controller->AddComponent( FRigDynamicsConfinerComponent::StaticStruct(), ConfinerComponentName, Owner)
32   Если (DynamicsConfinerComponentKey.IsValid())
34     Если (FRigDynamicsConfinerComponent* Component = GetConfiner(*ExecuteContext.Hierarchy, DynamicsConfinerComponentKey))
37       Записывает в Component->Shapes.Boxes значение Shapes.Boxes
38       Записывает в Component->Shapes.Capsules значение Shapes.Capsules
39       Записывает в Component->Shapes.Planes значение Shapes.Planes
40       Записывает в Component->Strength значение Strength
43     Если (FRigDynamicsSolverComponent* Solver = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
45       Вызывает Solver->Confiners.Add(DynamicsConfinerComponentKey)
50     Перебор — for (const FRigComponentKey& ParticleKey : ConfinedParticles)
52       Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, ParticleKey))
55         Вызывает ParticleComponent->ParticleProperties.Confiners.AddUnique(DynamicsConfinerComponentKey)
57       Иначе
59         Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING( TEXT("SpawnDynamicsConfiner: Unable to find confined particle"))
```

<a id="sym-228848"></a>

## FRigUnit_GetDynamicsConfinerExists_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerExecution.cpp, строка 68 · function

```
FRigUnit_GetDynamicsConfinerExists_Execute()
```

AST · строки 68–75

```
70 Если (!ExecuteContext.Hierarchy)
72   Завершает вызов без значения
74 Записывает в bExists значение GetConfiner(*ExecuteContext.Hierarchy, DynamicsConfinerComponentKey) != nullptr
```

<a id="sym-228849"></a>

## FRigUnit_HierarchySetDynamicsConfinerShapes_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerExecution.cpp, строка 78 · function

```
FRigUnit_HierarchySetDynamicsConfinerShapes_Execute()
```

AST · строки 78–95

```
80 Если (!ExecuteContext.Hierarchy)
82   Завершает вызов без значения
84 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
86   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR( TEXT("SetDynamicsConfinerShapes can only be used during Setup; " "use the per-shape Set nodes (by Name) at runtime."))
89   Завершает вызов без значения
91 Если (FRigDynamicsConfinerComponent* Component = GetConfiner(*ExecuteContext.Hierarchy, DynamicsConfinerComponentKey))
93   Записывает в Component->Shapes значение Shapes
```

<a id="sym-228850"></a>

## FRigUnit_HierarchyGetDynamicsConfinerShapes_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerExecution.cpp, строка 98 · function

```
FRigUnit_HierarchyGetDynamicsConfinerShapes_Execute()
```

AST · строки 98–109

```
100 Если (!ExecuteContext.Hierarchy)
102   Завершает вызов без значения
104 Если (const FRigDynamicsConfinerComponent* Component = GetConfiner(*ExecuteContext.Hierarchy, DynamicsConfinerComponentKey))
107   Записывает в Shapes значение Component->Shapes
```

<a id="sym-228851"></a>

## IMPLEMENT_SET_DYNAMICS_CONFINER_SHAPE

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerExecution.cpp, строка 180 · function

```
IMPLEMENT_SET_DYNAMICS_CONFINER_SHAPE(Box,Boxes)
```

Границы Ctags · строки 180–215

```
207 Если (!ExecuteContext.Hierarchy)
209   Завершает вызов без значения
211 Если (FRigDynamicsConfinerComponent* Component = GetConfiner(*ExecuteContext.Hierarchy, DynamicsConfinerComponentKey))
213   Записывает в Component->Strength значение Strength
```

<a id="sym-228852"></a>

## FRigUnit_HierarchyGetDynamicsConfinerStrength_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConfinerExecution.cpp, строка 218 · function

```
FRigUnit_HierarchyGetDynamicsConfinerStrength_Execute()
```

AST · строки 218–228

```
220 Если (!ExecuteContext.Hierarchy)
221   Завершает вызов без значения
223 Если (const FRigDynamicsConfinerComponent* Component = GetConfiner(*ExecuteContext.Hierarchy, DynamicsConfinerComponentKey))
226   Записывает в Strength значение Component->Strength
```

<a id="sym-228853"></a>

## FRigDynamicsConstraintComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConstraintComponent.cpp, строка 8 · function

```
void FRigDynamicsConstraintComponent::Serialize(FArchive & Ar)
```

AST · строки 8–27

```
10 Операция — Ar << ParentComponentKey
11 Операция — Ar << ChildComponentKey
12 Операция — Ar << ConstraintType
13 Операция — Ar << Strength
14 Операция — Ar << DampingRatio
15 Операция — Ar << ExtraDamping
16 Операция — Ar << LengthMultiplier
17 Операция — Ar << ExtraLength
18 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::AccelerationModeAndDamping)
20   Операция — Ar << bAccelerationMode
22 Иначе
22   Если (Ar.IsLoading())
25     Записывает в bAccelerationMode значение true
```

<a id="sym-228854"></a>

## FRigDynamicsConstraintComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConstraintComponent.cpp, строка 30 · function

```
void FRigDynamicsConstraintComponent::Save(FArchive & Ar)
```

AST · строки 30–35

```
32 Вызывает Ar.UsingCustomVersion(FRigDynamicsObjectVersion::GUID)
33 Вызывает FRigBaseComponent::Save(Ar)
34 Вызывает Serialize(Ar)
```

<a id="sym-228855"></a>

## FRigDynamicsConstraintComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConstraintComponent.cpp, строка 38 · function

```
void FRigDynamicsConstraintComponent::Load(FArchive & Ar)
```

AST · строки 38–42

```
40 Вызывает FRigBaseComponent::Load(Ar)
41 Вызывает Serialize(Ar)
```

<a id="sym-228856"></a>

## FRigUnit_SpawnDynamicsConstraint_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConstraintExecution.cpp, строка 42 · function

```
FRigUnit_SpawnDynamicsConstraint_Execute()
```

AST · строки 42–82

```
44 Если (!ExecuteContext.Hierarchy)
46   Завершает вызов без значения
48 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
50   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsConstraint can only be used during Setup"))
51   Завершает вызов без значения
54 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
56   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
58   Записывает в DynamicsConstraintComponentKey значение Controller->AddComponent( FRigDynamicsConstraintComponent::StaticStruct(), ConstraintComponentName, Owner)
60   Если (DynamicsConstraintComponentKey.IsValid())
62     Если (FRigDynamicsConstraintComponent* Component = GetConstraint(*ExecuteContext.Hierarchy, DynamicsConstraintComponentKey))
65       Записывает в Component->ParentComponentKey значение ParentComponentKey
66       Записывает в Component->ChildComponentKey значение ChildComponentKey
67       Записывает в Component->ConstraintType значение ConstraintType
68       Записывает в Component->Strength значение Strength
69       Записывает в Component->DampingRatio значение DampingRatio
70       Записывает в Component->ExtraDamping значение ExtraDamping
71       Записывает в Component->bAccelerationMode значение bAccelerationMode
72       Записывает в Component->LengthMultiplier значение LengthMultiplier
73       Записывает в Component->ExtraLength значение ExtraLength
76     Если (FRigDynamicsSolverComponent* Solver = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
78       Вызывает Solver->Constraints.Add(DynamicsConstraintComponentKey)
```

<a id="sym-228857"></a>

## FRigUnit_GetDynamicsConstraintExists_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConstraintExecution.cpp, строка 85 · function

```
FRigUnit_GetDynamicsConstraintExists_Execute()
```

AST · строки 85–92

```
87 Если (!ExecuteContext.Hierarchy)
89   Завершает вызов без значения
91 Записывает в bExists значение GetConstraint(*ExecuteContext.Hierarchy, DynamicsConstraintComponentKey) != nullptr
```

<a id="sym-228858"></a>

## IMPLEMENT_GET_DYNAMICS_CONSTRAINT

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConstraintExecution.cpp, строка 96 · function

```
Strength IMPLEMENT_GET_DYNAMICS_CONSTRAINT(Strength)
```

Границы Ctags · строки 96–127

```
118 Если (!ExecuteContext.Hierarchy)
120   Завершает вызов без значения
122 Если (FRigDynamicsConstraintComponent* Component = GetConstraint(*ExecuteContext.Hierarchy, DynamicsConstraintComponentKey))
125   Записывает в Component->bAccelerationMode значение bAccelerationMode
```

<a id="sym-228859"></a>

## FRigUnit_HierarchyGetDynamicsConstraintAccelerationMode_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsConstraintExecution.cpp, строка 130 · function

```
FRigUnit_HierarchyGetDynamicsConstraintAccelerationMode_Execute()
```

AST · строки 130–141

```
132 Если (!ExecuteContext.Hierarchy)
134   Завершает вызов без значения
136 Если (const FRigDynamicsConstraintComponent* Component = GetConstraint(*ExecuteContext.Hierarchy, DynamicsConstraintComponentKey))
139   Записывает в bAccelerationMode значение Component->bAccelerationMode
```

<a id="sym-228860"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 8 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsParticleProperties & Data)
```

Границы Ctags · строки 8–67

```
10 Операция — Ar << Data.Radius
11 Операция — Ar << Data.Mass
12 Операция — Ar << Data.MovementType
13 Операция — Ar << Data.GravityMultiplier
14 Операция — Ar << Data.Strength
15 Операция — Ar << Data.DampingRatio
16 Операция — Ar << Data.ExtraDamping
17 Операция — Ar << Data.TargetVelocityInfluence
18 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::TargetModeFloat)
20   Операция — Ar << Data.TargetMode
22 Иначе
25   Объявляет — uint8 LegacyTargetMode = 1;
26   Операция — Ar << LegacyTargetMode
28 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::AngleLimit)
30   Операция — Ar << Data.AngleLimit
31   Операция — Ar << Data.AngleLimitStrength
33 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::NoCollisionColliders)
35   Операция — Ar << Data.NoCollisionColliders
37 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::CollisionParticles)
39   Операция — Ar << Data.CollisionParticles
41 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::CollideWithColliders)
43   Операция — Ar << Data.bCollideWithColliders
45 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::ParticleDrag)
48   Операция — Ar << Data.Damping
50 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::Confiners)
52   Операция — Ar << Data.Confiners
54 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::AccelerationModeAndDamping)
56   Операция — Ar << Data.bAccelerationMode
57   Операция — Ar << Data.bScaleDampingByInverseMass
59 Иначе
59   Если (Ar.IsLoading())
63     Записывает в Data.bAccelerationMode значение true
64     Записывает в Data.bScaleDampingByInverseMass значение true
66 Возвращает Ar
```

<a id="sym-228861"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 70 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsShapeBox & Data)
```

Границы Ctags · строки 70–76

```
72 Операция — Ar << Data.Name
73 Операция — Ar << Data.TM
74 Операция — Ar << Data.Extents
75 Возвращает Ar
```

<a id="sym-228862"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 79 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsShapeCapsule & Data)
```

Границы Ctags · строки 79–86

```
81 Операция — Ar << Data.Name
82 Операция — Ar << Data.TM
83 Операция — Ar << Data.Radius
84 Операция — Ar << Data.Length
85 Возвращает Ar
```

<a id="sym-228863"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 89 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsShapePlane & Data)
```

Границы Ctags · строки 89–107

```
91 Операция — Ar << Data.Name
92 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::PlaneDefinition)
94   Операция — Ar << Data.TM
96 Иначе
98   Объявляет — FVector Junk;
99   Операция — Ar << Junk
100   Операция — Ar << Junk
102 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::PlaneExtents)
104   Операция — Ar << Data.Extents
106 Возвращает Ar
```

<a id="sym-228864"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 110 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsShapeCollection & Data)
```

Границы Ctags · строки 110–116

```
112 Операция — Ar << Data.Boxes
113 Операция — Ar << Data.Capsules
114 Операция — Ar << Data.Planes
115 Возвращает Ar
```

<a id="sym-228865"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 119 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsSimulationDragSettings & Data)
```

Границы Ctags · строки 119–134

```
121 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::SimulationAdditionalDrag)
125   Операция — Ar << Data.AdditionalDamping
128 Операция — Ar << Data.LinearDragMultiplier
129 Операция — Ar << Data.AngularDragMultiplier
130 Операция — Ar << Data.ExternalLinearVelocity
131 Операция — Ar << Data.ExternalAngularVelocity
132 Операция — Ar << Data.ExternalTurbulenceVelocity
133 Возвращает Ar
```

<a id="sym-228866"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 137 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsInertialForceSettings & Data)
```

Границы Ctags · строки 137–150

```
139 Операция — Ar << Data.Amount
140 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::InertialForcePerTermAmounts)
142   Операция — Ar << Data.LinearEulerAmount
143   Операция — Ar << Data.AngularEulerAmount
144   Операция — Ar << Data.CentrifugalAmount
145   Операция — Ar << Data.CoriolisAmount
149 Возвращает Ar
```

<a id="sym-228867"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 153 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsSimulationSpaceMotion & Data)
```

Границы Ctags · строки 153–167

```
155 Операция — Ar << Data.VerticalMotionScale
156 Операция — Ar << Data.bClampLinearVelocity
157 Операция — Ar << Data.MaxLinearVelocity
158 Операция — Ar << Data.bClampAngularVelocity
159 Операция — Ar << Data.MaxAngularVelocity
160 Операция — Ar << Data.bClampLinearAcceleration
161 Операция — Ar << Data.MaxLinearAcceleration
162 Операция — Ar << Data.bClampAngularAcceleration
163 Операция — Ar << Data.MaxAngularAcceleration
164 Операция — Ar << Data.InertialForces
165 Операция — Ar << Data.Drag
166 Возвращает Ar
```

<a id="sym-228868"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 170 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsTeleportDetectionSettings & Data)
```

Границы Ctags · строки 170–181

```
172 Операция — Ar << Data.bFromPositionChange
173 Операция — Ar << Data.PositionChangeThreshold
174 Операция — Ar << Data.bFromOrientationChange
175 Операция — Ar << Data.OrientationChangeThreshold
176 Операция — Ar << Data.bFromLinearAcceleration
177 Операция — Ar << Data.LinearAccelerationThreshold
178 Операция — Ar << Data.bFromAngularAcceleration
179 Операция — Ar << Data.AngularAccelerationThreshold
180 Возвращает Ar
```

<a id="sym-228869"></a>

## DrainLegacySimulationSpaceSettings

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 187 · function

```
void DrainLegacySimulationSpaceSettings(FArchive & Ar)
```

AST · строки 187–222

```
189 Объявляет — float LegacySpaceMovementAmount = 0.0f;
190 Объявляет — float LegacyVelocityScaleZ = 0.0f;
191 Объявляет — bool LegacyBool = false;
192 Объявляет — float LegacyFloat = 0.0f;
194 Операция — Ar << LegacySpaceMovementAmount
195 Операция — Ar << LegacyVelocityScaleZ
196 Операция — Ar << LegacyBool
196 Операция — Ar << LegacyFloat
197 Операция — Ar << LegacyBool
197 Операция — Ar << LegacyFloat
198 Операция — Ar << LegacyBool
198 Операция — Ar << LegacyFloat
199 Операция — Ar << LegacyBool
199 Операция — Ar << LegacyFloat
200 Операция — Ar << LegacyFloat
201 Операция — Ar << LegacyFloat
202 Операция — Ar << LegacyFloat
203 Операция — Ar << LegacyFloat
204 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::TeleportFlags)
206   Операция — Ar << LegacyBool
207   Операция — Ar << LegacyBool
208   Операция — Ar << LegacyBool
209   Операция — Ar << LegacyBool
211 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) < FRigDynamicsObjectVersion::DragSettings)
214   Объявляет — FVector LegacyVector;
215   Операция — Ar << LegacyFloat
216   Операция — Ar << LegacyFloat
217   Операция — Ar << LegacyVector
218   Операция — Ar << LegacyVector
219   Операция — Ar << LegacyVector
220   Операция — Ar << LegacyVector
```

<a id="sym-228870"></a>

## ConvertLegacyDynamicsSimulationSpaceSettings

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 231 · function

```
void ConvertLegacyDynamicsSimulationSpaceSettings(const FRigDynamicsSimulationSpaceSettings & In,FRigDynamicsSimulationSpaceMotion & OutMotion,FRigDynamicsTeleportDetectionSettings & OutTeleport)
```

AST · строки 231–255

```
236 Записывает в OutMotion.VerticalMotionScale значение In.VelocityScaleZ
237 Записывает в OutMotion.bClampLinearVelocity значение In.bClampLinearVelocity
238 Записывает в OutMotion.MaxLinearVelocity значение In.MaxLinearVelocity
239 Записывает в OutMotion.bClampAngularVelocity значение In.bClampAngularVelocity
240 Записывает в OutMotion.MaxAngularVelocity значение In.MaxAngularVelocity
241 Записывает в OutMotion.bClampLinearAcceleration значение In.bClampLinearAcceleration
242 Записывает в OutMotion.MaxLinearAcceleration значение In.MaxLinearAcceleration
243 Записывает в OutMotion.bClampAngularAcceleration значение In.bClampAngularAcceleration
244 Записывает в OutMotion.MaxAngularAcceleration значение In.MaxAngularAcceleration
245 Записывает в OutMotion.InertialForces.Amount значение In.SpaceMovementAmount
247 Записывает в OutTeleport.bFromLinearAcceleration значение In.bTeleportFromLinearAcceleration
248 Записывает в OutTeleport.LinearAccelerationThreshold значение In.LinearAccelerationThresholdForTeleport
249 Записывает в OutTeleport.bFromAngularAcceleration значение In.bTeleportFromAngularAcceleration
250 Записывает в OutTeleport.AngularAccelerationThreshold значение In.AngularAccelerationThresholdForTeleport
251 Записывает в OutTeleport.bFromPositionChange значение In.bTeleportFromPositionChange
252 Записывает в OutTeleport.PositionChangeThreshold значение In.PositionChangeThresholdForTeleport
253 Записывает в OutTeleport.bFromOrientationChange значение In.bTeleportFromOrientationChange
254 Записывает в OutTeleport.OrientationChangeThreshold значение In.OrientationChangeThresholdForTeleport
```

<a id="sym-228871"></a>

## operator <<

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsData.cpp, строка 258 · function

```
FArchive & operator <<(FArchive & Ar,FRigDynamicsSolverSettings & Data)
```

Границы Ctags · строки 258–309

```
260 Операция — Ar << Data.Gravity
261 Операция — Ar << Data.MaxTimeStep
262 Операция — Ar << Data.MaxNumSteps
263 Операция — Ar << Data.NumIterations
264 Операция — Ar << Data.NumConstraintSubIterations
265 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::BonePositionAndOrientationSetting)
267   Операция — Ar << Data.bReadBoneOrientations
268   Операция — Ar << Data.bReadBonePositions
270 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::SimulationSpace)
272   Операция — Ar << Data.SimulationSpace
273   Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) < FRigDynamicsObjectVersion::RemoveSolverLevelColliders)
277     Объявляет — ERigDynamicsSimulationSpace LegacyCollisionSpace = ERigDynamicsSimulationSpace::Component;
278     Операция — Ar << LegacyCollisionSpace
280   Операция — Ar << Data.SpaceBone
281   Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) < FRigDynamicsObjectVersion::RemoveSolverLevelColliders)
283     Объявляет — FRigDynamicsShapeCollection LegacyColliders;
284     Операция — Ar << LegacyColliders
287 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::ResetDetection)
289   Операция — Ar << Data.PositionThresholdForReset
290   Операция — Ar << Data.KinematicSpeedThresholdForReset
292 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::ResetFlags)
294   Операция — Ar << Data.bResetFromPosition
295   Операция — Ar << Data.bResetFromKinematicSpeed
297 Иначе
297   Если (Ar.IsLoading())
300     Записывает в Data.bResetFromPosition значение Data.PositionThresholdForReset > 0.0f
301     Записывает в Data.bResetFromKinematicSpeed значение Data.KinematicSpeedThresholdForReset > 0.0f
303 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::EvaluationIntervalReset)
305   Операция — Ar << Data.bResetFromEvaluationInterval
306   Операция — Ar << Data.EvaluationIntervalThresholdForReset
308 Возвращает Ar
```

<a id="sym-228872"></a>

## ComputeBoneChainPositions

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 22 · function

```
TArray<float> ComputeBoneChainPositions(const URigHierarchy & Hierarchy,const TArray<FRigElementKey> & BoneKeys)
```

AST · строки 22–122

```
25 Объявляет — const int32 NumBones = BoneKeys.Num();
27 Объявляет — TArray<float> ChainPositions;
28 Вызывает ChainPositions.SetNumZeroed(NumBones)
29 Если (NumBones == 0)
31   Возвращает ChainPositions
35 Объявляет — TMap<FRigElementKey, int32> IndexInSet;
36 Вызывает IndexInSet.Reserve(NumBones)
37 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
39   Вызывает IndexInSet.Add(BoneKeys[Index], Index)
43 Объявляет — TArray<int32> ParentIndices;
44 Вызывает ParentIndices.Init(INDEX_NONE, NumBones)
45 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
47   Объявляет — const FRigBaseElement* Element = Hierarchy.Find(BoneKeys[Index]);
48   Объявляет — const FRigBaseElement* Ancestor = Element ? Hierarchy.GetFirstParent(Element) : nullptr;
49   Цикл с условием — while (Ancestor)
51     Если (const int32* Found = IndexInSet.Find(Ancestor->GetKey()))
53       Записывает в ParentIndices[Index] значение *Found
54       Выходит из ближайшего цикла или switch — break;
56     Записывает в Ancestor значение Hierarchy.GetFirstParent(Ancestor)
61 Объявляет — TArray<TArray<int32>> ChildrenIndices;
62 Вызывает ChildrenIndices.SetNum(NumBones)
63 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
65   Объявляет — const int32 Parent = ParentIndices[Index];
66   Если (Parent != INDEX_NONE)
68     Вызывает ChildrenIndices[Parent].Add(Index)
73 Объявляет — TArray<int32> TopoOrder;
74 Вызывает TopoOrder.Reserve(NumBones)
75 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
77   Если (ParentIndices[Index] == INDEX_NONE)
79     Вызывает TopoOrder.Add(Index)
82 Цикл — for (int32 Head = 0; Head < TopoOrder.Num(); ++Head)
84   Объявляет — const int32 Node = TopoOrder[Head];
85   Перебор — for (int32 Child : ChildrenIndices[Node])
87     Вызывает TopoOrder.Add(Child)
90 Вызывает check(TopoOrder.Num() == NumBones)
93 Объявляет — TArray<int32> Depth;
94 Вызывает Depth.SetNumZeroed(NumBones)
95 Перебор — for (int32 Index : TopoOrder)
97   Объявляет — const int32 Parent = ParentIndices[Index];
98   Записывает в Depth[Index] значение (Parent == INDEX_NONE) ? 0 : Depth[Parent] + 1
102 Объявляет — TArray<int32> MaxToLeaf;
103 Вызывает MaxToLeaf.SetNumZeroed(NumBones)
104 Цикл — for (int32 OrderPos = TopoOrder.Num() - 1; OrderPos >= 0; --OrderPos)
106   Объявляет — const int32 Index = TopoOrder[OrderPos];
107   Объявляет — const int32 Parent = ParentIndices[Index];
108   Если (Parent != INDEX_NONE)
110     Записывает в MaxToLeaf[Parent] значение FMath::Max(MaxToLeaf[Parent], MaxToLeaf[Index] + 1)
115 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
117   Объявляет — const int32 Total = Depth[Index] + MaxToLeaf[Index];
118   Записывает в ChainPositions[Index] значение (Total > 0) ? (float(Depth[Index]) / float(Total)) : 0.0f
121 Возвращает ChainPositions
```

<a id="sym-228873"></a>

## FRigUnit_SpawnDynamicsChains_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 125 · function

```
FRigUnit_SpawnDynamicsChains_Execute()
```

AST · строки 125–275

```
127 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
129   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsChains can only be used during Setup"))
130   Завершает вызов без значения
135 Вызывает ParticleComponentKeys.Reset()
136 Вызывает ColliderComponentKeys.Reset()
138 Если (!ExecuteContext.Hierarchy)
140   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsChains: No Hierarchy"))
141   Завершает вызов без значения
143 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
145 Объявляет — URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController();
146 Если (!Controller)
148   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsChains: No Controller"))
149   Завершает вызов без значения
152 Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket(Controller, ExecuteContext.GetInstructionIndex());
156 Объявляет — FRigDynamicsSolverComponent* SolverComponent = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey);
159 Объявляет — TArray<FRigElementKey> ParticleElementKeys;
161 Объявляет — TSet<FRigElementKey> ExcludeElementKeys;
162 Перебор — for (const FRigElementKey& ElementKey : ChainTerminatorBones)
164   Объявляет — TArray<FRigElementKey> Children = Hierarchy.GetChildren(ElementKey, true);
165   Вызывает ExcludeElementKeys.Append(Children)
169 Перебор — for (const FRigElementKey& ElementKey : RootBones)
171   Вызывает ParticleElementKeys.Add(ElementKey)
173   Объявляет — TArray<FRigElementKey> Children = Hierarchy.GetChildren(ElementKey, true);
175   Перебор — for (const FRigElementKey& Child : Children)
177     Если (!ExcludeElementKeys.Contains(Child))
179       Вызывает ParticleElementKeys.AddUnique(Child)
185 Если (!ElementIncludeMask.IsEmpty())
187   Вызывает ParticleElementKeys.RemoveAll( [&ElementIncludeMask](const FRigElementKey& Key) { return ElementIncludeMask.Find(Key) == INDEX_NONE; })
190 Вызывает ParticleElementKeys.RemoveAll( [&ElementExcludeMask](const FRigElementKey& Key) { return ElementExcludeMask.Find(Key) != INDEX_NONE; })
194 Перебор — for (const FRigElementKey& ElementKey : ExtraBones)
196   Вызывает ParticleElementKeys.AddUnique(ElementKey)
204 Объявляет — const TArray<float> ChainPositions = ComputeBoneChainPositions(Hierarchy, ParticleElementKeys);
206 Объявляет — const FRichCurve* RadiusCurve = ChainCurves.RadiusMultiplier.GetRichCurveConst();
207 Объявляет — const FRichCurve* MassCurve = ChainCurves.MassMultiplier.GetRichCurveConst();
208 Объявляет — const FRichCurve* GravityCurve = ChainCurves.GravityMultiplier.GetRichCurveConst();
209 Объявляет — const FRichCurve* StrengthCurve = ChainCurves.StrengthMultiplier.GetRichCurveConst();
210 Объявляет — const FRichCurve* DampingRatioCurve = ChainCurves.DampingRatioMultiplier.GetRichCurveConst();
211 Объявляет — const FRichCurve* ExtraDampingCurve = ChainCurves.ExtraDampingMultiplier.GetRichCurveConst();
212 Объявляет — const FRichCurve* DampingCurve = ChainCurves.DampingMultiplier.GetRichCurveConst();
213 Объявляет — const FRichCurve* TargetModeCurve = ChainCurves.TargetModeMultiplier.GetRichCurveConst();
214 Объявляет — const FRichCurve* AngleLimitCurve = ChainCurves.AngleLimitMultiplier.GetRichCurveConst();
215 Объявляет — const FRichCurve* AngleLimitStrengthCurve = ChainCurves.AngleLimitStrengthMultiplier.GetRichCurveConst();
217 Цикл — for (int32 ParticleIndex = 0; ParticleIndex < ParticleElementKeys.Num(); ++ParticleIndex)
219   Объявляет — const FRigElementKey& ElementKey = ParticleElementKeys[ParticleIndex];
220   Объявляет — FRigComponentKey DynamicsParticleComponentKey = Controller->AddComponent( FRigDynamicsParticleComponent::StaticStruct(), ParticleComponentName, ElementKey);
222   Если (DynamicsParticleComponentKey.IsValid())
224     Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
227       Записывает в Component->ParticleProperties значение ParticleProperties
229       Объявляет — const float ChainPos = ChainPositions[ParticleIndex];
230       Обновляет Component->ParticleProperties.Radius операцией *= с RadiusCurve->Eval(ChainPos, 1.0f)
231       Обновляет Component->ParticleProperties.Mass операцией *= с MassCurve->Eval(ChainPos, 1.0f)
232       Обновляет Component->ParticleProperties.GravityMultiplier операцией *= с GravityCurve->Eval(ChainPos, 1.0f)
233       Обновляет Component->ParticleProperties.Strength операцией *= с StrengthCurve->Eval(ChainPos, 1.0f)
234       Обновляет Component->ParticleProperties.DampingRatio операцией *= с DampingRatioCurve->Eval(ChainPos, 1.0f)
235       Обновляет Component->ParticleProperties.ExtraDamping операцией *= с ExtraDampingCurve->Eval(ChainPos, 1.0f)
236       Обновляет Component->ParticleProperties.Damping операцией *= с DampingCurve->Eval(ChainPos, 1.0f)
237       Обновляет Component->ParticleProperties.TargetMode операцией *= с TargetModeCurve->Eval(ChainPos, 1.0f)
238       Обновляет Component->ParticleProperties.AngleLimit операцией *= с FMath::Clamp( AngleLimitCurve->Eval(ChainPos, 1.0f), 0.0f, 180.0f)
240       Обновляет Component->ParticleProperties.AngleLimitStrength операцией *= с AngleLimitStrengthCurve->Eval(ChainPos, 1.0f)
243     Если (SolverComponent)
245       Вызывает SolverComponent->Particles.Add(DynamicsParticleComponentKey)
247     Вызывает ParticleComponentKeys.Add(DynamicsParticleComponentKey)
251 Перебор — for (const FRigDynamicsShapeCollectionWithKey& ShapeCollectionWithKey : Colliders)
253   Объявляет — const FRigElementKey& OwnerKey = ShapeCollectionWithKey.Owner;
254   Объявляет — const FRigDynamicsShapeCollection& ShapeCollection = ShapeCollectionWithKey.Shapes;
256   Объявляет — FRigComponentKey ColliderComponentKey = Controller->AddComponent( FRigDynamicsColliderComponent::StaticStruct(), ColliderComponentName, OwnerKey);
258   Если (ColliderComponentKey.IsValid())
260     Если (FRigDynamicsColliderComponent* Component = GetCollider(*ExecuteContext.Hierarchy, ColliderComponentKey))
262       Записывает в Component->Shapes.Boxes значение ShapeCollection.Boxes
263       Записывает в Component->Shapes.Capsules значение ShapeCollection.Capsules
264       Записывает в Component->Shapes.Planes значение ShapeCollection.Planes
267     Если (SolverComponent)
269       Вызывает SolverComponent->Colliders.Add(ColliderComponentKey)
272     Вызывает ColliderComponentKeys.Add(ColliderComponentKey)
```

<a id="sym-228874"></a>

## FRigUnit_SpawnDynamicsChains_Execute::__anonb6ff54230102

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 188 · function

```
FRigUnit_SpawnDynamicsChains_Execute::__anonb6ff54230102(const FRigElementKey& Key)
```

Лямбда AST · строки 188–188

```
188 Захват лямбды — [&ElementIncludeMask]
188 Возвращает ElementIncludeMask.Find(Key) == INDEX_NONE
```

<a id="sym-228875"></a>

## FRigUnit_SpawnDynamicsChains_Execute::__anonb6ff54230202

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 191 · function

```
FRigUnit_SpawnDynamicsChains_Execute::__anonb6ff54230202(const FRigElementKey& Key)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — [&ElementExcludeMask]
191 Возвращает ElementExcludeMask.Find(Key) != INDEX_NONE
```

<a id="sym-228876"></a>

## FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 278 · function

```
FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset_Execute()
```

AST · строки 278–376

```
280 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
282   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset can only be used during Setup"))
283   Завершает вызов без значения
288 Вызывает DynamicsColliderComponentKeys.Reset()
290 Если (!ExecuteContext.Hierarchy)
292   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset: No Hierarchy"))
293   Завершает вызов без значения
295 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
297 Если (!PhysicsAsset)
299   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset needs a valid physics asset"))
300   Завершает вызов без значения
303 Объявляет — URigHierarchyController* Controller = Hierarchy.GetController();
304 Если (!Controller)
306   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset: No Controller"))
307   Завершает вызов без значения
310 Объявляет — FRigDynamicsSolverComponent* Solver = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey);
312 Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket(Controller, ExecuteContext.GetInstructionIndex());
314 Перебор — for (TObjectPtr<USkeletalBodySetup> SkeletalBodySetup : PhysicsAsset->SkeletalBodySetups)
316   Если (!SkeletalBodySetup)
318     Переходит к следующей итерации — continue;
322   Объявляет — FName BoneName = SkeletalBodySetup->BoneName;
323   Объявляет — const FRigElementKey OwnerElementKey(BoneName, ERigElementType::Bone);
324   Если (!ExecuteContext.Hierarchy->Find(OwnerElementKey))
326     Переходит к следующей итерации — continue;
328   Если (!BoneMask.IsEmpty() && BoneMask.Find(BoneName) == INDEX_NONE)
330     Переходит к следующей итерации — continue;
333   Объявляет — FRigComponentKey DynamicsColliderComponentKey = Controller->AddComponent( FRigDynamicsColliderComponent::StaticStruct(), ColliderComponentName, OwnerElementKey);
336   Если (DynamicsColliderComponentKey.IsValid())
338     Если (FRigDynamicsColliderComponent* Component = GetCollider(*ExecuteContext.Hierarchy, DynamicsColliderComponentKey))
341       Вызывает DynamicsColliderComponentKeys.Add(DynamicsColliderComponentKey)
343       Объявляет — FRigDynamicsShapeCollection& ColliderCollection = Component->Shapes;
345       Объявляет — const FKAggregateGeom& AggGeom = SkeletalBodySetup->AggGeom;
346       Перебор — for (const FKBoxElem& BoxElem : AggGeom.BoxElems)
348         Объявляет — FTransform TM(BoxElem.Rotation, BoxElem.Center);
349         Объявляет — FRigDynamicsShapeBox Box( FName(BoxElem.GetName()), TM, FVector(BoxElem.X, BoxElem.Y, BoxElem.Z));
351         Вызывает ColliderCollection.Boxes.Add(Box)
353       Перебор — for (const FKSphereElem& SphereElem : AggGeom.SphereElems)
355         Объявляет — FTransform TM(SphereElem.Center);
356         Объявляет — FRigDynamicsShapeCapsule Capsule( FName(SphereElem.GetName()), TM, SphereElem.Radius, 0.0f);
358         Вызывает ColliderCollection.Capsules.Add(Capsule)
360       Перебор — for (const FKSphylElem& SphylElem : AggGeom.SphylElems)
362         Объявляет — FTransform TM(SphylElem.Rotation, SphylElem.Center);
363         Объявляет — FRigDynamicsShapeCapsule Capsule( FName(SphylElem.GetName()), TM, SphylElem.Radius, SphylElem.Length);
365         Вызывает ColliderCollection.Capsules.Add(Capsule)
368       Если (Solver)
370         Вызывает Solver->Colliders.Add(DynamicsColliderComponentKey)
```

<a id="sym-228877"></a>

## FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset::GetUpgradeInfo

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 379 · function

```
FRigVMStructUpgradeInfo FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset::GetUpgradeInfo() const
```

AST · строки 379–393

```
381 Объявляет — FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset1 NewNode;
382 Записывает в NewNode.DynamicsSolverComponentKey значение DynamicsSolverComponentKey
383 Записывает в NewNode.ColliderComponentName значение ColliderComponentName
384 Записывает в NewNode.PhysicsAsset значение PhysicsAsset
386 Вызывает NewNode.ElementIncludeMask.Reserve(BoneMask.Num())
387 Перебор — for (const FName& BoneName : BoneMask)
389   Вызывает NewNode.ElementIncludeMask.Add(FRigElementKey(BoneName, ERigElementType::Bone))
392 Возвращает FRigVMStructUpgradeInfo(*this, NewNode)
```

<a id="sym-228878"></a>

## FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset1_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 396 · function

```
FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset1_Execute()
```

AST · строки 396–503

```
398 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
400   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset can only be used during Setup"))
401   Завершает вызов без значения
406 Вызывает DynamicsColliderComponentKeys.Reset()
408 Если (!ExecuteContext.Hierarchy)
410   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset: No Hierarchy"))
411   Завершает вызов без значения
413 Объявляет — URigHierarchy& Hierarchy = *ExecuteContext.Hierarchy;
415 Если (!PhysicsAsset)
417   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset needs a valid physics asset"))
418   Завершает вызов без значения
421 Объявляет — URigHierarchyController* Controller = Hierarchy.GetController();
422 Если (!Controller)
424   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("ImportDynamicsCollidersFromPhysicsAsset: No Controller"))
425   Завершает вызов без значения
428 Объявляет — FRigDynamicsSolverComponent* Solver = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey);
430 Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket(Controller, ExecuteContext.GetInstructionIndex());
432 Перебор — for (TObjectPtr<USkeletalBodySetup> SkeletalBodySetup : PhysicsAsset->SkeletalBodySetups)
434   Если (!SkeletalBodySetup)
436     Переходит к следующей итерации — continue;
440   Объявляет — FName BoneName = SkeletalBodySetup->BoneName;
441   Объявляет — const FRigElementKey OwnerElementKey(BoneName, ERigElementType::Bone);
442   Если (!ExecuteContext.Hierarchy->Find(OwnerElementKey))
444     Переходит к следующей итерации — continue;
446   Если (!ElementIncludeMask.IsEmpty() && ElementIncludeMask.Find(OwnerElementKey) == INDEX_NONE)
448     Переходит к следующей итерации — continue;
450   Если (ElementExcludeMask.Find(OwnerElementKey) != INDEX_NONE)
452     Переходит к следующей итерации — continue;
454   Если (bExcludeElementsWithParticles && Solver && Solver->Particles.ContainsByPredicate( [&OwnerElementKey](const FRigComponentKey& Key) { return Key.ElementKey == OwnerElementKey; }))
457     Переходит к следующей итерации — continue;
460   Объявляет — FRigComponentKey DynamicsColliderComponentKey = Controller->AddComponent( FRigDynamicsColliderComponent::StaticStruct(), ColliderComponentName, OwnerElementKey);
463   Если (DynamicsColliderComponentKey.IsValid())
465     Если (FRigDynamicsColliderComponent* Component = GetCollider(*ExecuteContext.Hierarchy, DynamicsColliderComponentKey))
468       Вызывает DynamicsColliderComponentKeys.Add(DynamicsColliderComponentKey)
470       Объявляет — FRigDynamicsShapeCollection& ColliderCollection = Component->Shapes;
472       Объявляет — const FKAggregateGeom& AggGeom = SkeletalBodySetup->AggGeom;
473       Перебор — for (const FKBoxElem& BoxElem : AggGeom.BoxElems)
475         Объявляет — FTransform TM(BoxElem.Rotation, BoxElem.Center);
476         Объявляет — FRigDynamicsShapeBox Box( FName(BoxElem.GetName()), TM, FVector(BoxElem.X, BoxElem.Y, BoxElem.Z));
478         Вызывает ColliderCollection.Boxes.Add(Box)
480       Перебор — for (const FKSphereElem& SphereElem : AggGeom.SphereElems)
482         Объявляет — FTransform TM(SphereElem.Center);
483         Объявляет — FRigDynamicsShapeCapsule Capsule( FName(SphereElem.GetName()), TM, SphereElem.Radius, 0.0f);
485         Вызывает ColliderCollection.Capsules.Add(Capsule)
487       Перебор — for (const FKSphylElem& SphylElem : AggGeom.SphylElems)
489         Объявляет — FTransform TM(SphylElem.Rotation, SphylElem.Center);
490         Объявляет — FRigDynamicsShapeCapsule Capsule( FName(SphylElem.GetName()), TM, SphylElem.Radius, SphylElem.Length);
492         Вызывает ColliderCollection.Capsules.Add(Capsule)
495       Если (Solver)
497         Вызывает Solver->Colliders.Add(DynamicsColliderComponentKey)
```

<a id="sym-228879"></a>

## FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset1_Execute::__anonb6ff54230302

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 455 · function

```
FRigUnit_HierarchyImportDynamicsCollidersFromPhysicsAsset1_Execute::__anonb6ff54230302(const FRigComponentKey& Key)
```

Лямбда AST · строки 455–455

```
455 Захват лямбды — [&OwnerElementKey]
455 Возвращает Key.ElementKey == OwnerElementKey
```

<a id="sym-228880"></a>

## FRigUnit_HierarchyAddDynamicsParticleForceField_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsExecutionHelpers.cpp, строка 506 · function

```
FRigUnit_HierarchyAddDynamicsParticleForceField_Execute()
```

AST · строки 506–527

```
508 Если (!ExecuteContext.Hierarchy)
510   Завершает вызов без значения
512 Объявляет — FRigDynamicsSolverComponent* SolverComponent = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey);
513 Если (!SolverComponent)
515   Завершает вызов без значения
517 Если (FRigDynamicsSolver* Solver = SolverComponent->GetDynamicsSolver())
519   Вызывает Solver->AddFieldForcesToParticles( *ExecuteContext.Hierarchy, *SolverComponent, Space, FieldTransform, Type, RadialForce, FieldCurves.RadialMultiplier.GetRichCurveConst(), LinearForceDirection, LinearForce, FieldCurves.LinearMultiplier.GetRichCurveConst(), RotationalForceAxis, RotationalForce, FieldCurves.RotationalMultiplier.GetRichCurveConst(), ExecuteContext.GetDrawInterface(), bDrawDebug, DebugForceScale)
```

<a id="sym-228881"></a>

## GetParticle

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 15 · function

```
FRigDynamicsParticleComponent * GetParticle(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 15–18

```
17 Возвращает Cast<FRigDynamicsParticleComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228882"></a>

## GetParticle

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 21 · function

```
const FRigDynamicsParticleComponent * GetParticle(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 21–24

```
23 Возвращает Cast<FRigDynamicsParticleComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228883"></a>

## GetParticle

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 28 · function

```
const FRigDynamicsParticleComponent * GetParticle(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 28–32

```
31 Возвращает Cast<FRigDynamicsParticleComponent>(CachedComponent.GetComponent(&Hierarchy))
```

<a id="sym-228884"></a>

## GetParticle

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 38 · function

```
FRigDynamicsParticleComponent * GetParticle(URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 38–42

```
40 Возвращает const_cast<FRigDynamicsParticleComponent*>( Cast<FRigDynamicsParticleComponent>(CachedComponent.GetComponent(&Hierarchy)))
```

<a id="sym-228885"></a>

## GetSolver

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 45 · function

```
FRigDynamicsSolverComponent * GetSolver(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 45–48

```
47 Возвращает Cast<FRigDynamicsSolverComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228886"></a>

## GetSolver

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 51 · function

```
const FRigDynamicsSolverComponent * GetSolver(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 51–54

```
53 Возвращает Cast<FRigDynamicsSolverComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228887"></a>

## GetSolver

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 58 · function

```
const FRigDynamicsSolverComponent * GetSolver(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 58–62

```
61 Возвращает Cast<FRigDynamicsSolverComponent>(CachedComponent.GetComponent(&Hierarchy))
```

<a id="sym-228888"></a>

## GetCollider

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 65 · function

```
FRigDynamicsColliderComponent * GetCollider(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 65–68

```
67 Возвращает Cast<FRigDynamicsColliderComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228889"></a>

## GetCollider

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 71 · function

```
const FRigDynamicsColliderComponent * GetCollider(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 71–74

```
73 Возвращает Cast<FRigDynamicsColliderComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228890"></a>

## GetCollider

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 78 · function

```
const FRigDynamicsColliderComponent * GetCollider(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 78–82

```
81 Возвращает Cast<FRigDynamicsColliderComponent>(CachedComponent.GetComponent(&Hierarchy))
```

<a id="sym-228891"></a>

## GetConfiner

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 85 · function

```
FRigDynamicsConfinerComponent * GetConfiner(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 85–88

```
87 Возвращает Cast<FRigDynamicsConfinerComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228892"></a>

## GetConfiner

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 91 · function

```
const FRigDynamicsConfinerComponent * GetConfiner(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 91–94

```
93 Возвращает Cast<FRigDynamicsConfinerComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228893"></a>

## GetConfiner

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 98 · function

```
const FRigDynamicsConfinerComponent * GetConfiner(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedComponent)
```

AST · строки 98–102

```
101 Возвращает Cast<FRigDynamicsConfinerComponent>(CachedComponent.GetComponent(&Hierarchy))
```

<a id="sym-228894"></a>

## GetConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 105 · function

```
FRigDynamicsConstraintComponent * GetConstraint(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 105–108

```
107 Возвращает Cast<FRigDynamicsConstraintComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228895"></a>

## GetConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 111 · function

```
const FRigDynamicsConstraintComponent * GetConstraint(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 111–114

```
113 Возвращает Cast<FRigDynamicsConstraintComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228896"></a>

## GetConstraint

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 118 · function

```
const FRigDynamicsConstraintComponent * GetConstraint(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedRigComponent)
```

AST · строки 118–122

```
121 Возвращает Cast<FRigDynamicsConstraintComponent>(CachedRigComponent.GetComponent(&Hierarchy))
```

<a id="sym-228897"></a>

## GetConeLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 125 · function

```
FRigDynamicsConeLimitComponent * GetConeLimit(URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 125–128

```
127 Возвращает Cast<FRigDynamicsConeLimitComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228898"></a>

## GetConeLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 131 · function

```
const FRigDynamicsConeLimitComponent * GetConeLimit(const URigHierarchy & Hierarchy,const FRigComponentKey & Key)
```

AST · строки 131–134

```
133 Возвращает Cast<FRigDynamicsConeLimitComponent>(Hierarchy.FindComponent(Key))
```

<a id="sym-228899"></a>

## GetConeLimit

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 138 · function

```
const FRigDynamicsConeLimitComponent * GetConeLimit(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedRigComponent)
```

AST · строки 138–142

```
141 Возвращает Cast<FRigDynamicsConeLimitComponent>(CachedRigComponent.GetComponent(&Hierarchy))
```

<a id="sym-228900"></a>

## GetGlobalTransform

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 146 · function

```
FTransform GetGlobalTransform(const URigHierarchy & Hierarchy,const FRigBaseComponent & Component)
```

AST · строки 146–151

```
149 Вызывает check(Component.GetElement())
150 Возвращает Hierarchy.GetGlobalTransform(Component.GetElement()->GetIndex())
```

<a id="sym-228901"></a>

## GetGlobalLocation

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 155 · function

```
FVector GetGlobalLocation(const URigHierarchy & Hierarchy,const FRigBaseComponent & Component)
```

AST · строки 155–160

```
158 Вызывает check(Component.GetElement())
159 Возвращает Hierarchy.GetGlobalTransform(Component.GetElement()->GetIndex()).GetLocation()
```

<a id="sym-228902"></a>

## GetElementIndex

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 164 · function

```
int32 GetElementIndex(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedRigComponent)
```

AST · строки 164–171

```
166 Вызывает CachedRigComponent.UpdateCache(&Hierarchy)
167 Объявляет — const FRigBaseElement* Element = CachedRigComponent.GetElement();
169 Вызывает check(Element)
170 Возвращает Element->GetIndex()
```

<a id="sym-228903"></a>

## GetGlobalTransform

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsHelpers.h, строка 174 · function

```
FTransform GetGlobalTransform(const URigHierarchy & Hierarchy,FCachedRigComponent & CachedRigComponent)
```

AST · строки 174–178

```
176 Объявляет — const int32 Index = GetElementIndex(Hierarchy, CachedRigComponent);
177 Возвращает Hierarchy.GetGlobalTransform(Index)
```

<a id="sym-228904"></a>

## FRigDynamicsObjectVersion::FRigDynamicsObjectVersion

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsObjectVersion.h, строка 56 · function

```
FRigDynamicsObjectVersion::FRigDynamicsObjectVersion()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-228905"></a>

## FRigDynamicsParticleComponent::Serialize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleComponent.cpp, строка 8 · function

```
void FRigDynamicsParticleComponent::Serialize(FArchive & Ar)
```

AST · строки 8–37

```
10 Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::HelperStructs)
12   Операция — Ar << ParticleProperties
14 Иначе
16   Операция — Ar << ParticleProperties.Radius
17   Операция — Ar << ParticleProperties.Mass
18   Операция — Ar << ParticleProperties.MovementType
19   Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::GravityMultiplier)
21     Операция — Ar << ParticleProperties.GravityMultiplier
23   Операция — Ar << ParticleProperties.Strength
24   Операция — Ar << ParticleProperties.DampingRatio
25   Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::ParticleExtraDamping)
27     Операция — Ar << ParticleProperties.ExtraDamping
29   Операция — Ar << ParticleProperties.TargetVelocityInfluence
30   Если (Ar.CustomVer(FRigDynamicsObjectVersion::GUID) >= FRigDynamicsObjectVersion::DynamicsTargetMode)
33     Объявляет — uint8 LegacyTargetMode = 1;
34     Операция — Ar << LegacyTargetMode
```

<a id="sym-228906"></a>

## FRigDynamicsParticleComponent::Save

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleComponent.cpp, строка 40 · function

```
void FRigDynamicsParticleComponent::Save(FArchive & Ar)
```

AST · строки 40–45

```
42 Вызывает Ar.UsingCustomVersion(FRigDynamicsObjectVersion::GUID)
43 Вызывает FRigBaseComponent::Save(Ar)
44 Вызывает Serialize(Ar)
```

<a id="sym-228907"></a>

## FRigDynamicsParticleComponent::Load

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleComponent.cpp, строка 48 · function

```
void FRigDynamicsParticleComponent::Load(FArchive & Ar)
```

AST · строки 48–52

```
50 Вызывает FRigBaseComponent::Load(Ar)
51 Вызывает Serialize(Ar)
```

<a id="sym-228908"></a>

## FRigUnit_SpawnDynamicsParticle_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 42 · function

```
FRigUnit_SpawnDynamicsParticle_Execute()
```

AST · строки 42–74

```
44 Если (!ExecuteContext.Hierarchy)
46   Завершает вызов без значения
48 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
50   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("SpawnDynamicsParticle can only be used during Setup"))
51   Завершает вызов без значения
54 Если (URigHierarchyController* Controller = ExecuteContext.Hierarchy->GetController())
56   Объявляет — FRigHierarchyControllerInstructionBracket InstructionBracket( Controller, ExecuteContext.GetInstructionIndex());
58   Записывает в DynamicsParticleComponentKey значение Controller->AddComponent( FRigDynamicsParticleComponent::StaticStruct(), ParticleComponentName, Owner)
60   Если (DynamicsParticleComponentKey.IsValid())
62     Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
65       Записывает в Component->ParticleProperties значение ParticleProperties
68     Если (FRigDynamicsSolverComponent* Solver = GetSolver(*ExecuteContext.Hierarchy, DynamicsSolverComponentKey))
70       Вызывает Solver->Particles.Add(DynamicsParticleComponentKey)
```

<a id="sym-228909"></a>

## FRigUnit_GetDynamicsParticleExists_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 77 · function

```
FRigUnit_GetDynamicsParticleExists_Execute()
```

AST · строки 77–84

```
79 Если (!ExecuteContext.Hierarchy)
81   Завершает вызов без значения
83 Записывает в bExists значение GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey) != nullptr
```

<a id="sym-228910"></a>

## FRigUnit_HierarchyDisableDynamicsCollisionWithCollider_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 87 · function

```
FRigUnit_HierarchyDisableDynamicsCollisionWithCollider_Execute()
```

AST · строки 87–108

```
89 Если (!ExecuteContext.Hierarchy)
91   Завершает вызов без значения
93 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
95   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("DisableDynamicsCollisionWithCollider can only be used during Setup"))
96   Завершает вызов без значения
99 Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
102   Вызывает ParticleComponent->ParticleProperties.NoCollisionColliders.AddUnique(DynamicsColliderComponentKey)
104 Иначе
106   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("DisableDynamicsCollisionWithCollider Unable to find particle"))
```

<a id="sym-228911"></a>

## FRigUnit_HierarchyAllowDynamicsCollisionWithCollider_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 111 · function

```
FRigUnit_HierarchyAllowDynamicsCollisionWithCollider_Execute()
```

AST · строки 111–132

```
113 Если (!ExecuteContext.Hierarchy)
115   Завершает вызов без значения
117 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
119   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("AllowDynamicsCollisionWithCollider can only be used during Setup"))
120   Завершает вызов без значения
123 Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
126   Вызывает ParticleComponent->ParticleProperties.NoCollisionColliders.Remove(DynamicsColliderComponentKey)
128 Иначе
130   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("AllowDynamicsCollisionWithCollider Unable to find particle"))
```

<a id="sym-228912"></a>

## FRigUnit_HierarchySetDynamicsParticleNoCollisionColliders_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 135 · function

```
FRigUnit_HierarchySetDynamicsParticleNoCollisionColliders_Execute()
```

AST · строки 135–157

```
137 Если (!ExecuteContext.Hierarchy)
139   Завершает вызов без значения
141 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
143   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR( TEXT("SetDynamicsParticleNoCollisionColliders can only be used during Setup"))
145   Завершает вызов без значения
148 Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
151   Записывает в ParticleComponent->ParticleProperties.NoCollisionColliders значение NoCollisionColliders
153 Иначе
155   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("SetDynamicsParticleNoCollisionColliders Unable to find particle"))
```

<a id="sym-228913"></a>

## FRigUnit_HierarchyGetDynamicsParticleNoCollisionColliders_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 160 · function

```
FRigUnit_HierarchyGetDynamicsParticleNoCollisionColliders_Execute()
```

AST · строки 160–171

```
162 Если (!ExecuteContext.Hierarchy)
164   Завершает вызов без значения
166 Если (const FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
169   Записывает в NoCollisionColliders значение ParticleComponent->ParticleProperties.NoCollisionColliders
```

<a id="sym-228914"></a>

## FRigUnit_HierarchyEnableDynamicsCollisionWithParticle_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 174 · function

```
FRigUnit_HierarchyEnableDynamicsCollisionWithParticle_Execute()
```

AST · строки 174–195

```
176 Если (!ExecuteContext.Hierarchy)
178   Завершает вызов без значения
180 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
182   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("EnableDynamicsCollisionWithParticle can only be used during Setup"))
183   Завершает вызов без значения
186 Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
189   Вызывает ParticleComponent->ParticleProperties.CollisionParticles.AddUnique(OtherDynamicsParticleComponentKey)
191 Иначе
193   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("EnableDynamicsCollisionWithParticle Unable to find particle"))
```

<a id="sym-228915"></a>

## FRigUnit_HierarchyDisableDynamicsCollisionWithParticle_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 198 · function

```
FRigUnit_HierarchyDisableDynamicsCollisionWithParticle_Execute()
```

AST · строки 198–221

```
200 Если (!ExecuteContext.Hierarchy)
202   Завершает вызов без значения
204 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
206   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("DisableDynamicsCollisionWithParticle can only be used during Setup"))
207   Завершает вызов без значения
210 Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
213   Вызывает ParticleComponent->ParticleProperties.CollisionParticles.Remove(OtherDynamicsParticleComponentKey)
216 Если (FRigDynamicsParticleComponent* OtherParticleComponent = GetParticle(*ExecuteContext.Hierarchy, OtherDynamicsParticleComponentKey))
219   Вызывает OtherParticleComponent->ParticleProperties.CollisionParticles.Remove(DynamicsParticleComponentKey)
```

<a id="sym-228916"></a>

## FRigUnit_HierarchyEnableDynamicsConfinementWithConfiner_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 224 · function

```
FRigUnit_HierarchyEnableDynamicsConfinementWithConfiner_Execute()
```

AST · строки 224–245

```
226 Если (!ExecuteContext.Hierarchy)
228   Завершает вызов без значения
230 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
232   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("EnableDynamicsConfinementWithConfiner can only be used during Setup"))
233   Завершает вызов без значения
236 Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
239   Вызывает ParticleComponent->ParticleProperties.Confiners.AddUnique(DynamicsConfinerComponentKey)
241 Иначе
243   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("EnableDynamicsConfinementWithConfiner Unable to find particle"))
```

<a id="sym-228917"></a>

## FRigUnit_HierarchyDisableDynamicsConfinementWithConfiner_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 248 · function

```
FRigUnit_HierarchyDisableDynamicsConfinementWithConfiner_Execute()
```

AST · строки 248–269

```
250 Если (!ExecuteContext.Hierarchy)
252   Завершает вызов без значения
254 Если (ExecuteContext.GetEventName() != FRigUnit_PrepareForExecution::EventName)
256   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_ERROR(TEXT("DisableDynamicsConfinementWithConfiner can only be used during Setup"))
257   Завершает вызов без значения
260 Если (FRigDynamicsParticleComponent* ParticleComponent = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
263   Вызывает ParticleComponent->ParticleProperties.Confiners.Remove(DynamicsConfinerComponentKey)
265 Иначе
267   Вызывает UE_CONTROLRIG_RIGUNIT_REPORT_WARNING(TEXT("DisableDynamicsConfinementWithConfiner Unable to find particle"))
```

<a id="sym-228918"></a>

## IMPLEMENT_GET_DYNAMICS_PARTICLE

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 273 · function

```
Radius IMPLEMENT_GET_DYNAMICS_PARTICLE(Radius)
```

Границы Ctags · строки 273–308

```
298 Если (!ExecuteContext.Hierarchy)
300   Завершает вызов без значения
302 Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
305   Записывает в Component->ParticleProperties.Damping значение Drag
306   Записывает в Component->ParticleProperties.bScaleDampingByInverseMass значение true
```

<a id="sym-228919"></a>

## FRigUnit_HierarchyGetDynamicsParticleDrag_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 315 · function

```
FRigUnit_HierarchyGetDynamicsParticleDrag_Execute()
```

AST · строки 315–328

```
317 Если (!ExecuteContext.Hierarchy)
319   Завершает вызов без значения
321 Если (const FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
324   Записывает в Drag значение Component->ParticleProperties.bScaleDampingByInverseMass ? Component->ParticleProperties.Damping : Component->ParticleProperties.Damping * Component->ParticleProperties.Mass
```

<a id="sym-228920"></a>

## FRigUnit_HierarchySetDynamicsParticleDamping_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 334 · function

```
FRigUnit_HierarchySetDynamicsParticleDamping_Execute()
```

AST · строки 334–346

```
336 Если (!ExecuteContext.Hierarchy)
338   Завершает вызов без значения
340 Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
343   Записывает в Component->ParticleProperties.Damping значение Damping
344   Записывает в Component->ParticleProperties.bScaleDampingByInverseMass значение false
```

<a id="sym-228921"></a>

## FRigUnit_HierarchyGetDynamicsParticleDamping_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 353 · function

```
FRigUnit_HierarchyGetDynamicsParticleDamping_Execute()
```

AST · строки 353–367

```
355 Если (!ExecuteContext.Hierarchy)
357   Завершает вызов без значения
359 Если (const FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
362   Объявляет — const float Mass = FMath::Max(Component->ParticleProperties.Mass, KINDA_SMALL_NUMBER);
363   Записывает в Damping значение Component->ParticleProperties.bScaleDampingByInverseMass ? Component->ParticleProperties.Damping / Mass : Component->ParticleProperties.Damping
```

<a id="sym-228922"></a>

## IMPLEMENT_GET_DYNAMICS_PARTICLE

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 371 · function

```
TargetVelocityInfluence IMPLEMENT_GET_DYNAMICS_PARTICLE(TargetVelocityInfluence)
```

Границы Ctags · строки 371–396

```
390 Если (!ExecuteContext.Hierarchy)
390   Завершает вызов без значения
391 Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
394   Записывает в Component->ParticleProperties.bCollideWithColliders значение bCollideWithColliders
```

<a id="sym-228923"></a>

## FRigUnit_HierarchyGetDynamicsParticleCollideWithColliders_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 399 · function

```
FRigUnit_HierarchyGetDynamicsParticleCollideWithColliders_Execute()
```

AST · строки 399–407

```
401 Если (!ExecuteContext.Hierarchy)
401   Завершает вызов без значения
402 Если (const FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
405   Записывает в bCollideWithColliders значение Component->ParticleProperties.bCollideWithColliders
```

<a id="sym-228924"></a>

## FRigUnit_HierarchySetDynamicsParticleAccelerationMode_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 410 · function

```
FRigUnit_HierarchySetDynamicsParticleAccelerationMode_Execute()
```

AST · строки 410–421

```
412 Если (!ExecuteContext.Hierarchy)
414   Завершает вызов без значения
416 Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
419   Записывает в Component->ParticleProperties.bAccelerationMode значение bAccelerationMode
```

<a id="sym-228925"></a>

## FRigUnit_HierarchyGetDynamicsParticleAccelerationMode_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 424 · function

```
FRigUnit_HierarchyGetDynamicsParticleAccelerationMode_Execute()
```

AST · строки 424–435

```
426 Если (!ExecuteContext.Hierarchy)
428   Завершает вызов без значения
430 Если (const FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
433   Записывает в bAccelerationMode значение Component->ParticleProperties.bAccelerationMode
```

<a id="sym-228926"></a>

## FRigUnit_HierarchySetDynamicsParticleScaleDampingByInverseMass_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 438 · function

```
FRigUnit_HierarchySetDynamicsParticleScaleDampingByInverseMass_Execute()
```

AST · строки 438–449

```
440 Если (!ExecuteContext.Hierarchy)
442   Завершает вызов без значения
444 Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
447   Записывает в Component->ParticleProperties.bScaleDampingByInverseMass значение bScaleDampingByInverseMass
```

<a id="sym-228927"></a>

## FRigUnit_HierarchyGetDynamicsParticleScaleDampingByInverseMass_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 452 · function

```
FRigUnit_HierarchyGetDynamicsParticleScaleDampingByInverseMass_Execute()
```

AST · строки 452–463

```
454 Если (!ExecuteContext.Hierarchy)
456   Завершает вызов без значения
458 Если (const FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
461   Записывает в bScaleDampingByInverseMass значение Component->ParticleProperties.bScaleDampingByInverseMass
```

<a id="sym-228928"></a>

## FRigUnit_HierarchyAddDynamicsParticleForce_Execute

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsParticleExecution.cpp, строка 466 · function

```
FRigUnit_HierarchyAddDynamicsParticleForce_Execute()
```

AST · строки 466–476

```
468 Если (!ExecuteContext.Hierarchy)
470   Завершает вызов без значения
472 Если (FRigDynamicsParticleComponent* Component = GetParticle(*ExecuteContext.Hierarchy, DynamicsParticleComponentKey))
474   Вызывает Component->PendingForces.Emplace(Force, Space, Type)
```

<a id="sym-228929"></a>

## FPerlinHelpers::Grad1

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 39 · function

```
float FPerlinHelpers::Grad1(int32 Hash,double X)
```

AST · строки 39–45

```
41 Объявляет — static const double Grad1Scales[16] = { -8 / 8., -7 / 8., -6 / 8., -5 / 8., -4 / 8., -3 / 8., -2 / 8., -1 / 8., 1 / 8., 2 / 8., 3 / 8., 4 / 8., 5 / 8., 6 / 8., 7 / 8., 8 / 8. };
44 Возвращает Grad1Scales[Hash & 15] * X
```

<a id="sym-228930"></a>

## FPerlinHelpers::SmoothCurve

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 48 · function

```
double FPerlinHelpers::SmoothCurve(double X)
```

AST · строки 48–51

```
50 Возвращает X * X * X * (X * (X * 6.0 - 15.0) + 10.0)
```

<a id="sym-228931"></a>

## FPerlinHelpers::PerlinNoise1D

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 54 · function

```
float FPerlinHelpers::PerlinNoise1D(double X)
```

AST · строки 54–68

```
56 Объявляет — const double Xfl = FMath::FloorToDouble(X);
57 Объявляет — const int64 Xi = (int64)(Xfl) & 255;
58 Обновляет X операцией -= с Xfl
59 Объявляет — const double Xm1 = X - 1.0;
61 Объявляет — const int32 A = Permutation[Xi];
62 Объявляет — const int32 B = Permutation[Xi + 1];
64 Объявляет — const double U = SmoothCurve(X);
67 Возвращает 2.0f * FMath::Lerp(Grad1(A, X), Grad1(B, Xm1), U)
```

<a id="sym-228932"></a>

## IsSimulationSpaceTeleport

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 76 · function

```
bool IsSimulationSpaceTeleport(const FRigDynamicsTeleportDetectionSettings & Detect,const FTransform & OldSimulationSpaceTM,const FTransform & NewSimulationSpaceTM,const FVector & NewLinearAcceleration,const FVector & NewAngularAcceleration)
```

AST · строки 76–124

```
83 Если (Detect.bFromPositionChange)
85   Объявляет — const double DeltaPosSq = (NewSimulationSpaceTM.GetTranslation() - OldSimulationSpaceTM.GetTranslation()).SizeSquared();
87   Объявляет — const double Threshold = Detect.PositionChangeThreshold;
88   Если (DeltaPosSq > Threshold * Threshold)
90     Возвращает true
94 Если (Detect.bFromOrientationChange)
96   Объявляет — const float DeltaAngleDeg = FMath::RadiansToDegrees( NewSimulationSpaceTM.GetRotation().AngularDistance(OldSimulationSpaceTM.GetRotation()));
98   Если (DeltaAngleDeg > Detect.OrientationChangeThreshold)
100     Возвращает true
104 Если (Detect.bFromLinearAcceleration)
106   Объявляет — const double Threshold = Detect.LinearAccelerationThreshold;
107   Если (NewLinearAcceleration.SizeSquared() > Threshold * Threshold)
109     Возвращает true
113 Если (Detect.bFromAngularAcceleration)
116   Объявляет — const double ThresholdRad = FMath::DegreesToRadians(Detect.AngularAccelerationThreshold);
117   Если (NewAngularAcceleration.SizeSquared() > ThresholdRad * ThresholdRad)
119     Возвращает true
123 Возвращает false
```

<a id="sym-228933"></a>

## FRigDynamicsSimulationSpaceState::Update

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 127 · function

```
void FRigDynamicsSimulationSpaceState::Update(const FRigDynamicsTeleportDetectionSettings & TeleportDetection,const FTransform & InComponentTM,const FTransform & InSimulationSpaceTM,float InDeltaTime)
```

AST · строки 127–184

```
133 Если (InDeltaTime > 0.0f)
135   Объявляет — FVector NewLinearVelocity = UE::PhysicsControl::CalculateLinearVelocity( SimulationSpaceTM.GetTranslation(), InSimulationSpaceTM.GetTranslation(), InDeltaTime);
137   Объявляет — FVector NewAngularVelocity = UE::PhysicsControl::CalculateAngularVelocity( SimulationSpaceTM.GetRotation(), InSimulationSpaceTM.GetRotation(), InDeltaTime);
140   Объявляет — FVector NewLinearAcceleration = FVector::ZeroVector;
141   Объявляет — FVector NewAngularAcceleration = FVector::ZeroVector;
142   Если (UpdatesSinceReset > 0)
144     Записывает в NewLinearAcceleration значение (NewLinearVelocity - LinearVelocity) / InDeltaTime
145     Записывает в NewAngularAcceleration значение (NewAngularVelocity - AngularVelocity) / InDeltaTime
148   Объявляет — const bool bTeleport = IsSimulationSpaceTeleport( TeleportDetection, SimulationSpaceTM, InSimulationSpaceTM, NewLinearAcceleration, NewAngularAcceleration);
150   Записывает в bTeleportDetectedInLastUpdate значение bTeleport
152   Если (bTeleport)
158     Записывает в LinearVelocity значение FVector::ZeroVector
159     Записывает в AngularVelocity значение FVector::ZeroVector
160     Записывает в LinearAcceleration значение FVector::ZeroVector
161     Записывает в AngularAcceleration значение FVector::ZeroVector
162     Записывает в UpdatesSinceReset значение 0
164   Иначе
166     Записывает в LinearVelocity значение NewLinearVelocity
167     Записывает в AngularVelocity значение NewAngularVelocity
168     Записывает в LinearAcceleration значение NewLinearAcceleration
169     Записывает в AngularAcceleration значение NewAngularAcceleration
170     Операция — ++UpdatesSinceReset
173   Записывает в PrevPrevSimulationSpaceTM значение PrevSimulationSpaceTM
174   Записывает в PrevSimulationSpaceTM значение SimulationSpaceTM
176   Записывает в PrevDeltaTime значение DeltaTime
177   Записывает в DeltaTime значение InDeltaTime
181 Записывает в SimulationSpaceTM значение InSimulationSpaceTM
182 Записывает в ComponentTM значение InComponentTM
183 Вызывает RecomputeCompositeTransforms()
```

<a id="sym-228934"></a>

## FRigDynamicsSimulationSpaceState::Reset

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 187 · function

```
void FRigDynamicsSimulationSpaceState::Reset(const FTransform & InComponentTM,const FTransform & InSimulationSpaceTM)
```

AST · строки 187–194

```
190 Записывает в *this значение FRigDynamicsSimulationSpaceState()
191 Записывает в SimulationSpaceTM значение InSimulationSpaceTM
192 Записывает в ComponentTM значение InComponentTM
193 Вызывает RecomputeCompositeTransforms()
```

<a id="sym-228935"></a>

## FRigDynamicsSimulationSpaceState::RecomputeCompositeTransforms

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 197 · function

```
void FRigDynamicsSimulationSpaceState::RecomputeCompositeTransforms()
```

AST · строки 197–206

```
201 Записывает в ComponentToSimSpaceTM значение ComponentTM * SimulationSpaceTM.Inverse()
202 Вызывает ComponentToSimSpaceTM.SetScale3D(FVector::OneVector)
204 Записывает в SimToComponentSpaceTM значение SimulationSpaceTM * ComponentTM.Inverse()
205 Вызывает SimToComponentSpaceTM.SetScale3D(FVector::OneVector)
```

<a id="sym-228936"></a>

## FRigDynamicsSimulationSpaceState::CalculateMotion

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSimulationSpace.cpp, строка 209 · function

```
RigParticleSimulation::FSimulationSpaceMotion FRigDynamicsSimulationSpaceState::CalculateMotion(const FRigDynamicsSimulationSpaceMotion & SpaceMotion,const double AbsoluteTime) const
```

AST · строки 209–278

```
213 Объявляет — using RigParticleSimulation::FSimVector;
215 Объявляет — const FRigDynamicsSimulationDragSettings& Drag = SpaceMotion.Drag;
218 Объявляет — FVector WorldLinVel = LinearVelocity;
219 Объявляет — FVector WorldAngVel = AngularVelocity;
220 Объявляет — FVector WorldLinAccel = LinearAcceleration;
221 Объявляет — FVector WorldAngAccel = AngularAcceleration;
223 Обновляет WorldLinVel.Z операцией *= с SpaceMotion.VerticalMotionScale
224 Обновляет WorldLinAccel.Z операцией *= с SpaceMotion.VerticalMotionScale
226 Если (SpaceMotion.bClampLinearVelocity)
228   Записывает в WorldLinVel значение WorldLinVel.GetClampedToMaxSize(SpaceMotion.MaxLinearVelocity)
230 Если (SpaceMotion.bClampAngularVelocity)
233   Записывает в WorldAngVel значение WorldAngVel.GetClampedToMaxSize(FMath::DegreesToRadians(SpaceMotion.MaxAngularVelocity))
235 Если (SpaceMotion.bClampLinearAcceleration)
237   Записывает в WorldLinAccel значение WorldLinAccel.GetClampedToMaxSize(SpaceMotion.MaxLinearAcceleration)
239 Если (SpaceMotion.bClampAngularAcceleration)
242   Записывает в WorldAngAccel значение WorldAngAccel.GetClampedToMaxSize(FMath::DegreesToRadians(SpaceMotion.MaxAngularAcceleration))
247 Объявляет — FVector WorldExtLinVel = Drag.ExternalLinearVelocity;
248 Объявляет — FVector WorldExtAngVel = FMath::DegreesToRadians(Drag.ExternalAngularVelocity);
249 Если (!Drag.ExternalTurbulenceVelocity.IsNearlyZero())
251   Объявляет — const FVector T( FPerlinHelpers::PerlinNoise1D(AbsoluteTime), FPerlinHelpers::PerlinNoise1D(AbsoluteTime + 10.0), FPerlinHelpers::PerlinNoise1D(AbsoluteTime + 20.0));
255   Обновляет WorldExtLinVel операцией += с T * Drag.ExternalTurbulenceVelocity
259 Объявляет — RigParticleSimulation::FSimulationSpaceMotion Result;
260 Записывает в Result.LinearVelocity значение FSimVector(SimulationSpaceTM.InverseTransformVectorNoScale(WorldLinVel))
261 Записывает в Result.AngularVelocity значение FSimVector(SimulationSpaceTM.InverseTransformVectorNoScale(WorldAngVel))
262 Записывает в Result.LinearAcceleration значение FSimVector(SimulationSpaceTM.InverseTransformVectorNoScale(WorldLinAccel))
263 Записывает в Result.AngularAcceleration значение FSimVector(SimulationSpaceTM.InverseTransformVectorNoScale(WorldAngAccel))
264 Записывает в Result.ExternalLinearVelocity значение FSimVector(SimulationSpaceTM.InverseTransformVectorNoScale(WorldExtLinVel))
265 Записывает в Result.ExternalAngularVelocity значение FSimVector(SimulationSpaceTM.InverseTransformVectorNoScale(WorldExtAngVel))
267 Записывает в Result.InertialForceAmount значение SpaceMotion.InertialForces.Amount
268 Записывает в Result.LinearEulerAmount значение SpaceMotion.InertialForces.LinearEulerAmount
269 Записывает в Result.AngularEulerAmount значение SpaceMotion.InertialForces.AngularEulerAmount
270 Записывает в Result.CentrifugalAmount значение SpaceMotion.InertialForces.CentrifugalAmount
271 Записывает в Result.CoriolisAmount значение SpaceMotion.InertialForces.CoriolisAmount
272 Записывает в Result.LinearDragMultiplier значение FMath::Clamp(Drag.LinearDragMultiplier, 0.0f, 1.0f)
273 Записывает в Result.AngularDragMultiplier значение FMath::Clamp(Drag.AngularDragMultiplier, 0.0f, 1.0f)
274 Записывает в Result.AdditionalDamping значение FMath::Max(Drag.AdditionalDamping, 0.0f)
275 Записывает в Result.bAccelerationsValid значение UpdatesSinceReset >= 2
277 Возвращает Result
```

<a id="sym-228937"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogRigDynamics)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-228938"></a>

## FRigDynamicsSolver::FRigDynamicsSolver

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 25 · function

```
FRigDynamicsSolver::FRigDynamicsSolver(const FName InOwnerName)
```

AST · строки 25–27

```
25 Инициализирует — : OwnerName(InOwnerName)
26 Пустое тело функции.
```

<a id="sym-228939"></a>

## FRigDynamicsSolver::GetParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 30 · function

```
int32 FRigDynamicsSolver::GetParticleIndexSlow(const FRigComponentKey & ComponentKey) const
```

AST · строки 30–40

```
32 Цикл — for (int32 Index = 0; Index < ParticleOwnerComponents.Num(); ++Index)
34   Если (ParticleOwnerComponents[Index].GetComponentKey() == ComponentKey)
36     Возвращает Index
39 Возвращает INDEX_NONE
```

<a id="sym-228940"></a>

## FRigDynamicsSolver::GetParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 43 · function

```
int32 FRigDynamicsSolver::GetParticleIndexSlow(const FRigBaseElement & Element,const URigHierarchy & Hierarchy)
```

AST · строки 43–53

```
45 Цикл — for (int32 Index = 0; Index < ParticleOwnerComponents.Num(); ++Index)
47   Если (ParticleOwnerComponents[Index].GetElement(&Hierarchy) == &Element)
49     Возвращает Index
52 Возвращает INDEX_NONE
```

<a id="sym-228941"></a>

## FRigDynamicsSolver::GetParentParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 56 · function

```
int32 FRigDynamicsSolver::GetParentParticleIndexSlow(const FRigBaseElement & Element,const URigHierarchy & Hierarchy)
```

AST · строки 56–70

```
59 Объявляет — const FRigBaseElement* ParentElement = Hierarchy.GetFirstParent(&Element);
60 Цикл с условием — while (ParentElement)
62   Объявляет — int32 Index = GetParticleIndexSlow(*ParentElement, Hierarchy);
63   Если (Index != INDEX_NONE)
65     Возвращает Index
67   Записывает в ParentElement значение Hierarchy.GetFirstParent(ParentElement)
69 Возвращает INDEX_NONE
```

<a id="sym-228942"></a>

## FRigDynamicsSolver::GetParentParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 73 · function

```
int32 FRigDynamicsSolver::GetParentParticleIndexSlow(int32 ParticleIndex,const URigHierarchy & Hierarchy)
```

AST · строки 73–83

```
75 Если (ParticleOwnerComponents.IsValidIndex(ParticleIndex))
77   Если (const FRigBaseElement* Element = ParticleOwnerComponents[ParticleIndex].GetElement(&Hierarchy))
79     Возвращает GetParentParticleIndexSlow(*Element, Hierarchy)
82 Возвращает INDEX_NONE
```

<a id="sym-228943"></a>

## FRigDynamicsSolver::Instantiate

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 86 · function

```
void FRigDynamicsSolver::Instantiate(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent)
```

AST · строки 86–125

```
91 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamicsSolver_Instantiate)
93 Если (!bNeedToInstantiate)
95   Завершает вызов без значения
100 Объявляет — FRigDynamicsSimulationSpaceState SpaceState;
101 Вызывает UpdateSimulationSpaceStateTransforms(ExecuteContext, Hierarchy, SolverComponent, 0.0f, SpaceState)
103 Вызывает ParticleTargetTMs.Reset()
104 Вызывает ParticleOwnerComponents.Reset()
105 Вызывает HardDistanceConstraintOwnerComponents.Reset()
106 Вызывает SoftDistanceConstraintOwnerComponents.Reset()
107 Вызывает ColliderOwnerComponents.Reset()
108 Вызывает ConfinerOwnerComponents.Reset()
109 Вызывает ConeLimitOwnerComponents.Reset()
111 Записывает в SimulationState значение RigParticleSimulation::FSimulationState()
113 Вызывает InstantiateColliders(Hierarchy, SolverComponent, SpaceState)
114 Вызывает InstantiateConfiners(Hierarchy, SolverComponent, SpaceState)
115 Вызывает InstantiateParticles(Hierarchy, SolverComponent, SpaceState)
116 Вызывает ComputeParticleParents(Hierarchy)
117 Вызывает SortParticles()
118 Вызывает SetParticlesNoCollision(Hierarchy)
119 Вызывает InstantiateSkeletalConstraints(Hierarchy)
120 Вызывает InstantiateDistanceConstraints(Hierarchy, SolverComponent)
121 Вызывает InstantiateConeLimits(Hierarchy, SolverComponent)
122 Вызывает SortConeLimits()
124 Записывает в bNeedToInstantiate значение false
```

<a id="sym-228944"></a>

## FRigDynamicsSolver::InstantiateColliders

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 128 · function

```
void FRigDynamicsSolver::InstantiateColliders(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const FRigDynamicsSimulationSpaceState & SpaceState)
```

AST · строки 128–170

```
135 Перебор — for (const FRigComponentKey& ColliderComponentKey : SolverComponent.Colliders)
137   Если (const FRigDynamicsColliderComponent* ColliderComponent = GetCollider(Hierarchy, ColliderComponentKey))
139     Объявляет — RigParticleSimulation::FShapeCollection& Collider = SimulationState.Colliders.AddDefaulted_GetRef();
140     Объявляет — FCachedRigComponent& CachedOwnerComponent = ColliderOwnerComponents.Add_GetRef( FCachedRigComponent(ColliderComponentKey, &Hierarchy, true));
143     Записывает в Collider.TargetTM значение SpaceState.ConvertComponentSpaceTransformToSimSpace( GetGlobalTransform(Hierarchy, CachedOwnerComponent))
145     Записывает в Collider.PreviousTM значение Collider.TargetTM
147     Перебор — for (const FRigDynamicsShapeBox& Box : ColliderComponent->Shapes.Boxes)
149       Объявляет — RigParticleSimulation::FBoxShape& BoxShape = Collider.BoxShapes.AddDefaulted_GetRef();
150       Записывает в BoxShape.TM значение FSimTransform(Box.TM)
151       Записывает в BoxShape.Extents значение FSimVector(Box.Extents)
153     Перебор — for (const FRigDynamicsShapeCapsule& Capsule : ColliderComponent->Shapes.Capsules)
155       Объявляет — RigParticleSimulation::FCapsuleShape& CapsuleShape = Collider.CapsuleShapes.AddDefaulted_GetRef();
157       Записывает в CapsuleShape.TM значение FSimTransform(Capsule.TM)
158       Записывает в CapsuleShape.Length значение Capsule.Length
159       Записывает в CapsuleShape.Radius значение Capsule.Radius
161     Перебор — for (const FRigDynamicsShapePlane& Plane : ColliderComponent->Shapes.Planes)
163       Объявляет — RigParticleSimulation::FPlaneShape& PlaneShape = Collider.PlaneShapes.AddDefaulted_GetRef();
165       Записывает в PlaneShape.TM значение FSimTransform(Plane.TM)
166       Записывает в PlaneShape.Extents значение FSimVector2D(Plane.Extents)
```

<a id="sym-228945"></a>

## FRigDynamicsSolver::InstantiateConfiners

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 173 · function

```
void FRigDynamicsSolver::InstantiateConfiners(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const FRigDynamicsSimulationSpaceState & SpaceState)
```

AST · строки 173–214

```
178 Перебор — for (const FRigComponentKey& ConfinerComponentKey : SolverComponent.Confiners)
180   Если (const FRigDynamicsConfinerComponent* ConfinerComponent = GetConfiner(Hierarchy, ConfinerComponentKey))
182     Объявляет — RigParticleSimulation::FShapeCollection& Confiner = SimulationState.Confiners.AddDefaulted_GetRef();
183     Вызывает SimulationState.ConfinerStrengths.Add(ConfinerComponent->Strength)
184     Объявляет — FCachedRigComponent& CachedOwnerComponent = ConfinerOwnerComponents.Add_GetRef( FCachedRigComponent(ConfinerComponentKey, &Hierarchy, true));
187     Записывает в Confiner.TargetTM значение SpaceState.ConvertComponentSpaceTransformToSimSpace( GetGlobalTransform(Hierarchy, CachedOwnerComponent))
189     Записывает в Confiner.PreviousTM значение Confiner.TargetTM
191     Перебор — for (const FRigDynamicsShapeBox& Box : ConfinerComponent->Shapes.Boxes)
193       Объявляет — RigParticleSimulation::FBoxShape& BoxShape = Confiner.BoxShapes.AddDefaulted_GetRef();
194       Записывает в BoxShape.TM значение FSimTransform(Box.TM)
195       Записывает в BoxShape.Extents значение FSimVector(Box.Extents)
197     Перебор — for (const FRigDynamicsShapeCapsule& Capsule : ConfinerComponent->Shapes.Capsules)
199       Объявляет — RigParticleSimulation::FCapsuleShape& CapsuleShape = Confiner.CapsuleShapes.AddDefaulted_GetRef();
201       Записывает в CapsuleShape.TM значение FSimTransform(Capsule.TM)
202       Записывает в CapsuleShape.Length значение Capsule.Length
203       Записывает в CapsuleShape.Radius значение Capsule.Radius
205     Перебор — for (const FRigDynamicsShapePlane& Plane : ConfinerComponent->Shapes.Planes)
207       Объявляет — RigParticleSimulation::FPlaneShape& PlaneShape = Confiner.PlaneShapes.AddDefaulted_GetRef();
209       Записывает в PlaneShape.TM значение FSimTransform(Plane.TM)
210       Записывает в PlaneShape.Extents значение FSimVector2D(Plane.Extents)
```

<a id="sym-228946"></a>

## FRigDynamicsSolver::InstantiateParticles

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 217 · function

```
void FRigDynamicsSolver::InstantiateParticles(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const FRigDynamicsSimulationSpaceState & SpaceState)
```

AST · строки 217–290

```
222 Объявляет — const int32 NumColliders = SimulationState.Colliders.Num();
223 Объявляет — const int32 NumColliderOwners = ColliderOwnerComponents.Num();
224 Объявляет — const int32 NumConfinerOwners = ConfinerOwnerComponents.Num();
226 Перебор — for (const FRigComponentKey& ParticleComponentKey : SolverComponent.Particles)
228   Если (const FRigDynamicsParticleComponent* ParticleComponent = GetParticle(Hierarchy, ParticleComponentKey))
230     Объявляет — RigParticleSimulation::FParticleInfo& ParticleInfo = SimulationState.ParticleInfos.AddDefaulted_GetRef();
231     Объявляет — RigParticleSimulation::FParticle& Particle = SimulationState.Particles.AddDefaulted_GetRef();
232     Объявляет — RigParticleSimulation::FParticleNoCollision& ParticleNoCollision = SimulationState.ParticleNoCollision.AddDefaulted_GetRef();
234     Вызывает ParticleNoCollision.NoCollisionColliderIndices.Init(false, NumColliders)
235     Вызывает SimulationState.ParticleToParticleCollision.AddDefaulted()
236     Объявляет — RigParticleSimulation::FParticleConfinement& ParticleConfinement = SimulationState.ParticleConfinement.AddDefaulted_GetRef();
238     Вызывает SimulationState.ParticleTargets.AddDefaulted()
239     Вызывает SimulationState.ParticleColliders.AddDefaulted()
241     Вызывает ParticleOwnerComponents.Add(FCachedRigComponent(ParticleComponentKey, &Hierarchy, true))
242     Вызывает ParticleTargetTMs.Add(GetGlobalTransform(Hierarchy, *ParticleComponent))
244     Записывает в ParticleInfo.TargetPosition значение FSimVector( SpaceState.ConvertComponentSpacePositionToSimSpace(GetGlobalLocation(Hierarchy, *ParticleComponent)))
246     Записывает в ParticleInfo.PreviousTargetPosition значение ParticleInfo.TargetPosition
247     Записывает в ParticleInfo.GravityMultiplier значение ParticleComponent->ParticleProperties.GravityMultiplier
248     Записывает в ParticleInfo.MovementType значение ParticleComponent->ParticleProperties.MovementType
250     Записывает в Particle.Position значение ParticleInfo.TargetPosition
251     Записывает в Particle.PrevPosition значение ParticleInfo.TargetPosition
254     Записывает в Particle.InvMass значение ParticleComponent->ParticleProperties.MovementType == ERigParticleSimulationMovementType::Simulated ? 1.0f / FMath::Max(ParticleComponent->ParticleProperties.Mass, KINDA_SMALL_NUMBER) : 0.0f
262     Перебор — for (const FRigComponentKey& NoCollisionColliderKey : ParticleComponent->ParticleProperties.NoCollisionColliders)
265       Цикл — for (int32 ColliderIndex = 0; ColliderIndex != NumColliderOwners; ++ColliderIndex)
267         Если (ColliderOwnerComponents[ColliderIndex].GetComponentKey() == NoCollisionColliderKey)
269           Записывает в ParticleNoCollision.NoCollisionColliderIndices[ColliderIndex] значение true
275     Перебор — for (const FRigComponentKey& ConfinerKey : ParticleComponent->ParticleProperties.Confiners)
277       Цикл — for (int32 ConfinerIndex = 0; ConfinerIndex != NumConfinerOwners; ++ConfinerIndex)
279         Если (ConfinerOwnerComponents[ConfinerIndex].GetComponentKey() == ConfinerKey)
281           Вызывает ParticleConfinement.ConfinerIndices.AddUnique(ConfinerIndex)
```

<a id="sym-228947"></a>

## FRigDynamicsSolver::ComputeParticleParents

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 293 · function

```
void FRigDynamicsSolver::ComputeParticleParents(const URigHierarchy & Hierarchy)
```

AST · строки 293–324

```
295 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
296 Цикл — for (int32 ParticleIndex = 0; ParticleIndex != NumParticles; ++ParticleIndex)
298   Объявляет — RigParticleSimulation::FParticleInfo& ParticleInfo = SimulationState.ParticleInfos[ParticleIndex];
299   Записывает в ParticleInfo.ParentParticleIndex значение GetParentParticleIndexSlow(ParticleIndex, Hierarchy)
301   Если (ParticleInfo.ParentParticleIndex == INDEX_NONE)
305     Записывает в SimulationState.Particles[ParticleIndex].InvMass значение 0.0f
306     Записывает в ParticleInfo.MovementType значение ERigParticleSimulationMovementType::Kinematic
308   Иначе
310     Объявляет — RigParticleSimulation::FParticleInfo& ParentParticleInfo = SimulationState.ParticleInfos[ParticleInfo.ParentParticleIndex];
312     Операция — ++ParentParticleInfo.NumChildren
317     Объявляет — const FRigBaseElement* ChildElement = ParticleOwnerComponents[ParticleIndex].GetElement(&Hierarchy);
318     Объявляет — const FRigBaseElement* DirectParent = Hierarchy.GetFirstParent(ChildElement);
319     Объявляет — const FRigBaseElement* ParentParticleElement = ParticleOwnerComponents[ParticleInfo.ParentParticleIndex].GetElement(&Hierarchy);
321     Записывает в ParticleInfo.bParentParticleIsDirectParent значение (DirectParent == ParentParticleElement)
```

<a id="sym-228948"></a>

## FRigDynamicsSolver::SortParticles

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 327 · function

```
void FRigDynamicsSolver::SortParticles()
```

AST · строки 327–343

```
329 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
332 Объявляет — const TArray<int32> SortedOrder = RigParticleSimulation::SortParticlesRootToLeaf(SimulationState);
334 Объявляет — TArray<FTransform> TempTMs;
334 Вызывает TempTMs.SetNum(NumParticles)
335 Объявляет — TArray<FCachedRigComponent> TempOwners;
335 Вызывает TempOwners.SetNum(NumParticles)
336 Цикл — for (int32 NewIndex = 0; NewIndex < NumParticles; ++NewIndex)
338   Записывает в TempTMs[NewIndex] значение MoveTemp(ParticleTargetTMs[SortedOrder[NewIndex]])
339   Записывает в TempOwners[NewIndex] значение MoveTemp(ParticleOwnerComponents[SortedOrder[NewIndex]])
341 Записывает в ParticleTargetTMs значение MoveTemp(TempTMs)
342 Записывает в ParticleOwnerComponents значение MoveTemp(TempOwners)
```

<a id="sym-228949"></a>

## FRigDynamicsSolver::SetParticlesNoCollision

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 346 · function

```
void FRigDynamicsSolver::SetParticlesNoCollision(const URigHierarchy & Hierarchy)
```

AST · строки 346–411

```
348 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
349 Объявляет — const int32 NumColliderOwners = ColliderOwnerComponents.Num();
351 Цикл — for (int32 ParticleIndex = 0; ParticleIndex != NumParticles; ++ParticleIndex)
356   Объявляет — RigParticleSimulation::FParticleNoCollision& ParticleNoCollision = SimulationState.ParticleNoCollision[ParticleIndex];
361   Объявляет — const FRigElementKey& OwningElementKey = ParticleOwnerComponents[ParticleIndex].GetElementKey();
362   Цикл — for (int32 ColliderIndex = 0; ColliderIndex != NumColliderOwners; ++ColliderIndex)
364     Объявляет — const FRigElementKey& ColliderElementKey = ColliderOwnerComponents[ColliderIndex].GetElementKey();
365     Если (OwningElementKey == ColliderElementKey)
367       Записывает в ParticleNoCollision.NoCollisionColliderIndices[ColliderIndex] значение true
373   Объявляет — const RigParticleSimulation::FParticleInfo& ParticleInfo = SimulationState.ParticleInfos[ParticleIndex];
374   Объявляет — int32 ParentParticleIndex = ParticleInfo.ParentParticleIndex;
375   Если (ParentParticleIndex != INDEX_NONE)
377     Объявляет — const FRigElementKey& OwningElementKey = ParticleOwnerComponents[ParentParticleIndex].GetElementKey();
378     Цикл — for (int32 ColliderIndex = 0; ColliderIndex != NumColliderOwners; ++ColliderIndex)
380       Объявляет — const FRigElementKey& ColliderElementKey = ColliderOwnerComponents[ColliderIndex].GetElementKey();
381       Если (OwningElementKey == ColliderElementKey)
383         Записывает в ParticleNoCollision.NoCollisionColliderIndices[ColliderIndex] значение true
394 Цикл — for (int32 ParticleIndex = 0; ParticleIndex != NumParticles; ++ParticleIndex)
396   Если (const FRigDynamicsParticleComponent* PC = GetParticle(Hierarchy, ParticleOwnerComponents[ParticleIndex]))
398     Перебор — for (const FRigComponentKey& CollisionParticleKey : PC->ParticleProperties.CollisionParticles)
400       Объявляет — const int32 OtherIndex = GetParticleIndexSlow(CollisionParticleKey);
401       Если (OtherIndex != INDEX_NONE && OtherIndex != ParticleIndex)
403         Объявляет — const int32 LowerIndex = FMath::Min(ParticleIndex, OtherIndex);
404         Объявляет — const int32 UpperIndex = FMath::Max(ParticleIndex, OtherIndex);
405         Вызывает SimulationState.ParticleToParticleCollision[LowerIndex] .CollisionParticleIndices.AddUnique(UpperIndex)
```

<a id="sym-228950"></a>

## FRigDynamicsSolver::InstantiateSkeletalConstraints

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 414 · function

```
void FRigDynamicsSolver::InstantiateSkeletalConstraints(const URigHierarchy & Hierarchy)
```

AST · строки 414–442

```
418 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
419 Цикл — for (int32 ParticleIndex = 0; ParticleIndex != NumParticles; ++ParticleIndex)
421   Объявляет — const int32 ParentIndex = SimulationState.ParticleInfos[ParticleIndex].ParentParticleIndex;
423   Если (ParentIndex != INDEX_NONE)
425     Объявляет — RigParticleSimulation::FHardDistanceConstraintInfo& ConstraintInfo = SimulationState.SkeletalConstraintInfos.AddDefaulted_GetRef();
427     Объявляет — RigParticleSimulation::FHardDistanceConstraint& Constraint = SimulationState.SkeletalConstraints.AddDefaulted_GetRef();
434     Записывает в ConstraintInfo.ParentIndex значение ParentIndex
435     Записывает в ConstraintInfo.ChildIndex значение ParticleIndex
437     Записывает в Constraint.TargetDistance значение FSimVector::Dist( FSimVector(GetGlobalTransform(Hierarchy, ParticleOwnerComponents[ParticleIndex]).GetLocation()), FSimVector(GetGlobalTransform(Hierarchy, ParticleOwnerComponents[ParentIndex]).GetLocation()))
```

<a id="sym-228951"></a>

## FRigDynamicsSolver::InstantiateDistanceConstraints

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 445 · function

```
void FRigDynamicsSolver::InstantiateDistanceConstraints(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent)
```

AST · строки 445–493

```
448 Перебор — for (const FRigComponentKey& ConstraintComponentKey : SolverComponent.Constraints)
450   Если (const FRigDynamicsConstraintComponent* ConstraintComponent = GetConstraint(Hierarchy, ConstraintComponentKey))
453     Объявляет — int32 ParentIndex = GetParticleIndexSlow(ConstraintComponent->ParentComponentKey);
454     Объявляет — int32 ChildIndex = GetParticleIndexSlow(ConstraintComponent->ChildComponentKey);
456     Если (ParentIndex == INDEX_NONE || ChildIndex == INDEX_NONE)
458       Переходит к следующей итерации — continue;
461     Выбор ветви — switch (ConstraintComponent->ConstraintType)
463       Ветка ERigParticleSimulationConstraintType::Hard
465         Объявляет — RigParticleSimulation::FHardDistanceConstraintInfo& ConstraintInfo = SimulationState.HardDistanceConstraintInfos.AddDefaulted_GetRef();
467         Вызывает SimulationState.HardDistanceConstraints.AddDefaulted()
468         Вызывает HardDistanceConstraintOwnerComponents.Add(FCachedRigComponent(ConstraintComponentKey, &Hierarchy, true))
470         Записывает в ConstraintInfo.ParentIndex значение ParentIndex
471         Записывает в ConstraintInfo.ChildIndex значение ChildIndex
474         Выходит из ближайшего цикла или switch — break;
475       Ветка ERigParticleSimulationConstraintType::Soft
477         Объявляет — RigParticleSimulation::FSoftDistanceConstraintInfo& ConstraintInfo = SimulationState.SoftDistanceConstraintInfos.AddDefaulted_GetRef();
479         Вызывает SimulationState.SoftDistanceConstraints.AddDefaulted()
480         Вызывает SoftDistanceConstraintOwnerComponents.Add(FCachedRigComponent(ConstraintComponentKey, &Hierarchy, true))
482         Записывает в ConstraintInfo.ParentIndex значение ParentIndex
483         Записывает в ConstraintInfo.ChildIndex значение ChildIndex
486         Выходит из ближайшего цикла или switch — break;
487       Ветка default
489         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-228952"></a>

## FRigDynamicsSolver::InstantiateConeLimits

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 496 · function

```
void FRigDynamicsSolver::InstantiateConeLimits(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent)
```

AST · строки 496–522

```
499 Перебор — for (const FRigComponentKey& ConeLimitComponentKey : SolverComponent.ConeLimits)
501   Если (const FRigDynamicsConeLimitComponent* CC = GetConeLimit(Hierarchy, ConeLimitComponentKey))
503     Объявляет — int32 GrandparentIndex = GetParticleIndexSlow(CC->GrandparentComponentKey);
504     Объявляет — int32 ParentIndex = GetParticleIndexSlow(CC->ParentComponentKey);
505     Объявляет — int32 ChildIndex = GetParticleIndexSlow(CC->ChildComponentKey);
507     Если (GrandparentIndex == INDEX_NONE || ParentIndex == INDEX_NONE || ChildIndex == INDEX_NONE)
509       Переходит к следующей итерации — continue;
512     Объявляет — RigParticleSimulation::FConeLimitInfo& Info = SimulationState.ConeLimitInfos.AddDefaulted_GetRef();
514     Вызывает SimulationState.ConeLimits.AddDefaulted()
515     Вызывает ConeLimitOwnerComponents.Add(FCachedRigComponent(ConeLimitComponentKey, &Hierarchy, true))
517     Записывает в Info.GrandparentIndex значение GrandparentIndex
518     Записывает в Info.ParentIndex значение ParentIndex
519     Записывает в Info.ChildIndex значение ChildIndex
```

<a id="sym-228953"></a>

## FRigDynamicsSolver::SortConeLimits

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 525 · function

```
void FRigDynamicsSolver::SortConeLimits()
```

AST · строки 525–561

```
528 Если (SimulationState.ConeLimits.Num() <= 1)
530   Завершает вызов без значения
533 Объявляет — const int32 NumConeLimits = SimulationState.ConeLimits.Num();
534 Объявляет — TArray<int32> ConeLimitOrder;
535 Вызывает ConeLimitOrder.SetNum(NumConeLimits)
536 Цикл — for (int32 Index = 0; Index < NumConeLimits; ++Index)
538   Записывает в ConeLimitOrder[Index] значение Index
540 Вызывает ConeLimitOrder.Sort([&](int32 A, int32 B) { return SimulationState.ConeLimitInfos[A].ChildIndex < SimulationState.ConeLimitInfos[B].ChildIndex; })
545 Объявляет — TArray<RigParticleSimulation::FConeLimitInfo> TempInfos;
546 Объявляет — TArray<RigParticleSimulation::FConeLimit> TempLimits;
547 Объявляет — TArray<FCachedRigComponent> TempOwners;
548 Вызывает TempInfos.SetNum(NumConeLimits)
549 Вызывает TempLimits.SetNum(NumConeLimits)
550 Вызывает TempOwners.SetNum(NumConeLimits)
552 Цикл — for (int32 Index = 0; Index < NumConeLimits; ++Index)
554   Записывает в TempInfos[Index] значение MoveTemp(SimulationState.ConeLimitInfos[ConeLimitOrder[Index]])
555   Записывает в TempLimits[Index] значение MoveTemp(SimulationState.ConeLimits[ConeLimitOrder[Index]])
556   Записывает в TempOwners[Index] значение MoveTemp(ConeLimitOwnerComponents[ConeLimitOrder[Index]])
558 Записывает в SimulationState.ConeLimitInfos значение MoveTemp(TempInfos)
559 Записывает в SimulationState.ConeLimits значение MoveTemp(TempLimits)
560 Записывает в ConeLimitOwnerComponents значение MoveTemp(TempOwners)
```

<a id="sym-228954"></a>

## FRigDynamicsSolver::SortConeLimits::__anon8d5042770102

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 541 · function

```
FRigDynamicsSolver::SortConeLimits::__anon8d5042770102(int32 A, int32 B)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [&]
542 Возвращает SimulationState.ConeLimitInfos[A].ChildIndex < SimulationState.ConeLimitInfos[B].ChildIndex
```

<a id="sym-228955"></a>

## FRigDynamicsSolver::UpdatePreDynamics

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 564 · function

```
void FRigDynamicsSolver::UpdatePreDynamics(URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,float DeltaTime)
```

AST · строки 564–812

```
567 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamics_UpdatePreDynamics)
570 Вызывает check (DeltaTime > 0.0f)
571 Объявляет — float InvDeltaTime = 1.0f / DeltaTime;
574 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamics_UpdatePreDynamics_Particles)
576 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
577 Вызывает check(SimulationState.ParticleInfos.Num() == NumParticles)
578 Вызывает check(ParticleOwnerComponents.Num() == NumParticles)
579 Цикл — for (int32 Index = 0; Index != NumParticles; ++Index)
581   Если (FRigDynamicsParticleComponent* PC = GetParticle(Hierarchy, ParticleOwnerComponents[Index]))
583     Вызывает RigParticleSimulation::UpdateParticle( SimulationState, Index, PC->ParticleProperties.Mass, PC->ParticleProperties.GravityMultiplier, PC->ParticleProperties.Radius, PC->ParticleProperties.Damping, PC->ParticleProperties.bScaleDampingByInverseMass, PC->ParticleProperties.bCollideWithColliders)
589     Объявляет — const FTransform TargetTM = GetGlobalTransform(Hierarchy, *PC);
590     Записывает в ParticleTargetTMs[Index] значение TargetTM
591     Объявляет — const FSimVector TargetSimSpace = SimulationSpaceState.ConvertComponentSpacePositionToSimSpace(TargetTM.GetLocation());
593     Вызывает RigParticleSimulation::UpdateParticleTarget( SimulationState, Index, InvDeltaTime, TargetSimSpace, PC->ParticleProperties.Strength, PC->ParticleProperties.DampingRatio, PC->ParticleProperties.ExtraDamping, PC->ParticleProperties.TargetVelocityInfluence, PC->ParticleProperties.TargetMode, PC->ParticleProperties.AngleLimit, PC->ParticleProperties.AngleLimitStrength, PC->ParticleProperties.bAccelerationMode)
603     Если (!PC->PendingForces.IsEmpty())
605       Если (SimulationState.Particles[Index].InvMass != 0.0f)
607         Объявляет — const float Mass = FMath::Max(PC->ParticleProperties.Mass, KINDA_SMALL_NUMBER);
608         Объявляет — FSimVector Accumulator = FSimVector::ZeroVector;
609         Перебор — for (const FRigDynamicsParticleForce& Pending : PC->PendingForces)
611           Объявляет — FSimVector ForceSim = FSimVector::ZeroVector;
612           Выбор ветви — switch (Pending.Space)
614             Ветка EPhysicsControlSpace::World
615               Записывает в ForceSim значение SimulationSpaceState.ConvertWorldVectorToSimSpace(Pending.Force)
616               Выходит из ближайшего цикла или switch — break;
617             Ветка EPhysicsControlSpace::Component
618               Записывает в ForceSim значение SimulationSpaceState.ConvertComponentSpaceVectorToSimSpace(Pending.Force)
619               Выходит из ближайшего цикла или switch — break;
620             Ветка EPhysicsControlSpace::Body
621               Записывает в ForceSim значение SimulationSpaceState.ConvertComponentSpaceVectorToSimSpace( TargetTM.TransformVectorNoScale(Pending.Force))
623               Выходит из ближайшего цикла или switch — break;
632           Выбор ветви — switch (Pending.Type)
634             Ветка EPhysicsControlForceType::Force
635               Обновляет Accumulator операцией += с ForceSim
636               Выходит из ближайшего цикла или switch — break;
637             Ветка EPhysicsControlForceType::Acceleration
638               Обновляет Accumulator операцией += с ForceSim * Mass
639               Выходит из ближайшего цикла или switch — break;
640             Ветка EPhysicsControlForceType::Impulse
641               Обновляет Accumulator операцией += с ForceSim * InvDeltaTime
642               Выходит из ближайшего цикла или switch — break;
643             Ветка EPhysicsControlForceType::VelocityChange
644               Обновляет Accumulator операцией += с ForceSim * (Mass * InvDeltaTime)
645               Выходит из ближайшего цикла или switch — break;
648         Обновляет SimulationState.ParticleInfos[Index].ExternalForce операцией += с Accumulator
650       Вызывает PC->PendingForces.Reset()
657 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamics_UpdatePreDynamics_Constraints)
661 Объявляет — const int32 NumSkeletalConstraints = SimulationState.SkeletalConstraints.Num();
662 Цикл — for (int32 Index = 0; Index != NumSkeletalConstraints; ++Index)
664   Вызывает RigParticleSimulation::UpdateSkeletalConstraint(SimulationState, Index)
668 Объявляет — const int32 NumHardConstraints = SimulationState.HardDistanceConstraints.Num();
669 Вызывает check(NumHardConstraints == SimulationState.HardDistanceConstraintInfos.Num())
670 Вызывает check(HardDistanceConstraintOwnerComponents.Num() == SimulationState.HardDistanceConstraintInfos.Num())
671 Цикл — for (int32 Index = 0; Index != NumHardConstraints; ++Index)
673   Если (const FRigDynamicsConstraintComponent* CC = GetConstraint( Hierarchy, HardDistanceConstraintOwnerComponents[Index]))
676     Вызывает RigParticleSimulation::UpdateHardDistanceConstraint( SimulationState, Index, CC->LengthMultiplier, CC->ExtraLength)
682 Объявляет — const int32 NumSoftConstraints = SimulationState.SoftDistanceConstraints.Num();
683 Вызывает check(NumSoftConstraints == SimulationState.SoftDistanceConstraintInfos.Num())
684 Вызывает check(SoftDistanceConstraintOwnerComponents.Num() == SimulationState.SoftDistanceConstraintInfos.Num())
685 Цикл — for (int32 Index = 0; Index != NumSoftConstraints; ++Index)
687   Если (const FRigDynamicsConstraintComponent* CC = GetConstraint( Hierarchy, SoftDistanceConstraintOwnerComponents[Index]))
690     Вызывает RigParticleSimulation::UpdateSoftDistanceConstraint(SimulationState, Index, CC->LengthMultiplier, CC->ExtraLength, CC->Strength, CC->DampingRatio, CC->ExtraDamping, CC->bAccelerationMode)
697 Объявляет — const int32 NumConeLimits = SimulationState.ConeLimits.Num();
698 Вызывает check(NumConeLimits == SimulationState.ConeLimitInfos.Num())
699 Вызывает check(ConeLimitOwnerComponents.Num() == SimulationState.ConeLimitInfos.Num())
700 Цикл — for (int32 Index = 0; Index != NumConeLimits; ++Index)
702   Если (const FRigDynamicsConeLimitComponent* CC = GetConeLimit( Hierarchy, ConeLimitOwnerComponents[Index]))
705     Вызывает RigParticleSimulation::UpdateConeLimit( SimulationState, Index, CC->Angle, CC->Strength, CC->DampingRatio)
712 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamics_UpdatePreDynamics_Colliders)
717 Объявляет — const int32 NumColliders = ColliderOwnerComponents.Num();
718 Вызывает check(NumColliders <= SimulationState.Colliders.Num())
719 Цикл — for (int32 Index = 0; Index != NumColliders; ++Index)
721   Если (const FRigDynamicsColliderComponent* ColliderComponent = GetCollider( Hierarchy, ColliderOwnerComponents[Index]))
724     Объявляет — const FSimTransform ColliderSimSpace = SimulationSpaceState.ConvertComponentSpaceTransformToSimSpace( GetGlobalTransform(Hierarchy, *ColliderComponent));
726     Вызывает RigParticleSimulation::UpdateCollider(SimulationState, Index, ColliderSimSpace)
728     Объявляет — RigParticleSimulation::FShapeCollection& Collider = SimulationState.Colliders[Index];
731     Объявляет — const int32 NumBoxes = ColliderComponent->Shapes.Boxes.Num();
732     Цикл — for (int32 BoxIndex = 0; BoxIndex != NumBoxes; ++BoxIndex)
734       Если (ensure(Collider.BoxShapes.IsValidIndex(BoxIndex)))
736         Объявляет — const FRigDynamicsShapeBox& Box = ColliderComponent->Shapes.Boxes[BoxIndex];
737         Вызывает Collider.BoxShapes[BoxIndex].Update(FSimTransform(Box.TM), FSimVector(Box.Extents))
740     Объявляет — const int32 NumCapsules = ColliderComponent->Shapes.Capsules.Num();
741     Цикл — for (int32 CapsuleIndex = 0; CapsuleIndex != NumCapsules; ++CapsuleIndex)
743       Если (ensure(Collider.CapsuleShapes.IsValidIndex(CapsuleIndex)))
745         Объявляет — const FRigDynamicsShapeCapsule& Capsule = ColliderComponent->Shapes.Capsules[CapsuleIndex];
746         Вызывает Collider.CapsuleShapes[CapsuleIndex].Update( FSimTransform(Capsule.TM), Capsule.Length, Capsule.Radius)
750     Объявляет — const int32 NumPlanes = ColliderComponent->Shapes.Planes.Num();
751     Цикл — for (int32 PlaneIndex = 0; PlaneIndex != NumPlanes; ++PlaneIndex)
753       Если (ensure(Collider.PlaneShapes.IsValidIndex(PlaneIndex)))
755         Объявляет — const FRigDynamicsShapePlane& Plane = ColliderComponent->Shapes.Planes[PlaneIndex];
756         Вызывает Collider.PlaneShapes[PlaneIndex].Update( FSimTransform(Plane.TM), FSimVector2D(Plane.Extents))
765 Объявляет — const int32 NumConfiners = ConfinerOwnerComponents.Num();
766 Вызывает check(NumConfiners == SimulationState.Confiners.Num())
767 Вызывает check(NumConfiners == SimulationState.ConfinerStrengths.Num())
768 Цикл — for (int32 Index = 0; Index != NumConfiners; ++Index)
770   Если (const FRigDynamicsConfinerComponent* ConfinerComponent = GetConfiner( Hierarchy, ConfinerOwnerComponents[Index]))
773     Объявляет — const FSimTransform ConfinerSimSpace = SimulationSpaceState.ConvertComponentSpaceTransformToSimSpace( GetGlobalTransform(Hierarchy, *ConfinerComponent));
775     Вызывает RigParticleSimulation::UpdateConfiner(SimulationState, Index, ConfinerSimSpace)
777     Записывает в SimulationState.ConfinerStrengths[Index] значение ConfinerComponent->Strength
779     Объявляет — RigParticleSimulation::FShapeCollection& Confiner = SimulationState.Confiners[Index];
780     Объявляет — const int32 NumBoxes = ConfinerComponent->Shapes.Boxes.Num();
781     Цикл — for (int32 BoxIndex = 0; BoxIndex != NumBoxes; ++BoxIndex)
783       Если (ensure(Confiner.BoxShapes.IsValidIndex(BoxIndex)))
785         Объявляет — const FRigDynamicsShapeBox& Box = ConfinerComponent->Shapes.Boxes[BoxIndex];
786         Вызывает Confiner.BoxShapes[BoxIndex].Update(FSimTransform(Box.TM), FSimVector(Box.Extents))
789     Объявляет — const int32 NumCapsules = ConfinerComponent->Shapes.Capsules.Num();
790     Цикл — for (int32 CapsuleIndex = 0; CapsuleIndex != NumCapsules; ++CapsuleIndex)
792       Если (ensure(Confiner.CapsuleShapes.IsValidIndex(CapsuleIndex)))
794         Объявляет — const FRigDynamicsShapeCapsule& Capsule = ConfinerComponent->Shapes.Capsules[CapsuleIndex];
795         Вызывает Confiner.CapsuleShapes[CapsuleIndex].Update( FSimTransform(Capsule.TM), Capsule.Length, Capsule.Radius)
799     Объявляет — const int32 NumPlanes = ConfinerComponent->Shapes.Planes.Num();
800     Цикл — for (int32 PlaneIndex = 0; PlaneIndex != NumPlanes; ++PlaneIndex)
802       Если (ensure(Confiner.PlaneShapes.IsValidIndex(PlaneIndex)))
804         Объявляет — const FRigDynamicsShapePlane& Plane = ConfinerComponent->Shapes.Planes[PlaneIndex];
805         Вызывает Confiner.PlaneShapes[PlaneIndex].Update( FSimTransform(Plane.TM), FSimVector2D(Plane.Extents))
```

<a id="sym-228956"></a>

## FRigDynamicsSolver::UpdatePostDynamics

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 815 · function

```
void FRigDynamicsSolver::UpdatePostDynamics(URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,float Alpha)
```

AST · строки 815–919

```
818 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamics_UpdatePostDynamics)
823 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
824 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
827   Записывает в SimulationState.ParticleInfos[Index].ExternalForce значение FSimVector::ZeroVector
829   Объявляет — const RigParticleSimulation::FParticle& Particle = SimulationState.Particles[Index];
830   Объявляет — const RigParticleSimulation::FParticleInfo& ParticleInfo = SimulationState.ParticleInfos[Index];
832   Если (ParticleInfo.NumChildren > 1)
837     Объявляет — const int32 BoneIndex = GetElementIndex(Hierarchy, ParticleOwnerComponents[Index]);
838     Объявляет — FTransform OriginalTM = Hierarchy.GetGlobalTransform(BoneIndex);
839     Объявляет — const FVector ParticlePosComponentSpace = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace(Particle.Position);
841     Объявляет — FTransform ParticleTM(ParticleTargetTMs[Index].GetRotation(), ParticlePosComponentSpace);
842     Объявляет — FTransform BlendedTM;
843     Вызывает BlendedTM.Blend(OriginalTM, ParticleTM, Alpha)
844     Вызывает Hierarchy.SetGlobalTransform(BoneIndex, BlendedTM)
846   Иначе
848     Объявляет — bool bForceSettingPosition = false;
849     Если (SolverComponent.Settings.bReadBoneOrientations)
851       Объявляет — const int32 ParentIndex = ParticleInfo.ParentParticleIndex;
854       Если (ParentIndex != INDEX_NONE)
856         Объявляет — const RigParticleSimulation::FParticleInfo& ParentParticleInfo = SimulationState.ParticleInfos[ParentIndex];
859         Если (Particle.InvMass == 0.0f && SimulationState.Particles[ParentIndex].InvMass == 0.0f)
864         Иначе
869           Если (ParentParticleInfo.NumChildren != 1)
871             Записывает в bForceSettingPosition значение true
873           Иначе
875             Объявляет — const FVector ChildParticlePos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( Particle.Position);
877             Объявляет — const FVector ParentParticlePos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( SimulationState.Particles[ParentIndex].Position);
879             Объявляет — const FVector DirectionFromParticles = ChildParticlePos - ParentParticlePos;
881             Объявляет — const int32 ParentBoneIndex = GetElementIndex(Hierarchy, ParticleOwnerComponents[ParentIndex]);
882             Объявляет — const int32 ChildBoneIndex = GetElementIndex(Hierarchy, ParticleOwnerComponents[Index]);
884             Объявляет — FTransform ParentBoneTransform = Hierarchy.GetGlobalTransform(ParentBoneIndex);
889             Объявляет — const FVector ChildBonePos = ParticleInfo.bParentParticleIsDirectParent ? ParentBoneTransform.TransformPositionNoScale( Hierarchy.GetLocalTransform(ChildBoneIndex).GetLocation()) : FVector(Hierarchy.GetGlobalTransform(ChildBoneIndex).GetLocation());
894             Объявляет — const FVector DirectionFromBones = ChildBonePos - ParentBoneTransform.GetLocation();
896             Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenVectors( DirectionFromBones, DirectionFromParticles);
898             Объявляет — const FQuat BlendedRotation = FQuat::Slerp(FQuat::Identity, DeltaRotation, Alpha);
899             Вызывает ParentBoneTransform.SetRotation(BlendedRotation * ParentBoneTransform.GetRotation())
900             Вызывает Hierarchy.SetGlobalTransform(ParentBoneIndex, ParentBoneTransform)
907     Если (SolverComponent.Settings.bReadBonePositions || bForceSettingPosition)
909       Объявляет — const int32 BoneIndex = GetElementIndex(Hierarchy, ParticleOwnerComponents[Index]);
910       Объявляет — FTransform Transform = Hierarchy.GetGlobalTransform(BoneIndex);
911       Объявляет — const FVector ParticlePosCS = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace( Particle.Position);
913       Объявляет — const FVector BlendedPosition = FMath::Lerp(Transform.GetLocation(), ParticlePosCS, Alpha);
914       Вызывает Transform.SetLocation(BlendedPosition)
915       Вызывает Hierarchy.SetGlobalTransform(BoneIndex, Transform)
```

<a id="sym-228957"></a>

## FRigDynamicsSolver::ResetPoseFromAnimation

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 922 · function

```
void FRigDynamicsSolver::ResetPoseFromAnimation(const URigHierarchy & Hierarchy)
```

AST · строки 922–941

```
924 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
925 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
927   Объявляет — RigParticleSimulation::FParticleInfo& Info = SimulationState.ParticleInfos[Index];
928   Объявляет — RigParticleSimulation::FParticle& Particle = SimulationState.Particles[Index];
930   Объявляет — const FTransform GlobalTM = GetGlobalTransform(Hierarchy, ParticleOwnerComponents[Index]);
932   Записывает в Info.TargetPosition значение SimulationSpaceState.ConvertComponentSpacePositionToSimSpace(GlobalTM.GetLocation())
932   Операция — ;
933   Записывает в Info.PreviousTargetPosition значение Info.TargetPosition
934   Записывает в Info.TargetVelocity значение FSimVector::ZeroVector
936   Записывает в Particle.Position значение Info.TargetPosition
937   Записывает в Particle.PrevPosition значение Info.TargetPosition
940 Записывает в SimulationState.PrevStepTime значение 0.0f
```

<a id="sym-228958"></a>

## FRigDynamicsSolver::AnyKinematicExceedsSpeed

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 944 · function

```
bool FRigDynamicsSolver::AnyKinematicExceedsSpeed(const float Threshold) const
```

AST · строки 944–962

```
946 Объявляет — const double ThresholdSq = double(Threshold) * double(Threshold);
947 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
948 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
950   Объявляет — const RigParticleSimulation::FParticle& Particle = SimulationState.Particles[Index];
951   Если (Particle.InvMass != 0.0f)
953     Переходит к следующей итерации — continue;
955   Объявляет — const RigParticleSimulation::FParticleInfo& Info = SimulationState.ParticleInfos[Index];
956   Если (double(Info.TargetVelocity.SizeSquared()) > ThresholdSq)
958     Возвращает true
961 Возвращает false
```

<a id="sym-228959"></a>

## FRigDynamicsSolver::AnyParticleExceedsDistanceFromOrigin

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 965 · function

```
bool FRigDynamicsSolver::AnyParticleExceedsDistanceFromOrigin(const float Threshold) const
```

AST · строки 965–978

```
967 Объявляет — const double ThresholdSq = double(Threshold) * double(Threshold);
968 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
969 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
971   Объявляет — const RigParticleSimulation::FParticle& Particle = SimulationState.Particles[Index];
972   Если (double(Particle.Position.SizeSquared()) > ThresholdSq)
974     Возвращает true
977 Возвращает false
```

<a id="sym-228960"></a>

## FRigDynamicsSolver::ClearParticlePendingForces

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 981 · function

```
void FRigDynamicsSolver::ClearParticlePendingForces(URigHierarchy & Hierarchy)
```

AST · строки 981–990

```
983 Перебор — for (FCachedRigComponent& Cached : ParticleOwnerComponents)
985   Если (FRigDynamicsParticleComponent* PC = GetParticle(Hierarchy, Cached))
987     Вызывает PC->PendingForces.Reset()
```

<a id="sym-228961"></a>

## FRigDynamicsSolver::AddFieldForcesToParticles

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 993 · function

```
void FRigDynamicsSolver::AddFieldForcesToParticles(URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const ERigDynamicsSimulationSpace FieldSpace,const FTransform & FieldTransform,const EPhysicsControlForceType Type,const float RadialForce,const FRichCurve * RadialMultiplier,const FVector & LinearForceDirection,const float LinearForce,const FRichCurve * LinearMultiplier,const FVector & RotationalForceAxis,const float RotationalForce,const FRichCurve * RotationalMultiplier,FRigVMDrawInterface * DrawInterface,const bool bDrawDebug,const float DebugForceScale)
```

AST · строки 993–1090

```
1011 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
1014 Объявляет — const FVector Radii = FieldTransform.GetScale3D();
1015 Если (Radii.X < KINDA_SMALL_NUMBER || Radii.Y < KINDA_SMALL_NUMBER || Radii.Z < KINDA_SMALL_NUMBER)
1017   Завершает вызов без значения
1021 Объявляет — FTransform FieldCompTM;
1022 Выбор ветви — switch (FieldSpace)
1024   Ветка ERigDynamicsSimulationSpace::World
1025     Записывает в FieldCompTM значение FieldTransform.GetRelativeTransform(SimulationSpaceState.GetComponentTM())
1026     Выходит из ближайшего цикла или switch — break;
1027   Ветка ERigDynamicsSimulationSpace::Component
1028     Записывает в FieldCompTM значение FieldTransform
1029     Выходит из ближайшего цикла или switch — break;
1030   Ветка ERigDynamicsSimulationSpace::SpaceBone
1031     Записывает в FieldCompTM значение FieldTransform * Hierarchy.GetGlobalTransform(SolverComponent.Settings.SpaceBone)
1032     Выходит из ближайшего цикла или switch — break;
1034 Объявляет — const FQuat FieldCompRotation = FieldCompTM.GetRotation();
1038 Объявляет — const FVector LinearDirLocal = LinearForceDirection.GetSafeNormal();
1040 Объявляет — auto EvalCurve = [](const FRichCurve* Curve, float X) { return Curve ? Curve->Eval(X, 1.0f) : 1.0f; };
1045 Объявляет — const bool bDraw = ShouldDrawForceFieldDebug(bDrawDebug) && DrawInterface != nullptr;
1046 Объявляет — const float EffectiveDebugForceScale = GetForceFieldDebugScale(DebugForceScale);
1047 Если (bDraw)
1049   Вызывает DrawForceFieldEllipsoid(DrawInterface, FieldCompTM, Radii)
1053 Цикл — for (int32 i = 0; i < NumParticles; ++i)
1055   Объявляет — const FVector ParticleCompPos = SimulationSpaceState.ConvertSimSpacePositionToComponentSpace(SimulationState.Particles[i].Position);
1058   Объявляет — const FVector ParticleLocal = FieldCompTM.InverseTransformPositionNoScale(ParticleCompPos);
1060   Объявляет — const FVector ParticleNorm(ParticleLocal.X / Radii.X, ParticleLocal.Y / Radii.Y, ParticleLocal.Z / Radii.Z);
1061   Объявляет — const float RadiusFraction = static_cast<float>(ParticleNorm.Size());
1062   Если (RadiusFraction > 1.0f)
1064     Переходит к следующей итерации — continue;
1068   Объявляет — const FVector RadialDir = ParticleLocal.GetSafeNormal();
1069   Объявляет — const FVector RadialContrib = RadialDir * (RadialForce * EvalCurve(RadialMultiplier, RadiusFraction));
1071   Объявляет — const FVector LinearContrib = LinearDirLocal * (LinearForce * EvalCurve(LinearMultiplier, RadiusFraction));
1074   Объявляет — const FVector Tangent = FVector::CrossProduct(RotationalForceAxis, ParticleLocal).GetSafeNormal();
1075   Объявляет — const FVector RotContrib = Tangent * (RotationalForce * EvalCurve(RotationalMultiplier, RadiusFraction));
1077   Объявляет — const FVector ForceLocal = RadialContrib + LinearContrib + RotContrib;
1078   Объявляет — const FVector ForceComp = FieldCompRotation.RotateVector(ForceLocal);
1080   Если (FRigDynamicsParticleComponent* PC = GetParticle(Hierarchy, ParticleOwnerComponents[i]))
1082     Вызывает PC->PendingForces.Emplace(ForceComp, EPhysicsControlSpace::Component, Type)
1085   Если (bDraw)
1087     Вызывает DrawForceFieldArrow(DrawInterface, ParticleCompPos, ForceComp * EffectiveDebugForceScale)
```

<a id="sym-228962"></a>

## FRigDynamicsSolver::AddFieldForcesToParticles::__anon8d5042770202

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 1041 · function

```
FRigDynamicsSolver::AddFieldForcesToParticles::__anon8d5042770202(const FRichCurve* Curve, float X)
```

Лямбда AST · строки 1041–1043

```
1040 Захват лямбды — []
1042 Возвращает Curve ? Curve->Eval(X, 1.0f) : 1.0f
```

<a id="sym-228963"></a>

## FRigDynamicsSolver::TrackParticlePositions

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 1093 · function

```
void FRigDynamicsSolver::TrackParticlePositions(const URigHierarchy & Hierarchy,const float DeltaTime)
```

AST · строки 1093–1116

```
1096 Вызывает check (DeltaTime > 0.0f)
1097 Объявляет — const float InvDeltaTime = 1.0f / DeltaTime;
1099 Объявляет — const int32 NumParticles = SimulationState.Particles.Num();
1100 Цикл — for (int32 Index = 0; Index < NumParticles; ++Index)
1102   Объявляет — RigParticleSimulation::FParticleInfo& Info = SimulationState.ParticleInfos[Index];
1103   Объявляет — RigParticleSimulation::FParticle& Particle = SimulationState.Particles[Index];
1105   Объявляет — const FTransform GlobalTM = GetGlobalTransform(Hierarchy, ParticleOwnerComponents[Index]);
1107   Записывает в Info.PreviousTargetPosition значение Info.TargetPosition
1108   Записывает в Info.TargetPosition значение SimulationSpaceState.ConvertComponentSpacePositionToSimSpace(GlobalTM.GetLocation())
1109   Записывает в Info.TargetVelocity значение (Info.TargetPosition - Info.PreviousTargetPosition) * InvDeltaTime
1111   Записывает в Particle.PrevPosition значение Particle.Position
1112   Записывает в Particle.Position значение Info.TargetPosition
1115 Записывает в SimulationState.PrevStepTime значение DeltaTime
```

<a id="sym-228964"></a>

## FRigDynamicsSolver::UpdateSimulationSpaceStateTransforms

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 1119 · function

```
void FRigDynamicsSolver::UpdateSimulationSpaceStateTransforms(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const float DeltaTime,FRigDynamicsSimulationSpaceState & OutState,const bool bReset)
```

AST · строки 1119–1166

```
1127 Объявляет — const FRigDynamicsSolverSettings& SolverSettings = SolverComponent.Settings;
1129 Объявляет — FTransform ComponentTM = ExecuteContext.GetToWorldSpaceTransform();
1131 Объявляет — FTransform SimulationSpaceTM;
1132 Выбор ветви — switch (SolverSettings.SimulationSpace)
1134   Ветка ERigDynamicsSimulationSpace::World
1137     Выходит из ближайшего цикла или switch — break;
1139   Ветка ERigDynamicsSimulationSpace::Component
1141     Записывает в SimulationSpaceTM значение ComponentTM
1142     Выходит из ближайшего цикла или switch — break;
1144   Ветка ERigDynamicsSimulationSpace::SpaceBone
1146     Если (SolverSettings.SpaceBone.IsValid())
1148       Записывает в SimulationSpaceTM значение Hierarchy.GetGlobalTransform(SolverSettings.SpaceBone) * ComponentTM
1150     Иначе
1152       Записывает в SimulationSpaceTM значение ComponentTM
1154     Выходит из ближайшего цикла или switch — break;
1158 Если (bReset)
1160   Вызывает OutState.Reset(ComponentTM, SimulationSpaceTM)
1162 Иначе
1164   Вызывает OutState.Update(SolverComponent.TeleportDetection, ComponentTM, SimulationSpaceTM, DeltaTime)
```

<a id="sym-228965"></a>

## FRigDynamicsSolver::StepSimulation

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.cpp, строка 1169 · function

```
void FRigDynamicsSolver::StepSimulation(const FRigVMExecuteContext & ExecuteContext,URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const AActor * OwningActorPtr,const float DeltaTimeOverride,const float SimulationSpaceDeltaTimeOverride,const float Alpha,const bool bTrackVelocitiesDuringPassThrough)
```

AST · строки 1169–1338

```
1179 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RigDynamics_StepSimulation)
1181 Объявляет — float DeltaTime = ExecuteContext.GetDeltaTime();
1182 Если (DeltaTimeOverride > 0.0f)
1184   Записывает в DeltaTime значение DeltaTimeOverride
1186 Иначе
1186   Если (DeltaTimeOverride < 0.0f)
1188     Записывает в DeltaTime значение 0.0f
1191 Объявляет — float SimulationSpaceDeltaTime = DeltaTime;
1192 Если (SimulationSpaceDeltaTimeOverride > 0.0f)
1194   Записывает в SimulationSpaceDeltaTime значение SimulationSpaceDeltaTimeOverride
1200 Объявляет — const double CurrentAbsoluteTime = ExecuteContext.GetAbsoluteTime();
1201 Объявляет — const double PreviousAbsoluteTime = LastEvaluationAbsoluteTime;
1202 Записывает в LastEvaluationAbsoluteTime значение CurrentAbsoluteTime
1205 Если (Alpha <= 0.0f)
1207   Если (bTrackVelocitiesDuringPassThrough)
1213     Если (DeltaTime > 0.0f)
1217       Если (bNeedToInstantiate)
1219         Вызывает Instantiate(ExecuteContext, Hierarchy, SolverComponent)
1221       Вызывает UpdateSimulationSpaceStateTransforms( ExecuteContext, Hierarchy, SolverComponent, SimulationSpaceDeltaTime, SimulationSpaceState)
1223       Записывает в SimulationSpaceMotion значение SimulationSpaceState.CalculateMotion( SolverComponent.SpaceMotion, ExecuteContext.GetAbsoluteTime())
1225       Вызывает TrackParticlePositions(Hierarchy, DeltaTime)
1229       Записывает в bNeedToResetPose значение false
1232   Иначе
1232     Если (!bNeedToInstantiate)
1236       Записывает в bNeedToResetPose значение true
1243   Вызывает ClearParticlePendingForces(Hierarchy)
1244   Завершает вызов без значения
1248 Записывает в bKinematicSpeedResetInLastStep значение false
1249 Записывает в bPositionResetInLastStep значение false
1250 Записывает в bEvaluationIntervalResetInLastStep значение false
1252 Если (bNeedToInstantiate)
1254   Вызывает Instantiate(ExecuteContext, Hierarchy, SolverComponent)
1261 Если (SolverComponent.Settings.bResetFromEvaluationInterval && PreviousAbsoluteTime >= 0.0)
1264   Объявляет — double constexpr DeltaTimeMargin = 0.01;
1265   Объявляет — const double Interval = CurrentAbsoluteTime - PreviousAbsoluteTime;
1266   Если (Interval > SolverComponent.Settings.EvaluationIntervalThresholdForReset && Interval > (DeltaTime + DeltaTimeMargin))
1269     Вызывает UE_LOGF(LogRigDynamics, Log, "Evaluation interval %f triggered reset", Interval)
1270     Записывает в bNeedToResetPose значение true
1271     Записывает в bEvaluationIntervalResetInLastStep значение true
1275 Если (bNeedToResetPose)
1279   Вызывает UpdateSimulationSpaceStateTransforms( ExecuteContext, Hierarchy, SolverComponent, 0.0f, SimulationSpaceState, /*bReset=*/true)
1281   Вызывает ResetPoseFromAnimation(Hierarchy)
1282   Записывает в bNeedToResetPose значение false
1285 Вызывает UpdateSimulationSpaceStateTransforms( ExecuteContext, Hierarchy, SolverComponent, SimulationSpaceDeltaTime, SimulationSpaceState)
1288 Записывает в SimulationSpaceMotion значение SimulationSpaceState.CalculateMotion( SolverComponent.SpaceMotion, ExecuteContext.GetAbsoluteTime())
1291 Объявляет — const FRigDynamicsSolverSettings& SolverSettings = SolverComponent.Settings;
1292 Объявляет — RigParticleSimulation::FSolverSettings ParticleSolverSettings;
1293 Записывает в ParticleSolverSettings.Gravity значение SimulationSpaceState.ConvertWorldVectorToSimSpace(SolverSettings.Gravity)
1294 Записывает в ParticleSolverSettings.NumIterations значение SolverSettings.NumIterations
1295 Записывает в ParticleSolverSettings.NumConstraintSubIterations значение SolverSettings.NumConstraintSubIterations
1296 Записывает в ParticleSolverSettings.MaxTimeStep значение CVarControlRigDynamicsMaxTimeStepOverride.GetValueOnAnyThread() < 0 ? SolverSettings.MaxTimeStep : CVarControlRigDynamicsMaxTimeStepOverride.GetValueOnAnyThread()
1298 Записывает в ParticleSolverSettings.MaxNumSteps значение CVarControlRigDynamicsMaxNumStepsOverride.GetValueOnAnyThread() < 0 ? SolverSettings.MaxNumSteps : CVarControlRigDynamicsMaxNumStepsOverride.GetValueOnAnyThread()
1301 Если (DeltaTime > 0.0f)
1303   Вызывает UpdatePreDynamics(Hierarchy, SolverComponent, DeltaTime)
1308   Если (SolverSettings.bResetFromKinematicSpeed && AnyKinematicExceedsSpeed(SolverSettings.KinematicSpeedThresholdForReset))
1311     Вызывает UE_LOGF(LogRigDynamics, Log, "Kinematic speed triggered reset")
1312     Вызывает ResetPoseFromAnimation(Hierarchy)
1313     Записывает в bKinematicSpeedResetInLastStep значение true
1316   Вызывает RigParticleSimulation::Simulate(SimulationState, ParticleSolverSettings, SimulationSpaceMotion, DeltaTime)
1320   Если (SolverSettings.bResetFromPosition && AnyParticleExceedsDistanceFromOrigin(SolverSettings.PositionThresholdForReset))
1323     Вызывает UE_LOGF(LogRigDynamics, Log, "Distance from origin triggered reset")
1324     Вызывает ResetPoseFromAnimation(Hierarchy)
1325     Записывает в bPositionResetInLastStep значение true
1328 Иначе
1333   Вызывает ClearParticlePendingForces(Hierarchy)
1337 Вызывает UpdatePostDynamics(Hierarchy, SolverComponent, Alpha)
```

<a id="sym-228966"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigDynamics,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-228967"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigDynamics,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-228968"></a>

## RigDynamicsShouldVisualize

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 32 · prototype

```
bool RigDynamicsShouldVisualize(const FRigDynamicsVisualizationSettings & VisualizationSettings)
```

[Разбор связанной реализации](symbols-0230.md#sym-229018)

Комментарий исходника

```
======================================================================================================================
True if any per-element draw would emit geometry OR the per-particle text overlay would draw, given
the rig's bShow flags + ParticleValueDisplay AND the per-element ControlRig.Dynamics.Show*Override
& ParticleValueDisplayOverride CVars
======================================================================================================================
```

<a id="sym-228969"></a>

## ShouldDrawForceFieldDebug

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 38 · prototype

```
bool ShouldDrawForceFieldDebug(bool SettingsValue)
```

Комментарий исходника

```
======================================================================================================================
Returns the effective per-call bDrawDebug for the force-field node, after applying the
ControlRig.Dynamics.ShowForceFieldsOverride CVar (-1 = use SettingsValue, 0/1 = force).
======================================================================================================================
```

<a id="sym-228970"></a>

## GetForceFieldDebugScale

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 44 · prototype

```
float GetForceFieldDebugScale(float SettingsValue)
```

Комментарий исходника

```
======================================================================================================================
Returns the effective DebugForceScale for the force-field node, after applying the
ControlRig.Dynamics.ForceFieldDebugScaleOverride CVar (negative = use SettingsValue).
======================================================================================================================
```

<a id="sym-228971"></a>

## DrawForceFieldEllipsoid

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 51 · prototype

```
void DrawForceFieldEllipsoid(FRigVMDrawInterface * DI,const FTransform & Pose,const FVector & Radii,float Thickness=0.0f,int32 Detail=24)
```

[Разбор связанной реализации](symbols-0230.md#sym-229026)

Комментарий исходника

```
======================================================================================================================
Traces three orthogonal ellipses (XY/YZ/XZ planes in the pose's local frame) using DrawLineStrip.
Detail is per-ring segment count. No-op if DI is null or the ControlRig.Dynamics.AllowVisualization
CVar is disabled.
======================================================================================================================
```

<a id="sym-228972"></a>

## DrawForceFieldArrow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 59 · prototype

```
void DrawForceFieldArrow(FRigVMDrawInterface * DI,const FVector & Origin,const FVector & Vector,float Thickness=0.0f)
```

[Разбор связанной реализации](symbols-0230.md#sym-229027)

Комментарий исходника

```
======================================================================================================================
Draws an arrow from Origin along Vector (Vector is in the same component space as Origin). Barbs
scale with arrow length. No-op if DI is null, the CVar is disabled, or Vector is near-zero.
======================================================================================================================
```

<a id="sym-228973"></a>

## FRigDynamicsSolver::FRigDynamicsSolver

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 70 · prototype

```
FRigDynamicsSolver::FRigDynamicsSolver(const FName InOwnerName)
```

[Разбор связанной реализации](symbols-0229.md#sym-228938)

<a id="sym-228974"></a>

## FRigDynamicsSolver::Instantiate

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 73 · prototype

```
void FRigDynamicsSolver::Instantiate(const FRigVMExecuteContext & ExecuteContext,const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent)
```

[Разбор связанной реализации](symbols-0229.md#sym-228943)

Комментарий исходника

```
This will initialise/create the simulation and then create everything we need in it.
```

<a id="sym-228975"></a>

## FRigDynamicsSolver::StepSimulation

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 82 · prototype

```
void FRigDynamicsSolver::StepSimulation(const FRigVMExecuteContext & ExecuteContext,URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const AActor * OwningActorPtr,const float DeltaTimeOverride,const float SimulationSpaceDeltaTimeOverride,const float Alpha,const bool bTrackVelocitiesDuringPassThrough)
```

[Разбор связанной реализации](symbols-0229.md#sym-228965)

Комментарий исходника

```
Integrates the simulation forwards.
If DeltaTimeOverride is +ve, then that value is used.
If it is zero, then delta time is taken from the execute context
If it is negative, then the simulation isn't stepped.
```

<a id="sym-228976"></a>

## FRigDynamicsSolver::Draw

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 93 · prototype

```
void FRigDynamicsSolver::Draw(FRigVMDrawInterface * DI,const URigHierarchy & Hierarchy,const UWorld * DebugWorld,const FRigDynamicsVisualizationSettings & VisualizationSettings) const
```

[Разбор связанной реализации](symbols-0230.md#sym-229025)

Комментарий исходника

```
Draws shapes etc.
```

<a id="sym-228977"></a>

## FRigDynamicsSolver::GetSimulationSpaceState

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 101 · function

```
const FRigDynamicsSimulationSpaceState & FRigDynamicsSolver::GetSimulationSpaceState() const
```

Границы Ctags · строки 101–101

```
101 Возвращает SimulationSpaceState
```

<a id="sym-228978"></a>

## FRigDynamicsSolver::AddFieldForcesToParticles

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 109 · prototype

```
void FRigDynamicsSolver::AddFieldForcesToParticles(URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const ERigDynamicsSimulationSpace FieldSpace,const FTransform & FieldTransform,const EPhysicsControlForceType Type,const float RadialForce,const FRichCurve * RadialMultiplier,const FVector & LinearForceDirection,const float LinearForce,const FRichCurve * LinearMultiplier,const FVector & RotationalForceAxis,const float RotationalForce,const FRichCurve * RotationalMultiplier,FRigVMDrawInterface * DrawInterface,const bool bDrawDebug,const float DebugForceScale)
```

[Разбор связанной реализации](symbols-0229.md#sym-228961)

Комментарий исходника

```
Adds a per-particle FRigDynamicsParticleForce on every simulated particle that lies inside
the given ellipsoidal field, computed from a radial + linear + rotational contribution shaped
by the supplied per-radius-fraction curves. The field's transform's translation+rotation
gives the ellipsoid centre and orientation. The transform's scale gives the per-axis radii.
Particles outside the ellipsoid are not affected. Passing nullptr for any curve makes that
contribution a flat 1.0.
```

<a id="sym-228979"></a>

## FRigDynamicsSolver::WasKinematicSpeedResetInLastStep

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 128 · function

```
bool FRigDynamicsSolver::WasKinematicSpeedResetInLastStep() const
```

AST · строки 128–128

```
128 Возвращает bKinematicSpeedResetInLastStep
```

<a id="sym-228980"></a>

## FRigDynamicsSolver::WasPositionResetInLastStep

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 131 · function

```
bool FRigDynamicsSolver::WasPositionResetInLastStep() const
```

AST · строки 131–131

```
131 Возвращает bPositionResetInLastStep
```

<a id="sym-228981"></a>

## FRigDynamicsSolver::WasEvaluationIntervalResetInLastStep

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 136 · function

```
bool FRigDynamicsSolver::WasEvaluationIntervalResetInLastStep() const
```

AST · строки 136–136

```
136 Возвращает bEvaluationIntervalResetInLastStep
```

<a id="sym-228982"></a>

## FRigDynamicsSolver::GetParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 140 · prototype

```
int32 FRigDynamicsSolver::GetParticleIndexSlow(const FRigBaseElement & Element,const URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228940)

Комментарий исходника

```
Returns the index into ComponentInfos/Particles for the given element, or INDEX_NONE
```

<a id="sym-228983"></a>

## FRigDynamicsSolver::GetParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 143 · prototype

```
int32 FRigDynamicsSolver::GetParticleIndexSlow(const FRigComponentKey & ComponentKey) const
```

[Разбор связанной реализации](symbols-0229.md#sym-228939)

Комментарий исходника

```
Returns the index into ComponentInfos/Particles for the given element, or INDEX_NONE
```

<a id="sym-228984"></a>

## FRigDynamicsSolver::GetParentParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 146 · prototype

```
int32 FRigDynamicsSolver::GetParentParticleIndexSlow(const FRigBaseElement & Element,const URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228941)

Комментарий исходника

```
Returns the index into ComponentInfos/Particles for the parent of the given element, or INDEX_NONE
```

<a id="sym-228985"></a>

## FRigDynamicsSolver::GetParentParticleIndexSlow

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 149 · prototype

```
int32 FRigDynamicsSolver::GetParentParticleIndexSlow(int32 ParticleIndex,const URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228942)

Комментарий исходника

```
Returns the index into ComponentInfos/Particles for the parent of the given particle, or INDEX_NONE
```

<a id="sym-228986"></a>

## FRigDynamicsSolver::UpdatePreDynamics

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 154 · prototype

```
void FRigDynamicsSolver::UpdatePreDynamics(URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,float DeltaTime)
```

[Разбор связанной реализации](symbols-0229.md#sym-228955)

Комментарий исходника

```
This will runs an update prior to the simulation update - e.g. read from the hierarchy target
positions etc. Requires DeltaTime > 0. Hierarchy is non-const because the pending forces need
to be cleared from the particle components' arrays.
```

<a id="sym-228987"></a>

## FRigDynamicsSolver::ClearParticlePendingForces

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 160 · prototype

```
void FRigDynamicsSolver::ClearParticlePendingForces(URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228960)

Комментарий исходника

```
Discards every particle's pending force queue without applying any of it. Called from
StepSimulation on paths where UpdatePreDynamics will not run (pass-through frames, or frames
with DeltaTime <= 0) so that queued forces do not accumulate into the next simulating frame.
```

<a id="sym-228988"></a>

## FRigDynamicsSolver::UpdatePostDynamics

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 163 · prototype

```
void FRigDynamicsSolver::UpdatePostDynamics(URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,float Alpha)
```

[Разбор связанной реализации](symbols-0229.md#sym-228956)

Комментарий исходника

```
This will read back from the simulation into the hierarchy
```

<a id="sym-228989"></a>

## FRigDynamicsSolver::TrackParticlePositions

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 168 · prototype

```
void FRigDynamicsSolver::TrackParticlePositions(const URigHierarchy & Hierarchy,float DeltaTime)
```

[Разбор связанной реализации](symbols-0229.md#sym-228963)

Комментарий исходника

```
Lightweight position tracking for pass-through mode (Alpha <= 0). Snaps particles to their
hierarchy targets so that implicit Verlet velocities remain valid for smooth resume. Requires
DeltaTime > 0.
```

<a id="sym-228990"></a>

## FRigDynamicsSolver::ResetPoseFromAnimation

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 173 · prototype

```
void FRigDynamicsSolver::ResetPoseFromAnimation(const URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228957)

Комментарий исходника

```
Snaps all particles to the current animation pose with zero velocity. Used when resuming
from a non-tracking pass-through, or after a reset. Assumes the simulation space state
has already been reset/updated for coordinate conversion.
```

<a id="sym-228991"></a>

## FRigDynamicsSolver::InstantiateColliders

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 176 · prototype

```
void FRigDynamicsSolver::InstantiateColliders(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const FRigDynamicsSimulationSpaceState & SpaceState)
```

[Разбор связанной реализации](symbols-0229.md#sym-228944)

Комментарий исходника

```
Instantiate helpers, called by Instantiate() in order.
```

<a id="sym-228992"></a>

## FRigDynamicsSolver::InstantiateConfiners

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 183 · prototype

```
void FRigDynamicsSolver::InstantiateConfiners(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const FRigDynamicsSimulationSpaceState & SpaceState)
```

[Разбор связанной реализации](symbols-0229.md#sym-228945)

Комментарий исходника

```
Mirrors InstantiateColliders for confiners. Must run before InstantiateParticles so that
particles can resolve their Confiners keys into simulation-state indices.
```

<a id="sym-228993"></a>

## FRigDynamicsSolver::InstantiateParticles

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 188 · prototype

```
void FRigDynamicsSolver::InstantiateParticles(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent,const FRigDynamicsSimulationSpaceState & SpaceState)
```

[Разбор связанной реализации](symbols-0229.md#sym-228946)

<a id="sym-228994"></a>

## FRigDynamicsSolver::ComputeParticleParents

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 196 · prototype

```
void FRigDynamicsSolver::ComputeParticleParents(const URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228947)

Комментарий исходника

```
Resolves each particle's parent particle index (walking the hierarchy), sets NumChildren
and bParentParticleIsDirectParent on the parent info, and forces root-most particles to
kinematic. Runs before SortParticles.
```

<a id="sym-228995"></a>

## FRigDynamicsSolver::SortParticles

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 201 · prototype

```
void FRigDynamicsSolver::SortParticles()
```

[Разбор связанной реализации](symbols-0229.md#sym-228948)

Комментарий исходника

```
Root-to-leaf BFS sort of particles, with remapping of the solver-owned parallel arrays
(ParticleTargetTMs, ParticleOwnerComponents). Constraint / cone-limit / collision indices
inside SimulationState are remapped by SortParticlesRootToLeaf itself.
```

<a id="sym-228996"></a>

## FRigDynamicsSolver::SetParticlesNoCollision

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 205 · prototype

```
void FRigDynamicsSolver::SetParticlesNoCollision(const URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228949)

Комментарий исходника

```
Post-sort: auto-disables collision between a particle and any collider on the same element
or the parent element, and resolves the user-specified particle-to-particle collision pairs.
```

<a id="sym-228997"></a>

## FRigDynamicsSolver::InstantiateSkeletalConstraints

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 209 · prototype

```
void FRigDynamicsSolver::InstantiateSkeletalConstraints(const URigHierarchy & Hierarchy)
```

[Разбор связанной реализации](symbols-0229.md#sym-228950)

Комментарий исходника

```
Creates one skeletal distance constraint per non-root particle (between the particle and
its parent particle). Constraint indices are in post-sort order.
```

<a id="sym-228998"></a>

## FRigDynamicsSolver::InstantiateDistanceConstraints

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 212 · prototype

```
void FRigDynamicsSolver::InstantiateDistanceConstraints(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent)
```

[Разбор связанной реализации](symbols-0229.md#sym-228951)

Комментарий исходника

```
Creates user-defined hard and soft distance constraints from the solver component.
```

<a id="sym-228999"></a>

## FRigDynamicsSolver::InstantiateConeLimits

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 216 · prototype

```
void FRigDynamicsSolver::InstantiateConeLimits(const URigHierarchy & Hierarchy,const FRigDynamicsSolverComponent & SolverComponent)
```

[Разбор связанной реализации](symbols-0229.md#sym-228952)

Комментарий исходника

```
Creates user-defined cone limits from the solver component.
```

<a id="sym-229000"></a>

## FRigDynamicsSolver::SortConeLimits

Plugins/Experimental/ControlRigDynamics/Source/ControlRigDynamics/Private/RigDynamicsSolver.h, строка 220 · prototype

```
void FRigDynamicsSolver::SortConeLimits()
```

[Разбор связанной реализации](symbols-0229.md#sym-228953)

Комментарий исходника

```
Sorts cone limits by child index (root-to-leaf) for better iterative convergence.
```

