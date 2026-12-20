# Записи 686001–687000

[По модулям](README.md) · [Предыдущий том](symbols-0686.md) · [Следующий том](symbols-0688.md)

<a id="sym-686001"></a>

## Metasound::Frontend::DocumentTransform::__anon7047544e0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 32 · function

```
Metasound::Frontend::DocumentTransform::__anon7047544e0102(const FNodeHandle&)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает FText()
```

<a id="sym-686002"></a>

## Metasound::Frontend::DocumentTransform::GetVersioningLoggingEnabled

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 34 · function

```
bool Metasound::Frontend::DocumentTransform::GetVersioningLoggingEnabled()
```

AST · строки 34–37

```
36 Возвращает bVersioningLoggingEnabled
```

<a id="sym-686003"></a>

## Metasound::Frontend::DocumentTransform::SetVersioningLoggingEnabled

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 39 · function

```
void Metasound::Frontend::DocumentTransform::SetVersioningLoggingEnabled(bool bEnabled)
```

Выполняет присваивание bVersioningLoggingEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в bVersioningLoggingEnabled значение bEnabled
```

<a id="sym-686004"></a>

## Metasound::Frontend::DocumentTransform::RegisterNodeDisplayNameProjection

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 44 · function

```
void Metasound::Frontend::DocumentTransform::RegisterNodeDisplayNameProjection(FGetNodeDisplayNameProjection && InNameProjection)
```

AST · строки 44–47

```
46 Записывает в NodeDisplayNameProjection значение MoveTemp(InNameProjection)
```

<a id="sym-686005"></a>

## Metasound::Frontend::DocumentTransform::GetNodeDisplayNameProjection

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 49 · function

```
FGetNodeDisplayNameProjectionRef Metasound::Frontend::DocumentTransform::GetNodeDisplayNameProjection()
```

AST · строки 49–52

```
51 Возвращает NodeDisplayNameProjection
```

<a id="sym-686006"></a>

## Metasound::Frontend::IDocumentTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 56 · function

```
bool Metasound::Frontend::IDocumentTransform::Transform(FMetasoundFrontendDocument & InOutDocument) const
```

AST · строки 56–60

```
58 Объявляет — FDocumentAccessPtr DocAccessPtr = MakeAccessPtr<FDocumentAccessPtr>(InOutDocument.AccessPoint, InOutDocument);
59 Возвращает Transform(FDocumentController::CreateDocumentHandle(DocAccessPtr))
```

<a id="sym-686007"></a>

## Metasound::Frontend::INodeTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 62 · function

```
bool Metasound::Frontend::INodeTransform::Transform(const FGuid & InNodeID,FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-686008"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 67 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces(const TArray<FMetasoundFrontendInterface> & InInterfacesToRemove,const TArray<FMetasoundFrontendInterface> & InInterfacesToAdd)
```

AST · строки 67–72

```
68 Инициализирует — : InterfacesToRemove(InInterfacesToRemove) , InterfacesToAdd(InInterfacesToAdd)
71 Вызывает Init()
```

<a id="sym-686009"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 74 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces(const TArray<FMetasoundFrontendVersion> & InInterfaceVersionsToRemove,const TArray<FMetasoundFrontendVersion> & InInterfaceVersionsToAdd)
```

AST · строки 74–99

```
76 Вызывает Algo::Transform(InInterfaceVersionsToRemove, InterfacesToRemove, [](const FMetasoundFrontendVersion& Version) { FMetasoundFrontendInterface Interface; const bool bFromInterfaceFound = IInterfaceRegistry::Get().FindInterface(Version, Interface); if (!ensureAlways(bFromInterfaceFound)) { METASOUND_VERSIONING_LOG(Error, TEXT("Failed to find interface '%s' to remove"), *Version.ToString()); } return Interface; })
87 Вызывает Algo::Transform(InInterfaceVersionsToAdd, InterfacesToAdd, [](const FMetasoundFrontendVersion& Version) { FMetasoundFrontendInterface Interface; const bool bToInterfaceFound = IInterfaceRegistry::Get().FindInterface(Version, Interface); if (!ensureAlways(bToInterfaceFound)) { METASOUND_VERSIONING_LOG(Error, TEXT("Failed to find interface '%s' to add"), *Version.ToString()); } return Interface; })
98 Вызывает Init()
```

<a id="sym-686010"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces::__anon7047544e0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 77 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces::__anon7047544e0202(const FMetasoundFrontendVersion& Version)
```

Лямбда AST · строки 77–85

```
76 Захват лямбды — []
78 Объявляет — FMetasoundFrontendInterface Interface;
79 Объявляет — const bool bFromInterfaceFound = IInterfaceRegistry::Get().FindInterface(Version, Interface);
80 Если (!ensureAlways(bFromInterfaceFound))
82   Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Failed to find interface '%s' to remove"), *Version.ToString())
84 Возвращает Interface
```

<a id="sym-686011"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces::__anon7047544e0302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 88 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::FModifyRootGraphInterfaces::__anon7047544e0302(const FMetasoundFrontendVersion& Version)
```

Лямбда AST · строки 88–96

```
87 Захват лямбды — []
89 Объявляет — FMetasoundFrontendInterface Interface;
90 Объявляет — const bool bToInterfaceFound = IInterfaceRegistry::Get().FindInterface(Version, Interface);
91 Если (!ensureAlways(bToInterfaceFound))
93   Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Failed to find interface '%s' to add"), *Version.ToString())
95 Возвращает Interface
```

<a id="sym-686012"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::SetDefaultNodeLocations

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 102 · function

```
void Metasound::Frontend::FModifyRootGraphInterfaces::SetDefaultNodeLocations(bool bInSetDefaultNodeLocations)
```

Выполняет присваивание bSetDefaultNodeLocations из bInSetDefaultNodeLocations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в bSetDefaultNodeLocations значение bInSetDefaultNodeLocations
```

<a id="sym-686013"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::SetNamePairingFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 108 · function

```
void Metasound::Frontend::FModifyRootGraphInterfaces::SetNamePairingFunction(const TFunction<bool (FName,FName)> & InNamePairingFunction)
```

Передаёт управление Init с аргументами &InNamePairingFunction. Сам вызов записан как отдельная инструкция.

AST · строки 108–112

```
111 Вызывает Init(&InNamePairingFunction)
```

<a id="sym-686014"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::AddMissingVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 114 · function

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::AddMissingVertices(FGraphHandle GraphHandle) const
```

AST · строки 114–129

```
116 Перебор — for (const FInputData& InputData : InputsToAdd)
118   Объявляет — const FMetasoundFrontendClassInput& InputToAdd = InputData.Input;
119   Вызывает GraphHandle->AddInputVertex(InputToAdd)
122 Перебор — for (const FOutputData& OutputData : OutputsToAdd)
124   Объявляет — const FMetasoundFrontendClassOutput& OutputToAdd = OutputData.Output;
125   Вызывает GraphHandle->AddOutputVertex(OutputToAdd)
128 Возвращает !InputsToAdd.IsEmpty() || !OutputsToAdd.IsEmpty()
```

<a id="sym-686015"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Init

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 131 · function

```
void Metasound::Frontend::FModifyRootGraphInterfaces::Init(const TFunction<bool (FName,FName)> * InNamePairingFunction)
```

AST · строки 131–240

```
133 Вызывает InputsToRemove.Reset()
134 Вызывает InputsToAdd.Reset()
135 Вызывает OutputsToRemove.Reset()
136 Вызывает OutputsToAdd.Reset()
137 Вызывает PairedInputs.Reset()
138 Вызывает PairedOutputs.Reset()
140 Перебор — for (const FMetasoundFrontendInterface& FromInterface : InterfacesToRemove)
142   Вызывает InputsToRemove.Append(FromInterface.Inputs)
143   Вызывает OutputsToRemove.Append(FromInterface.Outputs)
148 Перебор — for (const FMetasoundFrontendInterface& ToInterface : InterfacesToAdd)
150   Объявляет — TArray<FInputData> NewInputDataArray;
151   Перебор — for (const FMetasoundFrontendClassInput& Input : ToInterface.Inputs)
153     Объявляет — FInputData NewData;
154     Записывает в NewData.Input значение Input
155     Записывает в NewData.InputInterface значение &ToInterface
156     Вызывает NewInputDataArray.Add(NewData)
159   Вызывает InputsToAdd.Append(NewInputDataArray)
161   Объявляет — TArray<FOutputData> NewOutputDataArray;
162   Перебор — for (const FMetasoundFrontendClassOutput& Output : ToInterface.Outputs)
164     Объявляет — FOutputData NewData;
165     Записывает в NewData.Output значение Output
166     Записывает в NewData.OutputInterface значение &ToInterface
167     Вызывает NewOutputDataArray.Add(NewData)
170   Вызывает OutputsToAdd.Append(NewOutputDataArray)
174 Цикл — for (int32 AddIndex = InputsToAdd.Num() - 1; AddIndex >= 0; AddIndex--)
176   Объявляет — const FMetasoundFrontendClassVertex& VertexToAdd = InputsToAdd[AddIndex].Input;
178   Объявляет — const int32 RemoveIndex = InputsToRemove.IndexOfByPredicate([&](const FMetasoundFrontendClassVertex& VertexToRemove) { if (VertexToAdd.TypeName != VertexToRemove.TypeName) { return false; } if (InNamePairingFunction && *InNamePairingFunction) { return (*InNamePairingFunction)(VertexToAdd.Name, VertexToRemove.Name); } FName ParamA; FName ParamB; FName Namespace; VertexToAdd.SplitName(Namespace, ParamA); VertexToRemove.SplitName(Namespace, ParamB); return ParamA == ParamB; });
199   Если (INDEX_NONE != RemoveIndex)
201     Вызывает PairedInputs.Add(FVertexPair{InputsToRemove[RemoveIndex], InputsToAdd[AddIndex].Input})
202     Вызывает InputsToRemove.RemoveAtSwap(RemoveIndex)
203     Вызывает InputsToAdd.RemoveAtSwap(AddIndex)
208 Цикл — for (int32 AddIndex = OutputsToAdd.Num() - 1; AddIndex >= 0; AddIndex--)
210   Объявляет — const FMetasoundFrontendClassVertex& VertexToAdd = OutputsToAdd[AddIndex].Output;
212   Объявляет — const int32 RemoveIndex = OutputsToRemove.IndexOfByPredicate([&](const FMetasoundFrontendClassVertex& VertexToRemove) { if (VertexToAdd.TypeName != VertexToRemove.TypeName) { return false; } if (InNamePairingFunction && *InNamePairingFunction) { return (*InNamePairingFunction)(VertexToAdd.Name, VertexToRemove.Name); } FName ParamA; FName ParamB; FName Namespace; VertexToAdd.SplitName(Namespace, ParamA); VertexToRemove.SplitName(Namespace, ParamB); return ParamA == ParamB; });
233   Если (INDEX_NONE != RemoveIndex)
235     Вызывает PairedOutputs.Add(FVertexPair { OutputsToRemove[RemoveIndex], OutputsToAdd[AddIndex].Output })
236     Вызывает OutputsToRemove.RemoveAtSwap(RemoveIndex)
237     Вызывает OutputsToAdd.RemoveAtSwap(AddIndex)
```

<a id="sym-686016"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Init::__anon7047544e0402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 179 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::Init::__anon7047544e0402(const FMetasoundFrontendClassVertex& VertexToRemove)
```

Лямбда AST · строки 179–197

```
178 Захват лямбды — [&]
180 Если (VertexToAdd.TypeName != VertexToRemove.TypeName)
182   Возвращает false
185 Если (InNamePairingFunction && *InNamePairingFunction)
187   Возвращает (*InNamePairingFunction)(VertexToAdd.Name, VertexToRemove.Name)
190 Объявляет — FName ParamA;
191 Объявляет — FName ParamB;
192 Объявляет — FName Namespace;
193 Вызывает VertexToAdd.SplitName(Namespace, ParamA)
194 Вызывает VertexToRemove.SplitName(Namespace, ParamB)
196 Возвращает ParamA == ParamB
```

<a id="sym-686017"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Init::__anon7047544e0502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 213 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::Init::__anon7047544e0502(const FMetasoundFrontendClassVertex& VertexToRemove)
```

Лямбда AST · строки 213–231

```
212 Захват лямбды — [&]
214 Если (VertexToAdd.TypeName != VertexToRemove.TypeName)
216   Возвращает false
219 Если (InNamePairingFunction && *InNamePairingFunction)
221   Возвращает (*InNamePairingFunction)(VertexToAdd.Name, VertexToRemove.Name)
224 Объявляет — FName ParamA;
225 Объявляет — FName ParamB;
226 Объявляет — FName Namespace;
227 Вызывает VertexToAdd.SplitName(Namespace, ParamA)
228 Вызывает VertexToRemove.SplitName(Namespace, ParamB)
230 Возвращает ParamA == ParamB
```

<a id="sym-686018"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::RemoveUnsupportedVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 242 · function

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::RemoveUnsupportedVertices(FGraphHandle GraphHandle) const
```

AST · строки 242–269

```
245 Перебор — for (const FMetasoundFrontendClassVertex& InputToRemove : InputsToRemove)
247   Если (const FMetasoundFrontendClassInput* ClassInput = GraphHandle->FindClassInputWithName(InputToRemove.Name).Get())
249     Если (FMetasoundFrontendClassInput::IsFunctionalEquivalent(*ClassInput, InputToRemove))
251       Вызывает GraphHandle->RemoveInputVertex(InputToRemove.Name)
257 Перебор — for (const FMetasoundFrontendClassVertex& OutputToRemove : OutputsToRemove)
259   Если (const FMetasoundFrontendClassOutput* ClassOutput = GraphHandle->FindClassOutputWithName(OutputToRemove.Name).Get())
261     Если (FMetasoundFrontendClassOutput::IsFunctionalEquivalent(*ClassOutput, OutputToRemove))
263       Вызывает GraphHandle->RemoveOutputVertex(OutputToRemove.Name)
268 Возвращает !InputsToRemove.IsEmpty() || !OutputsToRemove.IsEmpty()
```

<a id="sym-686019"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::SwapPairedVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 271 · function

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::SwapPairedVertices(FGraphHandle GraphHandle) const
```

AST · строки 271–375

```
273 Перебор — for (const FVertexPair& InputPair : PairedInputs)
275   Объявляет — const FMetasoundFrontendClassVertex& OriginalVertex = InputPair.Get<0>();
276   Объявляет — FMetasoundFrontendClassInput NewVertex = InputPair.Get<1>();
279   Объявляет — TMap<FGuid, FVector2D> Locations;
280   Объявляет — TArray<FInputHandle> ConnectedInputs;
281   Если (const FMetasoundFrontendClassInput* ClassInput = GraphHandle->FindClassInputWithName(OriginalVertex.Name).Get())
283     Если (FMetasoundFrontendVertex::IsFunctionalEquivalent(*ClassInput, OriginalVertex))
285       Объявляет — const FMetasoundFrontendLiteral& DefaultLiteral = ClassInput->FindConstDefaultChecked(Frontend::DefaultPageID);
286       Записывает в NewVertex.FindDefaultChecked(Frontend::DefaultPageID) значение DefaultLiteral
287       Записывает в NewVertex.NodeID значение ClassInput->NodeID
288       Объявляет — FNodeHandle OriginalInputNode = GraphHandle->GetInputNodeWithName(OriginalVertex.Name);
290       Ветка препроцессора — #if WITH_EDITOR
291         Записывает в Locations значение OriginalInputNode->GetNodeStyle().Display.Locations
294       Объявляет — FOutputHandle OriginalInputNodeOutput = OriginalInputNode->GetOutputWithVertexName(OriginalVertex.Name);
295       Записывает в ConnectedInputs значение OriginalInputNodeOutput->GetConnectedInputs()
296       Вызывает GraphHandle->RemoveInputVertex(OriginalVertex.Name)
300   Объявляет — FNodeHandle NewInputNode = GraphHandle->AddInputVertex(NewVertex);
302   Ветка препроцессора — #if WITH_EDITOR
304     Если (!Locations.IsEmpty())
306       Объявляет — FMetasoundFrontendNodeStyle Style = NewInputNode->GetNodeStyle();
307       Записывает в Style.Display.Locations значение Locations
308       Вызывает NewInputNode->SetNodeStyle(Style)
313   Объявляет — FOutputHandle OutputHandle = NewInputNode->GetOutputWithVertexName(NewVertex.Name);
314   Перебор — for (FInputHandle& ConnectedInput : ConnectedInputs)
316     Вызывает OutputHandle->Connect(*ConnectedInput)
321 Перебор — for (const FVertexPair& OutputPair : PairedOutputs)
323   Объявляет — const FMetasoundFrontendClassVertex& OriginalVertex = OutputPair.Get<0>();
324   Объявляет — FMetasoundFrontendClassVertex NewVertex = OutputPair.Get<1>();
326   Ветка препроцессора — #if WITH_EDITOR
329     Объявляет — TMap<FGuid, FVector2D> Locations;
330     Вызывает Locations.Add(FGuid::NewGuid(), FVector2D { 0.f, 0.f })
333   Объявляет — FOutputHandle ConnectedOutput = IOutputController::GetInvalidHandle();
334   Если (const FMetasoundFrontendClassOutput* ClassOutput = GraphHandle->FindClassOutputWithName(OriginalVertex.Name).Get())
336     Если (FMetasoundFrontendVertex::IsFunctionalEquivalent(*ClassOutput, OriginalVertex))
338       Записывает в NewVertex.NodeID значение ClassOutput->NodeID
340       Ветка препроцессора — #if WITH_EDITOR
343         Вызывает NewVertex.Metadata.SetSerializeText(false)
346       Объявляет — FNodeHandle OriginalOutputNode = GraphHandle->GetOutputNodeWithName(OriginalVertex.Name);
348       Ветка препроцессора — #if WITH_EDITOR
349         Записывает в Locations значение OriginalOutputNode->GetNodeStyle().Display.Locations
352       Объявляет — FInputHandle Input = OriginalOutputNode->GetInputWithVertexName(OriginalVertex.Name);
353       Записывает в ConnectedOutput значение Input->GetConnectedOutput()
354       Вызывает GraphHandle->RemoveOutputVertex(OriginalVertex.Name)
358   Объявляет — FNodeHandle NewOutputNode = GraphHandle->AddOutputVertex(NewVertex);
360   Ветка препроцессора — #if WITH_EDITOR
361     Если (Locations.Num() > 0)
363       Объявляет — FMetasoundFrontendNodeStyle Style = NewOutputNode->GetNodeStyle();
364       Записывает в Style.Display.Locations значение Locations
365       Вызывает NewOutputNode->SetNodeStyle(Style)
370   Объявляет — FInputHandle InputHandle = NewOutputNode->GetInputWithVertexName(NewVertex.Name);
371   Вызывает ConnectedOutput->Connect(*InputHandle)
374 Возвращает !PairedInputs.IsEmpty() || !PairedOutputs.IsEmpty()
```

<a id="sym-686020"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 377 · function

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::Transform(FDocumentHandle InDocument) const
```

AST · строки 377–401

```
379 Объявляет — bool bDidEdit = false;
381 Объявляет — FGraphHandle GraphHandle = InDocument->GetRootGraph();
382 Если (ensure(GraphHandle->IsValid()))
384   Обновляет bDidEdit операцией |= с UpdateInterfacesInternal(InDocument)
386   Объявляет — const bool bAddedVertices = AddMissingVertices(GraphHandle);
387   Обновляет bDidEdit операцией |= с bAddedVertices
389   Обновляет bDidEdit операцией |= с SwapPairedVertices(GraphHandle)
390   Обновляет bDidEdit операцией |= с RemoveUnsupportedVertices(GraphHandle)
392   Ветка препроцессора — #if WITH_EDITORONLY_DATA
393     Если (bAddedVertices && bSetDefaultNodeLocations)
395       Вызывает UpdateAddedVertexNodePositions(GraphHandle)
400 Возвращает bDidEdit
```

<a id="sym-686021"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 403 · function

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::Transform(FMetasoundFrontendDocument & InOutDocument) const
```

AST · строки 403–407

```
405 Объявляет — FDocumentAccessPtr DocAccessPtr = MakeAccessPtr<FDocumentAccessPtr>(InOutDocument.AccessPoint, InOutDocument);
406 Возвращает Transform(FDocumentController::CreateDocumentHandle(DocAccessPtr))
```

<a id="sym-686022"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateInterfacesInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 409 · function

```
bool Metasound::Frontend::FModifyRootGraphInterfaces::UpdateInterfacesInternal(FDocumentHandle DocumentHandle) const
```

AST · строки 409–422

```
411 Перебор — for (const FMetasoundFrontendInterface& Interface : InterfacesToRemove)
413   Вызывает DocumentHandle->RemoveInterfaceVersion(Interface.Metadata.Version)
416 Перебор — for (const FMetasoundFrontendInterface& Interface : InterfacesToAdd)
418   Вызывает DocumentHandle->AddInterfaceVersion(Interface.Metadata.Version)
421 Возвращает !InterfacesToRemove.IsEmpty() || !InterfacesToAdd.IsEmpty()
```

<a id="sym-686023"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 425 · function

```
void Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions(FGraphHandle GraphHandle) const
```

AST · строки 425–501

```
427 Объявляет — auto SortAndPlaceMemberNodes = [&GraphHandle](EMetasoundFrontendClassType ClassType, TSet<FName>& AddedNames, TFunctionRef<int32(const FVertexName&)> InGetSortOrder) { // Add graph member nodes by sort order TSortedMap<int32, FNodeHandle> SortOrderToName; GraphHandle->IterateNodes([&GraphHandle, &SortOrderToName, &InGetSortOrder](FNodeHandle NodeHandle) { const int32 Index = InGetSortOrder(NodeHandle->GetNodeName()); SortOrderToName.Add(Index, NodeHandle); }, ClassType); // Prime the first location as an offset prior to an existing location (as provided by a swapped member) // to avoid placing away from user's active area if possible. FVector2D NextLocation = { 0.0f, 0.0f }; { int32 NumBeforeDefined = 1; for (const TPair<int32, FNodeHandle>& Pair : SortOrderToName) { const FConstNodeHandle& NodeHandle = Pair.Value; const FName NodeName = NodeHandle->GetNodeName(); if (AddedNames.Contains(NodeName)) { NumBeforeDefined++; } else { const TMap<FGuid, FVector2D>& Locations = NodeHandle->GetNodeStyle().Display.Locations; if (!Locations.IsEmpty()) { auto It = Locations.CreateConstIterator(); const TPair<FGuid, FVector2D>& Location = *It; NextLocation = Location.Value - (NumBeforeDefined * DisplayStyle::NodeLayout::DefaultOffsetY); break; } } } } // Iterate through sorted map in sequence, slotting in new locations after existing swapped nodes with predefined locations. for (TPair<int32, FNodeHandle>& Pair : SortOrderToName) { FNodeHandle& NodeHandle = Pair.Value; const FName NodeName = NodeHandle->GetNodeName(); if (AddedNames.Contains(NodeName)) { FMetasoundFrontendNodeStyle NewStyle = NodeHandle->GetNodeStyle(); NewStyle.Display.Locations.Add(FGuid::NewGuid(), NextLocation); NextLocation += DisplayStyle::NodeLayout::DefaultOffsetY; NodeHandle->SetNodeStyle(NewStyle); } else { for (const TPair<FGuid, FVector2D>& Location : NodeHandle->GetNodeStyle().Display.Locations) { NextLocation = Location.Value + DisplayStyle::NodeLayout::DefaultOffsetY; } } } };
488 Объявляет — TSet<FName> AddedNames;
489 Вызывает Algo::Transform(InputsToAdd, AddedNames, [](const FInputData& InputData) { return InputData.Input.Name; })
490 Объявляет — auto GetInputSortOrder = [&GraphHandle](const FVertexName& InVertexName) { return GraphHandle->GetSortOrderIndexForInput(InVertexName); };
491 Вызывает SortAndPlaceMemberNodes(EMetasoundFrontendClassType::Input, AddedNames, GetInputSortOrder)
496 Объявляет — TSet<FName> AddedNames;
497 Вызывает Algo::Transform(OutputsToAdd, AddedNames, [](const FOutputData& OutputData) { return OutputData.Output.Name; })
498 Объявляет — auto GetOutputSortOrder = [&GraphHandle](const FVertexName& InVertexName) { return GraphHandle->GetSortOrderIndexForOutput(InVertexName); };
499 Вызывает SortAndPlaceMemberNodes(EMetasoundFrontendClassType::Output, AddedNames, GetOutputSortOrder)
```

<a id="sym-686024"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 428 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0602(EMetasoundFrontendClassType ClassType, TSet<FName>& AddedNames, TFunctionRef<int32(const FVertexName&)> InGetSortOrder)
```

Лямбда AST · строки 428–484

```
427 Захват лямбды — [&GraphHandle]
430 Объявляет — TSortedMap<int32, FNodeHandle> SortOrderToName;
431 Вызывает GraphHandle->IterateNodes([&GraphHandle, &SortOrderToName, &InGetSortOrder](FNodeHandle NodeHandle) { const int32 Index = InGetSortOrder(NodeHandle->GetNodeName()); SortOrderToName.Add(Index, NodeHandle); }, ClassType)
439 Объявляет — FVector2D NextLocation = { 0.0f, 0.0f };
441 Объявляет — int32 NumBeforeDefined = 1;
442 Перебор — for (const TPair<int32, FNodeHandle>& Pair : SortOrderToName)
444   Объявляет — const FConstNodeHandle& NodeHandle = Pair.Value;
445   Объявляет — const FName NodeName = NodeHandle->GetNodeName();
446   Если (AddedNames.Contains(NodeName))
448     Операция — NumBeforeDefined++
450   Иначе
452     Объявляет — const TMap<FGuid, FVector2D>& Locations = NodeHandle->GetNodeStyle().Display.Locations;
453     Если (!Locations.IsEmpty())
455       Объявляет — auto It = Locations.CreateConstIterator();
456       Объявляет — const TPair<FGuid, FVector2D>& Location = *It;
457       Записывает в NextLocation значение Location.Value - (NumBeforeDefined * DisplayStyle::NodeLayout::DefaultOffsetY)
458       Выходит из ближайшего цикла или switch — break;
465 Перебор — for (TPair<int32, FNodeHandle>& Pair : SortOrderToName)
467   Объявляет — FNodeHandle& NodeHandle = Pair.Value;
468   Объявляет — const FName NodeName = NodeHandle->GetNodeName();
469   Если (AddedNames.Contains(NodeName))
471     Объявляет — FMetasoundFrontendNodeStyle NewStyle = NodeHandle->GetNodeStyle();
472     Вызывает NewStyle.Display.Locations.Add(FGuid::NewGuid(), NextLocation)
473     Обновляет NextLocation операцией += с DisplayStyle::NodeLayout::DefaultOffsetY
474     Вызывает NodeHandle->SetNodeStyle(NewStyle)
476   Иначе
478     Перебор — for (const TPair<FGuid, FVector2D>& Location : NodeHandle->GetNodeStyle().Display.Locations)
480       Записывает в NextLocation значение Location.Value + DisplayStyle::NodeLayout::DefaultOffsetY
```

<a id="sym-686025"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0602::__anon7047544e0702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 432 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0602::__anon7047544e0702(FNodeHandle NodeHandle)
```

Лямбда AST · строки 432–435

```
431 Захват лямбды — [&GraphHandle, &SortOrderToName, &InGetSortOrder]
433 Объявляет — const int32 Index = InGetSortOrder(NodeHandle->GetNodeName());
434 Вызывает SortOrderToName.Add(Index, NodeHandle)
```

<a id="sym-686026"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 489 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0802(const FInputData& InputData)
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — []
489 Возвращает InputData.Input.Name
```

<a id="sym-686027"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0902

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 490 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0902(const FVertexName& InVertexName)
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — [&GraphHandle]
490 Возвращает GraphHandle->GetSortOrderIndexForInput(InVertexName)
```

<a id="sym-686028"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0a02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 497 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0a02(const FOutputData& OutputData)
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — []
497 Возвращает OutputData.Output.Name
```

<a id="sym-686029"></a>

## Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0b02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 498 · function

```
Metasound::Frontend::FModifyRootGraphInterfaces::UpdateAddedVertexNodePositions::__anon7047544e0b02(const FVertexName& InVertexName)
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — [&GraphHandle]
498 Возвращает GraphHandle->GetSortOrderIndexForOutput(InVertexName)
```

<a id="sym-686030"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 503 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::Transform(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform)
```

AST · строки 503–521

```
505 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FAutoUpdateRootGraph::Transform)
508 Если (TConstStructView<FMetaSoundFrontendDocumentTemplate> DocTemplate = InOutBuilderToTransform.GetConstDocumentTemplate(); DocTemplate.IsValid())
510   Вызывает InOutBuilderToTransform.ConfigureDocument()
512   Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(&InOutBuilderToTransform.CastDocumentObjectChecked<UObject>());
513   Вызывает DocInterface->ConformObjectToDocument()
514   Вызывает InOutBuilderToTransform.SynchronizeDependencyMetadata()
520 Возвращает UpdateExternalDependencies(InOutBuilderToTransform)
```

<a id="sym-686031"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 523 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::CanAutoUpdate(const FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InNodeID,const FGuid & InPageID)
```

AST · строки 523–555

```
526 Объявляет — const FMetasoundFrontendNode* Node = InOutBuilderToTransform.FindNode(InNodeID, &InPageID);
527 Если (!Node)
529   Возвращает false
531 Объявляет — const FMetasoundFrontendClass* Class = InOutBuilderToTransform.FindDependency(Node->ClassID);
532 Если (!Class)
534   Возвращает false
537 Объявляет — FMetaSoundClassInfo RegistryClassInfo;
538 Если (ISearchEngine::Get().FindRegisteredClass(Class->Metadata.GetClassName(), Class->Metadata.GetVersion().Major, RegistryClassInfo))
541   Если (RegistryClassInfo.Version == Class->Metadata.GetVersion())
543     Если (HasInterfaceUpdate(InOutBuilderToTransform, InNodeID, InPageID))
545       Возвращает true
548     Возвращает HasAutoAppliedCustomUpdateTransform(Class->Metadata.GetClassName(), Class->Metadata.GetVersion().Major)
551   Возвращает true
554 Возвращает HasAutoAppliedCustomUpdateTransform(Class->Metadata.GetClassName(), Class->Metadata.GetVersion().Major)
```

<a id="sym-686032"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::HasAutoAppliedCustomUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 557 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::HasAutoAppliedCustomUpdateTransform(const FMetasoundFrontendClassName & InClassName,int32 InMajorVersion)
```

AST · строки 557–564

```
559 Если (const TSharedPtr<const FBaseNodeUpdateTransform> MajorCustomUpdateTransform = INodeClassRegistry::Get()->FindCustomNodeUpdateTransform(InClassName, InMajorVersion))
561   Возвращает MajorCustomUpdateTransform && MajorCustomUpdateTransform->ShouldAutoApply()
563 Возвращает false
```

<a id="sym-686033"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::HasInterfaceUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 566 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::HasInterfaceUpdate(const FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InNodeID,const FGuid & InPageID)
```

AST · строки 566–574

```
568 Объявляет — constexpr bool bUseHighestMinorVersion = true;
569 Объявляет — constexpr bool bForceRegenerateClassInterfaceOverride = true;
570 Объявляет — FClassInterfaceUpdates InterfaceUpdates;
572 Вызывает InOutBuilderToTransform.DiffAgainstRegistryInterface(InNodeID, InPageID, bUseHighestMinorVersion, InterfaceUpdates, bForceRegenerateClassInterfaceOverride)
573 Возвращает InterfaceUpdates.ContainsChanges() || !InOutBuilderToTransform.NodeInterfaceMatchesClassInterface(InNodeID, InPageID)
```

<a id="sym-686034"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::ProcessMinorVersionUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 577 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::ProcessMinorVersionUpdate(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FNodeClassRegistryKey & InCurrentNodeKey,const FNodeClassRegistryKey & InHighestRegistryVersionKey,const FGuid & InNodeID,const FGuid & InPageID,FString * InOutAutoUpdateReasonString)
```

AST · строки 577–613

```
579 Если (InHighestRegistryVersionKey.IsValid())
582   Если (InCurrentNodeKey.Version.Minor == InHighestRegistryVersionKey.Version.Minor)
585     Если (HasInterfaceUpdate(InOutBuilderToTransform, InNodeID, InPageID))
587       Объявляет — TSharedRef<FBaseNodeUpdateTransform> Transform = MakeShared<FBaseNodeUpdateTransform>(InCurrentNodeKey);
588       Вызывает Transform->Update(InOutBuilderToTransform, InNodeID, &InPageID)
589       Если (InOutAutoUpdateReasonString)
591         Записывает в *InOutAutoUpdateReasonString значение TEXT("Interface change detected")
593       Возвращает true
596     Возвращает false
598   Иначе
601     Объявляет — TSharedRef<FBaseNodeUpdateTransform> Transform = MakeShared<FBaseNodeUpdateTransform>(InHighestRegistryVersionKey);
602     Вызывает Transform->Update(InOutBuilderToTransform, InNodeID, &InPageID)
603     Если (InOutAutoUpdateReasonString)
605       Записывает в *InOutAutoUpdateReasonString значение TEXT("Default minor version update to ") + InHighestRegistryVersionKey.Version.ToString()
607     Возвращает true
612 Возвращает false
```

<a id="sym-686035"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::ProcessMajorVersionUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 615 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::ProcessMajorVersionUpdate(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FNodeClassRegistryKey & InCurrentNodeRegistryKey,const FGuid & InNodeID,const FGuid & InPageID,FNodeClassRegistryKey & OutNewNodeRegistryKey)
```

AST · строки 615–626

```
617 Объявляет — const TSharedPtr<const FBaseNodeUpdateTransform> Transform = INodeClassRegistry::Get()->FindCustomNodeUpdateTransform(InCurrentNodeRegistryKey.ClassName, InCurrentNodeRegistryKey.Version.Major);
618 Если (Transform && Transform->ShouldAutoApply())
620   Вызывает Transform->Update(InOutBuilderToTransform, InNodeID, &InPageID)
621   Записывает в OutNewNodeRegistryKey значение Transform->GetNewNodeClassKey()
622   Возвращает true
625 Возвращает false
```

<a id="sym-686036"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 628 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform)
```

AST · строки 628–693

```
630 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies)
632 Объявляет — bool bDidEdit = false;
633 Объявляет — const FMetasoundFrontendGraphClass& RootGraph = InOutBuilderToTransform.GetConstDocumentChecked().RootGraph;
634 Вызывает RootGraph.IterateGraphPages([this, &InOutBuilderToTransform, &bDidEdit](const FMetasoundFrontendGraph& Graph) { const FGuid PageID = Graph.PageID; // Make a copy of info from node array because updates can modify the node array using FNodeInfo = TPair<FGuid/*NodeID*/, FNodeClassRegistryKey/*NodeRegistryKey*/>; TArray<FNodeInfo> NodeInfos; InOutBuilderToTransform.IterateNodesByClassType([&](const FMetasoundFrontendClass& Class, const FMetasoundFrontendNode& Node) { NodeInfos.Emplace(FNodeInfo(Node.GetID(), FNodeClassRegistryKey(Class.Metadata))); }, EMetasoundFrontendClassType::External, &PageID); for (const FNodeInfo& NodeInfo : NodeInfos) { const FGuid& NodeID = NodeInfo.Key; FNodeClassRegistryKey CurrentNodeClassKey = NodeInfo.Value; // Process minor and major version updates until no more updates can be applied bool bUpdated = true; while (bUpdated) { bUpdated = false; FMetaSoundClassInfo RegistryClassInfo; ISearchEngine::Get().FindRegisteredClass(CurrentNodeClassKey.ClassName, CurrentNodeClassKey.Version.Major, RegistryClassInfo); const FNodeClassRegistryKey RegistryClassKey = RegistryClassInfo.ToRegistryKey(); FString AutoUpdateReasonLog; if (ProcessMinorVersionUpdate(InOutBuilderToTransform, CurrentNodeClassKey, RegistryClassKey, NodeID, PageID, &AutoUpdateReasonLog)) { METASOUND_VERSIONING_LOG(Display, TEXT("Auto-Updating '%s' node class '%s': %s"), *DebugAssetPath, *CurrentNodeClassKey.ToString(), *AutoUpdateReasonLog); bUpdated = true; bDidEdit |= true; CurrentNodeClassKey = RegistryClassKey; } if (ProcessMajorVersionUpdate(InOutBuilderToTransform, CurrentNodeClassKey, NodeID, PageID, /*NewRegistryKey*/CurrentNodeClassKey)) { METASOUND_VERSIONING_LOG(Display, TEXT("Auto-Updating '%s' node class '%s': Custom autoapplied major version update"), *DebugAssetPath, *CurrentNodeClassKey.ToString()); bUpdated = true; bDidEdit |= true; } } // Check that final node class is valid (matches something in the registry) FMetaSoundClassInfo RegistryClassInfo; if (!ISearchEngine::Get().FindRegisteredClass(CurrentNodeClassKey.ClassName, CurrentNodeClassKey.Version.Major, RegistryClassInfo)) { METASOUND_VERSIONING_LOG(Error, TEXT("Failure Auto-Updating '%s': Final node class '%s' does not exist in the registry"), *DebugAssetPath, *CurrentNodeClassKey.ToString()); } bDidEdit |= bUpdated; } })
687 Если (bDidEdit)
689   Вызывает InOutBuilderToTransform.RemoveUnusedDependencies()
690   Вызывает InOutBuilderToTransform.SynchronizeDependencyMetadata()
692 Возвращает bDidEdit
```

<a id="sym-686037"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies::__anon7047544e0c02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 635 · function

```
Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies::__anon7047544e0c02(const FMetasoundFrontendGraph& Graph)
```

Лямбда AST · строки 635–685

```
634 Захват лямбды — [this, &InOutBuilderToTransform, &bDidEdit]
636 Объявляет — const FGuid PageID = Graph.PageID;
639 Операция — using FNodeInfo = TPair<FGuid/*NodeID*/, FNodeClassRegistryKey/*NodeRegistryKey*/>;
640 Объявляет — TArray<FNodeInfo> NodeInfos;
641 Вызывает InOutBuilderToTransform.IterateNodesByClassType([&](const FMetasoundFrontendClass& Class, const FMetasoundFrontendNode& Node) { NodeInfos.Emplace(FNodeInfo(Node.GetID(), FNodeClassRegistryKey(Class.Metadata))); }, EMetasoundFrontendClassType::External, &PageID)
646 Перебор — for (const FNodeInfo& NodeInfo : NodeInfos)
648   Объявляет — const FGuid& NodeID = NodeInfo.Key;
649   Объявляет — FNodeClassRegistryKey CurrentNodeClassKey = NodeInfo.Value;
652   Объявляет — bool bUpdated = true;
653   Цикл с условием — while (bUpdated)
655     Записывает в bUpdated значение false
657     Объявляет — FMetaSoundClassInfo RegistryClassInfo;
658     Вызывает ISearchEngine::Get().FindRegisteredClass(CurrentNodeClassKey.ClassName, CurrentNodeClassKey.Version.Major, RegistryClassInfo)
659     Объявляет — const FNodeClassRegistryKey RegistryClassKey = RegistryClassInfo.ToRegistryKey();
661     Объявляет — FString AutoUpdateReasonLog;
662     Если (ProcessMinorVersionUpdate(InOutBuilderToTransform, CurrentNodeClassKey, RegistryClassKey, NodeID, PageID, &AutoUpdateReasonLog))
664       Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Auto-Updating '%s' node class '%s': %s"), *DebugAssetPath, *CurrentNodeClassKey.ToString(), *AutoUpdateReasonLog)
665       Записывает в bUpdated значение true
666       Обновляет bDidEdit операцией |= с true
667       Записывает в CurrentNodeClassKey значение RegistryClassKey
669     Если (ProcessMajorVersionUpdate(InOutBuilderToTransform, CurrentNodeClassKey, NodeID, PageID, /*NewRegistryKey*/CurrentNodeClassKey))
671       Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Auto-Updating '%s' node class '%s': Custom autoapplied major version update"), *DebugAssetPath, *CurrentNodeClassKey.ToString())
672       Записывает в bUpdated значение true
673       Обновляет bDidEdit операцией |= с true
678   Объявляет — FMetaSoundClassInfo RegistryClassInfo;
679   Если (!ISearchEngine::Get().FindRegisteredClass(CurrentNodeClassKey.ClassName, CurrentNodeClassKey.Version.Major, RegistryClassInfo))
681     Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Failure Auto-Updating '%s': Final node class '%s' does not exist in the registry"), *DebugAssetPath, *CurrentNodeClassKey.ToString())
683   Обновляет bDidEdit операцией |= с bUpdated
```

<a id="sym-686038"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies::__anon7047544e0c02::__anon7047544e0d02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 642 · function

```
Metasound::Frontend::FAutoUpdateRootGraph::UpdateExternalDependencies::__anon7047544e0c02::__anon7047544e0d02(const FMetasoundFrontendClass& Class, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — [&]
643 Вызывает NodeInfos.Emplace(FNodeInfo(Node.GetID(), FNodeClassRegistryKey(Class.Metadata)))
```

<a id="sym-686039"></a>

## Metasound::Frontend::FAutoUpdateRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 695 · function

```
bool Metasound::Frontend::FAutoUpdateRootGraph::Transform(FDocumentHandle InDocument)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 695–698

```
697 Возвращает false
```

<a id="sym-686040"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 701 · function

```
bool Metasound::Frontend::FRebuildPresetRootGraph::Transform(FDocumentHandle InDocument) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 701–704

```
703 Возвращает false
```

<a id="sym-686041"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 706 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::FRebuildPresetRootGraph(const FMetasoundFrontendDocument & InReferencedDocument)
```

AST · строки 706–708

```
707 Пустое тело функции.
```

<a id="sym-686042"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 710 · function

```
bool Metasound::Frontend::FRebuildPresetRootGraph::Transform(FMetasoundFrontendDocument & InDocument) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 710–713

```
712 Возвращает false
```

<a id="sym-686043"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 715 · function

```
bool Metasound::Frontend::FRebuildPresetRootGraph::Transform(FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform) const
```

AST · строки 715–787

```
717 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(Metasound::Frontend::FRebuildPresetRootGraph::Transform)
720 Объявляет — const FMetaSoundFrontendPresetTemplate* PresetTemplate = InOutBuilderToTransform.GetConstTemplateAs<FMetaSoundFrontendPresetTemplate>();
721 Если (!PresetTemplate || !ParentBuilder)
723   Возвращает false
728 Объявляет — TArray<FMetasoundFrontendClassInput> ClassInputs = GenerateRequiredClassInputs(InOutBuilderToTransform);
729 Объявляет — TArray<FMetasoundFrontendClassOutput> ClassOutputs = GenerateRequiredClassOutputs(InOutBuilderToTransform);
731 Ветка препроцессора — #if WITH_EDITORONLY_DATA
733   Объявляет — FMemberIDToMetadataMap CachedMemberMetadata = CacheMemberMetadata(*PresetTemplate, InOutBuilderToTransform);
736 Объявляет — FGuid PresetNodeID;
737 Вызывает InOutBuilderToTransform.IterateNodesByClassType([&](const FMetasoundFrontendClass&, const FMetasoundFrontendNode& Node) { PresetNodeID = Node.GetID(); }, EMetasoundFrontendClassType::External)
742 Если (!PresetNodeID.IsValid())
746   Объявляет — const FMetasoundFrontendDocument& DocumentToTransform = InOutBuilderToTransform.GetConstDocumentChecked();
747   Записывает в PresetNodeID значение DocumentToTransform.RootGraph.ID
751 Объявляет — TSharedRef<FDocumentModifyDelegates> ModifyDelegates = MakeShared<FDocumentModifyDelegates>(InOutBuilderToTransform.GetDocumentDelegates());
752 Вызывает InOutBuilderToTransform.ClearDocument(ModifyDelegates)
754 Ветка препроцессора — #if WITH_EDITORONLY_DATA
755   Вызывает InOutBuilderToTransform.SetIsGraphEditable(false)
761 Объявляет — const FMetasoundFrontendDocument& ParentDocument = ParentBuilder->GetConstDocumentChecked();
762 Объявляет — const TSet<FMetasoundFrontendVersion>& RefInterfaceVersions = ParentDocument.Interfaces;
763 Перебор — for (const FMetasoundFrontendVersion& Version : RefInterfaceVersions)
765   Вызывает InOutBuilderToTransform.AddInterface(Version.Name, /*bAddUserModifiableInterfaceOnly = */false, ParentBuilder)
769 Объявляет — const FMetasoundFrontendNode* ReferencedNode = InOutBuilderToTransform.AddGraphNode(ParentDocument.RootGraph, PresetNodeID);
770 Вызывает check(ReferencedNode)
772 Ветка препроцессора — #if WITH_EDITOR
774   Объявляет — const FGuid EdNodeGuid = FGuid::NewGuid();
775   Вызывает InOutBuilderToTransform.SetNodeLocation(PresetNodeID, DisplayStyle::NodeLayout::DefaultOffsetX, &EdNodeGuid)
779 Вызывает AddAndConnectInputs(*PresetTemplate, ClassInputs, InOutBuilderToTransform, PresetNodeID)
780 Вызывает AddAndConnectOutputs(ClassOutputs, InOutBuilderToTransform, PresetNodeID)
782 Ветка препроцессора — #if WITH_EDITORONLY_DATA
783   Вызывает AddMemberMetadata(CachedMemberMetadata, InOutBuilderToTransform)
786 Возвращает true
```

<a id="sym-686044"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::Transform::__anon7047544e0e02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 738 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::Transform::__anon7047544e0e02(const FMetasoundFrontendClass&, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 738–740

```
737 Захват лямбды — [&]
739 Записывает в PresetNodeID значение Node.GetID()
```

<a id="sym-686045"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 790 · function

```
void Metasound::Frontend::FRebuildPresetRootGraph::AddMemberMetadata(const FMemberIDToMetadataMap & InCachedMemberMetadata,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform) const
```

AST · строки 790–803

```
793 Если (!InCachedMemberMetadata.IsEmpty())
795   Перебор — for (const TPair<FGuid, TObjectPtr<UMetaSoundFrontendMemberMetadata>>& MemberMetadataPair : InCachedMemberMetadata)
797     Если (InOutBuilderToTransform.FindNode(MemberMetadataPair.Key))
799       Вызывает InOutBuilderToTransform.SetMemberMetadata(*MemberMetadataPair.Value)
```

<a id="sym-686046"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 805 · function

```
FRebuildPresetRootGraph::FMemberIDToMetadataMap Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata(const FMetaSoundFrontendPresetTemplate & PresetTemplate,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform) const
```

AST · строки 805–872

```
807 Объявляет — FMemberIDToMetadataMap CachedMemberMetadata;
809 Объявляет — auto CreateNewLiteral = [&](UMetaSoundFrontendMemberMetadata* TemplateObject, FGuid MemberID) -> UMetaSoundFrontendMemberMetadata* { if (TemplateObject) { UMetaSoundFrontendMemberMetadata* NewMetadata = NewObject<UMetaSoundFrontendMemberMetadata>(&InOutBuilderToTransform.CastDocumentObjectChecked<UObject>(), TemplateObject->GetClass(), FName(), RF_Transactional, TemplateObject); check(NewMetadata); NewMetadata->MemberID = MemberID; return NewMetadata; } return nullptr; };
821 Объявляет — const FMetasoundFrontendDocument& ParentDocument = ParentBuilder->GetConstDocumentChecked();
822 Объявляет — const FMetasoundFrontendDocument& DocumentToTransform = InOutBuilderToTransform.GetConstDocumentChecked();
823 Перебор — for (const FMetasoundFrontendClassInput& ParentClassInput : ParentDocument.RootGraph.GetDefaultInterface().Inputs)
825   Объявляет — UMetaSoundFrontendMemberMetadata* MemberMetadata = nullptr;
827   Объявляет — FGuid MemberID;
828   Объявляет — const FMetasoundFrontendClassInput* ExistingClassInput = InOutBuilderToTransform.FindGraphInput(ParentClassInput.Name);
829   Если (!ExistingClassInput)
832     Объявляет — const TArray<FMetasoundFrontendClassInput>& PresetInputs = DocumentToTransform.RootGraph.GetDefaultInterface().Inputs;
833     Записывает в ExistingClassInput значение PresetInputs.FindByPredicate( [&](const FMetasoundFrontendClassInput& PresetInput) { return PresetInput.NodeID == ParentClassInput.NodeID; })
840   Если (ExistingClassInput && ExistingClassInput->TypeName == ParentClassInput.TypeName)
842     Записывает в MemberID значение ExistingClassInput->NodeID
846     Если (const FPresetVertexMetadata* VertexMetadata = PresetTemplate.FindConstVertexMetadata<FPresetVertexMetadata>(MemberID); VertexMetadata && !VertexMetadata->bOverrideInheritedDefault)
849       Объявляет — UMetaSoundFrontendMemberMetadata* ParentMetadata = ParentBuilder->FindMemberMetadata(ParentClassInput.NodeID);
850       Записывает в MemberMetadata значение CreateNewLiteral(ParentMetadata, MemberID)
852     Иначе
855       Записывает в MemberMetadata значение InOutBuilderToTransform.FindMemberMetadata(ExistingClassInput->NodeID)
858   Иначе
860     Объявляет — UMetaSoundFrontendMemberMetadata* ParentMetadata = ParentBuilder->FindMemberMetadata(ParentClassInput.NodeID);
861     Записывает в MemberID значение ParentClassInput.NodeID
862     Записывает в MemberMetadata значение CreateNewLiteral(ParentMetadata, MemberID)
865   Если (MemberMetadata)
867     Вызывает CachedMemberMetadata.Emplace(MemberID, MemberMetadata)
871 Возвращает CachedMemberMetadata
```

<a id="sym-686047"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata::__anon7047544e0f02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 810 · function

```
UMetaSoundFrontendMemberMetadata * Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata::__anon7047544e0f02(UMetaSoundFrontendMemberMetadata* TemplateObject, FGuid MemberID)
```

Лямбда AST · строки 810–819

```
809 Захват лямбды — [&]
811 Если (TemplateObject)
813   Объявляет — UMetaSoundFrontendMemberMetadata* NewMetadata = NewObject<UMetaSoundFrontendMemberMetadata>(&InOutBuilderToTransform.CastDocumentObjectChecked<UObject>(), TemplateObject->GetClass(), FName(), RF_Transactional, TemplateObject);
814   Вызывает check(NewMetadata)
815   Записывает в NewMetadata->MemberID значение MemberID
816   Возвращает NewMetadata
818 Возвращает nullptr
```

<a id="sym-686048"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata::__anon7047544e1002

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 835 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::CacheMemberMetadata::__anon7047544e1002(const FMetasoundFrontendClassInput& PresetInput)
```

Лямбда AST · строки 835–837

```
834 Захват лямбды — [&]
836 Возвращает PresetInput.NodeID == ParentClassInput.NodeID
```

<a id="sym-686049"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 875 · function

```
void Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectInputs(const FMetaSoundFrontendPresetTemplate & PresetTemplate,const TArray<FMetasoundFrontendClassInput> & InClassInputs,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InReferencedNodeID) const
```

AST · строки 875–980

```
877 Объявляет — TArray<const FMetasoundFrontendVertex*> ReferencedNodeInputVertices;
879 Ветка препроцессора — #if WITH_EDITORONLY_DATA
881   Объявляет — TMap<const FMetasoundFrontendVertex*, const FGuid> InputTemplateNodeIDs;
884 Перебор — for (const FMetasoundFrontendClassInput& ClassInput : InClassInputs)
886   Объявляет — const FName InputName = ClassInput.Name;
888   Объявляет — const FMetasoundFrontendNode* InputNode = InOutBuilderToTransform.FindGraphInputNode(InputName);
889   Если (!InputNode)
891     Записывает в InputNode значение InOutBuilderToTransform.AddGraphInput(ClassInput)
893   Иначе
895     Вызывает InOutBuilderToTransform.SetGraphInputDefaults(InputName, ClassInput.GetDefaults())
899   Вызывает check(InputNode)
900   Объявляет — const FGuid InputNodeID = InputNode->GetID();
901   Объявляет — const FMetasoundFrontendVertex* InputNodeOutputVertex = InOutBuilderToTransform.FindNodeOutput(InputNodeID, InputName);
902   Вызывает check(InputNodeOutputVertex)
903   Объявляет — const FMetasoundFrontendVertex* ReferencedNodeInputVertex = InOutBuilderToTransform.FindNodeInput(InReferencedNodeID, InputName);
904   Вызывает check(ReferencedNodeInputVertex)
906   Вызывает ReferencedNodeInputVertices.Add(ReferencedNodeInputVertex)
909   Ветка препроцессора — #if WITH_EDITORONLY_DATA
911     Объявляет — const FName DataType = InputNode->Interface.Outputs.Last().TypeName;
914     Объявляет — const INodeTemplate* InputTemplate = INodeTemplateRegistry::Get().FindTemplate(FInputNodeTemplate::ClassName);
915     Вызывает check(InputTemplate)
917     Объявляет — FNodeTemplateGenerateInterfaceParams Params{ { }, { DataType } };
918     Объявляет — const FMetasoundFrontendNode* TemplateNode = InOutBuilderToTransform.AddNodeByTemplate(*InputTemplate, MoveTemp(Params));
920     Вызывает check(TemplateNode)
921     Вызывает InputTemplateNodeIDs.Add(ReferencedNodeInputVertex, TemplateNode->GetID())
923     Объявляет — const FGuid TemplateNodeInputVertexID = TemplateNode->Interface.Inputs.Last().VertexID;
924     Объявляет — const FGuid TemplateNodeOutputVertexID = TemplateNode->Interface.Outputs.Last().VertexID;
925     Вызывает InOutBuilderToTransform.AddEdge(FMetasoundFrontendEdge { InputNodeID, InputNodeOutputVertex->VertexID, TemplateNode->GetID(), TemplateNodeInputVertexID })
932     Вызывает InOutBuilderToTransform.AddEdge(FMetasoundFrontendEdge { TemplateNode->GetID(), TemplateNodeOutputVertexID, InReferencedNodeID, ReferencedNodeInputVertex->VertexID })
939     Ветка препроцессора — #else // !WITH_EDITORONLY_DATA
941       Вызывает InOutBuilderToTransform.AddEdge(FMetasoundFrontendEdge { InputNodeID, InputNodeOutputVertex->VertexID, InReferencedNodeID, ReferencedNodeInputVertex->VertexID })
952 Ветка препроцессора — #if WITH_EDITOR
955   Объявляет — const FMetasoundFrontendGraphClass& ParentRootGraph = ParentBuilder->GetConstDocumentChecked().RootGraph;
956   Объявляет — FMetasoundFrontendInterfaceStyle Style = ParentRootGraph.GetDefaultInterface().GetInputStyle();
960   Объявляет — auto GetInputDisplayName = [&InOutBuilderToTransform, &InReferencedNodeID](const FMetasoundFrontendVertex& Vertex) { return InOutBuilderToTransform.GetNodeInputDisplayName(InReferencedNodeID, Vertex.Name); };
964   Вызывает Style.SortVertices(ReferencedNodeInputVertices, GetInputDisplayName)
966   Вызывает InOutBuilderToTransform.SetInputStyle(MoveTemp(Style))
969   Объявляет — FVector2D InputNodeLocation = FVector2D::ZeroVector;
970   Перебор — for (const FMetasoundFrontendVertex* NodeInputVertex : ReferencedNodeInputVertices)
972     Объявляет — const FGuid* TemplateNodeID = InputTemplateNodeIDs.Find(NodeInputVertex);
973     Если (TemplateNodeID)
975       Вызывает InOutBuilderToTransform.SetNodeLocation(*TemplateNodeID, InputNodeLocation)
976       Обновляет InputNodeLocation операцией += с DisplayStyle::NodeLayout::DefaultOffsetY
```

<a id="sym-686050"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectInputs::__anon7047544e1102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 961 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectInputs::__anon7047544e1102(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 961–963

```
960 Захват лямбды — [&InOutBuilderToTransform, &InReferencedNodeID]
962 Возвращает InOutBuilderToTransform.GetNodeInputDisplayName(InReferencedNodeID, Vertex.Name)
```

<a id="sym-686051"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 982 · function

```
void Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectOutputs(const TArray<FMetasoundFrontendClassOutput> & InClassOutputs,FMetaSoundFrontendDocumentBuilder & InOutBuilderToTransform,const FGuid & InReferencedNodeID) const
```

AST · строки 982–1042

```
985 Объявляет — TArray<const FMetasoundFrontendVertex*> ReferencedNodeOutputVertices;
987 Перебор — for (const FMetasoundFrontendClassOutput& ClassOutput : InClassOutputs)
990   Объявляет — const FMetasoundFrontendNode* OutputNode = InOutBuilderToTransform.FindGraphOutputNode(ClassOutput.Name);
991   Если (!OutputNode)
993     Записывает в OutputNode значение InOutBuilderToTransform.AddGraphOutput(ClassOutput)
995   Вызывает check(OutputNode)
998   Объявляет — const FMetasoundFrontendVertex* ReferencedNodeOutputVertex = InOutBuilderToTransform.FindNodeOutput(InReferencedNodeID, ClassOutput.Name);
999   Вызывает check(ReferencedNodeOutputVertex)
1000   Объявляет — const FMetasoundFrontendVertex* OutputNodeInputVertex = InOutBuilderToTransform.FindNodeInput(OutputNode->GetID(), ClassOutput.Name);
1001   Вызывает check(OutputNodeInputVertex)
1003   Вызывает InOutBuilderToTransform.AddEdge(FMetasoundFrontendEdge { InReferencedNodeID, ReferencedNodeOutputVertex->VertexID, OutputNode->GetID(), OutputNodeInputVertex->VertexID })
1010   Вызывает ReferencedNodeOutputVertices.Add(ReferencedNodeOutputVertex)
1013 Ветка препроцессора — #if WITH_EDITOR
1016   Объявляет — const FMetasoundFrontendGraphClass& ParentRootGraph = ParentBuilder->GetConstDocumentChecked().RootGraph;
1017   Объявляет — FMetasoundFrontendInterfaceStyle Style = ParentRootGraph.GetDefaultInterface().GetOutputStyle();
1021   Объявляет — auto GetOutputDisplayName = [&InOutBuilderToTransform, &InReferencedNodeID](const FMetasoundFrontendVertex& Vertex) { return InOutBuilderToTransform.GetNodeOutputDisplayName(InReferencedNodeID, Vertex.Name); };
1025   Вызывает Style.SortVertices(ReferencedNodeOutputVertices, GetOutputDisplayName)
1027   Вызывает InOutBuilderToTransform.SetOutputStyle(MoveTemp(Style))
1030   Объявляет — FVector2D OutputNodeLocation = (2 * DisplayStyle::NodeLayout::DefaultOffsetX);
1031   Перебор — for (const FMetasoundFrontendVertex* OutputVertex : ReferencedNodeOutputVertices)
1033     Объявляет — const FName NodeName = OutputVertex->Name;
1034     Объявляет — const FGuid OutputNodeID = InOutBuilderToTransform.FindGraphOutputNode(NodeName)->GetID();
1037     Объявляет — const FGuid EdNodeGuid = FGuid::NewGuid();
1038     Вызывает InOutBuilderToTransform.SetNodeLocation(OutputNodeID, OutputNodeLocation)
1039     Обновляет OutputNodeLocation операцией += с DisplayStyle::NodeLayout::DefaultOffsetY
```

<a id="sym-686052"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectOutputs::__anon7047544e1202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1022 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::AddAndConnectOutputs::__anon7047544e1202(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 1022–1024

```
1021 Захват лямбды — [&InOutBuilderToTransform, &InReferencedNodeID]
1023 Возвращает InOutBuilderToTransform.GetNodeOutputDisplayName(InReferencedNodeID, Vertex.Name)
```

<a id="sym-686053"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1044 · function

```
TArray<FMetasoundFrontendClassInput> Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs(FMetaSoundFrontendDocumentBuilder & InDocumentToTransformBuilder) const
```

AST · строки 1044–1119

```
1046 Объявляет — TArray<FMetasoundFrontendClassInput> ClassInputs;
1047 Вызывает check(ParentBuilder)
1049 Объявляет — const FMetasoundFrontendDocument& ParentDocument = ParentBuilder->GetConstDocumentChecked();
1050 Объявляет — const FMetasoundFrontendDocument& DocumentToTransform = InDocumentToTransformBuilder.GetConstDocumentChecked();
1052 Объявляет — const FMetaSoundFrontendPresetTemplate* PresetTemplate = InDocumentToTransformBuilder.GetConstTemplateAs<FMetaSoundFrontendPresetTemplate>();
1053 Вызывает check(PresetTemplate)
1056 Перебор — for (const FMetasoundFrontendClassInput& ParentClassInput : ParentDocument.RootGraph.GetDefaultInterface().Inputs)
1059   Объявляет — FMetasoundFrontendClassInput NewClassInput = ParentClassInput;
1060   Записывает в NewClassInput.VertexID значение FDocumentIDGenerator::Get().CreateVertexID(DocumentToTransform)
1061   Вызывает NewClassInput.ResetDefaults(/*bInitializeDefaultPage=*/false)
1064   Объявляет — const FMetasoundFrontendClassInput* ExistingClassInput = InDocumentToTransformBuilder.FindGraphInput(ParentClassInput.Name);
1065   Если (ExistingClassInput)
1067     Записывает в NewClassInput.NodeID значение ExistingClassInput->NodeID
1069   Иначе
1072     Объявляет — const TArray<FMetasoundFrontendClassInput>& PresetInputs = DocumentToTransform.RootGraph.GetDefaultInterface().Inputs;
1073     Записывает в ExistingClassInput значение PresetInputs.FindByPredicate( [&](const FMetasoundFrontendClassInput& PresetInput) { return PresetInput.NodeID == ParentClassInput.NodeID; })
1080   Объявляет — auto InheritDefaultsFromInput = [&NewClassInput](const FMetasoundFrontendClassInput& InInput) { InInput.IterateDefaults([&NewClassInput](const FGuid& PageID, const FMetasoundFrontendLiteral& Literal) { NewClassInput.AddDefault(PageID) = Literal; }); };
1089   Если (ExistingClassInput && ExistingClassInput->TypeName == ParentClassInput.TypeName)
1091     Объявляет — bool bInherited = false;
1095     Если (const FPresetVertexMetadata* VertexMetadata = PresetTemplate->FindConstVertexMetadata<FPresetVertexMetadata>(ExistingClassInput->NodeID))
1097       Если (!VertexMetadata->bOverrideInheritedDefault)
1099         Вызывает InheritDefaultsFromInput(ParentClassInput)
1100         Записывает в bInherited значение true
1105     Если (!bInherited)
1107       Вызывает InheritDefaultsFromInput(*ExistingClassInput)
1110   Иначе
1112     Вызывает InheritDefaultsFromInput(ParentClassInput)
1115   Вызывает ClassInputs.Add(MoveTemp(NewClassInput))
1118 Возвращает ClassInputs
```

<a id="sym-686054"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs::__anon7047544e1302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1075 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs::__anon7047544e1302(const FMetasoundFrontendClassInput& PresetInput)
```

Лямбда AST · строки 1075–1077

```
1074 Захват лямбды — [&]
1076 Возвращает PresetInput.NodeID == ParentClassInput.NodeID
```

<a id="sym-686055"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs::__anon7047544e1402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1081 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs::__anon7047544e1402(const FMetasoundFrontendClassInput& InInput)
```

Лямбда AST · строки 1081–1086

```
1080 Захват лямбды — [&NewClassInput]
1082 Вызывает InInput.IterateDefaults([&NewClassInput](const FGuid& PageID, const FMetasoundFrontendLiteral& Literal) { NewClassInput.AddDefault(PageID) = Literal; })
```

<a id="sym-686056"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs::__anon7047544e1402::__anon7047544e1502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1083 · function

```
Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassInputs::__anon7047544e1402::__anon7047544e1502(const FGuid& PageID, const FMetasoundFrontendLiteral& Literal)
```

Лямбда AST · строки 1083–1085

```
1082 Захват лямбды — [&NewClassInput]
1084 Записывает в NewClassInput.AddDefault(PageID) значение Literal
```

<a id="sym-686057"></a>

## Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1121 · function

```
TArray<FMetasoundFrontendClassOutput> Metasound::Frontend::FRebuildPresetRootGraph::GenerateRequiredClassOutputs(FMetaSoundFrontendDocumentBuilder & InDocumentToTransformBuilder) const
```

AST · строки 1121–1142

```
1123 Объявляет — TArray<FMetasoundFrontendClassOutput> ClassOutputs;
1124 Вызывает check(ParentBuilder)
1126 Объявляет — const FMetasoundFrontendDocument& ParentDocument = ParentBuilder->GetConstDocumentChecked();
1127 Объявляет — const FMetasoundFrontendDocument& DocumentToTransform = InDocumentToTransformBuilder.GetConstDocumentChecked();
1129 Перебор — for (const FMetasoundFrontendClassOutput& ParentClassOutput : ParentDocument.RootGraph.GetDefaultInterface().Outputs)
1132   Объявляет — FMetasoundFrontendClassOutput NewClassOutput = ParentClassOutput;
1133   Записывает в NewClassOutput.VertexID значение FDocumentIDGenerator::Get().CreateVertexID(DocumentToTransform)
1135   Если (const FMetasoundFrontendClassOutput* ExistingClassOutput = InDocumentToTransformBuilder.FindGraphOutput(ParentClassOutput.Name))
1137     Записывает в NewClassOutput.NodeID значение ExistingClassOutput->NodeID
1139   Вызывает ClassOutputs.Add(MoveTemp(NewClassOutput))
1141 Возвращает ClassOutputs
```

<a id="sym-686058"></a>

## Metasound::Frontend::FRenameRootGraphClass::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1144 · function

```
bool Metasound::Frontend::FRenameRootGraphClass::Transform(FDocumentHandle InDocument) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1144–1147

```
1146 Возвращает false
```

<a id="sym-686059"></a>

## Metasound::Frontend::FRenameRootGraphClass::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendTransform.cpp, строка 1149 · function

```
bool Metasound::Frontend::FRenameRootGraphClass::Transform(FMetasoundFrontendDocument & InOutDocument) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1149–1152

```
1151 Возвращает false
```

<a id="sym-686060"></a>

## Metasound::Frontend::FVariableController::FVariableController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 10 · function

```
Metasound::Frontend::FVariableController::FVariableController(const FVariableController::FInitParams & InParams)
```

AST · строки 10–14

```
11 Инициализирует — : VariablePtr(InParams.VariablePtr) , OwningGraph(InParams.OwningGraph)
13 Пустое тело функции.
```

<a id="sym-686061"></a>

## Metasound::Frontend::FVariableController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 16 · function

```
bool Metasound::Frontend::FVariableController::IsValid() const
```

AST · строки 16–23

```
18 Если (nullptr != VariablePtr.Get())
20   Возвращает OwningGraph->IsValid()
22 Возвращает false
```

<a id="sym-686062"></a>

## Metasound::Frontend::FVariableController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 25 · function

```
FGuid Metasound::Frontend::FVariableController::GetID() const
```

AST · строки 25–32

```
27 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
29   Возвращает Variable->ID
31 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-686063"></a>

## Metasound::Frontend::FVariableController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 35 · function

```
const FName & Metasound::Frontend::FVariableController::GetDataType() const
```

Границы Ctags · строки 35–42

```
37 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
39   Возвращает Variable->TypeName
41 Возвращает Invalid::GetInvalidName()
```

<a id="sym-686064"></a>

## Metasound::Frontend::FVariableController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 45 · function

```
const FName & Metasound::Frontend::FVariableController::GetName() const
```

Границы Ctags · строки 45–52

```
47 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
49   Возвращает Variable->Name
51 Возвращает Invalid::GetInvalidName()
```

<a id="sym-686065"></a>

## Metasound::Frontend::FVariableController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 54 · function

```
void Metasound::Frontend::FVariableController::SetName(const FName & InName)
```

AST · строки 54–60

```
56 Если (FMetasoundFrontendVariable* Variable = VariablePtr.Get())
58   Записывает в Variable->Name значение InName
```

<a id="sym-686066"></a>

## Metasound::Frontend::FVariableController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 64 · function

```
FText Metasound::Frontend::FVariableController::GetDisplayName() const
```

AST · строки 64–71

```
66 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
68   Возвращает Variable->DisplayName
70 Возвращает Invalid::GetInvalidText()
```

<a id="sym-686067"></a>

## Metasound::Frontend::FVariableController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 73 · function

```
void Metasound::Frontend::FVariableController::SetDisplayName(const FText & InDisplayName)
```

AST · строки 73–79

```
75 Если (FMetasoundFrontendVariable* Variable = VariablePtr.Get())
77   Записывает в Variable->DisplayName значение InDisplayName
```

<a id="sym-686068"></a>

## Metasound::Frontend::FVariableController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 82 · function

```
FText Metasound::Frontend::FVariableController::GetDescription() const
```

AST · строки 82–89

```
84 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
86   Возвращает Variable->Description
88 Возвращает Invalid::GetInvalidText()
```

<a id="sym-686069"></a>

## Metasound::Frontend::FVariableController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 91 · function

```
void Metasound::Frontend::FVariableController::SetDescription(const FText & InDescription)
```

AST · строки 91–97

```
93 Если (FMetasoundFrontendVariable* Variable = VariablePtr.Get())
95   Записывает в Variable->Description значение InDescription
```

<a id="sym-686070"></a>

## Metasound::Frontend::FVariableController::FindMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 100 · function

```
FNodeHandle Metasound::Frontend::FVariableController::FindMutatorNode()
```

AST · строки 100–111

```
102 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
104   Если (Metasound::FrontendInvalidID != Variable->MutatorNodeID)
106     Возвращает OwningGraph->GetNodeWithID(Variable->MutatorNodeID)
110 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-686071"></a>

## Metasound::Frontend::FVariableController::FindMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 113 · function

```
FConstNodeHandle Metasound::Frontend::FVariableController::FindMutatorNode() const
```

AST · строки 113–124

```
115 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
117   Если (Metasound::FrontendInvalidID != Variable->MutatorNodeID)
119     Возвращает OwningGraph->GetNodeWithID(Variable->MutatorNodeID)
123 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-686072"></a>

## Metasound::Frontend::FVariableController::FindAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 125 · function

```
TArray<FNodeHandle> Metasound::Frontend::FVariableController::FindAccessorNodes()
```

AST · строки 125–133

```
127 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
129   Возвращает GetNodeArray(Variable->AccessorNodeIDs)
132 Возвращает TArray<FNodeHandle>()
```

<a id="sym-686073"></a>

## Metasound::Frontend::FVariableController::FindAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 134 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FVariableController::FindAccessorNodes() const
```

AST · строки 134–142

```
136 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
138   Возвращает GetNodeArray(Variable->AccessorNodeIDs)
141 Возвращает TArray<FConstNodeHandle>()
```

<a id="sym-686074"></a>

## Metasound::Frontend::FVariableController::FindDeferredAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 144 · function

```
TArray<FNodeHandle> Metasound::Frontend::FVariableController::FindDeferredAccessorNodes()
```

AST · строки 144–152

```
146 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
148   Возвращает GetNodeArray(Variable->DeferredAccessorNodeIDs)
151 Возвращает TArray<FNodeHandle>()
```

<a id="sym-686075"></a>

## Metasound::Frontend::FVariableController::FindDeferredAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 154 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FVariableController::FindDeferredAccessorNodes() const
```

AST · строки 154–161

```
156 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
158   Возвращает GetNodeArray(Variable->DeferredAccessorNodeIDs)
160 Возвращает TArray<FConstNodeHandle>()
```

<a id="sym-686076"></a>

## Metasound::Frontend::FVariableController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 164 · function

```
FGraphHandle Metasound::Frontend::FVariableController::GetOwningGraph()
```

AST · строки 164–167

```
166 Возвращает OwningGraph
```

<a id="sym-686077"></a>

## Metasound::Frontend::FVariableController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 170 · function

```
FConstGraphHandle Metasound::Frontend::FVariableController::GetOwningGraph() const
```

AST · строки 170–173

```
172 Возвращает OwningGraph
```

<a id="sym-686078"></a>

## Metasound::Frontend::FVariableController::GetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 176 · function

```
const FMetasoundFrontendLiteral & Metasound::Frontend::FVariableController::GetLiteral() const
```

Границы Ctags · строки 176–184

```
178 Если (const FMetasoundFrontendVariable* Variable = VariablePtr.Get())
180   Возвращает Variable->Literal
183 Возвращает Invalid::GetInvalidLiteral()
```

<a id="sym-686079"></a>

## Metasound::Frontend::FVariableController::SetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 187 · function

```
bool Metasound::Frontend::FVariableController::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 187–196

```
189 Если (FMetasoundFrontendVariable* Variable = VariablePtr.Get())
191   Записывает в Variable->Literal значение InLiteral
192   Возвращает true
195 Возвращает false
```

<a id="sym-686080"></a>

## Metasound::Frontend::FVariableController::GetNodeArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 198 · function

```
TArray<FNodeHandle> Metasound::Frontend::FVariableController::GetNodeArray(const TArray<FGuid> & InNodeIDs)
```

AST · строки 198–210

```
200 Объявляет — TArray<FNodeHandle> Nodes;
201 Перебор — for (const FGuid& ID : InNodeIDs)
203   Объявляет — FNodeHandle Node = OwningGraph->GetNodeWithID(ID);
204   Если (Node->IsValid())
206     Вызывает Nodes.Add(Node)
209 Возвращает Nodes
```

<a id="sym-686081"></a>

## Metasound::Frontend::FVariableController::GetNodeArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 212 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FVariableController::GetNodeArray(const TArray<FGuid> & InNodeIDs) const
```

AST · строки 212–224

```
214 Объявляет — TArray<FConstNodeHandle> Nodes;
215 Перебор — for (const FGuid& ID : InNodeIDs)
217   Объявляет — FConstNodeHandle Node = OwningGraph->GetNodeWithID(ID);
218   Если (Node->IsValid())
220     Вызывает Nodes.Add(Node)
223 Возвращает Nodes
```

<a id="sym-686082"></a>

## Metasound::Frontend::FVariableController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 226 · function

```
FDocumentAccess Metasound::Frontend::FVariableController::ShareAccess()
```

AST · строки 226–230

```
228 Объявляет — FDocumentAccess Access;
229 Возвращает Access
```

<a id="sym-686083"></a>

## Metasound::Frontend::FVariableController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.cpp, строка 232 · function

```
FConstDocumentAccess Metasound::Frontend::FVariableController::ShareAccess() const
```

AST · строки 232–236

```
234 Объявляет — FConstDocumentAccess Access;
235 Возвращает Access
```

<a id="sym-686084"></a>

## Metasound::Frontend::FVariableController::FVariableController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 26 · prototype

```
UE_API Metasound::Frontend::FVariableController::FVariableController(const FInitParams & InParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-686085"></a>

## Metasound::Frontend::FVariableController::~FVariableController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 27 · prototype

```
Metasound::Frontend::FVariableController::~FVariableController()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686086"></a>

## Metasound::Frontend::FVariableController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 30 · prototype

```
UE_API bool Metasound::Frontend::FVariableController::IsValid() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686061)

Комментарий исходника

```
Returns true if the controller is in a valid state.
```

<a id="sym-686087"></a>

## Metasound::Frontend::FVariableController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 32 · prototype

```
UE_API FGuid Metasound::Frontend::FVariableController::GetID() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686062)

<a id="sym-686088"></a>

## Metasound::Frontend::FVariableController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 35 · prototype

```
UE_API const FName & Metasound::Frontend::FVariableController::GetDataType() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686063)

Комментарий исходника

```
Returns the data type name associated with this variable.
```

<a id="sym-686089"></a>

## Metasound::Frontend::FVariableController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 38 · prototype

```
UE_API const FName & Metasound::Frontend::FVariableController::GetName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686064)

Комментарий исходника

```
Returns the name associated with this variable.
```

<a id="sym-686090"></a>

## Metasound::Frontend::FVariableController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 41 · prototype

```
UE_API void Metasound::Frontend::FVariableController::SetName(const FName & InName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686065)

Комментарий исходника

```
Sets the name associated with this variable.
```

<a id="sym-686091"></a>

## Metasound::Frontend::FVariableController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 45 · prototype

```
UE_API FText Metasound::Frontend::FVariableController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686066)

Комментарий исходника

```
Returns the human readable name associated with this variable.
```

<a id="sym-686092"></a>

## Metasound::Frontend::FVariableController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 48 · prototype

```
UE_API void Metasound::Frontend::FVariableController::SetDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686067)

Комментарий исходника

```
Sets the human readable name associated with this variable.
```

<a id="sym-686093"></a>

## Metasound::Frontend::FVariableController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 51 · prototype

```
UE_API FText Metasound::Frontend::FVariableController::GetDescription() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686068)

Комментарий исходника

```
Returns the human readable description associated with this variable.
```

<a id="sym-686094"></a>

## Metasound::Frontend::FVariableController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 54 · prototype

```
UE_API void Metasound::Frontend::FVariableController::SetDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0687.md#sym-686069)

Комментарий исходника

```
Sets the human readable description associated with this variable.
```

<a id="sym-686095"></a>

## Metasound::Frontend::FVariableController::FindMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 58 · prototype

```
UE_API FNodeHandle Metasound::Frontend::FVariableController::FindMutatorNode()
```

[Разбор связанной реализации](symbols-0687.md#sym-686070)

Комментарий исходника

```
Returns the mutator node associated with this variable.
```

<a id="sym-686096"></a>

## Metasound::Frontend::FVariableController::FindMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 61 · prototype

```
UE_API FConstNodeHandle Metasound::Frontend::FVariableController::FindMutatorNode() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686071)

Комментарий исходника

```
Returns the mutator node associated with this variable.
```

<a id="sym-686097"></a>

## Metasound::Frontend::FVariableController::FindAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 64 · prototype

```
UE_API TArray<FNodeHandle> Metasound::Frontend::FVariableController::FindAccessorNodes()
```

[Разбор связанной реализации](symbols-0687.md#sym-686072)

Комментарий исходника

```
Returns the accessor nodes associated with this variable.
```

<a id="sym-686098"></a>

## Metasound::Frontend::FVariableController::FindAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 67 · prototype

```
UE_API TArray<FConstNodeHandle> Metasound::Frontend::FVariableController::FindAccessorNodes() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686073)

Комментарий исходника

```
Returns the accessor nodes associated with this variable.
```

<a id="sym-686099"></a>

## Metasound::Frontend::FVariableController::FindDeferredAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 70 · prototype

```
UE_API TArray<FNodeHandle> Metasound::Frontend::FVariableController::FindDeferredAccessorNodes()
```

[Разбор связанной реализации](symbols-0687.md#sym-686074)

Комментарий исходника

```
Returns the deferred accessor nodes associated with this variable.
```

<a id="sym-686100"></a>

## Metasound::Frontend::FVariableController::FindDeferredAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 73 · prototype

```
UE_API TArray<FConstNodeHandle> Metasound::Frontend::FVariableController::FindDeferredAccessorNodes() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686075)

Комментарий исходника

```
Returns the deferred accessor nodes associated with this variable.
```

<a id="sym-686101"></a>

## Metasound::Frontend::FVariableController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 76 · prototype

```
UE_API FGraphHandle Metasound::Frontend::FVariableController::GetOwningGraph()
```

[Разбор связанной реализации](symbols-0687.md#sym-686076)

Комментарий исходника

```
Returns a FGraphHandle to the node which owns this variable.
```

<a id="sym-686102"></a>

## Metasound::Frontend::FVariableController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 79 · prototype

```
UE_API FConstGraphHandle Metasound::Frontend::FVariableController::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686077)

Комментарий исходника

```
Returns a FConstGraphHandle to the node which owns this variable.
```

<a id="sym-686103"></a>

## Metasound::Frontend::FVariableController::GetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 82 · prototype

```
UE_API const FMetasoundFrontendLiteral & Metasound::Frontend::FVariableController::GetLiteral() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686078)

Комментарий исходника

```
Returns the value for the given variable instance if set.
```

<a id="sym-686104"></a>

## Metasound::Frontend::FVariableController::SetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 85 · prototype

```
UE_API bool Metasound::Frontend::FVariableController::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0687.md#sym-686079)

Комментарий исходника

```
Sets the value for the given variable instance
```

<a id="sym-686105"></a>

## Metasound::Frontend::FVariableController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 88 · prototype

```
UE_API FConstDocumentAccess Metasound::Frontend::FVariableController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686083)

<a id="sym-686106"></a>

## Metasound::Frontend::FVariableController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 89 · prototype

```
UE_API FDocumentAccess Metasound::Frontend::FVariableController::ShareAccess()
```

[Разбор связанной реализации](symbols-0687.md#sym-686082)

<a id="sym-686107"></a>

## Metasound::Frontend::FVariableController::GetNodeArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 91 · prototype

```
UE_API TArray<FNodeHandle> Metasound::Frontend::FVariableController::GetNodeArray(const TArray<FGuid> & InNodeIDs)
```

[Разбор связанной реализации](symbols-0687.md#sym-686080)

<a id="sym-686108"></a>

## Metasound::Frontend::FVariableController::GetNodeArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendVariableController.h, строка 92 · prototype

```
UE_API TArray<FConstNodeHandle> Metasound::Frontend::FVariableController::GetNodeArray(const TArray<FGuid> & InNodeIDs) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686081)

<a id="sym-686109"></a>

## Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::FGraphOperatorFactoryAdapter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 13 · function

```
Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::FGraphOperatorFactoryAdapter(const IGraph & InGraph)
```

Границы Ctags · строки 13–17

```
16 Пустое тело функции.
```

<a id="sym-686110"></a>

## Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 19 · function

```
TUniquePtr<IOperator> Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

Границы Ctags · строки 19–38

```
25 Объявляет — FInputVertexInterfaceData InputData = InParams.InputData;
26 Вызывает CreateDefaultsIfNotBound(InParams.OperatorSettings, InputData)
28 Объявляет — FBuildOperatorParams ForwardParams { *Graph, // Point to correct INode instance InParams.OperatorSettings, InputData, InParams.Environment, InParams.Builder, InParams.GraphRenderCost };
37 Возвращает GraphFactory->CreateOperator(ForwardParams, OutResults)
```

<a id="sym-686111"></a>

## Metasound::Frontend::FGraphNode::FGraphNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 40 · function

```
Metasound::Frontend::FGraphNode::FGraphNode(const FNodeInitData & InNodeInitData,TSharedRef<const IGraph> InGraphToWrap)
```

AST · строки 40–43

```
41 Инициализирует — : FGraphNode(FNodeData(InNodeInitData.InstanceName, InNodeInitData.InstanceID, InGraphToWrap->GetVertexInterface()), MoveTemp(InGraphToWrap))
42 Пустое тело функции.
```

<a id="sym-686112"></a>

## Metasound::Frontend::FGraphNode::FGraphNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 45 · function

```
Metasound::Frontend::FGraphNode::FGraphNode(FNodeData InNodeData,TSharedRef<const IGraph> InGraphToWrap)
```

AST · строки 45–50

```
46 Инициализирует — : NodeData(MoveTemp(InNodeData)) , Factory(MakeShared<FGraphOperatorFactoryAdapter>(*InGraphToWrap)) , Graph(MoveTemp(InGraphToWrap))
49 Пустое тело функции.
```

<a id="sym-686113"></a>

## Metasound::Frontend::FGraphNode::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 52 · function

```
const FName & Metasound::Frontend::FGraphNode::GetInstanceName() const
```

Возвращает результат Graph->GetInstanceName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 52–57

```
56 Возвращает Graph->GetInstanceName()
```

<a id="sym-686114"></a>

## Metasound::Frontend::FGraphNode::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 59 · function

```
const FGuid & Metasound::Frontend::FGraphNode::GetInstanceID() const
```

Границы Ctags · строки 59–62

```
61 Возвращает NodeData.ID
```

<a id="sym-686115"></a>

## Metasound::Frontend::FGraphNode::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 64 · function

```
const FNodeClassMetadata & Metasound::Frontend::FGraphNode::GetMetadata() const
```

Возвращает результат Graph->GetMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–67

```
66 Возвращает Graph->GetMetadata()
```

<a id="sym-686116"></a>

## Metasound::Frontend::FGraphNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 69 · function

```
const FVertexInterface & Metasound::Frontend::FGraphNode::GetVertexInterface() const
```

Границы Ctags · строки 69–72

```
71 Возвращает NodeData.Interface
```

<a id="sym-686117"></a>

## Metasound::Frontend::FGraphNode::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 74 · function

```
void Metasound::Frontend::FGraphNode::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

AST · строки 74–84

```
76 Если (FInputDataVertex* Vertex = NodeData.Interface.GetInputInterface().Find(InVertexName))
78   Вызывает Vertex->SetDefaultLiteral(InLiteral)
80 Иначе
82   Вызывает UE_LOGF(LogMetaSound, Error, "Could not set default input. Could not find input vertex %ls on node %ls of node class %ls", *InVertexName.ToString(), *GetInstanceName().ToString(), *GetMetadata().ClassName.ToString())
```

<a id="sym-686118"></a>

## Metasound::Frontend::FGraphNode::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 86 · function

```
TSharedPtr<const IOperatorData> Metasound::Frontend::FGraphNode::GetOperatorData() const
```

AST · строки 86–89

```
88 Возвращает NodeData.OperatorData
```

<a id="sym-686119"></a>

## Metasound::Frontend::FGraphNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.cpp, строка 91 · function

```
FOperatorFactorySharedRef Metasound::Frontend::FGraphNode::GetDefaultOperatorFactory() const
```

AST · строки 91–94

```
93 Возвращает Factory
```

<a id="sym-686120"></a>

## Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::FGraphOperatorFactoryAdapter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 26 · prototype

```
Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::FGraphOperatorFactoryAdapter(const IGraph & InGraph)
```

[Разбор связанной реализации](symbols-0687.md#sym-686109)

<a id="sym-686121"></a>

## Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::~FGraphOperatorFactoryAdapter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 27 · prototype

```
Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::~FGraphOperatorFactoryAdapter()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686122"></a>

## Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 29 · prototype

```
TUniquePtr<IOperator> Metasound::Frontend::FGraphNode::FGraphOperatorFactoryAdapter::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0687.md#sym-686110)

<a id="sym-686123"></a>

## Metasound::Frontend::FGraphNode::FGraphNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 37 · prototype

```
Metasound::Frontend::FGraphNode::FGraphNode(const FNodeInitData & InNodeInitData,TSharedRef<const IGraph> InGraphToWrap)
```

[Разбор связанной реализации](symbols-0687.md#sym-686111)

<a id="sym-686124"></a>

## Metasound::Frontend::FGraphNode::FGraphNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 39 · prototype

```
Metasound::Frontend::FGraphNode::FGraphNode(FNodeData InNodeData,TSharedRef<const IGraph> InGraphToWrap)
```

[Разбор связанной реализации](symbols-0687.md#sym-686112)

<a id="sym-686125"></a>

## Metasound::Frontend::FGraphNode::GetInstanceName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 41 · prototype

```
const FName & Metasound::Frontend::FGraphNode::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686113)

<a id="sym-686126"></a>

## Metasound::Frontend::FGraphNode::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 43 · prototype

```
const FGuid & Metasound::Frontend::FGraphNode::GetInstanceID() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686114)

<a id="sym-686127"></a>

## Metasound::Frontend::FGraphNode::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 45 · prototype

```
const FNodeClassMetadata & Metasound::Frontend::FGraphNode::GetMetadata() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686115)

<a id="sym-686128"></a>

## Metasound::Frontend::FGraphNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 47 · prototype

```
const FVertexInterface & Metasound::Frontend::FGraphNode::GetVertexInterface() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686116)

<a id="sym-686129"></a>

## Metasound::Frontend::FGraphNode::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 49 · prototype

```
void Metasound::Frontend::FGraphNode::SetDefaultInput(const FVertexName & InVertexName,const FLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0687.md#sym-686117)

<a id="sym-686130"></a>

## Metasound::Frontend::FGraphNode::GetOperatorData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 51 · prototype

```
TSharedPtr<const IOperatorData> Metasound::Frontend::FGraphNode::GetOperatorData() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686118)

<a id="sym-686131"></a>

## Metasound::Frontend::FGraphNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundGraphNode.h, строка 53 · prototype

```
FOperatorFactorySharedRef Metasound::Frontend::FGraphNode::GetDefaultOperatorFactory() const
```

[Разбор связанной реализации](symbols-0687.md#sym-686119)

<a id="sym-686132"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::FNonExecutableInputOperatorBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 18 · function

```
Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::FNonExecutableInputOperatorBase(const FVertexName & InVertexName,FAnyDataReference && InDataRef)
```

AST · строки 18–22

```
19 Инициализирует — : VertexName(InVertexName) , DataRef(MoveTemp(InDataRef))
21 Пустое тело функции.
```

<a id="sym-686133"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 24 · function

```
void Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindVertex с аргументами VertexName, DataRef. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает InOutVertexData.BindVertex(VertexName, DataRef)
```

<a id="sym-686134"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 29 · function

```
void Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

Передаёт управление InOutVertexData.BindVertex с аргументами VertexName, DataRef. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает InOutVertexData.BindVertex(VertexName, DataRef)
```

<a id="sym-686135"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 34 · function

```
IOperator::FExecuteFunction Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–37

```
36 Возвращает nullptr
```

<a id="sym-686136"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetPostExecuteFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 39 · function

```
IOperator::FPostExecuteFunction Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetPostExecuteFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 39–42

```
41 Возвращает nullptr
```

<a id="sym-686137"></a>

## Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetResetFunction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 44 · function

```
IOperator::FResetFunction Metasound::MetasoundInputNodePrivate::FNonExecutableInputOperatorBase::GetResetFunction()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–47

```
46 Возвращает nullptr
```

<a id="sym-686138"></a>

## Metasound::FInputNode::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 51 · function

```
FName Metasound::FInputNode::GetVariantName(EVertexAccessType InVertexAccess)
```

AST · строки 51–61

```
53 Если (EVertexAccessType::Value == InVertexAccess)
55   Возвращает ConstructorVariant
57 Иначе
59   Возвращает FName()
```

<a id="sym-686139"></a>

## Metasound::FInputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 63 · function

```
FVertexInterface Metasound::FInputNode::CreateVertexInterface(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess,const FLiteral & InLiteral)
```

AST · строки 63–73

```
65 Возвращает FVertexInterface( FInputVertexInterface( FInputDataVertex(InVertexName, InDataTypeName, FDataVertexMetadata{ FText::GetEmpty() }, InVertexAccess, InLiteral) ), FOutputVertexInterface( FOutputDataVertex(InVertexName, InDataTypeName, FDataVertexMetadata{ FText::GetEmpty() }, InVertexAccess) ) )
```

<a id="sym-686140"></a>

## Metasound::FInputNode::CreateDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 76 · function

```
FVertexInterface Metasound::FInputNode::CreateDefaultVertexInterface(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess,const FLiteral * InDefaultLiteral)
```

AST · строки 76–86

```
78 Если (InDefaultLiteral)
80   Возвращает CreateVertexInterface(InVertexName, InDataTypeName, InVertexAccess, *InDefaultLiteral)
82 Иначе
84   Возвращает CreateVertexInterface(InVertexName, InDataTypeName, InVertexAccess, FLiteral())
```

<a id="sym-686141"></a>

## Metasound::FInputNode::GetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 88 · function

```
FText Metasound::FInputNode::GetInputDescription()
```

Возвращает результат METASOUND_LOCTEXT с аргументами "Metasound_InputNodeDescription", "Input into the parent MetaSound graph.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает METASOUND_LOCTEXT("Metasound_InputNodeDescription", "Input into the parent MetaSound graph.")
```

<a id="sym-686142"></a>

## Metasound::FInputNode::GetNodeMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 93 · function

```
FNodeClassMetadata Metasound::FInputNode::GetNodeMetadata(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess)
```

Возвращает результат CreateNodeClassMetadata с аргументами InVertexName, InDataTypeName, InVertexAccess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает CreateNodeClassMetadata(InVertexName, InDataTypeName, InVertexAccess)
```

<a id="sym-686143"></a>

## Metasound::FInputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 98 · function

```
FNodeClassMetadata Metasound::FInputNode::CreateNodeClassMetadata(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccess)
```

AST · строки 98–111

```
100 Объявляет — FNodeClassMetadata Info;
102 Записывает в Info.ClassName значение { "Input", InDataTypeName, GetVariantName(InVertexAccess) }
103 Записывает в Info.MajorVersion значение 1
104 Записывает в Info.MinorVersion значение 0
105 Записывает в Info.Description значение GetInputDescription()
106 Записывает в Info.Author значение PluginAuthor
107 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
108 Записывает в Info.DefaultInterface значение CreateDefaultVertexInterface(InVertexName, InDataTypeName, InVertexAccess)
110 Возвращает Info
```

<a id="sym-686144"></a>

## Metasound::FInputNode::FInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 113 · function

```
Metasound::FInputNode::FInputNode(FInputNodeConstructorParams && InParams,const FName & InDataTypeName,EVertexAccessType InVertexAccess,FOperatorFactorySharedRef InFactory)
```

AST · строки 113–116

```
114 Инициализирует — : FInputNode(MoveTemp(InFactory), FNodeData{InParams.NodeName, InParams.InstanceID, CreateVertexInterface(InParams.VertexName, InDataTypeName, InVertexAccess, InParams.InitParam)}, MakeShared<const FNodeClassMetadata>(CreateNodeClassMetadata(InParams.VertexName, InDataTypeName, InVertexAccess)))
115 Пустое тело функции.
```

<a id="sym-686145"></a>

## Metasound::FInputNode::FInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 118 · function

```
Metasound::FInputNode::FInputNode(FOperatorFactorySharedRef InFactory,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 118–122

```
119 Инициализирует — : FBasicNode(MoveTemp(InNodeData), MoveTemp(InClassMetadata)) , Factory(MoveTemp(InFactory))
121 Пустое тело функции.
```

<a id="sym-686146"></a>

## Metasound::FInputNode::GetVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 124 · function

```
const FVertexName & Metasound::FInputNode::GetVertexName() const
```

Границы Ctags · строки 124–129

```
126 Объявляет — const FInputVertexInterface& Inputs = GetVertexInterface().GetInputInterface();
127 Вызывает check(Inputs.Num() == 1)
128 Возвращает Inputs.At(0).VertexName
```

<a id="sym-686147"></a>

## Metasound::FInputNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundInputNode.cpp, строка 131 · function

```
TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::FInputNode::GetDefaultOperatorFactory() const
```

AST · строки 131–134

```
133 Возвращает Factory
```

<a id="sym-686148"></a>

## Metasound::StructDeserializerBackendUtilities::ClearPropertyValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 40 · function

```
bool Metasound::StructDeserializerBackendUtilities::ClearPropertyValue(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 40–58

```
42 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer);
44 Если (ArrayProperty != nullptr)
46   Если (ArrayProperty->Inner != Property)
48     Возвращает false
51   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
52   Записывает в ArrayIndex значение ArrayHelper.AddValue()
55 Вызывает Property->ClearValue_InContainer(Data, ArrayIndex)
57 Возвращает true
```

<a id="sym-686149"></a>

## Metasound::StructDeserializerBackendUtilities::GetPropertyValuePtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 71 · function

```
void * Metasound::StructDeserializerBackendUtilities::GetPropertyValuePtr(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 71–94

```
73 Вызывает check(Property)
75 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer))
77   Если (ArrayProperty->Inner != Property)
79     Возвращает nullptr
82   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
83   Объявляет — int32 Index = ArrayHelper.AddValue();
85   Возвращает ArrayHelper.GetRawPtr(Index)
88 Если (ArrayIndex >= Property->ArrayDim)
90   Возвращает nullptr
93 Возвращает Property->template ContainerPtrToValuePtr<void>(Data, ArrayIndex)
```

<a id="sym-686150"></a>

## Metasound::StructDeserializerBackendUtilities::SetPropertyValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 107 · function

```
bool Metasound::StructDeserializerBackendUtilities::SetPropertyValue(PropertyType * Property,FProperty * Outer,void * Data,int32 ArrayIndex,const ValueType & Value)
```

AST · строки 107–116

```
109 Если (void* Ptr = GetPropertyValuePtr(Property, Outer, Data, ArrayIndex))
111   Вызывает Property->SetPropertyValue(Ptr, Value)
112   Возвращает true
115 Возвращает false
```

<a id="sym-686151"></a>

## Metasound::JsonStructSerializerBackend::WritePropertyValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 123 · function

```
void Metasound::JsonStructSerializerBackend::WritePropertyValue(const TSharedRef<JsonWriterType> JsonWriter,const FStructSerializerState & State,const ValueType & Value)
```

AST · строки 123–142

```
125 Если ((State.ValueProperty == nullptr) || (State.ValueProperty->ArrayDim > 1) || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>())
130   Вызывает JsonWriter->WriteValue(Value)
132 Иначе
132   Если (State.KeyProperty != nullptr)
134     Объявляет — FString KeyString;
135     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
136     Вызывает JsonWriter->WriteValue(KeyString, Value)
138   Иначе
140     Вызывает JsonWriter->WriteValue(State.ValueProperty->GetName(), Value)
```

<a id="sym-686152"></a>

## Metasound::JsonStructSerializerBackend::WriteNull

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 145 · function

```
void Metasound::JsonStructSerializerBackend::WriteNull(const TSharedRef<TJsonWriter<UCS2CHAR>> JsonWriter,const FStructSerializerState & State)
```

AST · строки 145–164

```
147 Если ((State.ValueProperty == nullptr) || (State.ValueProperty->ArrayDim > 1) || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>())
152   Вызывает JsonWriter->WriteNull()
154 Иначе
154   Если (State.KeyProperty != nullptr)
156     Объявляет — FString KeyString;
157     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
158     Вызывает JsonWriter->WriteNull(KeyString)
160   Иначе
162     Вызывает JsonWriter->WriteNull(State.ValueProperty->GetName())
```

<a id="sym-686153"></a>

## Metasound::TJsonStructSerializerBackend::TJsonStructSerializerBackend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 184 · function

```
Metasound::TJsonStructSerializerBackend::TJsonStructSerializerBackend(FArchive & InArchive,const EStructSerializerBackendFlags InFlags)
```

AST · строки 184–187

```
185 Инициализирует — : JsonWriter(TJsonWriter<CharType, PrintPolicy>::Create(&InArchive)) , Flags(InFlags)
187 Пустое тело функции.
```

<a id="sym-686154"></a>

## Metasound::TJsonStructSerializerBackend::~TJsonStructSerializerBackend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 189 · prototype

```
Metasound::TJsonStructSerializerBackend::~TJsonStructSerializerBackend()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686155"></a>

## Metasound::TJsonStructSerializerBackend::BeginArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 195 · function

```
void Metasound::TJsonStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

AST · строки 195–211

```
197 Если (State.ValueProperty->GetOwner<FArrayProperty>())
199   Вызывает JsonWriter->WriteArrayStart()
201 Иначе
201   Если (State.KeyProperty != nullptr)
203     Объявляет — FString KeyString;
204     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
205     Вызывает JsonWriter->WriteArrayStart(KeyString)
207   Иначе
209     Вызывает JsonWriter->WriteArrayStart(State.ValueProperty->GetName())
```

<a id="sym-686156"></a>

## Metasound::TJsonStructSerializerBackend::BeginStructure

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 213 · function

```
void Metasound::TJsonStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

AST · строки 213–236

```
215 Если (State.ValueProperty != nullptr)
217   Если (State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>())
219     Вызывает JsonWriter->WriteObjectStart()
221   Иначе
221     Если (State.KeyProperty != nullptr)
223       Объявляет — FString KeyString;
224       Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
225       Вызывает JsonWriter->WriteObjectStart(KeyString)
227     Иначе
229       Вызывает JsonWriter->WriteObjectStart(State.ValueProperty->GetName())
232 Иначе
234   Вызывает JsonWriter->WriteObjectStart()
```

<a id="sym-686157"></a>

## Metasound::TJsonStructSerializerBackend::EndArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 238 · function

```
void Metasound::TJsonStructSerializerBackend::EndArray(const FStructSerializerState & State)
```

Передаёт управление JsonWriter->WriteArrayEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-686158"></a>

## Metasound::TJsonStructSerializerBackend::EndStructure

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 243 · function

```
void Metasound::TJsonStructSerializerBackend::EndStructure(const FStructSerializerState & State)
```

Передаёт управление JsonWriter->WriteObjectEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-686159"></a>

## Metasound::TJsonStructSerializerBackend::WriteComment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 248 · function

```
void Metasound::TJsonStructSerializerBackend::WriteComment(const FString & Comment)
```

AST · строки 248–251

```
249 Пустое тело функции.
```

<a id="sym-686160"></a>

## Metasound::TJsonStructSerializerBackend::WriteProperty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 253 · function

```
void Metasound::TJsonStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

AST · строки 253–380

```
255 Объявляет — using namespace JsonStructSerializerBackend;
258 Если (State.FieldType == FBoolProperty::StaticClass())
260   Вызывает WritePropertyValue(JsonWriter, State, CastFieldChecked<FBoolProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
264 Иначе
264   Если (State.FieldType == FEnumProperty::StaticClass())
266     Объявляет — FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(State.ValueProperty);
268     Вызывает WritePropertyValue(JsonWriter, State, EnumProperty->GetEnum()->GetNameStringByValue(EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(EnumProperty->ContainerPtrToValuePtr<void>(State.ValueData, ArrayIndex))))
270   Иначе
270     Если (State.FieldType == FByteProperty::StaticClass())
272       Объявляет — FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(State.ValueProperty);
274       Если (ByteProperty->IsEnum())
276         Вызывает WritePropertyValue(JsonWriter, State, ByteProperty->Enum->GetNameStringByValue(ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex)))
278       Иначе
280         Вызывает WritePropertyValue(JsonWriter, State, (double)ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
285     Иначе
285       Если (State.FieldType == FDoubleProperty::StaticClass())
287         Вызывает WritePropertyValue(JsonWriter, State, CastFieldChecked<FDoubleProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
289       Иначе
289         Если (State.FieldType == FFloatProperty::StaticClass())
291           Вызывает WritePropertyValue(JsonWriter, State, CastFieldChecked<FFloatProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
295         Иначе
295           Если (State.FieldType == FIntProperty::StaticClass())
297             Вызывает WritePropertyValue(JsonWriter, State, (double)CastFieldChecked<FIntProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
299           Иначе
299             Если (State.FieldType == FInt8Property::StaticClass())
301               Вызывает WritePropertyValue(JsonWriter, State, (double)CastFieldChecked<FInt8Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
303             Иначе
303               Если (State.FieldType == FInt16Property::StaticClass())
305                 Вызывает WritePropertyValue(JsonWriter, State, (double)CastFieldChecked<FInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
307               Иначе
307                 Если (State.FieldType == FInt64Property::StaticClass())
309                   Вызывает WritePropertyValue(JsonWriter, State, (double)CastFieldChecked<FInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
313                 Иначе
313                   Если (State.FieldType == FUInt16Property::StaticClass())
315                     Вызывает WritePropertyValue(JsonWriter, State, (double)CastFieldChecked<FUInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
317                   Иначе
317                     Если (State.FieldType == FUInt32Property::StaticClass())
319                       Вызывает WritePropertyValue(JsonWriter, State, (double)CastFieldChecked<FUInt32Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
321                     Иначе
321                       Если (State.FieldType == FUInt64Property::StaticClass())
323                         Вызывает WritePropertyValue(JsonWriter, State, (double)CastFieldChecked<FUInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
327                       Иначе
327                         Если (State.FieldType == FNameProperty::StaticClass())
329                           Вызывает WritePropertyValue(JsonWriter, State, CastFieldChecked<FNameProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex).ToString())
331                         Иначе
331                           Если (State.FieldType == FStrProperty::StaticClass())
333                             Вызывает WritePropertyValue(JsonWriter, State, CastFieldChecked<FStrProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
335                           Иначе
335                             Если (State.FieldType == FTextProperty::StaticClass())
337                               Объявляет — const FText& TextValue = CastFieldChecked<FTextProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
338                               Если (EnumHasAnyFlags(Flags, EStructSerializerBackendFlags::WriteTextAsComplexString))
340                                 Объявляет — FString TextValueString;
341                                 Вызывает FTextStringHelper::WriteToBuffer(TextValueString, TextValue)
342                                 Вызывает WritePropertyValue(JsonWriter, State, TextValueString)
344                               Иначе
346                                 Вызывает WritePropertyValue(JsonWriter, State, TextValue.ToString())
351                             Иначе
351                               Если (State.FieldType == FSoftClassProperty::StaticClass())
353                                 Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftClassProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
354                                 Вызывает WritePropertyValue(JsonWriter, State, Value.IsValid() ? Value->GetPathName() : FString())
356                               Иначе
356                                 Если (State.FieldType == FWeakObjectProperty::StaticClass())
358                                   Объявляет — FWeakObjectPtr const& Value = CastFieldChecked<FWeakObjectProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
359                                   Вызывает WritePropertyValue(JsonWriter, State, Value.IsValid() ? Value.Get()->GetPathName() : FString())
361                                 Иначе
361                                   Если (State.FieldType == FSoftObjectProperty::StaticClass())
363                                     Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftObjectProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
364                                     Вызывает WritePropertyValue(JsonWriter, State, Value.ToString())
366                                   Иначе
366                                     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(State.ValueProperty))
371                                       Объявляет — UObject* const Value = ObjectProperty->GetObjectPropertyValue_InContainer(State.ValueData, ArrayIndex);
372                                       Вызывает WritePropertyValue(JsonWriter, State, Value ? Value->GetPathName() : FString())
376                                     Иначе
378                                       Вызывает UE_LOGF(LogSerialization, Verbose, "FJsonStructSerializerBackend: Property %ls cannot be serialized, because its type (%ls) is not supported", *State.ValueProperty->GetFName().ToString(), *State.ValueType->GetFName().ToString())
```

<a id="sym-686161"></a>

## Metasound::TJsonStructSerializerBackend::GetWriter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 385 · function

```
TSharedRef<TJsonWriter<CharType,PrintPolicy>> & Metasound::TJsonStructSerializerBackend::GetWriter()
```

Границы Ctags · строки 385–388

```
387 Возвращает JsonWriter
```

<a id="sym-686162"></a>

## Metasound::TJsonStructDeserializerBackend::TJsonStructDeserializerBackend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 416 · function

```
Metasound::TJsonStructDeserializerBackend::TJsonStructDeserializerBackend(FArchive & Archive)
```

AST · строки 416–418

```
417 Инициализирует — : JsonReader(TJsonReader<CharType>::Create(&Archive))
418 Пустое тело функции.
```

<a id="sym-686163"></a>

## Metasound::TJsonStructDeserializerBackend::~TJsonStructDeserializerBackend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 420 · prototype

```
Metasound::TJsonStructDeserializerBackend::~TJsonStructDeserializerBackend()
```

Явное объявление · строки 420–420

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686164"></a>

## Metasound::TJsonStructDeserializerBackend::GetCurrentPropertyName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 426 · function

```
const FString & Metasound::TJsonStructDeserializerBackend::GetCurrentPropertyName() const
```

Возвращает результат JsonReader->GetIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 426–429

```
428 Возвращает JsonReader->GetIdentifier()
```

<a id="sym-686165"></a>

## Metasound::TJsonStructDeserializerBackend::GetDebugString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 431 · function

```
FString Metasound::TJsonStructDeserializerBackend::GetDebugString() const
```

AST · строки 431–434

```
433 Возвращает FString::Printf(TEXT("Line: %u, Ch: %u"), JsonReader->GetLineNumber(), JsonReader->GetCharacterNumber())
```

<a id="sym-686166"></a>

## Metasound::TJsonStructDeserializerBackend::GetLastErrorMessage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 436 · function

```
const FString & Metasound::TJsonStructDeserializerBackend::GetLastErrorMessage() const
```

Возвращает результат JsonReader->GetErrorMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 436–439

```
438 Возвращает JsonReader->GetErrorMessage()
```

<a id="sym-686167"></a>

## Metasound::TJsonStructDeserializerBackend::GetNextToken

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 441 · function

```
bool Metasound::TJsonStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

AST · строки 441–484

```
443 Если (!JsonReader->ReadNext(LastNotation))
445   Возвращает false
448 Выбор ветви — switch (LastNotation)
450   Ветка EJsonNotation::ArrayEnd
451     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayEnd
452     Выходит из ближайшего цикла или switch — break;
454   Ветка EJsonNotation::ArrayStart
455     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayStart
456     Выходит из ближайшего цикла или switch — break;
458   Ветка EJsonNotation::Boolean
459   Ветка EJsonNotation::Null
460   Ветка EJsonNotation::Number
461   Ветка EJsonNotation::String
463     Записывает в OutToken значение EStructDeserializerBackendTokens::Property
465     Выходит из ближайшего цикла или switch — break;
467   Ветка EJsonNotation::Error
468     Записывает в OutToken значение EStructDeserializerBackendTokens::Error
469     Выходит из ближайшего цикла или switch — break;
471   Ветка EJsonNotation::ObjectEnd
472     Записывает в OutToken значение EStructDeserializerBackendTokens::StructureEnd
473     Выходит из ближайшего цикла или switch — break;
475   Ветка EJsonNotation::ObjectStart
476     Записывает в OutToken значение EStructDeserializerBackendTokens::StructureStart
477     Выходит из ближайшего цикла или switch — break;
479   Ветка default
480     Записывает в OutToken значение EStructDeserializerBackendTokens::None
483 Возвращает true
```

<a id="sym-686168"></a>

## Metasound::TJsonStructDeserializerBackend::ReadProperty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 486 · function

```
bool Metasound::TJsonStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 486–664

```
488 Выбор ветви — switch (LastNotation)
491   Ветка EJsonNotation::Boolean
493     Объявляет — bool BoolValue = JsonReader->GetValueAsBoolean();
495     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
497       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(BoolProperty, Outer, Data, ArrayIndex, BoolValue)
500     Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
502     Вызывает UE_LOGF(LogSerialization, Verbose, "Boolean field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), BoolValue ? *(CoreTexts.True.ToString()) : *(CoreTexts.False.ToString()), *Property->GetClass()->GetName(), *GetDebugString())
504     Возвращает false
506     Выходит из ближайшего цикла или switch — break;
509   Ветка EJsonNotation::Number
511     Объявляет — double NumericValue = JsonReader->GetValueAsNumber();
513     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
515       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, (int8)NumericValue)
518     Если (FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
520       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(DoubleProperty, Outer, Data, ArrayIndex, (double)NumericValue)
523     Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
525       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FloatProperty, Outer, Data, ArrayIndex, (float)NumericValue)
528     Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property))
530       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(IntProperty, Outer, Data, ArrayIndex, (int32)NumericValue)
533     Если (FUInt32Property* UInt32Property = CastField<FUInt32Property>(Property))
535       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(UInt32Property, Outer, Data, ArrayIndex, (uint32)NumericValue)
538     Если (FInt16Property* Int16Property = CastField<FInt16Property>(Property))
540       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int16Property, Outer, Data, ArrayIndex, (int16)NumericValue)
543     Если (FUInt16Property* FInt16Property = CastField<FUInt16Property>(Property))
545       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FInt16Property, Outer, Data, ArrayIndex, (uint16)NumericValue)
548     Если (FInt64Property* Int64Property = CastField<FInt64Property>(Property))
550       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int64Property, Outer, Data, ArrayIndex, (int64)NumericValue)
553     Если (FUInt64Property* FInt64Property = CastField<FUInt64Property>(Property))
555       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FInt64Property, Outer, Data, ArrayIndex, (uint64)NumericValue)
558     Если (FInt8Property* Int8Property = CastField<FInt8Property>(Property))
560       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int8Property, Outer, Data, ArrayIndex, (int8)NumericValue)
563     Вызывает UE_LOGF(LogSerialization, Verbose, "Numeric field %ls with value '%f' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), NumericValue, *Property->GetClass()->GetName(), *GetDebugString())
565     Возвращает false
567     Выходит из ближайшего цикла или switch — break;
570   Ветка EJsonNotation::Null
571     Возвращает StructDeserializerBackendUtilities::ClearPropertyValue(Property, Outer, Data, ArrayIndex)
574   Ветка EJsonNotation::String
576     Объявляет — const FString& StringValue = JsonReader->GetValueAsString();
578     Если (FStrProperty* StrProperty = CastField<FStrProperty>(Property))
580       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(StrProperty, Outer, Data, ArrayIndex, StringValue)
583     Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
585       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(NameProperty, Outer, Data, ArrayIndex, FName(*StringValue))
588     Если (FTextProperty* TextProperty = CastField<FTextProperty>(Property))
590       Объявляет — FText TextValue;
591       Если (!FTextStringHelper::ReadFromBuffer(*StringValue, TextValue))
593         Записывает в TextValue значение FText::FromString(StringValue)
595       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(TextProperty, Outer, Data, ArrayIndex, TextValue)
598     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
600       Если (!ByteProperty->Enum)
602         Возвращает false
605       Объявляет — int32 Value = ByteProperty->Enum->GetValueByName(*StringValue);
606       Если (Value == INDEX_NONE)
608         Возвращает false
611       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, (uint8)Value)
614     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
616       Объявляет — int64 Value = EnumProperty->GetEnum()->GetValueByName(*StringValue);
617       Если (Value == INDEX_NONE)
619         Возвращает false
622       Если (void* ElementPtr = StructDeserializerBackendUtilities::GetPropertyValuePtr(EnumProperty, Outer, Data, ArrayIndex))
624         Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(ElementPtr, Value)
625         Возвращает true
628       Возвращает false
631     Если (FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
633       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ClassProperty, Outer, Data, ArrayIndex, LoadObject<UClass>(nullptr, *StringValue, nullptr, LOAD_NoWarn))
636     Если (FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(Property))
638       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(SoftClassProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(LoadObject<UClass>(nullptr, *StringValue, nullptr, LOAD_NoWarn)))
641     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
643       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ObjectProperty, Outer, Data, ArrayIndex, StaticFindObject(ObjectProperty->PropertyClass, nullptr, *StringValue))
646     Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
648       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(WeakObjectProperty, Outer, Data, ArrayIndex, FWeakObjectPtr(StaticFindObject(WeakObjectProperty->PropertyClass, nullptr, *StringValue)))
651     Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
653       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(SoftObjectProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(FSoftObjectPath(StringValue)))
656     Вызывает UE_LOGF(LogSerialization, Verbose, "String field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), *StringValue, *Property->GetClass()->GetName(), *GetDebugString())
658     Возвращает false
660     Выходит из ближайшего цикла или switch — break;
663 Возвращает true
```

<a id="sym-686169"></a>

## Metasound::TJsonStructDeserializerBackend::SkipArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 666 · function

```
void Metasound::TJsonStructDeserializerBackend::SkipArray()
```

Передаёт управление JsonReader->SkipArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 666–669

```
668 Вызывает JsonReader->SkipArray()
```

<a id="sym-686170"></a>

## Metasound::TJsonStructDeserializerBackend::SkipStructure

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 671 · function

```
void Metasound::TJsonStructDeserializerBackend::SkipStructure()
```

Передаёт управление JsonReader->SkipObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает JsonReader->SkipObject()
```

<a id="sym-686171"></a>

## Metasound::TJsonStructDeserializerBackend::GetLastIdentifier

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 677 · function

```
FString & Metasound::TJsonStructDeserializerBackend::GetLastIdentifier()
```

Границы Ctags · строки 677–680

```
679 Возвращает LastIdentifier
```

<a id="sym-686172"></a>

## Metasound::TJsonStructDeserializerBackend::GetLastNotation

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 682 · function

```
EJsonNotation Metasound::TJsonStructDeserializerBackend::GetLastNotation()
```

AST · строки 682–685

```
684 Возвращает LastNotation
```

<a id="sym-686173"></a>

## Metasound::TJsonStructDeserializerBackend::GetReader

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundJsonBackend.h, строка 687 · function

```
TSharedRef<TJsonReader<CharType>> & Metasound::TJsonStructDeserializerBackend::GetReader()
```

Границы Ctags · строки 687–690

```
689 Возвращает JsonReader
```

<a id="sym-686174"></a>

## Metasound::FLiteralNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundLiteralNode.cpp, строка 13 · function

```
FVertexInterface Metasound::FLiteralNode::CreateVertexInterface(const FName & InDataTypeName,EVertexAccessType InAccessType)
```

AST · строки 13–28

```
15 Объявляет — using namespace LiteralNodeNames;
16 Объявляет — const FDataVertexMetadata OutputMetadata { FText::GetEmpty() // description , METASOUND_GET_PARAM_DISPLAYNAME(OutputValue) // display name };
22 Возвращает FVertexInterface( FInputVertexInterface(), FOutputVertexInterface( FOutputDataVertex(METASOUND_GET_PARAM_NAME(OutputValue), InDataTypeName, OutputMetadata, InAccessType) ) )
```

<a id="sym-686175"></a>

## Metasound::FLiteralNode::GetNodeMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundLiteralNode.cpp, строка 30 · function

```
FNodeClassMetadata Metasound::FLiteralNode::GetNodeMetadata(const FName & InDataTypeName,EVertexAccessType InAccessType)
```

AST · строки 30–46

```
32 Объявляет — FNodeClassMetadata Info;
34 Записывает в Info.ClassName значение {"Literal", InDataTypeName, ""}
35 Записывает в Info.MajorVersion значение 1
36 Записывает в Info.MinorVersion значение 0
37 Ветка препроцессора — #if WITH_EDITOR
38   Записывает в Info.DisplayName значение FText::Format(LOCTEXT("Metasound_LiteralNodeDisplayNameFormat", "Literal {0}"), FText::FromName(InDataTypeName))
39   Записывает в Info.Description значение LOCTEXT("Metasound_LiteralNodeDescription", "Literal accessible within a parent Metasound graph.")
41 Записывает в Info.Author значение PluginAuthor
42 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
43 Записывает в Info.DefaultInterface значение CreateVertexInterface(InDataTypeName, InAccessType)
45 Возвращает Info
```

<a id="sym-686176"></a>

## Metasound::FLiteralNode::FLiteralNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundLiteralNode.cpp, строка 48 · function

```
Metasound::FLiteralNode::FLiteralNode(const FVertexName & InInstanceName,const FGuid & InInstanceID,const FName & InDataTypeName,EVertexAccessType InAccessType,FOperatorFactorySharedRef InFactory)
```

AST · строки 48–53

```
49 Инициализирует — : FNode(InInstanceName, InInstanceID, GetNodeMetadata(InDataTypeName, InAccessType)) , Interface(CreateVertexInterface(InDataTypeName, InAccessType)) , Factory(InFactory)
52 Пустое тело функции.
```

<a id="sym-686177"></a>

## Metasound::FLiteralNode::GetVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundLiteralNode.cpp, строка 55 · function

```
const FVertexInterface & Metasound::FLiteralNode::GetVertexInterface() const
```

Границы Ctags · строки 55–58

```
57 Возвращает Interface
```

<a id="sym-686178"></a>

## Metasound::FLiteralNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundLiteralNode.cpp, строка 60 · function

```
TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::FLiteralNode::GetDefaultOperatorFactory() const
```

AST · строки 60–63

```
62 Возвращает Factory
```

<a id="sym-686179"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::FNodeRegistryEntryBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 13 · function

```
Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::FNodeRegistryEntryBase(const Metasound::FNodeClassMetadata & InMetadata,const FModuleInfo & InOwningModuleInfo)
```

AST · строки 13–21

```
14 Инициализирует — : ClassMetadata(MakeShared<FNodeClassMetadata>(InMetadata)) , FrontendClass(GenerateClass(InMetadata)) #if WITH_EDITORONLY_DATA , PluginName(InOwningModuleInfo.PluginName) , ModuleName(InOwningModuleInfo.ModuleName)
20 Пустое тело функции.
```

<a id="sym-686180"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 23 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetFrontendClass() const
```

Границы Ctags · строки 23–26

```
25 Возвращает FrontendClass
```

<a id="sym-686181"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetImplementedInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 28 · function

```
const TSet<FMetasoundFrontendVersion> * Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetImplementedInterfaces() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–31

```
30 Возвращает nullptr
```

<a id="sym-686182"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetDefaultVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 33 · function

```
FVertexInterface Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetDefaultVertexInterface() const
```

Возвращает результат FVertexInterface с аргументами ClassMetadata->DefaultInterface. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FVertexInterface(ClassMetadata->DefaultInterface)
```

<a id="sym-686183"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 38 · function

```
const FClassInterface & Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetClassInterface() const
```

Границы Ctags · строки 38–41

```
40 Возвращает ClassMetadata->DefaultInterface
```

<a id="sym-686184"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::CreateFrontendNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 43 · function

```
TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::CreateFrontendNodeConfiguration() const
```

AST · строки 43–46

```
45 Возвращает TInstancedStruct<FMetaSoundFrontendNodeConfiguration>()
```

<a id="sym-686185"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::IsCompatibleNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 48 · function

```
bool Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::IsCompatibleNodeConfiguration(TConstStructView<FMetaSoundFrontendNodeConfiguration> InNodeConfiguration) const
```

AST · строки 48–52

```
51 Возвращает !InNodeConfiguration.IsValid()
```

<a id="sym-686186"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 54 · function

```
TSharedRef<const FNodeClassMetadata> Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetNodeClassMetadata() const
```

AST · строки 54–57

```
56 Возвращает ClassMetadata
```

<a id="sym-686187"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetPluginName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 59 · function

```
FName Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetPluginName() const
```

AST · строки 59–62

```
61 Возвращает PluginName
```

<a id="sym-686188"></a>

## Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetModuleName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 64 · function

```
FName Metasound::Frontend::NodeRegistrationPrivate::FNodeRegistryEntryBase::GetModuleName() const
```

AST · строки 64–67

```
66 Возвращает ModuleName
```

<a id="sym-686189"></a>

## Metasound::Frontend::NodeRegistrationPrivate::RegisterNodeInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 70 · function

```
bool Metasound::Frontend::NodeRegistrationPrivate::RegisterNodeInternal(TUniquePtr<INodeClassRegistryEntry> && InEntry)
```

AST · строки 70–77

```
72 Объявляет — Frontend::FNodeRegistryKey Key = INodeClassRegistry::Get()->RegisterNode(MoveTemp(InEntry));
73 Объявляет — const bool bSuccessfullyRegisteredNode = Key.IsValid();
74 Вызывает ensureAlwaysMsgf(bSuccessfullyRegisteredNode, TEXT("Registering node class failed. Please check the logs."))
76 Возвращает bSuccessfullyRegisteredNode
```

<a id="sym-686190"></a>

## Metasound::Frontend::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 81 · function

```
bool Metasound::Frontend::UnregisterNode(const FNodeClassRegistryKey & InRegistryKey,const FModuleInfo & InModuleInfo)
```

AST · строки 81–99

```
83 Объявляет — INodeClassRegistry& Registry = INodeClassRegistry::GetChecked();
85 Ветка препроцессора — #if WITH_EDITORONLY_DATA && !UE_BUILD_SHIPPING
86   Если (Registry.IsNodeRegistered(InRegistryKey))
90     Объявляет — const FName ExpectedPlugin = Registry.GetOwningPluginName(InRegistryKey);
91     Объявляет — const FName ExpectedModule = Registry.GetOwningModuleName(InRegistryKey);
92     Объявляет — const bool bIsMatchingModuleInfo = (InModuleInfo.PluginName == ExpectedPlugin) && (InModuleInfo.ModuleName == ExpectedModule);
94     Вызывает UE_CLOGF(!bIsMatchingModuleInfo, LogMetaSound, Error, "Owning Module Info does not match between registration and unregistration of node %ls. Expected unregistration to come from plugin %ls and module %ls, but encountered it from plugin %ls and module %ls", *InRegistryKey.ToString(), *ExpectedPlugin.ToString(), *ExpectedModule.ToString(), *InModuleInfo.PluginName.ToString(), *InModuleInfo.ModuleName.ToString())
98 Возвращает Registry.UnregisterNode(InRegistryKey)
```

<a id="sym-686191"></a>

## Metasound::Frontend::UnregisterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundNodeRegistrationMacro.cpp, строка 101 · function

```
bool Metasound::Frontend::UnregisterNode(const FNodeClassMetadata & InMetadata,const FModuleInfo & InModuleInfo)
```

AST · строки 101–104

```
103 Возвращает UnregisterNode(FNodeClassRegistryKey(InMetadata), InModuleInfo)
```

<a id="sym-686192"></a>

## Metasound::OutputNodePrivate::FOutputOperator::FOutputOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 18 · prototype

```
Metasound::OutputNodePrivate::FOutputOperator::FOutputOperator(const FVertexName & InVertexName,const FAnyDataReference & InDataReference)
```

[Разбор связанной реализации](symbols-0687.md#sym-686198)

<a id="sym-686193"></a>

## Metasound::OutputNodePrivate::FOutputOperator::~FOutputOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 19 · prototype

```
Metasound::OutputNodePrivate::FOutputOperator::~FOutputOperator()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686194"></a>

## Metasound::OutputNodePrivate::FOutputOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 21 · prototype

```
void Metasound::OutputNodePrivate::FOutputOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0687.md#sym-686199)

<a id="sym-686195"></a>

## Metasound::OutputNodePrivate::FOutputOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 22 · prototype

```
void Metasound::OutputNodePrivate::FOutputOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

[Разбор связанной реализации](symbols-0687.md#sym-686200)

<a id="sym-686196"></a>

## Metasound::OutputNodePrivate::FOutputOperatorFactory::FOutputOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 33 · prototype

```
Metasound::OutputNodePrivate::FOutputOperatorFactory::FOutputOperatorFactory(const FVertexName & InVertexName)
```

[Разбор связанной реализации](symbols-0687.md#sym-686201)

<a id="sym-686197"></a>

## Metasound::OutputNodePrivate::FOutputOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 34 · prototype

```
TUniquePtr<IOperator> Metasound::OutputNodePrivate::FOutputOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

[Разбор связанной реализации](symbols-0687.md#sym-686202)

<a id="sym-686198"></a>

## Metasound::OutputNodePrivate::FOutputOperator::FOutputOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 40 · function

```
Metasound::OutputNodePrivate::FOutputOperator::FOutputOperator(const FVertexName & InVertexName,const FAnyDataReference & InDataReference)
```

AST · строки 40–44

```
41 Инициализирует — : VertexName(InVertexName) , DataReference(InDataReference)
43 Пустое тело функции.
```

<a id="sym-686199"></a>

## Metasound::OutputNodePrivate::FOutputOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 46 · function

```
void Metasound::OutputNodePrivate::FOutputOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindVertex с аргументами VertexName, DataReference. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает InVertexData.BindVertex(VertexName, DataReference)
```

<a id="sym-686200"></a>

## Metasound::OutputNodePrivate::FOutputOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 51 · function

```
void Metasound::OutputNodePrivate::FOutputOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

Передаёт управление InVertexData.BindVertex с аргументами VertexName, DataReference. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает InVertexData.BindVertex(VertexName, DataReference)
```

<a id="sym-686201"></a>

## Metasound::OutputNodePrivate::FOutputOperatorFactory::FOutputOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 56 · function

```
Metasound::OutputNodePrivate::FOutputOperatorFactory::FOutputOperatorFactory(const FVertexName & InVertexName)
```

AST · строки 56–59

```
57 Инициализирует — : VertexName(InVertexName)
58 Пустое тело функции.
```

<a id="sym-686202"></a>

## Metasound::OutputNodePrivate::FOutputOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 61 · function

```
TUniquePtr<IOperator> Metasound::OutputNodePrivate::FOutputOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 61–100

```
63 Объявляет — using namespace OutputNodePrivate;
65 Объявляет — const FInputDataVertex& Vertex = InParams.InputData.GetVertex(VertexName);
68 Если (const FAnyDataReference* Ref = InParams.InputData.FindDataReference(VertexName))
70   Вызывает checkf(IsCastable(Ref->GetDataTypeName(), Vertex.DataTypeName), TEXT("Mismatched data type names on output node (%s). Expected (%s), received (%s)."), *VertexName.ToString(), *Vertex.DataTypeName.ToString(), *(Ref->GetDataTypeName().ToString()))
71   Возвращает MakeUnique<FOutputOperator>(VertexName, *Ref)
73 Иначе
76   Объявляет — Frontend::IDataTypeRegistry& DataTypeRegistry = Frontend::IDataTypeRegistry::Get();
78   Если (const Frontend::IDataTypeRegistryEntry* Entry = DataTypeRegistry.FindDataTypeRegistryEntry(Vertex.DataTypeName))
80     Объявляет — FLiteral Literal = Vertex.GetDefaultLiteral();
81     Если (!Literal.IsValid())
85       Записывает в Literal значение DataTypeRegistry.CreateDefaultLiteral(Vertex.DataTypeName)
89     Объявляет — TOptional<FAnyDataReference> DataReference = Entry->CreateDataReference(EDataReferenceAccessType::Value, Literal, InParams.OperatorSettings);
90     Если (DataReference.IsSet())
92       Возвращает MakeUnique<FOutputOperator>(VertexName, *DataReference)
98 Вызывает OutResults.Errors.Emplace(MakeUnique<FMissingOutputNodeInputReferenceError>(InParams.Node))
99 Возвращает TUniquePtr<IOperator>(nullptr)
```

<a id="sym-686203"></a>

## Metasound::FOutputNode::GetVariantName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 104 · function

```
FName Metasound::FOutputNode::GetVariantName(EVertexAccessType InVertexAccessType)
```

AST · строки 104–116

```
106 Объявляет — using namespace OutputNodePrivate;
108 Если (EVertexAccessType::Value == InVertexAccessType)
110   Возвращает ValueVertexAccessVariantName
112 Иначе
114   Возвращает ReferenceVertexAccessVariantName
```

<a id="sym-686204"></a>

## Metasound::FOutputNode::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 118 · function

```
FVertexInterface Metasound::FOutputNode::CreateVertexInterface(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccessType)
```

AST · строки 118–130

```
120 Объявляет — static const FText VertexDescription = METASOUND_LOCTEXT("Metasound_OutputVertexDescription", "Output from the parent Metasound graph.");
122 Возвращает FVertexInterface( FInputVertexInterface( FInputDataVertex(InVertexName, InDataTypeName, FDataVertexMetadata{VertexDescription}, InVertexAccessType) ), FOutputVertexInterface( FOutputDataVertex(InVertexName, InDataTypeName, FDataVertexMetadata{VertexDescription}, InVertexAccessType) ) )
```

<a id="sym-686205"></a>

## Metasound::FOutputNode::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 132 · function

```
FNodeClassMetadata Metasound::FOutputNode::CreateNodeClassMetadata(const FVertexName & InVertexName,const FName & InDataTypeName,EVertexAccessType InVertexAccessType)
```

AST · строки 132–145

```
134 Объявляет — FNodeClassMetadata Info;
136 Записывает в Info.ClassName значение { "Output", InDataTypeName, GetVariantName(InVertexAccessType)}
137 Записывает в Info.MajorVersion значение 1
138 Записывает в Info.MinorVersion значение 0
139 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_OutputNodeDescription", "Output from the parent Metasound graph.")
140 Записывает в Info.Author значение PluginAuthor
141 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
142 Записывает в Info.DefaultInterface значение CreateVertexInterface(InVertexName, InDataTypeName, InVertexAccessType)
144 Возвращает Info
```

<a id="sym-686206"></a>

## Metasound::FOutputNode::FOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 147 · function

```
Metasound::FOutputNode::FOutputNode(const FVertexName & InVertexName,FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 147–151

```
148 Инициализирует — : FBasicNode(MoveTemp(InNodeData), MoveTemp(InClassMetadata)) , Factory(MakeShared<OutputNodePrivate::FOutputOperatorFactory, ESPMode::ThreadSafe>(InVertexName))
150 Пустое тело функции.
```

<a id="sym-686207"></a>

## Metasound::FOutputNode::FOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 153 · function

```
Metasound::FOutputNode::FOutputNode(const FVertexName & InVertexName,const FGuid & InInstanceID,const FVertexName & InInstanceName,const FName & InDataTypeName,EVertexAccessType InVertexAccessType)
```

AST · строки 153–158

```
154 Инициализирует — : FOutputNode(InVertexName, FNodeData{InInstanceName, InInstanceID, CreateVertexInterface(InVertexName, InDataTypeName, InVertexAccessType)}, MakeShared<FNodeClassMetadata>(CreateNodeClassMetadata(InVertexName, InDataTypeName, InVertexAccessType)))
157 Пустое тело функции.
```

<a id="sym-686208"></a>

## Metasound::FOutputNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundOutputNode.cpp, строка 160 · function

```
TSharedRef<IOperatorFactory,ESPMode::ThreadSafe> Metasound::FOutputNode::GetDefaultOperatorFactory() const
```

AST · строки 160–163

```
162 Возвращает Factory
```

<a id="sym-686209"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetasoundParamPack,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-686210"></a>

## UMetasoundParameterPack::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 27 · function

```
TSharedPtr<Audio::IProxyData> UMetasoundParameterPack::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

AST · строки 27–30

```
29 Возвращает MakeShared<FMetasoundParameterPackProxy>(ParameterStorage)
```

<a id="sym-686211"></a>

## UMetasoundParameterPack::CreateSendAddressFromEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 32 · function

```
Metasound::FSendAddress UMetasoundParameterPack::CreateSendAddressFromEnvironment(const Metasound::FMetasoundEnvironment & InEnvironment)
```

AST с фрагментами · строки 32–37

```
34 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromEnvironment(InEnvironment, MetasoundParameterPack::RoutingName, Metasound::GetMetasoundDataTypeName<FMetasoundParameterStorageWrapper>());
36 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-686212"></a>

## UMetasoundParameterPack::GetClassInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 39 · function

```
FMetasoundFrontendClassInput UMetasoundParameterPack::GetClassInput()
```

AST · строки 39–49

```
41 Объявляет — FMetasoundFrontendClassInput ClassInput;
42 Записывает в ClassInput.Name значение MetasoundParameterPack::RoutingName
43 Записывает в ClassInput.TypeName значение Metasound::GetMetasoundDataTypeName<FMetasoundParameterStorageWrapper>()
45 Объявляет — constexpr UObject* NullObjectPtr = nullptr;
46 Записывает в ClassInput.InitDefault() значение FAudioParameter { MetasoundParameterPack::RoutingName, NullObjectPtr }
48 Возвращает ClassInput
```

<a id="sym-686213"></a>

## UMetasoundParameterPack::MakeMetasoundParameterPack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 51 · function

```
UMetasoundParameterPack * UMetasoundParameterPack::MakeMetasoundParameterPack()
```

AST · строки 51–54

```
53 Возвращает NewObject<UMetasoundParameterPack>()
```

<a id="sym-686214"></a>

## UMetasoundParameterPack::SetBool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 56 · function

```
ESetParamResult UMetasoundParameterPack::SetBool(FName Name,bool InValue,bool OnlyIfExists)
```

AST · строки 56–59

```
58 Возвращает SetParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<bool>(), InValue, OnlyIfExists)
```

<a id="sym-686215"></a>

## UMetasoundParameterPack::SetInt

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 61 · function

```
ESetParamResult UMetasoundParameterPack::SetInt(FName Name,int32 InValue,bool OnlyIfExists)
```

AST · строки 61–64

```
63 Возвращает SetParameter<int32>(Name, Metasound::GetMetasoundDataTypeName<int32>(), InValue, OnlyIfExists)
```

<a id="sym-686216"></a>

## UMetasoundParameterPack::SetFloat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 66 · function

```
ESetParamResult UMetasoundParameterPack::SetFloat(FName Name,float InValue,bool OnlyIfExists)
```

AST · строки 66–69

```
68 Возвращает SetParameter<float>(Name, Metasound::GetMetasoundDataTypeName<float>(), InValue, OnlyIfExists)
```

<a id="sym-686217"></a>

## UMetasoundParameterPack::SetString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 71 · function

```
ESetParamResult UMetasoundParameterPack::SetString(FName Name,const FString & InValue,bool OnlyIfExists)
```

AST · строки 71–74

```
73 Возвращает SetParameter<FString>(Name, Metasound::GetMetasoundDataTypeName<FString>(), InValue, OnlyIfExists)
```

<a id="sym-686218"></a>

## UMetasoundParameterPack::SetTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 76 · function

```
ESetParamResult UMetasoundParameterPack::SetTrigger(FName Name,bool OnlyIfExists)
```

AST · строки 76–79

```
78 Возвращает SetParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>(), true, OnlyIfExists)
```

<a id="sym-686219"></a>

## UMetasoundParameterPack::GetBool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 81 · function

```
bool UMetasoundParameterPack::GetBool(FName Name,ESetParamResult & Result) const
```

AST · строки 81–84

```
83 Возвращает GetParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<bool>(), Result)
```

<a id="sym-686220"></a>

## UMetasoundParameterPack::GetInt

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 86 · function

```
int32 UMetasoundParameterPack::GetInt(FName Name,ESetParamResult & Result) const
```

AST · строки 86–89

```
88 Возвращает GetParameter<int32>(Name, Metasound::GetMetasoundDataTypeName<int32>(), Result)
```

<a id="sym-686221"></a>

## UMetasoundParameterPack::GetFloat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 91 · function

```
float UMetasoundParameterPack::GetFloat(FName Name,ESetParamResult & Result) const
```

AST · строки 91–94

```
93 Возвращает GetParameter<float>(Name, Metasound::GetMetasoundDataTypeName<float>(), Result)
```

<a id="sym-686222"></a>

## UMetasoundParameterPack::GetString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 96 · function

```
FString UMetasoundParameterPack::GetString(FName Name,ESetParamResult & Result) const
```

AST · строки 96–99

```
98 Возвращает GetParameter<FString>(Name, Metasound::GetMetasoundDataTypeName<FString>(), Result)
```

<a id="sym-686223"></a>

## UMetasoundParameterPack::GetTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 101 · function

```
bool UMetasoundParameterPack::GetTrigger(FName Name,ESetParamResult & Result) const
```

AST · строки 101–104

```
103 Возвращает GetParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>(), Result)
```

<a id="sym-686224"></a>

## UMetasoundParameterPack::GetBoolParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 106 · function

```
bool * UMetasoundParameterPack::GetBoolParameterPtr(FName Name) const
```

AST · строки 106–109

```
108 Возвращает GetParameterPtr<bool>(Name, Metasound::GetMetasoundDataTypeName<bool>())
```

<a id="sym-686225"></a>

## UMetasoundParameterPack::GetIntParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 111 · function

```
int32 * UMetasoundParameterPack::GetIntParameterPtr(FName Name) const
```

AST · строки 111–114

```
113 Возвращает GetParameterPtr<int32>(Name, Metasound::GetMetasoundDataTypeName<int32>())
```

<a id="sym-686226"></a>

## UMetasoundParameterPack::GetFloatParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 116 · function

```
float * UMetasoundParameterPack::GetFloatParameterPtr(FName Name) const
```

AST · строки 116–119

```
118 Возвращает GetParameterPtr<float>(Name, Metasound::GetMetasoundDataTypeName<float>())
```

<a id="sym-686227"></a>

## UMetasoundParameterPack::GetStringParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 121 · function

```
FString * UMetasoundParameterPack::GetStringParameterPtr(FName Name) const
```

AST · строки 121–124

```
123 Возвращает GetParameterPtr<FString>(Name, Metasound::GetMetasoundDataTypeName<FString>())
```

<a id="sym-686228"></a>

## UMetasoundParameterPack::GetTriggerParameterPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 126 · function

```
bool * UMetasoundParameterPack::GetTriggerParameterPtr(FName Name) const
```

AST · строки 126–129

```
128 Возвращает GetParameterPtr<bool>(Name, Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>())
```

<a id="sym-686229"></a>

## UMetasoundParameterPack::HasBool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 131 · function

```
bool UMetasoundParameterPack::HasBool(FName Name) const
```

AST · строки 131–134

```
133 Возвращает HasParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<bool>())
```

<a id="sym-686230"></a>

## UMetasoundParameterPack::HasInt

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 136 · function

```
bool UMetasoundParameterPack::HasInt(FName Name) const
```

AST · строки 136–139

```
138 Возвращает HasParameter<int32>(Name, Metasound::GetMetasoundDataTypeName<int32>())
```

<a id="sym-686231"></a>

## UMetasoundParameterPack::HasFloat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 141 · function

```
bool UMetasoundParameterPack::HasFloat(FName Name) const
```

AST · строки 141–144

```
143 Возвращает HasParameter<float>(Name, Metasound::GetMetasoundDataTypeName<float>())
```

<a id="sym-686232"></a>

## UMetasoundParameterPack::HasString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 146 · function

```
bool UMetasoundParameterPack::HasString(FName Name) const
```

AST · строки 146–149

```
148 Возвращает HasParameter<FString>(Name, Metasound::GetMetasoundDataTypeName<FString>())
```

<a id="sym-686233"></a>

## UMetasoundParameterPack::HasTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 151 · function

```
bool UMetasoundParameterPack::HasTrigger(FName Name) const
```

AST · строки 151–154

```
153 Возвращает HasParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>())
```

<a id="sym-686234"></a>

## UMetasoundParameterPack::AddBoolParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 156 · function

```
void UMetasoundParameterPack::AddBoolParameter(FName Name,bool InValue)
```

AST · строки 156–159

```
158 Вызывает AddParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<bool>(), InValue)
```

<a id="sym-686235"></a>

## UMetasoundParameterPack::AddIntParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 161 · function

```
void UMetasoundParameterPack::AddIntParameter(FName Name,int32 InValue)
```

AST · строки 161–164

```
163 Вызывает AddParameter<int32>(Name, Metasound::GetMetasoundDataTypeName<int32>(), InValue)
```

<a id="sym-686236"></a>

## UMetasoundParameterPack::AddFloatParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 166 · function

```
void UMetasoundParameterPack::AddFloatParameter(FName Name,float InValue)
```

AST · строки 166–169

```
168 Вызывает AddParameter<float>(Name, Metasound::GetMetasoundDataTypeName<float>(), InValue)
```

<a id="sym-686237"></a>

## UMetasoundParameterPack::AddStringParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 171 · function

```
void UMetasoundParameterPack::AddStringParameter(FName Name,const FString & InValue)
```

AST · строки 171–174

```
173 Вызывает AddParameter<FString>(Name, Metasound::GetMetasoundDataTypeName<FString>(), InValue)
```

<a id="sym-686238"></a>

## UMetasoundParameterPack::AddTriggerParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 176 · function

```
void UMetasoundParameterPack::AddTriggerParameter(FName Name,bool InValue)
```

AST · строки 176–179

```
178 Вызывает AddParameter<bool>(Name, Metasound::GetMetasoundDataTypeName<Metasound::FTrigger>(), InValue)
```

<a id="sym-686239"></a>

## UMetasoundParameterPack::GetParameterStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 181 · function

```
FSharedMetasoundParameterStoragePtr UMetasoundParameterPack::GetParameterStorage() const
```

AST · строки 181–184

```
183 Возвращает ParameterStorage
```

<a id="sym-686240"></a>

## UMetasoundParameterPack::GetCopyOfParameterStorage

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterPack.cpp, строка 186 · function

```
FSharedMetasoundParameterStoragePtr UMetasoundParameterPack::GetCopyOfParameterStorage() const
```

AST · строки 186–193

```
188 Если (!ParameterStorage.IsValid())
190   Возвращает nullptr
192 Возвращает MakeShared<FMetasoundParameterPackStorage>(*ParameterStorage)
```

<a id="sym-686241"></a>

## Metasound::Frontend::ConvertParameterToLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 25 · function

```
FLiteral Metasound::Frontend::ConvertParameterToLiteral(FAudioParameter && InValue)
```

AST · строки 25–105

```
27 Выбор ветви — switch (InValue.ParamType)
29   Ветка EAudioParameterType::Trigger
30   Ветка EAudioParameterType::Boolean
32     Возвращает FLiteral(InValue.BoolParam)
35   Ветка EAudioParameterType::BooleanArray
37     Возвращает FLiteral(MoveTemp(InValue.ArrayBoolParam))
40   Ветка EAudioParameterType::Float
42     Возвращает FLiteral(InValue.FloatParam)
45   Ветка EAudioParameterType::FloatArray
47     Возвращает FLiteral(MoveTemp(InValue.ArrayFloatParam))
50   Ветка EAudioParameterType::Integer
52     Возвращает FLiteral(InValue.IntParam)
55   Ветка EAudioParameterType::IntegerArray
57     Возвращает FLiteral(MoveTemp(InValue.ArrayIntParam))
60   Ветка EAudioParameterType::None
62     Возвращает FLiteral()
65   Ветка EAudioParameterType::NoneArray
67     Объявляет — TArray<FLiteral::FNone> InitArray;
68     Вызывает InitArray.Init(FLiteral::FNone(), InValue.IntParam)
69     Возвращает FLiteral(MoveTemp(InitArray))
72   Ветка EAudioParameterType::Object
74     Если (InValue.ObjectProxies.IsEmpty())
76       Возвращает FLiteral()
79     Возвращает FLiteral(MoveTemp(InValue.ObjectProxies[0]))
82   Ветка EAudioParameterType::ObjectArray
84     Возвращает FLiteral(MoveTemp(InValue.ObjectProxies))
87   Ветка EAudioParameterType::String
89     Возвращает FLiteral(MoveTemp(InValue.StringParam))
92   Ветка EAudioParameterType::StringArray
94     Возвращает FLiteral(MoveTemp(InValue.ArrayStringParam))
97   Ветка default
99     Операция — static_assert(static_cast<int32>(EAudioParameterType::COUNT) == 13, "Possible missing switch case coverage");
100     Вызывает checkNoEntry()
104 Возвращает FLiteral()
```

<a id="sym-686242"></a>

## Metasound::Frontend::ConvertParameterToLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 107 · function

```
FLiteral Metasound::Frontend::ConvertParameterToLiteral(const FAudioParameter & InValue)
```

AST · строки 107–187

```
109 Выбор ветви — switch (InValue.ParamType)
111   Ветка EAudioParameterType::Trigger
112   Ветка EAudioParameterType::Boolean
114     Возвращает FLiteral(InValue.BoolParam)
117   Ветка EAudioParameterType::BooleanArray
119     Возвращает FLiteral(InValue.ArrayBoolParam)
122   Ветка EAudioParameterType::Float
124     Возвращает FLiteral(InValue.FloatParam)
127   Ветка EAudioParameterType::FloatArray
129     Возвращает FLiteral(InValue.ArrayFloatParam)
132   Ветка EAudioParameterType::Integer
134     Возвращает FLiteral(InValue.IntParam)
137   Ветка EAudioParameterType::IntegerArray
139     Возвращает FLiteral(InValue.ArrayIntParam)
142   Ветка EAudioParameterType::None
144     Возвращает FLiteral()
147   Ветка EAudioParameterType::NoneArray
149     Объявляет — TArray<FLiteral::FNone> InitArray;
150     Вызывает InitArray.Init(FLiteral::FNone(), InValue.IntParam)
151     Возвращает FLiteral(InitArray)
154   Ветка EAudioParameterType::Object
156     Если (InValue.ObjectProxies.IsEmpty())
158       Возвращает FLiteral()
161     Возвращает FLiteral(InValue.ObjectProxies.Last())
164   Ветка EAudioParameterType::ObjectArray
166     Возвращает FLiteral(InValue.ObjectProxies)
169   Ветка EAudioParameterType::String
171     Возвращает FLiteral(InValue.StringParam)
174   Ветка EAudioParameterType::StringArray
176     Возвращает FLiteral(InValue.ArrayStringParam)
179   Ветка default
181     Операция — static_assert(static_cast<int32>(EAudioParameterType::COUNT) == 13, "Possible missing switch case coverage");
182     Вызывает checkNoEntry()
186 Возвращает FLiteral()
```

<a id="sym-686243"></a>

## Metasound::Frontend::ConvertParameterToDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 189 · function

```
FName Metasound::Frontend::ConvertParameterToDataType(EAudioParameterType InParameterType)
```

AST · строки 189–222

```
191 Выбор ветви — switch (InParameterType)
193   Ветка EAudioParameterType::Trigger
194   Ветка EAudioParameterType::Boolean
195     Возвращает GetMetasoundDataTypeName<bool>()
196   Ветка EAudioParameterType::BooleanArray
197     Возвращает GetMetasoundDataTypeName<TArray<bool>>()
198   Ветка EAudioParameterType::Float
199     Возвращает GetMetasoundDataTypeName<float>()
200   Ветка EAudioParameterType::FloatArray
201     Возвращает GetMetasoundDataTypeName<TArray<float>>()
202   Ветка EAudioParameterType::Integer
203     Возвращает GetMetasoundDataTypeName<int32>()
204   Ветка EAudioParameterType::IntegerArray
205     Возвращает GetMetasoundDataTypeName<TArray<int32>>()
206   Ветка EAudioParameterType::String
207     Возвращает GetMetasoundDataTypeName<FString>()
208   Ветка EAudioParameterType::StringArray
209     Возвращает GetMetasoundDataTypeName<TArray<FString>>()
211   Ветка EAudioParameterType::Object
212   Ветка EAudioParameterType::ObjectArray
215   Ветка EAudioParameterType::None
216   Ветка EAudioParameterType::NoneArray
217   Ветка default
218     Вызывает ensureAlwaysMsgf(false, TEXT("Failed to convert AudioParameterType to POD MetaSound DataType"))
219   Операция — static_assert(static_cast<int32>(EAudioParameterType::COUNT) == 13, "Possible missing case coverage");
220   Возвращает FName()
```

<a id="sym-686244"></a>

## Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 225 · function

```
FSendAddress Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromEnvironment(const FMetasoundEnvironment & InEnvironment,const FVertexName & InVertexName,const FName & InTypeName)
```

AST с фрагментами · строки 225–238

```
227 Объявляет — using namespace Frontend;
229 Объявляет — uint64 InstanceID = -1;
230 Если (ensure(InEnvironment.Contains<uint64>(CoreInterface::Environment::InstanceID)))
232   Записывает в InstanceID значение InEnvironment.GetValue<uint64>(CoreInterface::Environment::InstanceID)
235 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CreateSendAddressFromInstanceID(InstanceID, InVertexName, InTypeName);
237 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-686245"></a>

## Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromInstanceID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 240 · function

```
FSendAddress Metasound::FMetaSoundParameterTransmitter::CreateSendAddressFromInstanceID(uint64 InInstanceID,const FVertexName & InVertexName,const FName & InTypeName)
```

Возвращает результат FSendAddress с аргументами InVertexName, InTypeName, InInstanceID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает FSendAddress(InVertexName, InTypeName, InInstanceID)
```

<a id="sym-686246"></a>

## Metasound::FMetaSoundParameterTransmitter::FMetaSoundParameterTransmitter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 245 · function

```
Metasound::FMetaSoundParameterTransmitter::FMetaSoundParameterTransmitter(FMetaSoundParameterTransmitter::FInitParams && InInitParams)
```

AST · строки 245–252

```
246 Инициализирует — : Audio::FParameterTransmitterBase(MoveTemp(InInitParams.DefaultParams)) , InstanceID(InInitParams.InstanceID) , DebugMetaSoundName(InInitParams.DebugMetaSoundName) , AvailableParameterNames(MoveTemp(InInitParams.ValidParameterNames)) , DataChannel(MoveTemp(InInitParams.DataChannel))
251 Пустое тело функции.
```

<a id="sym-686247"></a>

## Metasound::FMetaSoundParameterTransmitter::AddAvailableParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 254 · function

```
void Metasound::FMetaSoundParameterTransmitter::AddAvailableParameter(FName InName)
```

Передаёт управление AvailableParameterNames.Add с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает AvailableParameterNames.Add(InName)
```

<a id="sym-686248"></a>

## Metasound::FMetaSoundParameterTransmitter::RemoveAvailableParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 259 · function

```
void Metasound::FMetaSoundParameterTransmitter::RemoveAvailableParameter(FName InName)
```

Передаёт управление AvailableParameterNames.Remove с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает AvailableParameterNames.Remove(InName)
```

<a id="sym-686249"></a>

## Metasound::FMetaSoundParameterTransmitter::SetVirtualizedParameters

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 264 · function

```
bool Metasound::FMetaSoundParameterTransmitter::SetVirtualizedParameters(TArray<FAudioParameter> && InParameters)
```

AST · строки 264–290

```
266 Вызывает check(IsInAudioThread())
268 Объявляет — bool bSuccess = true;
271 Цикл — for (int32 ParamIndex = InParameters.Num() - 1; ParamIndex >= 0; --ParamIndex)
276   Объявляет — FAudioParameter& Param = InParameters[ParamIndex];
277   Если (Param.ParamType == EAudioParameterType::Trigger)
279     Вызывает InParameters.RemoveAtSwap(ParamIndex, 1, EAllowShrinking::No)
283 Если (!InParameters.IsEmpty())
285   Обновляет bSuccess операцией &= с FParameterTransmitterBase::SetParameters(MoveTemp(InParameters))
288 Вызывает InParameters.Reset()
289 Возвращает bSuccess
```

<a id="sym-686250"></a>

## Metasound::FMetaSoundParameterTransmitter::SetParameters

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 292 · function

```
bool Metasound::FMetaSoundParameterTransmitter::SetParameters(TArray<FAudioParameter> && InParameters)
```

AST · строки 292–323

```
294 Вызывает check(IsInAudioThread())
298 Если (IsVirtualized())
300   Возвращает SetVirtualizedParameters(MoveTemp(InParameters))
303 Объявляет — bool bSuccess = true;
305 Цикл — for (int32 ParamIndex = InParameters.Num() - 1; ParamIndex >= 0; --ParamIndex)
307   Объявляет — FAudioParameter& Param = InParameters[ParamIndex];
308   Объявляет — const FName ParamName = Param.ParamName;
309   Если (!SetParameterWithLiteral(ParamName, Frontend::ConvertParameterToLiteral(Param)))
311     Вызывает InParameters.RemoveAtSwap(ParamIndex, EAllowShrinking::No)
312     Записывает в bSuccess значение false
316 Если (!InParameters.IsEmpty())
318   Обновляет bSuccess операцией &= с FParameterTransmitterBase::SetParameters(MoveTemp(InParameters))
321 Вызывает InParameters.Reset()
322 Возвращает bSuccess
```

<a id="sym-686251"></a>

## Metasound::FMetaSoundParameterTransmitter::SetParameterWithLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundParameterTransmitter.cpp, строка 325 · function

```
bool Metasound::FMetaSoundParameterTransmitter::SetParameterWithLiteral(FName InParameterName,const FLiteral & InLiteral)
```

AST · строки 325–344

```
327 Если (AvailableParameterNames.Contains(InParameterName))
329   Если (DataChannel.IsValid())
331     Вызывает DataChannel->Enqueue(FParameter{InParameterName, InLiteral})
334   Возвращает true
338 Если (MetaSoundParameterEnableWarningOnIgnoredParameterCVar)
340   Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to set parameter %ls in asset %ls on instance %lld with value %ls. No runtime modifiable input with that name exists on instance.", *InParameterName.ToString(), *DebugMetaSoundName.ToString(), InstanceID, *LexToString(InLiteral))
343 Возвращает false
```

<a id="sym-686252"></a>

## Metasound::ReceiveNodeInfo::GetClassNameForDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundReceiveNode.cpp, строка 31 · function

```
FNodeClassName Metasound::ReceiveNodeInfo::GetClassNameForDataType(const FName & InDataTypeName)
```

AST · строки 31–34

```
33 Возвращает FNodeClassName { "Receive", InDataTypeName, FName() }
```

<a id="sym-686253"></a>

## Metasound::ReceiveNodeInfo::GetCurrentMajorVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundReceiveNode.cpp, строка 36 · function

```
int32 Metasound::ReceiveNodeInfo::GetCurrentMajorVersion()
```

AST · строки 36–36

```
36 Возвращает 1
```

<a id="sym-686254"></a>

## Metasound::ReceiveNodeInfo::GetCurrentMinorVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundReceiveNode.cpp, строка 38 · function

```
int32 Metasound::ReceiveNodeInfo::GetCurrentMinorVersion()
```

AST · строки 38–38

```
38 Возвращает 0
```

<a id="sym-686255"></a>

## Metasound::ReceiveNodePrivate::CreateNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundReceiveNode.cpp, строка 43 · function

```
Frontend::FNodeClassRegistryKey Metasound::ReceiveNodePrivate::CreateNodeClassRegistryKey(const FName & InDataTypeName)
```

AST · строки 43–47

```
45 Объявляет — using namespace ReceiveNodeInfo;
46 Возвращает Frontend::FNodeClassRegistryKey{EMetasoundFrontendClassType::External, GetClassNameForDataType(InDataTypeName), GetCurrentMajorVersion(), GetCurrentMinorVersion()}
```

<a id="sym-686256"></a>

## Metasound::FTransmissionAddress::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 13 · function

```
bool Metasound::FTransmissionAddress::operator ==(const FTransmissionAddress & InOther) const
```

Возвращает результат IsEqual с аргументами InOther. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает IsEqual(InOther)
```

<a id="sym-686257"></a>

## Metasound::FTransmissionAddress::operator !=

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 18 · function

```
bool Metasound::FTransmissionAddress::operator !=(const FTransmissionAddress & InOther) const
```

AST · строки 18–21

```
20 Возвращает !IsEqual(InOther)
```

<a id="sym-686258"></a>

## Metasound::FSendAddress::FSendAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 25 · function

```
Metasound::FSendAddress::FSendAddress(const FString & InChannelName)
```

AST · строки 25–30

```
26 Инициализирует — : ChannelName(*InChannelName) , DataType() , InstanceID(INDEX_NONE)
29 Пустое тело функции.
```

<a id="sym-686259"></a>

## Metasound::FSendAddress::FSendAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 32 · function

```
Metasound::FSendAddress::FSendAddress(const FName & InChannelName,const FName & InDataType,uint64 InInstanceID)
```

AST · строки 32–37

```
33 Инициализирует — : ChannelName(InChannelName) , DataType(InDataType) , InstanceID(InInstanceID)
36 Пустое тело функции.
```

<a id="sym-686260"></a>

## Metasound::FSendAddress::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 39 · function

```
FName Metasound::FSendAddress::GetAddressType() const
```

AST · строки 39–42

```
41 Возвращает FSendAddress::AddressType
```

<a id="sym-686261"></a>

## Metasound::FSendAddress::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 44 · function

```
TUniquePtr<FTransmissionAddress> Metasound::FSendAddress::Clone() const
```

AST · строки 44–47

```
46 Возвращает MakeUnique<FSendAddress>(*this)
```

<a id="sym-686262"></a>

## Metasound::FSendAddress::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 49 · function

```
FName Metasound::FSendAddress::GetDataType() const
```

AST · строки 49–52

```
51 Возвращает DataType
```

<a id="sym-686263"></a>

## Metasound::FSendAddress::GetChannelName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 54 · function

```
const FName & Metasound::FSendAddress::GetChannelName() const
```

Границы Ctags · строки 54–57

```
56 Возвращает ChannelName
```

<a id="sym-686264"></a>

## Metasound::FSendAddress::GetInstanceID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 59 · function

```
uint64 Metasound::FSendAddress::GetInstanceID() const
```

AST · строки 59–62

```
61 Возвращает InstanceID
```

<a id="sym-686265"></a>

## Metasound::FSendAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 64 · function

```
FString Metasound::FSendAddress::ToString() const
```

AST · строки 64–67

```
66 Возвращает FString::Format(TEXT("SendAddress {0}:{1}[Type={2}]"), {ChannelName.ToString(), InstanceID, DataType.ToString()})
```

<a id="sym-686266"></a>

## Metasound::FSendAddress::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 69 · function

```
uint32 Metasound::FSendAddress::GetHash() const
```

AST · строки 69–74

```
71 Объявляет — uint32 HashedChannel = HashCombineFast(GetTypeHashHelper(DataType), GetTypeHashHelper(ChannelName));
72 Записывает в HashedChannel значение HashCombineFast(HashedChannel, GetTypeHashHelper(InstanceID))
73 Возвращает HashedChannel
```

<a id="sym-686267"></a>

## Metasound::FSendAddress::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 76 · function

```
bool Metasound::FSendAddress::IsEqual(const FTransmissionAddress & InOther) const
```

AST · строки 76–83

```
78 Если (const FSendAddress* OtherSendAddress = CastAddressType<FSendAddress>(InOther))
80   Возвращает (InstanceID == OtherSendAddress->InstanceID) && (ChannelName == OtherSendAddress->ChannelName) && (DataType == OtherSendAddress->DataType)
82 Возвращает false
```

<a id="sym-686268"></a>

## Metasound::IReceiver::~IReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 85 · function

```
Metasound::IReceiver::~IReceiver()
```

Передаёт управление DataChannel->OnReceiverDestroyed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает DataChannel->OnReceiverDestroyed()
```

<a id="sym-686269"></a>

## Metasound::ISender::~ISender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 90 · function

```
Metasound::ISender::~ISender()
```

Передаёт управление DataChannel->OnSenderDestroyed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает DataChannel->OnSenderDestroyed()
```

<a id="sym-686270"></a>

## Metasound::FDataTransmissionCenter::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 95 · function

```
FDataTransmissionCenter & Metasound::FDataTransmissionCenter::Get()
```

Границы Ctags · строки 95–99

```
97 Объявляет — static FDataTransmissionCenter Singleton;
98 Возвращает Singleton
```

<a id="sym-686271"></a>

## Metasound::FDataTransmissionCenter::RegisterNewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 101 · function

```
TUniquePtr<ISender> Metasound::FDataTransmissionCenter::RegisterNewSender(const FTransmissionAddress & InAddress,const FSenderInitParams & InitParams)
```

Возвращает результат GlobalRouter.RegisterNewSender с аргументами InAddress, InitParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает GlobalRouter.RegisterNewSender(InAddress, InitParams)
```

<a id="sym-686272"></a>

## Metasound::FDataTransmissionCenter::RegisterNewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 106 · function

```
TUniquePtr<IReceiver> Metasound::FDataTransmissionCenter::RegisterNewReceiver(const FTransmissionAddress & InAddress,const FReceiverInitParams & InitParams)
```

Возвращает результат GlobalRouter.RegisterNewReceiver с аргументами InAddress, InitParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает GlobalRouter.RegisterNewReceiver(InAddress, InitParams)
```

<a id="sym-686273"></a>

## Metasound::FDataTransmissionCenter::UnregisterDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 111 · function

```
bool Metasound::FDataTransmissionCenter::UnregisterDataChannel(const FTransmissionAddress & InAddress)
```

Возвращает результат GlobalRouter.UnregisterDataChannel с аргументами InAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает GlobalRouter.UnregisterDataChannel(InAddress)
```

<a id="sym-686274"></a>

## Metasound::FDataTransmissionCenter::UnregisterDataChannelIfUnconnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 116 · function

```
bool Metasound::FDataTransmissionCenter::UnregisterDataChannelIfUnconnected(const FTransmissionAddress & InAddress)
```

Возвращает результат GlobalRouter.UnregisterDataChannelIfUnconnected с аргументами InAddress. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает GlobalRouter.UnregisterDataChannelIfUnconnected(InAddress)
```

<a id="sym-686275"></a>

## Metasound::FDataTransmissionCenter::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 121 · function

```
bool Metasound::FDataTransmissionCenter::PushLiteral(FName DataType,FName GlobalChannelName,const FLiteral & InParam)
```

AST с фрагментами · строки 121–126

```
123 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GlobalRouter.PushLiteral(DataType, GlobalChannelName, InParam);
125 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-686276"></a>

## Metasound::FAddressRouter::FAddressRouter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 128 · function

```
Metasound::FAddressRouter::FAddressRouter(const FAddressRouter & Other)
```

AST · строки 128–131

```
129 Инициализирует — : DataChannelMap(Other.DataChannelMap)
130 Пустое тело функции.
```

<a id="sym-686277"></a>

## Metasound::FAddressRouter::FindDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 133 · function

```
TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::FAddressRouter::FindDataChannel(const FTransmissionAddress & InAddress)
```

AST · строки 133–147

```
135 Объявляет — TSharedPtr<IDataChannel, ESPMode::ThreadSafe> Channel;
138 Объявляет — FScopeLock ScopeLock(&DataChannelMapMutationLock);
140 Если (TSharedRef<IDataChannel, ESPMode::ThreadSafe>* ExistingChannelPtr = DataChannelMap.Find(InAddress))
142   Записывает в Channel значение *ExistingChannelPtr
146 Возвращает Channel
```

<a id="sym-686278"></a>

## Metasound::FAddressRouter::GetDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 149 · function

```
TSharedPtr<IDataChannel,ESPMode::ThreadSafe> Metasound::FAddressRouter::GetDataChannel(const FTransmissionAddress & InAddress,const FOperatorSettings & InOperatorSettings)
```

AST · строки 149–167

```
151 Операция — METASOUND_LLM_SCOPE
152 Объявляет — TSharedPtr<IDataChannel, ESPMode::ThreadSafe> DataChannel = FindDataChannel(InAddress);
154 Если (!DataChannel.IsValid())
156   Объявляет — FScopeLock ScopeLock(&DataChannelMapMutationLock);
159   Записывает в DataChannel значение Metasound::Frontend::IDataTypeRegistry::Get().CreateDataChannel(InAddress.GetDataType(), InOperatorSettings)
160   Если (DataChannel.IsValid())
162     Вызывает DataChannelMap.Add(InAddress, DataChannel.ToSharedRef())
166 Возвращает DataChannel
```

<a id="sym-686279"></a>

## Metasound::FAddressRouter::RegisterNewSender

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 169 · function

```
TUniquePtr<ISender> Metasound::FAddressRouter::RegisterNewSender(const FTransmissionAddress & InAddress,const FSenderInitParams & InitParams)
```

AST · строки 169–182

```
171 Операция — METASOUND_LLM_SCOPE
172 Объявляет — TSharedPtr<IDataChannel, ESPMode::ThreadSafe> DataChannel = GetDataChannel(InAddress, InitParams.OperatorSettings);
174 Если (DataChannel.IsValid())
176   Возвращает DataChannel->NewSender(InitParams)
178 Иначе
180   Возвращает TUniquePtr<ISender>(nullptr)
```

<a id="sym-686280"></a>

## Metasound::FAddressRouter::PushLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 184 · function

```
bool Metasound::FAddressRouter::PushLiteral(const FName & InDataTypeName,const FName & InChannelName,const FLiteral & InParam)
```

AST · строки 184–197

```
186 Объявляет — FSendAddress Address{ InChannelName, InDataTypeName };
188 Объявляет — TSharedPtr<IDataChannel, ESPMode::ThreadSafe> Channel = FindDataChannel(Address);
189 Если (Channel.IsValid())
191   Возвращает Channel->PushLiteral(InParam)
193 Иначе
195   Возвращает false
```

<a id="sym-686281"></a>

## Metasound::FAddressRouter::UnregisterDataChannel

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 199 · function

```
bool Metasound::FAddressRouter::UnregisterDataChannel(const FTransmissionAddress & InAddress)
```

AST · строки 199–218

```
201 Операция — METASOUND_LLM_SCOPE
202 Объявляет — FScopeLock ScopeLock(&DataChannelMapMutationLock);
204 Если (TSharedRef<IDataChannel, ESPMode::ThreadSafe>* Channel = DataChannelMap.Find(InAddress))
206   Если (const int32 NumReceiversActive = Channel->Get().GetNumActiveReceivers())
208     Вызывает UE_LOGF(LogMetaSound, Verbose, "DataChannel '%ls' shutting down with %d receivers active.", *InAddress.ToString(), NumReceiversActive)
211   Если (const int32 NumSendersActive = Channel->Get().GetNumActiveSenders())
213     Вызывает UE_LOGF(LogMetaSound, Verbose, "DataChannel '%ls' shutting down with %d senders active.", *InAddress.ToString(), NumSendersActive)
217 Возвращает DataChannelMap.Remove(InAddress) > 0
```

<a id="sym-686282"></a>

## Metasound::FAddressRouter::UnregisterDataChannelIfUnconnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 220 · function

```
bool Metasound::FAddressRouter::UnregisterDataChannelIfUnconnected(const FTransmissionAddress & InAddress)
```

AST · строки 220–237

```
222 Операция — METASOUND_LLM_SCOPE
223 Объявляет — FScopeLock ScopeLock(&DataChannelMapMutationLock);
225 Если (TSharedRef<IDataChannel, ESPMode::ThreadSafe>* Channel = DataChannelMap.Find(InAddress))
227   Если (0 == Channel->Get().GetNumActiveReceivers())
229     Если (0 == Channel->Get().GetNumActiveSenders())
231       Возвращает DataChannelMap.Remove(InAddress) > 0
236 Возвращает false
```

<a id="sym-686283"></a>

## Metasound::FAddressRouter::RegisterNewReceiver

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 239 · function

```
TUniquePtr<IReceiver> Metasound::FAddressRouter::RegisterNewReceiver(const FTransmissionAddress & InAddress,const FReceiverInitParams & InitParams)
```

AST · строки 239–252

```
241 Операция — METASOUND_LLM_SCOPE
242 Объявляет — TSharedPtr<IDataChannel, ESPMode::ThreadSafe> DataChannel = GetDataChannel(InAddress, InitParams.OperatorSettings);
244 Если (DataChannel.IsValid())
246   Возвращает DataChannel->NewReceiver(InitParams)
248 Иначе
250   Возвращает TUniquePtr<IReceiver>(nullptr)
```

<a id="sym-686284"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 254 · function

```
Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey(const FTransmissionAddress & InCopy)
```

Границы Ctags · строки 254–256

```
256 Пустое тело функции.
```

<a id="sym-686285"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 258 · function

```
Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey(const FTransmissionAddressKey & InCopy)
```

Границы Ctags · строки 258–260

```
260 Пустое тело функции.
```

<a id="sym-686286"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 262 · function

```
Metasound::FAddressRouter::FTransmissionAddressKey::FTransmissionAddressKey(TUniquePtr<FTransmissionAddress> && InImpl)
```

Границы Ctags · строки 262–265

```
264 Пустое тело функции.
```

<a id="sym-686287"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 267 · function

```
FAddressRouter::FTransmissionAddressKey & Metasound::FAddressRouter::FTransmissionAddressKey::operator =(const FTransmissionAddress & InOther)
```

Границы Ctags · строки 267–271

```
269 Записывает в PImpl значение InOther.Clone()
270 Возвращает *this
```

<a id="sym-686288"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 273 · function

```
FName Metasound::FAddressRouter::FTransmissionAddressKey::GetAddressType() const
```

Возвращает результат PImpl->GetAddressType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 273–276

```
275 Возвращает PImpl->GetAddressType()
```

<a id="sym-686289"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 278 · function

```
FName Metasound::FAddressRouter::FTransmissionAddressKey::GetDataType() const
```

Возвращает результат PImpl->GetDataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 278–281

```
280 Возвращает PImpl->GetDataType()
```

<a id="sym-686290"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 283 · function

```
TUniquePtr<FTransmissionAddress> Metasound::FAddressRouter::FTransmissionAddressKey::Clone() const
```

Возвращает результат PImpl->Clone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 283–286

```
285 Возвращает PImpl->Clone()
```

<a id="sym-686291"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 288 · function

```
FString Metasound::FAddressRouter::FTransmissionAddressKey::ToString() const
```

Возвращает результат PImpl->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 288–291

```
290 Возвращает PImpl->ToString()
```

<a id="sym-686292"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 293 · function

```
uint32 Metasound::FAddressRouter::FTransmissionAddressKey::GetHash() const
```

Возвращает результат GetTypeHash с аргументами *PImpl. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 293–296

```
295 Возвращает GetTypeHash(*PImpl)
```

<a id="sym-686293"></a>

## Metasound::FAddressRouter::FTransmissionAddressKey::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundRouter.cpp, строка 298 · function

```
bool Metasound::FAddressRouter::FTransmissionAddressKey::IsEqual(const FTransmissionAddress & InOther) const
```

Границы Ctags · строки 298–301

```
300 Возвращает InOther == *PImpl
```

<a id="sym-686294"></a>

## Metasound::SendNodePrivate::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundSendNode.cpp, строка 12 · function

```
FVertexInterface Metasound::SendNodePrivate::CreateVertexInterface(const FName & InDataTypeName)
```

AST · строки 12–29

```
14 Объявляет — using namespace SendVertexNames;
15 Объявляет — static const FDataVertexMetadata AddressInputMetadata { FText::GetEmpty() // description , METASOUND_GET_PARAM_DISPLAYNAME(AddressInput) // display name };
21 Возвращает FVertexInterface( FInputVertexInterface( TInputDataVertex<FSendAddress>(METASOUND_GET_PARAM_NAME(AddressInput), AddressInputMetadata), FInputDataVertex(GetSendInputName(InDataTypeName), InDataTypeName, FDataVertexMetadata{ FText::GetEmpty() }) ), FOutputVertexInterface( ) )
```

<a id="sym-686295"></a>

## Metasound::SendNodePrivate::GetSendInputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundSendNode.cpp, строка 31 · function

```
const FName & Metasound::SendNodePrivate::GetSendInputName(const FName & InDataTypeName)
```

Границы Ctags · строки 31–34

```
33 Возвращает InDataTypeName
```

<a id="sym-686296"></a>

## Metasound::SendNodePrivate::CreateNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundSendNode.cpp, строка 36 · function

```
FNodeClassName Metasound::SendNodePrivate::CreateNodeClassName(const FName & InDataTypeName)
```

AST · строки 36–39

```
38 Возвращает FNodeClassName{ "Send", InDataTypeName, FName() }
```

<a id="sym-686297"></a>

## Metasound::SendNodePrivate::CreateNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundSendNode.cpp, строка 41 · function

```
Frontend::FNodeClassRegistryKey Metasound::SendNodePrivate::CreateNodeClassRegistryKey(const FName & InDataTypeName)
```

AST · строки 41–44

```
43 Возвращает Frontend::FNodeClassRegistryKey{EMetasoundFrontendClassType::External, CreateNodeClassName(InDataTypeName), SendNodeMajorVersion, SendNodeMinorVersion}
```

<a id="sym-686298"></a>

## Metasound::SendNodePrivate::CreateNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundSendNode.cpp, строка 46 · function

```
FNodeClassMetadata Metasound::SendNodePrivate::CreateNodeClassMetadata(const FName & InDataTypeName,const FText & InDataTypeDisplayText)
```

AST · строки 46–68

```
48 Объявляет — const FVertexName& InputName = GetSendInputName(InDataTypeName);
49 Объявляет — FNodeClassMetadata Info;
51 Записывает в Info.ClassName значение CreateNodeClassName(InDataTypeName)
52 Записывает в Info.MajorVersion значение SendNodeMajorVersion
53 Записывает в Info.MinorVersion значение SendNodeMinorVersion
54 Записывает в Info.DisplayName значение METASOUND_LOCTEXT_FORMAT("Metasound_SendNodeDisplayNameFormat", "Send {0}", InDataTypeDisplayText)
55 Записывает в Info.Description значение METASOUND_LOCTEXT("Metasound_SendNodeDescription", "Sends data from a send node with the same name.")
56 Записывает в Info.Author значение PluginAuthor
57 Записывает в Info.PromptIfMissing значение PluginNodeMissingPrompt
58 Записывает в Info.DefaultInterface значение CreateVertexInterface(InDataTypeName)
59 Записывает в Info.CategoryHierarchy значение { METASOUND_LOCTEXT("Metasound_TransmissionNodeCategory", "Transmission") }
60 Записывает в Info.Keywords значение { }
65 Вызывает EnumAddFlags(Info.AccessFlags, ENodeClassAccessFlags::Deprecated)
67 Возвращает Info
```

<a id="sym-686299"></a>

## Metasound::FTrigger::FTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 11 · function

```
Metasound::FTrigger::FTrigger(const FOperatorSettings & InSettings,bool bShouldTrigger)
```

AST · строки 11–19

```
12 Инициализирует — : NumFramesPerBlock(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate())
15 Если (bShouldTrigger)
17   Вызывает TriggerFrame(0)
```

<a id="sym-686300"></a>

## Metasound::FTrigger::FTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 21 · function

```
Metasound::FTrigger::FTrigger(const FOperatorSettings & InSettings,int32 InFrameToTrigger)
```

AST · строки 21–26

```
22 Инициализирует — : NumFramesPerBlock(InSettings.GetNumFramesPerBlock()) , SampleRate(InSettings.GetSampleRate())
25 Вызывает TriggerFrame(InFrameToTrigger)
```

<a id="sym-686301"></a>

## Metasound::FTrigger::FTrigger

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 28 · function

```
Metasound::FTrigger::FTrigger(const FOperatorSettings & InSettings)
```

AST · строки 28–30

```
29 Инициализирует — : FTrigger(InSettings, false)
30 Пустое тело функции.
```

<a id="sym-686302"></a>

## Metasound::FTrigger::AssignRawParameter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 32 · function

```
void Metasound::FTrigger::AssignRawParameter(const void * ParamPackPayload)
```

Передаёт управление TriggerFrame с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 32–37

```
36 Вызывает TriggerFrame(0)
```

<a id="sym-686303"></a>

## Metasound::FTrigger::TriggerFrame

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 39 · function

```
void Metasound::FTrigger::TriggerFrame(int32 InFrameToTrigger)
```

AST · строки 39–53

```
41 Если (ensureMsgf(InFrameToTrigger >= 0, TEXT("Do not trigger negative frames [%d]"), InFrameToTrigger))
44   Вызывает TriggeredFrames.Insert(InFrameToTrigger, Algo::LowerBound(TriggeredFrames, InFrameToTrigger))
46   Если (InFrameToTrigger < NumFramesPerBlock)
48     Вызывает UpdateLastTriggerIndexInBlock()
51   Записывает в bHasTrigger значение true
```

<a id="sym-686304"></a>

## Metasound::FTrigger::AdvanceBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 55 · function

```
void Metasound::FTrigger::AdvanceBlock()
```

Передаёт управление Advance с аргументами NumFramesPerBlock. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Advance(NumFramesPerBlock)
```

<a id="sym-686305"></a>

## Metasound::FTrigger::Advance

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 60 · function

```
void Metasound::FTrigger::Advance(int32 InNumFrames)
```

AST · строки 60–87

```
62 Если (bHasTrigger)
64   Объявляет — const int32 NumToRemove = Algo::LowerBound(TriggeredFrames, InNumFrames);
66   Если (NumToRemove)
68     Вызывает TriggeredFrames.RemoveAt(0, NumToRemove, EAllowShrinking::No)
71   Объявляет — const int32 Num = TriggeredFrames.Num();
73   Если (Num > 0)
75     Цикл — for (int32 i = 0; i < Num; i++)
77       Обновляет TriggeredFrames[i] операцией -= с InNumFrames
80   Иначе
82     Записывает в bHasTrigger значение false
85   Вызывает UpdateLastTriggerIndexInBlock()
```

<a id="sym-686306"></a>

## Metasound::FTrigger::Num

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 89 · function

```
int32 Metasound::FTrigger::Num() const
```

Возвращает результат TriggeredFrames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TriggeredFrames.Num()
```

<a id="sym-686307"></a>

## Metasound::FTrigger::NumTriggeredInBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 94 · function

```
int32 Metasound::FTrigger::NumTriggeredInBlock() const
```

AST · строки 94–97

```
96 Возвращает LastTriggerIndexInBlock
```

<a id="sym-686308"></a>

## Metasound::FTrigger::operator []

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 99 · function

```
int32 Metasound::FTrigger::operator [](int32 InTriggerIndex) const
```

Возвращает результат индексирования TriggeredFrames значением InTriggerIndex. Проверка допустимости индекса внутри оператора [] зависит от типа TriggeredFrames.

AST · строки 99–102

```
101 Возвращает TriggeredFrames[InTriggerIndex]
```

<a id="sym-686309"></a>

## Metasound::FTrigger::First

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 104 · function

```
int32 Metasound::FTrigger::First() const
```

AST · строки 104–107

```
106 Возвращает TriggeredFrames.IsEmpty() ? INDEX_NONE : TriggeredFrames[0]
```

<a id="sym-686310"></a>

## Metasound::FTrigger::Last

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 109 · function

```
int32 Metasound::FTrigger::Last() const
```

AST · строки 109–112

```
111 Возвращает TriggeredFrames.IsEmpty() ? INDEX_NONE : TriggeredFrames.Last()
```

<a id="sym-686311"></a>

## Metasound::FTrigger::IsTriggered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 114 · function

```
bool Metasound::FTrigger::IsTriggered() const
```

AST · строки 114–117

```
116 Возвращает bHasTrigger
```

<a id="sym-686312"></a>

## Metasound::FTrigger::IsTriggeredInBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 119 · function

```
bool Metasound::FTrigger::IsTriggeredInBlock() const
```

Результат определяет оператор > для левого операнда LastTriggerIndexInBlock и правого операнда 0.

AST · строки 119–122

```
121 Возвращает LastTriggerIndexInBlock > 0
```

<a id="sym-686313"></a>

## Metasound::FTrigger::operator bool

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 124 · function

```
Metasound::FTrigger::operator bool() const
```

Возвращает результат IsTriggeredInBlock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает IsTriggeredInBlock()
```

<a id="sym-686314"></a>

## Metasound::FTrigger::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 129 · function

```
void Metasound::FTrigger::Reset()
```

AST · строки 129–134

```
131 Вызывает TriggeredFrames.Reset()
132 Записывает в LastTriggerIndexInBlock значение 0
133 Записывает в bHasTrigger значение false
```

<a id="sym-686315"></a>

## Metasound::FTrigger::RemoveAfter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 136 · function

```
void Metasound::FTrigger::RemoveAfter(int32 InStartingFrame)
```

AST · строки 136–155

```
138 Если (InStartingFrame <= 0)
140   Вызывает Reset()
142 Иначе
142   Если (TriggeredFrames.Num() > 0)
145     Объявляет — int32 BeginningIndex = Algo::UpperBound(TriggeredFrames, InStartingFrame);
146     Объявляет — int32 NumToRemove = TriggeredFrames.Num() - BeginningIndex;
148     Если (NumToRemove > 0)
150       Вызывает TriggeredFrames.RemoveAt(BeginningIndex, NumToRemove)
151       Вызывает UpdateLastTriggerIndexInBlock()
152       Записывает в bHasTrigger значение TriggeredFrames.Num() > 0
```

<a id="sym-686316"></a>

## Metasound::FTrigger::UpdateLastTriggerIndexInBlock

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 157 · function

```
void Metasound::FTrigger::UpdateLastTriggerIndexInBlock()
```

AST · строки 157–160

```
159 Записывает в LastTriggerIndexInBlock значение Algo::LowerBound(TriggeredFrames, NumFramesPerBlock)
```

<a id="sym-686317"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundTrigger.cpp, строка 163 · function

```
const TCHAR * LexToString(const Metasound::FTrigger & Trigger)
```

AST · строки 163–171

```
165 Если (Trigger)
167   Возвращает TEXT("Metasound::FTrigger_True")
170 Возвращает TEXT("Metasound::FTrigger_False")
```

<a id="sym-686318"></a>

## Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::FAudioAnalyzerNodeTemplateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 14 · prototype

```
Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::FAudioAnalyzerNodeTemplateTransform()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686319"></a>

## Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::~FAudioAnalyzerNodeTemplateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 15 · prototype

```
Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::~FAudioAnalyzerNodeTemplateTransform()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686320"></a>

## Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 17 · prototype

```
bool Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::Transform(const FGuid & InPageID,const FGuid & InNodeID,FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686321)

<a id="sym-686321"></a>

## Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 20 · function

```
bool Metasound::Frontend::AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform::Transform(const FGuid & InPageID,const FGuid & InNodeID,FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

Возвращает результат OutBuilder.RemoveNode с аргументами InNodeID, &InPageID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–24

```
23 Возвращает OutBuilder.RemoveNode(InNodeID, &InPageID)
```

<a id="sym-686322"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 31 · function

```
FMetasoundFrontendNodeInterface Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeInterface(FNodeTemplateGenerateInterfaceParams InParams) const
```

AST · строки 31–39

```
33 Объявляет — static const FName VertexName = "Value";
34 Объявляет — const FName DataType = GetMetasoundDataTypeName<FAudioBuffer>();
36 Объявляет — FMetasoundFrontendNodeInterface NewInterface;
37 Вызывает NewInterface.Inputs.Add(FMetasoundFrontendVertex{ VertexName, DataType, FGuid::NewGuid() })
38 Возвращает NewInterface
```

<a id="sym-686323"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 41 · function

```
const FMetasoundFrontendClassName & Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetClassName() const
```

Границы Ctags · строки 41–44

```
43 Возвращает ClassName
```

<a id="sym-686324"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 46 · function

```
TUniquePtr<INodeTemplateTransform> Metasound::Frontend::FAudioAnalyzerNodeTemplate::GenerateNodeTransform() const
```

AST · строки 46–49

```
48 Возвращает TUniquePtr<INodeTemplateTransform>(new AudioAnalyzerNodeTemplatePrivate::FAudioAnalyzerNodeTemplateTransform())
```

<a id="sym-686325"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 51 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetFrontendClass() const
```

Границы Ctags · строки 51–69

```
53 Объявляет — auto CreateFrontendClass = []() { FMetasoundFrontendClass Class; Class.Metadata.SetClassName(ClassName); #if WITH_EDITOR Class.Metadata.SetSerializeText(false); Class.Metadata.SetAuthor(Metasound::PluginAuthor); #endif // WITH_EDITOR Class.Metadata.SetType(EMetasoundFrontendClassType::Template); Class.Metadata.SetVersion(VersionNumber); return Class; };
67 Объявляет — static const FMetasoundFrontendClass FrontendClass = CreateFrontendClass();
68 Возвращает FrontendClass
```

<a id="sym-686326"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetFrontendClass::__anonc4a748100102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 54 · function

```
Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetFrontendClass::__anonc4a748100102()
```

Лямбда AST · строки 54–65

```
53 Захват лямбды — []
55 Объявляет — FMetasoundFrontendClass Class;
56 Вызывает Class.Metadata.SetClassName(ClassName)
57 Ветка препроцессора — #if WITH_EDITOR
58   Вызывает Class.Metadata.SetSerializeText(false)
59   Вызывает Class.Metadata.SetAuthor(Metasound::PluginAuthor)
61 Вызывает Class.Metadata.SetType(EMetasoundFrontendClassType::Template)
62 Вызывает Class.Metadata.SetVersion(VersionNumber)
64 Возвращает Class
```

<a id="sym-686327"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 71 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeInputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

AST · строки 71–74

```
73 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-686328"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 76 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetNodeOutputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

AST · строки 76–79

```
78 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-686329"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetVersionNumber

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 81 · function

```
const FMetasoundFrontendVersionNumber & Metasound::Frontend::FAudioAnalyzerNodeTemplate::GetVersionNumber() const
```

Границы Ctags · строки 81–84

```
83 Возвращает VersionNumber
```

<a id="sym-686330"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 86 · function

```
bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputAccessTypeDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 86–89

```
88 Возвращает false
```

<a id="sym-686331"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 91 · function

```
bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsInputConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-686332"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 96 · function

```
bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputAccessTypeDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–99

```
98 Возвращает false
```

<a id="sym-686333"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 101 · function

```
bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsOutputConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–104

```
103 Возвращает false
```

<a id="sym-686334"></a>

## Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsValidNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateAudioAnalyzer.cpp, строка 106 · function

```
bool Metasound::Frontend::FAudioAnalyzerNodeTemplate::IsValidNodeInterface(const FMetasoundFrontendNodeInterface & InNodeInterface) const
```

AST · строки 106–124

```
108 Если (InNodeInterface.Inputs.Num() != 1)
110   Возвращает false
113 Если (InNodeInterface.Outputs.Num() != 0)
115   Возвращает false
118 Если (InNodeInterface.Inputs.Last().TypeName != GetMetasoundDataTypeName<FAudioBuffer>())
120   Возвращает false
123 Возвращает true
```

<a id="sym-686335"></a>

## Metasound::Frontend::InputNodeTemplatePrivate::InitTemplateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 26 · function

```
const FMetasoundFrontendNode * Metasound::Frontend::InputNodeTemplatePrivate::InitTemplateNode(const INodeTemplate & InTemplate,FName InputName,FMetaSoundFrontendDocumentBuilder & InOutBuilder,const FMetasoundFrontendVertexHandle & InputNodeVertex,const TArray<FMetasoundFrontendVertexHandle> & ConnectedVertices,const FGuid * InPageID=nullptr)
```

AST · строки 26–118

```
33 Объявляет — FMetasoundFrontendEdge NewEdge;
34 Объявляет — FName TypeName;
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Объявляет — TMap<FGuid, FVector2D> Locations;
41 Объявляет — const FMetasoundFrontendNode* InputNode = InOutBuilder.FindGraphInputNode(InputName, InPageID);
42 Вызывает check(InputNode)
43 Записывает в TypeName значение InputNode->Interface.Outputs.Last().TypeName
44 Операция — NewEdge.FromNodeID = InputNode->GetID(), NewEdge.FromVertexID = InputNode->Interface.Outputs.Last().VertexID
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Записывает в Locations значение InputNode->Style.Display.Locations
49   Вызывает ensure(Locations.Num() <= 1)
53 Объявляет — FNodeTemplateGenerateInterfaceParams Params { { }, { TypeName } };
55 Объявляет — const FMetasoundFrontendNode* TemplateNode = InOutBuilder.AddNodeByTemplate(InTemplate, MoveTemp(Params), FGuid::NewGuid(), InPageID);
56 Вызывает check(TemplateNode)
57 Записывает в NewEdge.ToNodeID значение TemplateNode->GetID()
58 Записывает в NewEdge.ToVertexID значение TemplateNode->Interface.Inputs.Last().VertexID
60 Ветка препроцессора — #if WITH_EDITORONLY_DATA
61   Если (Locations.IsEmpty())
64     Если (!ConnectedVertices.IsEmpty())
66       Вызывает UE_LOGF(LogMetaSound, Display, "Template node being generated for input '%ls' had no editor location set.  Procedurally placing near connected node.", *InputName.ToString())
67       Объявляет — FVector2D NewLocation;
68       Если (const FMetasoundFrontendNode* Node = InOutBuilder.FindNode(ConnectedVertices.Last().NodeID))
70         Если (!Node->Style.Display.Locations.IsEmpty())
72           Объявляет — auto It = Node->Style.Display.Locations.CreateConstIterator();
73           Объявляет — const TPair<FGuid, FVector2D>& Pair = *It;
74           Объявляет — const FGuid ConnectedVertexID = ConnectedVertices.Last().VertexID;
75           Объявляет — const uint32 Index = Node->Interface.Inputs.IndexOfByPredicate([&ConnectedVertexID](const FMetasoundFrontendVertex& Input) { return Input.VertexID == ConnectedVertexID; });
79           Записывает в NewLocation значение Pair.Value
80           Обновляет NewLocation операцией -= с DisplayStyle::NodeLayout::DefaultOffsetX
82           Обновляет NewLocation операцией += с Index * DisplayStyle::NodeLayout::DefaultOffsetY
86       Вызывает InOutBuilder.SetNodeLocation(NewEdge.ToNodeID, NewLocation, nullptr, InPageID)
89   Иначе
91     Перебор — for (const TPair<FGuid, FVector2D>& Pair : Locations)
93       Вызывает InOutBuilder.SetNodeLocation(NewEdge.ToNodeID, Pair.Value, nullptr, InPageID)
99 Вызывает InOutBuilder.AddEdge(MoveTemp(NewEdge), InPageID)
101 Объявляет — FMetasoundFrontendEdge EdgeToRemove { InputNodeVertex.NodeID, InputNodeVertex.VertexID };
102 Перебор — for (const FMetasoundFrontendVertexHandle& ConnectedVertex : ConnectedVertices)
105   Записывает в EdgeToRemove.ToNodeID значение ConnectedVertex.NodeID
106   Записывает в EdgeToRemove.ToVertexID значение ConnectedVertex.VertexID
107   Вызывает InOutBuilder.RemoveEdge(EdgeToRemove)
109   Вызывает InOutBuilder.AddEdge(FMetasoundFrontendEdge { TemplateNode->GetID(), TemplateNode->Interface.Outputs.Last().VertexID, ConnectedVertex.NodeID, ConnectedVertex.VertexID })
117 Возвращает TemplateNode
```

<a id="sym-686336"></a>

## Metasound::Frontend::InputNodeTemplatePrivate::InitTemplateNode::__anonf121ab480102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 76 · function

```
Metasound::Frontend::InputNodeTemplatePrivate::InitTemplateNode::__anonf121ab480102(const FMetasoundFrontendVertex& Input)
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [&ConnectedVertexID]
77 Возвращает Input.VertexID == ConnectedVertexID
```

<a id="sym-686337"></a>

## Metasound::Frontend::FInputNodeTemplate::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 126 · function

```
const FMetasoundFrontendNode * Metasound::Frontend::FInputNodeTemplate::CreateNode(FMetaSoundFrontendDocumentBuilder & InOutBuilder,FName InputName,const FGuid * InPageID)
```

AST · строки 126–146

```
128 Если (const FMetasoundFrontendClassInput* Input = InOutBuilder.FindGraphInput(InputName))
130   Объявляет — const INodeTemplate* ThisTemplate = INodeTemplateRegistry::Get().FindTemplate(ClassName);
131   Вызывает check(ThisTemplate)
133   Объявляет — const FMetasoundFrontendNode* InputNode = InOutBuilder.FindGraphInputNode(InputName);
134   Если (!InputNode)
136     Возвращает nullptr
139   Объявляет — const FGuid& InputNodeOutputVertexID = InputNode->Interface.Outputs.Last().VertexID;
140   Объявляет — FMetasoundFrontendVertexHandle InputNodeVertex { InputNode->GetID(), InputNodeOutputVertexID };
142   Возвращает InputNodeTemplatePrivate::InitTemplateNode(*ThisTemplate, InputName, InOutBuilder, InputNodeVertex, /*ConnectedVertices*/{}, InPageID)
145 Возвращает nullptr
```

<a id="sym-686338"></a>

## Metasound::Frontend::FInputNodeTemplate::FindNodeClassInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 149 · function

```
const TArray<FMetasoundFrontendClassInputDefault> * Metasound::Frontend::FInputNodeTemplate::FindNodeClassInputDefaults(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName VertexName) const
```

Возвращает результат FNodeTemplateBase::FindNodeClassInputDefaults с аргументами InBuilder, InPageID, InNodeID, VertexName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–153

```
152 Возвращает FNodeTemplateBase::FindNodeClassInputDefaults(InBuilder, InPageID, InNodeID, VertexName)
```

<a id="sym-686339"></a>

## Metasound::Frontend::FInputNodeTemplate::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 155 · function

```
const FMetasoundFrontendClassName & Metasound::Frontend::FInputNodeTemplate::GetClassName() const
```

Границы Ctags · строки 155–158

```
157 Возвращает FInputNodeTemplate::ClassName
```

<a id="sym-686340"></a>

## Metasound::Frontend::FInputNodeTemplate::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 161 · function

```
FText Metasound::Frontend::FInputNodeTemplate::GetNodeDisplayName(const IMetaSoundDocumentInterface & Interface,const FGuid & InPageID,const FGuid & InNodeID) const
```

AST · строки 161–164

```
163 Возвращает { }
```

<a id="sym-686341"></a>

## Metasound::Frontend::FInputNodeTemplate::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 167 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::FInputNodeTemplate::GetFrontendClass() const
```

Границы Ctags · строки 167–196

```
169 Объявляет — auto CreateFrontendClass = []() { using namespace Metasound; FMetasoundFrontendClass Class; Class.Metadata.SetClassName(ClassName); #if WITH_EDITOR Class.Metadata.SetSerializeText(false); Class.Metadata.SetAuthor(PluginAuthor); Class.Metadata.SetDescription(FInputNode::GetInputDescription()); FMetasoundFrontendClassStyleDisplay& StyleDisplay = Class.Style.Display; StyleDisplay.bShowInputNames = false; StyleDisplay.bShowOutputNames = true; StyleDisplay.bShowLiterals = false; StyleDisplay.bShowName = true; #endif // WITH_EDITOR Class.Metadata.SetType(EMetasoundFrontendClassType::Template); Class.Metadata.SetVersion(VersionNumber); return Class; };
194 Объявляет — static const FMetasoundFrontendClass FrontendClass = CreateFrontendClass();
195 Возвращает FrontendClass
```

<a id="sym-686342"></a>

## Metasound::Frontend::FInputNodeTemplate::GetFrontendClass::__anonf121ab480202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 170 · function

```
Metasound::Frontend::FInputNodeTemplate::GetFrontendClass::__anonf121ab480202()
```

Лямбда AST · строки 170–192

```
169 Захват лямбды — []
171 Объявляет — using namespace Metasound;
173 Объявляет — FMetasoundFrontendClass Class;
174 Вызывает Class.Metadata.SetClassName(ClassName)
176 Ветка препроцессора — #if WITH_EDITOR
177   Вызывает Class.Metadata.SetSerializeText(false)
178   Вызывает Class.Metadata.SetAuthor(PluginAuthor)
179   Вызывает Class.Metadata.SetDescription(FInputNode::GetInputDescription())
181   Объявляет — FMetasoundFrontendClassStyleDisplay& StyleDisplay = Class.Style.Display;
182   Записывает в StyleDisplay.bShowInputNames значение false
183   Записывает в StyleDisplay.bShowOutputNames значение true
184   Записывает в StyleDisplay.bShowLiterals значение false
185   Записывает в StyleDisplay.bShowName значение true
188 Вызывает Class.Metadata.SetType(EMetasoundFrontendClassType::Template)
189 Вызывает Class.Metadata.SetVersion(VersionNumber)
191 Возвращает Class
```

<a id="sym-686343"></a>

## Metasound::Frontend::FInputNodeTemplate::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 198 · function

```
const FInputNodeTemplate & Metasound::Frontend::FInputNodeTemplate::GetChecked()
```

Границы Ctags · строки 198–203

```
200 Объявляет — const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(GetRegistryKey());
201 Вызывает checkf(Template, TEXT("Failed to find InputNodeTemplate, which is required for migrating editor document data"))
202 Возвращает static_cast<const FInputNodeTemplate&>(*Template)
```

<a id="sym-686344"></a>

## Metasound::Frontend::FInputNodeTemplate::GetRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 205 · function

```
const FNodeRegistryKey & Metasound::Frontend::FInputNodeTemplate::GetRegistryKey()
```

Границы Ctags · строки 205–209

```
207 Объявляет — static const FNodeRegistryKey RegistryKey(EMetasoundFrontendClassType::Template, ClassName, VersionNumber);
208 Возвращает RegistryKey
```

<a id="sym-686345"></a>

## Metasound::Frontend::FInputNodeTemplate::GetNodeInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 211 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeTemplate::GetNodeInputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

AST · строки 211–224

```
213 Объявляет — const FMetasoundFrontendNode* ConnectedInputNode = nullptr;
214 Если (const FMetasoundFrontendVertex* ConnectedInputOutput = InBuilder.FindNodeOutputConnectedToNodeInput(InNodeID, InVertexID, &ConnectedInputNode, &InPageID))
216   Вызывает check(ConnectedInputNode)
217   Объявляет — const FMetasoundFrontendClass* InputClass = InBuilder.FindDependency(ConnectedInputNode->ClassID);
218   Вызывает check(InputClass)
220   Возвращает InputClass->GetInterfaceForNode(*ConnectedInputNode).Outputs.Last().AccessType
223 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-686346"></a>

## Metasound::Frontend::FInputNodeTemplate::GetNodeOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 226 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeTemplate::GetNodeOutputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

AST · строки 226–235

```
228 Если (const FMetasoundFrontendNode* Node = InBuilder.FindNode(InNodeID, &InPageID))
230   Объявляет — const FMetasoundFrontendVertex& Input = Node->Interface.Inputs.Last();
231   Возвращает GetNodeInputAccessType(InBuilder, InPageID, InNodeID, Input.VertexID)
234 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-686347"></a>

## Metasound::Frontend::FInputNodeTemplate::GetOutputVertexDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 238 · function

```
FText Metasound::Frontend::FInputNodeTemplate::GetOutputVertexDisplayName(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName OutputName) const
```

AST · строки 238–262

```
240 Объявляет — const FMetasoundFrontendNode* OwningNode = InBuilder.FindNode(InNodeID, &InPageID);
241 Если (!OwningNode)
243   Возвращает FText::FromName(OutputName)
246 Объявляет — const FMetasoundFrontendNode* ConnectedInputNode = nullptr;
247 Объявляет — const FMetasoundFrontendVertex* ConnectedOutput = InBuilder.FindNodeOutputConnectedToNodeInput(InNodeID, OwningNode->Interface.Inputs.Last().VertexID, &ConnectedInputNode, &InPageID);
248 Если (ensureMsgf(ConnectedInputNode, TEXT("Input template node should always be connected to associated input node's only output")))
250   Объявляет — FName NodeName = ConnectedInputNode->Name;
251   Объявляет — FText DisplayName;
252   Если (const FMetasoundFrontendClassInput* Input = InBuilder.FindGraphInput(NodeName))
254     Записывает в DisplayName значение Input->Metadata.GetDisplayName()
257   Объявляет — constexpr bool bIncludeNamespace = true;
258   Возвращает INodeTemplate::ResolveMemberDisplayName(NodeName, DisplayName, bIncludeNamespace)
261 Возвращает FRerouteNodeTemplate::GetOutputVertexDisplayName(InBuilder, InPageID, InNodeID, OutputName)
```

<a id="sym-686348"></a>

## Metasound::Frontend::FInputNodeTemplate::HasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 264 · function

```
bool Metasound::Frontend::FInputNodeTemplate::HasRequiredConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FString * OutMessage) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 264–267

```
266 Возвращает true
```

<a id="sym-686349"></a>

## Metasound::Frontend::FInputNodeTemplate::IsInputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 270 · function

```
bool Metasound::Frontend::FInputNodeTemplate::IsInputAccessTypeDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 270–273

```
272 Возвращает true
```

<a id="sym-686350"></a>

## Metasound::Frontend::FInputNodeTemplate::IsInputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 275 · function

```
bool Metasound::Frontend::FInputNodeTemplate::IsInputConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 275–278

```
277 Возвращает false
```

<a id="sym-686351"></a>

## Metasound::Frontend::FInputNodeTemplate::IsOutputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 280 · function

```
bool Metasound::Frontend::FInputNodeTemplate::IsOutputAccessTypeDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 280–283

```
282 Возвращает true
```

<a id="sym-686352"></a>

## Metasound::Frontend::FInputNodeTemplate::Inject

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateInput.cpp, строка 286 · function

```
bool Metasound::Frontend::FInputNodeTemplate::Inject(FMetaSoundFrontendDocumentBuilder & InOutBuilder,bool bForceNodeCreation) const
```

AST · строки 286–344

```
288 Объявляет — bool bInjectedNodes = false;
290 Объявляет — const TArray<FMetasoundFrontendClassInput>& Inputs = InOutBuilder.GetConstDocumentChecked().RootGraph.GetDefaultInterface().Inputs;
291 Перебор — for (const FMetasoundFrontendClassInput& Input : Inputs)
294   Объявляет — const FMetasoundFrontendNode* InputNode = InOutBuilder.FindGraphInputNode(Input.Name);
295   Если (!InputNode)
297     Переходит к следующей итерации — continue;
300   Объявляет — const FGuid& InputNodeOutputVertexID = InputNode->Interface.Outputs.Last().VertexID;
302   Объявляет — TArray<const FMetasoundFrontendNode*> ConnectedInputNodes;
303   Объявляет — TArray<const FMetasoundFrontendVertex*> ConnectedInputVertices = InOutBuilder.FindNodeInputsConnectedToNodeOutput(InputNode->GetID(), InputNodeOutputVertexID, &ConnectedInputNodes);
305   Объявляет — FMetasoundFrontendVertexHandle InputNodeVertex { InputNode->GetID(), InputNodeOutputVertexID };
307   Объявляет — bool bHasTemplateConnection = false;
309   Объявляет — TArray<FMetasoundFrontendVertexHandle> ConnectedVertices;
310   Цикл — for (int32 Index = 0; Index < ConnectedInputVertices.Num(); ++Index)
315     Объявляет — const FMetasoundFrontendVertex* ConnectedVertex = ConnectedInputVertices[Index];
316     Объявляет — const FMetasoundFrontendNode* ConnectedNode = ConnectedInputNodes[Index];
317     Объявляет — const FMetasoundFrontendClass* Class = InOutBuilder.FindDependency(ConnectedNode->ClassID);
318     Если (Class->Metadata.GetClassName() == FInputNodeTemplate::ClassName)
320       Записывает в bHasTemplateConnection значение true
322     Иначе
324       Вызывает ConnectedVertices.Add(FMetasoundFrontendVertexHandle { ConnectedNode->GetID(), ConnectedVertex->VertexID })
328   Если (ConnectedVertices.IsEmpty())
330     Если (bForceNodeCreation && !bHasTemplateConnection)
332       Записывает в bInjectedNodes значение true
333       Вызывает InputNodeTemplatePrivate::InitTemplateNode(*this, Input.Name, InOutBuilder, InputNodeVertex, ConnectedVertices)
336   Иначе
338     Записывает в bInjectedNodes значение true
339     Вызывает InputNodeTemplatePrivate::InitTemplateNode(*this, Input.Name, InOutBuilder, InputNodeVertex, ConnectedVertices)
343 Возвращает bInjectedNodes
```

<a id="sym-686353"></a>

## Metasound::Frontend::ReroutePrivate::FRerouteNodeVertexPair::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 25 · function

```
bool Metasound::Frontend::ReroutePrivate::FRerouteNodeVertexPair::IsValid() const
```

AST · строки 25–28

```
27 Возвращает Node && Vertex
```

<a id="sym-686354"></a>

## Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::FRerouteNodeTemplateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 34 · prototype

```
Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::FRerouteNodeTemplateTransform()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686355"></a>

## Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::~FRerouteNodeTemplateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 35 · prototype

```
Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::~FRerouteNodeTemplateTransform()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686356"></a>

## Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 37 · prototype

```
bool Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::Transform(const FGuid & InPageID,const FGuid & InNodeID,FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

[Разбор связанной реализации](symbols-0687.md#sym-686357)

<a id="sym-686357"></a>

## Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 40 · function

```
bool Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::Transform(const FGuid & InPageID,const FGuid & InNodeID,FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST · строки 40–101

```
42 Объявляет — FMetasoundFrontendEdge InputEdge;
43 Объявляет — TArray<FMetasoundFrontendEdge> OutputEdges;
45 Объявляет — const FMetasoundFrontendNode* Node = OutBuilder.FindNode(InNodeID, &InPageID);
46 Если (ensureMsgf(Node, TEXT("Failed to find node with ID '%s' when reroute template node transform was given a valid ID for builder '%s'."), *InNodeID.ToString(), *OutBuilder.GetDebugName()))
50   Если (!ensureMsgf(Node->Interface.Inputs.Num() == 1, TEXT("Reroute nodes must only have one input")))
52     Возвращает false
55   Если (!ensureMsgf(Node->Interface.Outputs.Num() == 1, TEXT("Reroute nodes must only have one output")))
57     Возвращает false
62   Объявляет — const FMetasoundFrontendVertex& InputVertex = Node->Interface.Inputs.Last();
63   Объявляет — TArray<const FMetasoundFrontendEdge*> InputEdges = OutBuilder.FindEdges(Node->GetID(), InputVertex.VertexID, &InPageID);
64   Если (!InputEdges.IsEmpty())
66     Записывает в InputEdge значение *InputEdges.Last()
72   Объявляет — const FMetasoundFrontendVertex& OutputVertex = Node->Interface.Outputs.Last();
73   Объявляет — TArray<const FMetasoundFrontendEdge*> CurrentOutputEdges = OutBuilder.FindEdges(Node->GetID(), OutputVertex.VertexID, &InPageID);
74   Вызывает Algo::Transform(CurrentOutputEdges, OutputEdges, [](const FMetasoundFrontendEdge* CurrentEdge) { check(CurrentEdge); return *CurrentEdge; })
82   Вызывает OutBuilder.RemoveNode(Node->GetID(), &InPageID)
86   Если (InputEdge.GetFromVertexHandle().IsSet())
88     Объявляет — bool bModified = !OutputEdges.IsEmpty();
89     Перебор — for (FMetasoundFrontendEdge& OutputEdge : OutputEdges)
91       Записывает в OutputEdge.FromNodeID значение InputEdge.FromNodeID
92       Записывает в OutputEdge.FromVertexID значение InputEdge.FromVertexID
93       Вызывает OutBuilder.AddEdge(MoveTemp(OutputEdge), &InPageID)
96     Возвращает bModified
100 Возвращает false
```

<a id="sym-686358"></a>

## Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::Transform::__anon9bcdf77e0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 75 · function

```
Metasound::Frontend::ReroutePrivate::FRerouteNodeTemplateTransform::Transform::__anon9bcdf77e0102(const FMetasoundFrontendEdge* CurrentEdge)
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — []
76 Вызывает check(CurrentEdge)
77 Возвращает *CurrentEdge
```

<a id="sym-686359"></a>

## Metasound::Frontend::ReroutePrivate::FindReroutedOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 103 · function

```
FRerouteNodeVertexPair Metasound::Frontend::ReroutePrivate::FindReroutedOutputVertex(const FMetasoundFrontendClassName & InClassName,const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FMetasoundFrontendNode & InOutputOwningNode,const FMetasoundFrontendVertex & InOutputVertex)
```

AST · строки 103–134

```
108 Объявляет — const FMetasoundFrontendVertex* ReroutedVertex = &InOutputVertex;
109 Объявляет — const FMetasoundFrontendNode* ReroutedNode = &InOutputOwningNode;
111 Если (const FMetasoundFrontendClass* Class = InBuilder.FindDependency(InOutputOwningNode.ClassID))
113   Если (Class->Metadata.GetClassName() == InClassName)
115     Объявляет — const FGuid& OutputOwningNodeID = InOutputOwningNode.GetID();
116     Объявляет — TArray<const FMetasoundFrontendVertex*> Inputs = InBuilder.FindNodeInputs(OutputOwningNodeID, { }, &InPageID);
117     Если (!Inputs.IsEmpty())
119       Если (const FMetasoundFrontendVertex* RerouteInput = Inputs.Last())
121         Если (const FMetasoundFrontendVertex* OutputVertex = InBuilder.FindNodeOutputConnectedToNodeInput(OutputOwningNodeID, RerouteInput->VertexID, &ReroutedNode, &InPageID))
123           Вызывает check(ReroutedNode)
124           Возвращает FindReroutedOutputVertex(InClassName, InBuilder, InPageID, *ReroutedNode, *OutputVertex)
129     Возвращает { }
133 Возвращает FRerouteNodeVertexPair { ReroutedNode, ReroutedVertex }
```

<a id="sym-686360"></a>

## Metasound::Frontend::ReroutePrivate::FindReroutedInputVertices

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 136 · function

```
void Metasound::Frontend::ReroutePrivate::FindReroutedInputVertices(const FMetasoundFrontendClassName & InClassName,const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FMetasoundFrontendNode & InInputOwningNode,const FMetasoundFrontendVertex & InInputVertex,TArray<const FMetasoundFrontendNode * > & InOutReroutedInputOwningNodes,TArray<const FMetasoundFrontendVertex * > & InOutReroutedInputVertices)
```

AST · строки 136–178

```
145 Объявляет — using namespace Frontend;
147 Если (const FMetasoundFrontendClass* Class = InBuilder.FindDependency(InInputOwningNode.ClassID))
149   Если (Class->Metadata.GetClassName() == InClassName)
151     Объявляет — const FGuid& InputOwningNodeID = InInputOwningNode.GetID();
152     Объявляет — TArray<const FMetasoundFrontendVertex*> Outputs = InBuilder.FindNodeOutputs(InputOwningNodeID);
153     Перебор — for (const FMetasoundFrontendVertex* Output : Outputs)
155       Вызывает check(Output)
157       Объявляет — TArray<const FMetasoundFrontendNode*> ConnectedInputNodes;
158       Объявляет — TArray<const FMetasoundFrontendVertex*> ConnectedInputVertices = InBuilder.FindNodeInputsConnectedToNodeOutput(InputOwningNodeID, Output->VertexID, &ConnectedInputNodes, &InPageID);
159       Вызывает check(ConnectedInputNodes.Num() == ConnectedInputVertices.Num())
161       Цикл — for (int32 Index = 0; Index < ConnectedInputNodes.Num(); ++Index)
163         Объявляет — const FMetasoundFrontendNode* ConnectedInputOwningNode = ConnectedInputNodes[Index];
164         Вызывает check(ConnectedInputOwningNode)
165         Объявляет — const FMetasoundFrontendVertex* ConnectedInputVertex = ConnectedInputVertices[Index];
166         Вызывает check(ConnectedInputVertex)
168         Вызывает FindReroutedInputVertices(InClassName, InBuilder, InPageID, *ConnectedInputOwningNode, *ConnectedInputVertex, InOutReroutedInputOwningNodes, InOutReroutedInputVertices)
172     Завершает вызов без значения
176 Вызывает InOutReroutedInputOwningNodes.Add(&InInputOwningNode)
177 Вызывает InOutReroutedInputVertices.Add(&InInputVertex)
```

<a id="sym-686361"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 185 · function

```
const FMetasoundFrontendClassName & Metasound::Frontend::FRerouteNodeTemplate::GetClassName() const
```

Границы Ctags · строки 185–188

```
187 Возвращает FRerouteNodeTemplate::ClassName
```

<a id="sym-686362"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetNodeDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 191 · function

```
FText Metasound::Frontend::FRerouteNodeTemplate::GetNodeDisplayName(const IMetaSoundDocumentInterface & DocumentInterface,const FGuid & InPageID,const FGuid & InNodeID) const
```

AST · строки 191–194

```
193 Возвращает { }
```

<a id="sym-686363"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 197 · function

```
FMetasoundFrontendNodeInterface Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeInterface(FNodeTemplateGenerateInterfaceParams InParams) const
```

AST · строки 197–226

```
199 Объявляет — FName DataType;
201 Если (!InParams.InputsToConnect.IsEmpty())
203   Записывает в DataType значение InParams.InputsToConnect.Last()
206 Если (!InParams.OutputsToConnect.IsEmpty())
208   Объявляет — const FName OutputDataType = InParams.OutputsToConnect.Last();
209   Если (DataType.IsNone())
211     Записывает в DataType значение OutputDataType
213   Иначе
215     Вызывает checkf(DataType == OutputDataType, TEXT("Cannot generate MetasoundFrontendNodeInterface via reroute template with params of unmatched or unset input/output DataType"))
219 Объявляет — static const FName VertexName = "Value";
220 Объявляет — FMetasoundFrontendNodeInterface NewInterface;
221 Вызывает NewInterface.Inputs.Add(FMetasoundFrontendVertex { VertexName, DataType, FGuid::NewGuid() })
222 Вызывает NewInterface.Outputs.Add(FMetasoundFrontendVertex { VertexName, DataType, FGuid::NewGuid() })
224 Возвращает NewInterface
```

<a id="sym-686364"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 228 · function

```
TUniquePtr<INodeTemplateTransform> Metasound::Frontend::FRerouteNodeTemplate::GenerateNodeTransform() const
```

AST · строки 228–232

```
230 Объявляет — using namespace ReroutePrivate;
231 Возвращает TUniquePtr<INodeTemplateTransform>(new FRerouteNodeTemplateTransform())
```

<a id="sym-686365"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetFrontendClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 234 · function

```
const FMetasoundFrontendClass & Metasound::Frontend::FRerouteNodeTemplate::GetFrontendClass() const
```

Границы Ctags · строки 234–263

```
236 Объявляет — auto CreateFrontendClass = []() { FMetasoundFrontendClass Class; Class.Metadata.SetClassName(ClassName); #if WITH_EDITOR Class.Metadata.SetSerializeText(false); Class.Metadata.SetAuthor(Metasound::PluginAuthor); Class.Metadata.SetDescription(Metasound::PluginNodeMissingPrompt); FMetasoundFrontendClassStyleDisplay& StyleDisplay = Class.Style.Display; StyleDisplay.ImageName = "MetasoundEditor.Graph.Node.Class.Reroute"; StyleDisplay.bShowInputNames = false; StyleDisplay.bShowOutputNames = false; StyleDisplay.bShowLiterals = false; StyleDisplay.bShowName = false; #endif // WITH_EDITOR Class.Metadata.SetType(EMetasoundFrontendClassType::Template); Class.Metadata.SetVersion(VersionNumber); return Class; };
261 Объявляет — static const FMetasoundFrontendClass FrontendClass = CreateFrontendClass();
262 Возвращает FrontendClass
```

<a id="sym-686366"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetFrontendClass::__anon9bcdf77e0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 237 · function

```
Metasound::Frontend::FRerouteNodeTemplate::GetFrontendClass::__anon9bcdf77e0202()
```

Лямбда AST · строки 237–259

```
236 Захват лямбды — []
238 Объявляет — FMetasoundFrontendClass Class;
239 Вызывает Class.Metadata.SetClassName(ClassName)
241 Ветка препроцессора — #if WITH_EDITOR
242   Вызывает Class.Metadata.SetSerializeText(false)
243   Вызывает Class.Metadata.SetAuthor(Metasound::PluginAuthor)
244   Вызывает Class.Metadata.SetDescription(Metasound::PluginNodeMissingPrompt)
246   Объявляет — FMetasoundFrontendClassStyleDisplay& StyleDisplay = Class.Style.Display;
247   Записывает в StyleDisplay.ImageName значение "MetasoundEditor.Graph.Node.Class.Reroute"
248   Записывает в StyleDisplay.bShowInputNames значение false
249   Записывает в StyleDisplay.bShowOutputNames значение false
250   Записывает в StyleDisplay.bShowLiterals значение false
251   Записывает в StyleDisplay.bShowName значение false
254 Вызывает Class.Metadata.SetType(EMetasoundFrontendClassType::Template)
255 Вызывает Class.Metadata.SetVersion(VersionNumber)
258 Возвращает Class
```

<a id="sym-686367"></a>

## Metasound::Frontend::FRerouteNodeTemplate::FindNodeClassInputDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 265 · function

```
const TArray<FMetasoundFrontendClassInputDefault> * Metasound::Frontend::FRerouteNodeTemplate::FindNodeClassInputDefaults(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FName VertexName) const
```

AST · строки 265–292

```
268 Если (const FMetasoundFrontendNode* Node = InBuilder.FindNode(InNodeID, &InPageID))
271   Объявляет — const FMetasoundFrontendVertex& RerouteOutput = Node->Interface.Outputs.Last();
273   Объявляет — TArray<const FMetasoundFrontendNode*> ConnectedNodes;
274   Объявляет — TArray<const FMetasoundFrontendVertex*> ConnectedInputs = InBuilder.FindNodeInputsConnectedToNodeOutput(InNodeID, RerouteOutput.VertexID, &ConnectedNodes, &InPageID);
275   Цикл — for (int32 Index = 0; Index < ConnectedNodes.Num(); ++Index)
277     Объявляет — const FMetasoundFrontendNode* ConnectedNode = ConnectedNodes[Index];
278     Если (const FMetasoundFrontendClass* ConnectedNodeClass = InBuilder.FindDependency(ConnectedNode->ClassID))
280       Объявляет — const FMetasoundFrontendVertex* ConnectedInput = ConnectedInputs[Index];
281       Если (ConnectedNodeClass->Metadata.GetClassName() == GetClassName())
283         Возвращает this->FindNodeClassInputDefaults(InBuilder, InPageID, ConnectedNode->GetID(), ConnectedInput->Name)
286       Возвращает InBuilder.FindNodeClassInputDefaults(ConnectedNode->GetID(), ConnectedInput->Name, &InPageID)
291 Возвращает nullptr
```

<a id="sym-686368"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetNodeInputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 294 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FRerouteNodeTemplate::GetNodeInputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

AST · строки 294–321

```
297 Если (const FMetasoundFrontendNode* Node = InBuilder.FindNode(InNodeID, &InPageID))
300   Объявляет — const FMetasoundFrontendVertex& RerouteOutput = Node->Interface.Outputs.Last();
302   Объявляет — TArray<const FMetasoundFrontendNode*> ConnectedNodes;
303   Объявляет — TArray<const FMetasoundFrontendVertex*> ConnectedInputs = InBuilder.FindNodeInputsConnectedToNodeOutput(InNodeID, RerouteOutput.VertexID, &ConnectedNodes, &InPageID);
304   Цикл — for (int32 Index = 0; Index < ConnectedNodes.Num(); ++Index)
306     Объявляет — const FMetasoundFrontendNode* ConnectedNode = ConnectedNodes[Index];
307     Если (const FMetasoundFrontendClass* ConnectedNodeClass = InBuilder.FindDependency(ConnectedNode->ClassID))
309       Объявляет — const FMetasoundFrontendVertex* ConnectedInput = ConnectedInputs[Index];
310       Если (ConnectedNodeClass->Metadata.GetClassName() == GetClassName())
312         Возвращает this->GetNodeInputAccessType(InBuilder, InPageID, ConnectedNode->GetID(), ConnectedInput->VertexID)
315       Возвращает InBuilder.GetNodeInputAccessType(ConnectedNode->GetID(), ConnectedInput->VertexID, &InPageID)
320 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-686369"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetNodeOutputAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 323 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FRerouteNodeTemplate::GetNodeOutputAccessType(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,const FGuid & InVertexID) const
```

AST · строки 323–347

```
326 Если (const FMetasoundFrontendNode* Node = InBuilder.FindNode(InNodeID))
329   Объявляет — const FMetasoundFrontendVertex& RerouteInput = Node->Interface.Inputs.Last();
331   Объявляет — const FMetasoundFrontendNode* ConnectedNode = nullptr;
332   Если (const FMetasoundFrontendVertex* ConnectedOutput = InBuilder.FindNodeOutputConnectedToNodeInput(InNodeID, RerouteInput.VertexID, &ConnectedNode, &InPageID))
334     Если (const FMetasoundFrontendClass* ConnectedNodeClass = InBuilder.FindDependency(ConnectedNode->ClassID))
336       Если (ConnectedNodeClass->Metadata.GetClassName() == ClassName)
338         Возвращает this->GetNodeOutputAccessType(InBuilder, InPageID, ConnectedNode->GetID(), ConnectedOutput->VertexID)
341       Возвращает InBuilder.GetNodeOutputAccessType(ConnectedNode->GetID(), ConnectedOutput->VertexID, &InPageID)
346 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-686370"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 349 · function

```
const FNodeRegistryKey & Metasound::Frontend::FRerouteNodeTemplate::GetRegistryKey()
```

Границы Ctags · строки 349–353

```
351 Объявляет — static const FNodeRegistryKey RegistryKey = FNodeRegistryKey(EMetasoundFrontendClassType::Template, ClassName, VersionNumber);
352 Возвращает RegistryKey
```

<a id="sym-686371"></a>

## Metasound::Frontend::FRerouteNodeTemplate::GetVersionNumber

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 355 · function

```
const FMetasoundFrontendVersionNumber & Metasound::Frontend::FRerouteNodeTemplate::GetVersionNumber() const
```

Границы Ctags · строки 355–358

```
357 Возвращает VersionNumber
```

<a id="sym-686372"></a>

## Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 361 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections(const FMetaSoundFrontendDocumentBuilder & InBuilder,const FGuid & InPageID,const FGuid & InNodeID,FString * OutMessage) const
```

AST · строки 361–393

```
363 Объявляет — const FMetasoundFrontendNode* Node = InBuilder.FindNode(InNodeID);
364 Если (!Node)
366   Возвращает false
369 Объявляет — TArray<const FMetasoundFrontendVertex*> Outputs = InBuilder.FindNodeOutputs(InNodeID, { }, &InPageID);
370 Объявляет — const bool bConnectedToNonRerouteOutputs = Algo::AnyOf(Outputs, [&InBuilder, &InPageID, &Node](const FMetasoundFrontendVertex* OutputVertex) { using namespace ReroutePrivate; return FindReroutedOutputVertex(ClassName, InBuilder, InPageID, *Node, *OutputVertex).IsValid(); });
376 Объявляет — TArray<const FMetasoundFrontendVertex*> Inputs = InBuilder.FindNodeInputs(InNodeID, { }, &InPageID);
377 Объявляет — const bool bConnectedToNonRerouteInputs = Algo::AnyOf(Inputs, [&InBuilder, &InPageID, &Node](const FMetasoundFrontendVertex* InputVertex) { using namespace ReroutePrivate; TArray<const FMetasoundFrontendVertex*> InputVertices; TArray<const FMetasoundFrontendNode*> InputVerticesOwningNodes; FindReroutedInputVertices(ClassName, InBuilder, InPageID, *Node, *InputVertex, InputVerticesOwningNodes, InputVertices); return !InputVertices.IsEmpty(); });
386 Объявляет — const bool bHasRequiredConnections = bConnectedToNonRerouteOutputs || bConnectedToNonRerouteOutputs == bConnectedToNonRerouteInputs;
387 Если (!bHasRequiredConnections && OutMessage)
389   Записывает в *OutMessage значение TEXT("Reroute node(s) missing non-reroute input connection(s).")
392 Возвращает bHasRequiredConnections
```

<a id="sym-686373"></a>

## Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections::__anon9bcdf77e0302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 371 · function

```
Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections::__anon9bcdf77e0302(const FMetasoundFrontendVertex* OutputVertex)
```

Лямбда AST · строки 371–374

```
370 Захват лямбды — [&InBuilder, &InPageID, &Node]
372 Объявляет — using namespace ReroutePrivate;
373 Возвращает FindReroutedOutputVertex(ClassName, InBuilder, InPageID, *Node, *OutputVertex).IsValid()
```

<a id="sym-686374"></a>

## Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections::__anon9bcdf77e0402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 378 · function

```
Metasound::Frontend::FRerouteNodeTemplate::HasRequiredConnections::__anon9bcdf77e0402(const FMetasoundFrontendVertex* InputVertex)
```

Лямбда AST · строки 378–384

```
377 Захват лямбды — [&InBuilder, &InPageID, &Node]
379 Объявляет — using namespace ReroutePrivate;
380 Объявляет — TArray<const FMetasoundFrontendVertex*> InputVertices;
381 Объявляет — TArray<const FMetasoundFrontendNode*> InputVerticesOwningNodes;
382 Вызывает FindReroutedInputVertices(ClassName, InBuilder, InPageID, *Node, *InputVertex, InputVerticesOwningNodes, InputVertices)
383 Возвращает !InputVertices.IsEmpty()
```

<a id="sym-686375"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnEdgeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 395 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::OnEdgeAdded(const FTemplateNodeEdgeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

AST · строки 395–467

```
397 Объявляет — using namespace ReroutePrivate;
399 Объявляет — const FRerouteNodeVertexPair RerouteOutputPair = FindReroutedOutputVertex(GetClassName(), TransactionContext.Builder, TransactionContext.PageID, *TransactionContext.FromNode, *TransactionContext.FromOutput);
400 Если (RerouteOutputPair.IsValid())
402   Вызывает check(RerouteOutputPair.Node && RerouteOutputPair.Vertex)
404   Если (RerouteOutputPair.Node != TransactionContext.FromNode)
406     Если (const FMetasoundFrontendClass* RerouteClass = TransactionContext.Builder.FindDependency(RerouteOutputPair.Node->ClassID))
408       Если (RerouteClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
410         Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(RerouteClass->Metadata.GetClassName()))
412           Объявляет — FTemplateNodeEdgeTransactionContext RerouteContext = TransactionContext;
413           Записывает в RerouteContext.FromNode значение RerouteOutputPair.Node
414           Записывает в RerouteContext.FromOutput значение RerouteOutputPair.Vertex
415           Возвращает Template->OnEdgeAdded(RerouteContext, OutTransactor)
421   Объявляет — TArray<const FMetasoundFrontendNode*> ReroutedInputOwningNodes;
422   Объявляет — TArray<const FMetasoundFrontendVertex*> ReroutedInputVertices;
424   Вызывает FindReroutedInputVertices( ClassName, TransactionContext.Builder, TransactionContext.PageID, *TransactionContext.ToNode, *TransactionContext.ToInput, ReroutedInputOwningNodes, ReroutedInputVertices)
433   Цикл — for (int32 Index = 0; Index < ReroutedInputOwningNodes.Num(); ++Index)
435     Объявляет — bool bHandled = false;
436     Если (const FMetasoundFrontendClass* RerouteClass = TransactionContext.Builder.FindDependency(ReroutedInputOwningNodes[Index]->ClassID))
438       Если (RerouteClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
440         Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(RerouteClass->Metadata.GetClassName()))
442           Объявляет — FTemplateNodeEdgeTransactionContext RerouteContext = TransactionContext;
443           Записывает в RerouteContext.FromNode значение RerouteOutputPair.Node
444           Записывает в RerouteContext.FromOutput значение RerouteOutputPair.Vertex
445           Записывает в RerouteContext.ToNode значение ReroutedInputOwningNodes[Index]
446           Записывает в RerouteContext.ToInput значение ReroutedInputVertices[Index]
447           Записывает в bHandled значение Template->OnEdgeAdded(RerouteContext, OutTransactor)
452     Если (!bHandled)
454       Вызывает OutTransactor.AddDataEdge( RerouteOutputPair.Node->GetID(), RerouteOutputPair.Vertex->Name, ReroutedInputOwningNodes[Index]->GetID(), ReroutedInputVertices[Index]->Name)
466 Возвращает true
```

<a id="sym-686376"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnNodeAdded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 469 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::OnNodeAdded(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–473

```
472 Возвращает true
```

<a id="sym-686377"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 475 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingEdge(const FTemplateNodeEdgeRemoveTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

AST · строки 475–553

```
477 Объявляет — using namespace ReroutePrivate;
479 Объявляет — const FRerouteNodeVertexPair RerouteOutputPair = FindReroutedOutputVertex(GetClassName(), TransactionContext.Builder, TransactionContext.PageID, *TransactionContext.FromNode, *TransactionContext.FromOutput);
480 Если (RerouteOutputPair.IsValid())
482   Если (RerouteOutputPair.Node != TransactionContext.FromNode)
484     Вызывает check(RerouteOutputPair.Node && RerouteOutputPair.Vertex)
485     Если (const FMetasoundFrontendClass* RerouteClass = TransactionContext.Builder.FindDependency(RerouteOutputPair.Node->ClassID))
487       Если (RerouteClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
489         Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(RerouteClass->Metadata.GetClassName()))
491           Объявляет — FTemplateNodeEdgeRemoveTransactionContext RerouteContext = TransactionContext;
492           Записывает в RerouteContext.FromNode значение RerouteOutputPair.Node
493           Записывает в RerouteContext.FromOutput значение RerouteOutputPair.Vertex
494           Возвращает Template->OnRemoveSwappingEdge(RerouteContext, OutTransactor)
500   Объявляет — TArray<const FMetasoundFrontendNode*> ReroutedInputOwningNodes;
501   Объявляет — TArray<const FMetasoundFrontendVertex*> ReroutedInputVertices;
503   Вызывает FindReroutedInputVertices( // We use the direct reroute ClassName because, for now, no inheriting classes of reroute are supported. // Recursion should probably ClassName, TransactionContext.Builder, TransactionContext.PageID, *TransactionContext.ToNode, *TransactionContext.ToInput, ReroutedInputOwningNodes, ReroutedInputVertices)
514   Цикл — for (int32 Index = 0; Index < ReroutedInputOwningNodes.Num(); ++Index)
516     Объявляет — bool bHandled = false;
517     Если (const FMetasoundFrontendClass* RerouteClass = TransactionContext.Builder.FindDependency(ReroutedInputOwningNodes[Index]->ClassID))
519       Если (RerouteClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
521         Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(RerouteClass->Metadata.GetClassName()))
523           Объявляет — FTemplateNodeEdgeRemoveTransactionContext ReroutedContext = TransactionContext;
524           Записывает в ReroutedContext.FromNode значение RerouteOutputPair.Node
525           Записывает в ReroutedContext.FromOutput значение RerouteOutputPair.Vertex
526           Записывает в ReroutedContext.ToNode значение ReroutedInputOwningNodes[Index]
527           Записывает в ReroutedContext.ToInput значение ReroutedInputVertices[Index]
528           Записывает в bHandled значение Template->OnRemoveSwappingEdge(ReroutedContext, OutTransactor)
533     Если (!bHandled)
535       Если (const FMetasoundFrontendLiteral* DefaultLiteral = TransactionContext.ResolveActiveNodeInputDefault(RerouteOutputPair.Node->GetID(), RerouteOutputPair.Vertex->Name))
537         Вызывает OutTransactor.RemoveDataEdge( RerouteOutputPair.Node->GetID(), RerouteOutputPair.Vertex->Name, ReroutedInputOwningNodes[Index]->GetID(), ReroutedInputVertices[Index]->Name, DefaultLiteral->ToLiteral(ReroutedInputVertices[Index]->TypeName), &FMetaSoundFrontendDocumentBuilder::CreateDataReference)
552 Возвращает true
```

<a id="sym-686378"></a>

## Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 555 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::OnRemoveSwappingNode(const FTemplateNodeTransactionContext & TransactionContext,DynamicGraph::FDynamicOperatorTransactor & OutTransactor) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 555–559

```
558 Возвращает true
```

<a id="sym-686379"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsInputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 562 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::IsInputAccessTypeDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 562–565

```
564 Возвращает true
```

<a id="sym-686380"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsInputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 567 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::IsInputConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 567–570

```
569 Возвращает true
```

<a id="sym-686381"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsOutputConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 572 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::IsOutputConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 572–575

```
574 Возвращает true
```

<a id="sym-686382"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsOutputAccessTypeDynamic

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 577 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::IsOutputAccessTypeDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 577–580

```
579 Возвращает true
```

<a id="sym-686383"></a>

## Metasound::Frontend::FRerouteNodeTemplate::IsValidNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/NodeTemplates/MetasoundFrontendNodeTemplateReroute.cpp, строка 582 · function

```
bool Metasound::Frontend::FRerouteNodeTemplate::IsValidNodeInterface(const FMetasoundFrontendNodeInterface & InNodeInterface) const
```

AST · строки 582–601

```
584 Если (InNodeInterface.Inputs.Num() != 1)
586   Возвращает false
589 Если (InNodeInterface.Outputs.Num() != 1)
591   Возвращает false
594 Объявляет — const FName DataType = InNodeInterface.Inputs.Last().TypeName;
595 Если (DataType != InNodeInterface.Outputs.Last().TypeName)
597   Возвращает false
600 Возвращает IDataTypeRegistry::Get().IsRegistered(DataType)
```

<a id="sym-686384"></a>

## Metasound::Frontend::FAnalyzerAddress::FAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 26 · prototype

```
UE_API Metasound::Frontend::FAnalyzerAddress::FAnalyzerAddress(const FString & InAddressString)
```

[Разбор связанной реализации](symbols-0683.md#sym-682395)

<a id="sym-686385"></a>

## Metasound::Frontend::FAnalyzerAddress::FAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 27 · prototype

```
Metasound::Frontend::FAnalyzerAddress::FAnalyzerAddress()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686386"></a>

## Metasound::Frontend::FAnalyzerAddress::~FAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 29 · prototype

```
Metasound::Frontend::FAnalyzerAddress::~FAnalyzerAddress()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686387"></a>

## Metasound::Frontend::FAnalyzerAddress::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 31 · prototype

```
UE_API FName Metasound::Frontend::FAnalyzerAddress::GetAddressType() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682396)

<a id="sym-686388"></a>

## Metasound::Frontend::FAnalyzerAddress::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 33 · prototype

```
UE_API FName Metasound::Frontend::FAnalyzerAddress::GetDataType() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682397)

<a id="sym-686389"></a>

## Metasound::Frontend::FAnalyzerAddress::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 35 · prototype

```
UE_API TUniquePtr<FTransmissionAddress> Metasound::Frontend::FAnalyzerAddress::Clone() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682398)

<a id="sym-686390"></a>

## Metasound::Frontend::FAnalyzerAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 38 · prototype

```
UE_API FString Metasound::Frontend::FAnalyzerAddress::ToString() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682401)

Комментарий исходника

```
Converts AnalyzerAddress to String representation using the PathSeparator
```

<a id="sym-686391"></a>

## Metasound::Frontend::FAnalyzerAddress::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 40 · prototype

```
UE_API uint32 Metasound::Frontend::FAnalyzerAddress::GetHash() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682399)

<a id="sym-686392"></a>

## Metasound::Frontend::FAnalyzerAddress::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerAddress.h, строка 42 · prototype

```
UE_API bool Metasound::Frontend::FAnalyzerAddress::IsEqual(const FTransmissionAddress & InOther) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682400)

<a id="sym-686393"></a>

## Metasound::Frontend::IVertexAnalyzerFactory::~IVertexAnalyzerFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 15 · prototype

```
Metasound::Frontend::IVertexAnalyzerFactory::~IVertexAnalyzerFactory()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686394"></a>

## Metasound::Frontend::IVertexAnalyzerFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 17 · prototype

```
const TArray<FAnalyzerOutput> & Metasound::Frontend::IVertexAnalyzerFactory::GetAnalyzerOutputs() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686395"></a>

## Metasound::Frontend::IVertexAnalyzerFactory::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 18 · prototype

```
FName Metasound::Frontend::IVertexAnalyzerFactory::GetDataType() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686396"></a>

## Metasound::Frontend::IVertexAnalyzerFactory::CreateAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 19 · prototype

```
TUniquePtr<IVertexAnalyzer> Metasound::Frontend::IVertexAnalyzerFactory::CreateAnalyzer(const FCreateAnalyzerParams & InParams) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686397"></a>

## Metasound::Frontend::TVertexAnalyzerFactory::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 26 · function

```
const FName & Metasound::Frontend::TVertexAnalyzerFactory::GetAnalyzerName()
```

Возвращает результат TAnalyzerClass::GetAnalyzerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 26–26

```
26 Возвращает TAnalyzerClass::GetAnalyzerName()
```

<a id="sym-686398"></a>

## Metasound::Frontend::TVertexAnalyzerFactory::~TVertexAnalyzerFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 28 · prototype

```
Metasound::Frontend::TVertexAnalyzerFactory::~TVertexAnalyzerFactory()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686399"></a>

## Metasound::Frontend::TVertexAnalyzerFactory::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 30 · function

```
FName Metasound::Frontend::TVertexAnalyzerFactory::GetDataType() const
```

Возвращает результат TAnalyzerClass::GetDataType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TAnalyzerClass::GetDataType()
```

<a id="sym-686400"></a>

## Metasound::Frontend::TVertexAnalyzerFactory::CreateAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerFactory.h, строка 31 · function

```
TUniquePtr<IVertexAnalyzer> Metasound::Frontend::TVertexAnalyzerFactory::CreateAnalyzer(const FCreateAnalyzerParams & InParams) const
```

AST · строки 31–34

```
33 Возвращает TUniquePtr<IVertexAnalyzer>(new TAnalyzerClass(InParams))
```

<a id="sym-686401"></a>

## Metasound::Frontend::IVertexAnalyzerRegistry::~IVertexAnalyzerRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerRegistry.h, строка 22 · prototype

```
Metasound::Frontend::IVertexAnalyzerRegistry::~IVertexAnalyzerRegistry()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686402"></a>

## Metasound::Frontend::IVertexAnalyzerRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerRegistry.h, строка 24 · prototype

```
UE_API IVertexAnalyzerRegistry & Metasound::Frontend::IVertexAnalyzerRegistry::Get()
```

[Разбор связанной реализации](symbols-0683.md#sym-682407)

<a id="sym-686403"></a>

## Metasound::Frontend::IVertexAnalyzerRegistry::FindAnalyzerFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerRegistry.h, строка 26 · prototype

```
const IVertexAnalyzerFactory * Metasound::Frontend::IVertexAnalyzerRegistry::FindAnalyzerFactory(FName InAnalyzerName) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686404"></a>

## Metasound::Frontend::IVertexAnalyzerRegistry::RegisterAnalyzerFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerRegistry.h, строка 27 · prototype

```
void Metasound::Frontend::IVertexAnalyzerRegistry::RegisterAnalyzerFactory(FName AnalyzerName,TUniquePtr<IVertexAnalyzerFactory> && Factory)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686405"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::FMetasoundAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerView.h, строка 34 · prototype

```
Metasound::Frontend::FMetasoundAnalyzerView::FMetasoundAnalyzerView()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686406"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::FMetasoundAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerView.h, строка 35 · prototype

```
UE_API Metasound::Frontend::FMetasoundAnalyzerView::FMetasoundAnalyzerView(FAnalyzerAddress && InAnalyzerAddress)
```

[Разбор связанной реализации](symbols-0683.md#sym-682408)

<a id="sym-686407"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::BindToAllOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerView.h, строка 37 · prototype

```
UE_API void Metasound::Frontend::FMetasoundAnalyzerView::BindToAllOutputs(const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0683.md#sym-682409)

<a id="sym-686408"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::UnbindOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerView.h, строка 38 · prototype

```
UE_API bool Metasound::Frontend::FMetasoundAnalyzerView::UnbindOutput(FName InOutputName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682410)

<a id="sym-686409"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::TryGetOutputData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerView.h, строка 41 · function

```
bool Metasound::Frontend::FMetasoundAnalyzerView::TryGetOutputData(FName InOutputName,DataType & OutValue)
```

AST · строки 41–55

```
43 Объявляет — TSharedPtr<IReceiver>* Receiver = OutputReceivers.Find(InOutputName);
44 Если (Receiver && Receiver->IsValid())
46   Объявляет — TReceiver<DataType>& TypedReceiver = (*Receiver)->GetAs<TReceiver<DataType>>();
47   Если (TypedReceiver.CanPop())
49     Вызывает TypedReceiver.Pop(OutValue)
50     Возвращает true
54 Возвращает false
```

<a id="sym-686410"></a>

## Metasound::Frontend::FMetasoundAnalyzerView::GetBoundOutputDescriptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendAnalyzerView.h, строка 63 · prototype

```
UE_API TArray<FBoundOutputDescription> Metasound::Frontend::FMetasoundAnalyzerView::GetBoundOutputDescriptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-686411"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::FGraphAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 25 · function

```
Metasound::Frontend::FGraphAnalyzerAddress::FGraphAnalyzerAddress(uint64 InInstanceID)
```

AST · строки 25–28

```
26 Инициализирует — : InstanceID(InInstanceID)
27 Пустое тело функции.
```

<a id="sym-686412"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::~FGraphAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 30 · prototype

```
Metasound::Frontend::FGraphAnalyzerAddress::~FGraphAnalyzerAddress()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686413"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::GetAddressType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 32 · function

```
FName Metasound::Frontend::FGraphAnalyzerAddress::GetAddressType() const
```

AST · строки 32–35

```
34 Возвращает "GraphAnalyzer"
```

<a id="sym-686414"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 37 · function

```
FName Metasound::Frontend::FGraphAnalyzerAddress::GetDataType() const
```

AST · строки 37–40

```
39 Возвращает GetMetasoundDataTypeName<TArray<FAnalyzerAddress>>()
```

<a id="sym-686415"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::Clone

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 42 · function

```
TUniquePtr<FTransmissionAddress> Metasound::Frontend::FGraphAnalyzerAddress::Clone() const
```

AST · строки 42–45

```
44 Возвращает TUniquePtr<FTransmissionAddress>(new FGraphAnalyzerAddress(*this))
```

<a id="sym-686416"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 47 · function

```
FString Metasound::Frontend::FGraphAnalyzerAddress::ToString() const
```

AST · строки 47–50

```
49 Возвращает FString::Printf(TEXT("%s%s%lld"), *GetAddressType().ToString(), METASOUND_ANALYZER_PATH_SEPARATOR, InstanceID)
```

<a id="sym-686417"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::GetHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 52 · function

```
uint32 Metasound::Frontend::FGraphAnalyzerAddress::GetHash() const
```

AST · строки 52–55

```
54 Возвращает static_cast<uint32>(InstanceID)
```

<a id="sym-686418"></a>

## Metasound::Frontend::FGraphAnalyzerAddress::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 57 · function

```
bool Metasound::Frontend::FGraphAnalyzerAddress::IsEqual(const FTransmissionAddress & InOther) const
```

AST · строки 57–66

```
59 Если (InOther.GetAddressType() != GetAddressType())
61   Возвращает false
64 Объявляет — const FGraphAnalyzerAddress& OtherAddr = static_cast<const FGraphAnalyzerAddress&>(InOther);
65 Возвращает OtherAddr.InstanceID == InstanceID
```

<a id="sym-686419"></a>

## Metasound::Frontend::FGraphAnalyzer::FGraphAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 81 · prototype

```
UE_API Metasound::Frontend::FGraphAnalyzer::FGraphAnalyzer(const FOperatorSettings & InSettings,uint64 InInstanceID,FNodeVertexDataReferenceMap && InGraphReferences)
```

[Разбор связанной реализации](symbols-0683.md#sym-682412)

<a id="sym-686420"></a>

## Metasound::Frontend::FGraphAnalyzer::~FGraphAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 82 · prototype

```
Metasound::Frontend::FGraphAnalyzer::~FGraphAnalyzer()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686421"></a>

## Metasound::Frontend::FGraphAnalyzer::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzer.h, строка 85 · prototype

```
UE_API void Metasound::Frontend::FGraphAnalyzer::Execute()
```

[Разбор связанной реализации](symbols-0683.md#sym-682413)

Комментарий исходника

```
Execute analysis for the current block
```

<a id="sym-686422"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetMetaSoundAssetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 31 · prototype

```
UE_API const FMetasoundAssetBase & Metasound::Frontend::FMetasoundGraphAnalyzerView::GetMetaSoundAssetChecked() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682431)

<a id="sym-686423"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::SendActiveAnalyzers

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 32 · prototype

```
UE_API void Metasound::Frontend::FMetasoundGraphAnalyzerView::SendActiveAnalyzers()
```

[Разбор связанной реализации](symbols-0683.md#sym-682432)

<a id="sym-686424"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 42 · prototype

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView(const FMetasoundGraphAnalyzerView &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-686425"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 43 · prototype

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView(FMetasoundGraphAnalyzerView &&)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-686426"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 44 · prototype

```
FMetasoundGraphAnalyzerView & Metasound::Frontend::FMetasoundGraphAnalyzerView::operator =(const FMetasoundGraphAnalyzerView &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-686427"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 45 · prototype

```
FMetasoundGraphAnalyzerView & Metasound::Frontend::FMetasoundGraphAnalyzerView::operator =(FMetasoundGraphAnalyzerView &&)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-686428"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 48 · prototype

```
Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686429"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 50 · prototype

```
UE_API Metasound::Frontend::FMetasoundGraphAnalyzerView::FMetasoundGraphAnalyzerView(const FMetasoundAssetBase & InAssetBase,uint64 InInstanceID,const FOperatorSettings & InOperatorSettings)
```

[Разбор связанной реализации](symbols-0683.md#sym-682417)

<a id="sym-686430"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::~FMetasoundGraphAnalyzerView

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 51 · prototype

```
UE_API Metasound::Frontend::FMetasoundGraphAnalyzerView::~FMetasoundGraphAnalyzerView()
```

[Разбор связанной реализации](symbols-0683.md#sym-682418)

<a id="sym-686431"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForAllSupportedOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 53 · prototype

```
UE_API void Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForAllSupportedOutputs(FName InAnalyzerName,bool bInRequiresConnection=true)
```

[Разбор связанной реализации](symbols-0683.md#sym-682419)

<a id="sym-686432"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForSpecifiedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 54 · prototype

```
UE_API FGuid Metasound::Frontend::FMetasoundGraphAnalyzerView::AddAnalyzerForSpecifiedOutput(const FGuid & InNodeID,FVertexName InOutputName,FName InAnalyzerName,FName InAnalyzerMemberName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682421)

<a id="sym-686433"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerForAllSupportedOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 55 · prototype

```
UE_API void Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerForAllSupportedOutputs(FName InAnalyzerName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682426)

<a id="sym-686434"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerInstance

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 56 · prototype

```
UE_API void Metasound::Frontend::FMetasoundGraphAnalyzerView::RemoveAnalyzerInstance(FName InAnalyzerName,const FGuid & InAnalyzerInstanceID)
```

[Разбор связанной реализации](symbols-0683.md#sym-682428)

<a id="sym-686435"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::HasAnalyzerInstance

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 57 · prototype

```
UE_API bool Metasound::Frontend::FMetasoundGraphAnalyzerView::HasAnalyzerInstance(FName InAnalyzerName,const FGuid & InAnalyzerInstanceID) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682430)

<a id="sym-686436"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 58 · prototype

```
UE_API TArray<FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews(FName InAnalyzerName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682422)

<a id="sym-686437"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 59 · prototype

```
UE_API TArray<const FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViews(FName InAnalyzerName) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682423)

<a id="sym-686438"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 60 · prototype

```
UE_API TArray<FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput(const FGuid & InNodeID,FName InOutputName,FName InAnalyzerName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682424)

<a id="sym-686439"></a>

## Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendGraphAnalyzerView.h, строка 61 · prototype

```
UE_API TArray<const FMetasoundAnalyzerView * > Metasound::Frontend::FMetasoundGraphAnalyzerView::GetAnalyzerViewsForOutput(const FGuid & InNodeID,FName InOutputName,FName InAnalyzerName) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682425)

<a id="sym-686440"></a>

## Metasound::Frontend::IVertexAnalyzer::~IVertexAnalyzer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 46 · prototype

```
Metasound::Frontend::IVertexAnalyzer::~IVertexAnalyzer()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686441"></a>

## Metasound::Frontend::IVertexAnalyzer::GetAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 49 · prototype

```
const FAnalyzerAddress & Metasound::Frontend::IVertexAnalyzer::GetAnalyzerAddress() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686442"></a>

## Metasound::Frontend::IVertexAnalyzer::GetDataReferenceId

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 52 · prototype

```
FDataReferenceID Metasound::Frontend::IVertexAnalyzer::GetDataReferenceId() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686443"></a>

## Metasound::Frontend::IVertexAnalyzer::SetDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 55 · prototype

```
void Metasound::Frontend::IVertexAnalyzer::SetDataReference(const FAnyDataReference & NewDataRef)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686444"></a>

## Metasound::Frontend::IVertexAnalyzer::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 58 · prototype

```
void Metasound::Frontend::IVertexAnalyzer::Execute()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686445"></a>

## Metasound::Frontend::IVertexAnalyzer::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 60 · prototype

```
Metasound::Frontend::IVertexAnalyzer::DECLARE_DELEGATE_TwoParams(FOnOutputDataChanged,FName,TSharedPtr<IOutputStorage>)
```

Явное объявление · строки 60–60

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnOutputDataChanged,FName,TSharedPtr<IOutputStorage>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-686446"></a>

## Metasound::Frontend::IBoundAnalyzerOutput::~IBoundAnalyzerOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 70 · prototype

```
Metasound::Frontend::IBoundAnalyzerOutput::~IBoundAnalyzerOutput()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686447"></a>

## Metasound::Frontend::IBoundAnalyzerOutput::GetDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 73 · prototype

```
FAnyDataReference Metasound::Frontend::IBoundAnalyzerOutput::GetDataReference() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686448"></a>

## Metasound::Frontend::IBoundAnalyzerOutput::PushData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 76 · prototype

```
void Metasound::Frontend::IBoundAnalyzerOutput::PushData()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686449"></a>

## Metasound::Frontend::IBoundAnalyzerOutput::CreateOutputData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 79 · prototype

```
TSharedPtr<IOutputStorage> Metasound::Frontend::IBoundAnalyzerOutput::CreateOutputData() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686450"></a>

## Metasound::Frontend::TBoundAnalyzerOutput::TBoundAnalyzerOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 87 · function

```
Metasound::Frontend::TBoundAnalyzerOutput::TBoundAnalyzerOutput(const FAnalyzerAddress & InAnalyzerOutputAddress,const FOperatorSettings & InOperatorSettings,TDataReadReference<DataType> InData)
```

AST · строки 87–93

```
88 Инициализирует — : Address(InAnalyzerOutputAddress) , DataRef(InData)
91 Записывает в Sender значение FDataTransmissionCenter::Get().RegisterNewSender<DataType>(InAnalyzerOutputAddress, FSenderInitParams { InOperatorSettings, 0 })
92 Вызывает ensure(Sender)
```

<a id="sym-686451"></a>

## Metasound::Frontend::TBoundAnalyzerOutput::~TBoundAnalyzerOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 95 · function

```
Metasound::Frontend::TBoundAnalyzerOutput::~TBoundAnalyzerOutput()
```

AST · строки 95–107

```
102 Если (Sender.IsValid())
104   Вызывает Sender.Reset()
105   Вызывает FDataTransmissionCenter::Get().UnregisterDataChannel(Address)
```

<a id="sym-686452"></a>

## Metasound::Frontend::TBoundAnalyzerOutput::GetDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 109 · function

```
FAnyDataReference Metasound::Frontend::TBoundAnalyzerOutput::GetDataReference() const
```

AST · строки 109–112

```
111 Возвращает DataRef
```

<a id="sym-686453"></a>

## Metasound::Frontend::TBoundAnalyzerOutput::PushData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 114 · function

```
void Metasound::Frontend::TBoundAnalyzerOutput::PushData()
```

AST · строки 114–120

```
116 Если (Sender.IsValid())
118   Вызывает Sender->Push(*DataRef)
```

<a id="sym-686454"></a>

## Metasound::Frontend::TBoundAnalyzerOutput::CreateOutputData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 122 · function

```
TSharedPtr<IOutputStorage> Metasound::Frontend::TBoundAnalyzerOutput::CreateOutputData() const
```

AST · строки 122–125

```
124 Возвращает MakeShared<TOutputStorage<DataType>>(*DataRef)
```

<a id="sym-686455"></a>

## Metasound::Frontend::FVertexAnalyzerBase::FVertexAnalyzerBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 137 · function

```
Metasound::Frontend::FVertexAnalyzerBase::FVertexAnalyzerBase(const FAnalyzerAddress & InAnalyzerAddress,const FAnyDataReference & InDataReference)
```

AST · строки 137–141

```
138 Инициализирует — : AnalyzerAddress(InAnalyzerAddress) , VertexDataReference(InDataReference)
140 Пустое тело функции.
```

<a id="sym-686456"></a>

## Metasound::Frontend::FVertexAnalyzerBase::~FVertexAnalyzerBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 143 · prototype

```
Metasound::Frontend::FVertexAnalyzerBase::~FVertexAnalyzerBase()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686457"></a>

## Metasound::Frontend::FVertexAnalyzerBase::GetAnalyzerAddress

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 145 · function

```
const FAnalyzerAddress & Metasound::Frontend::FVertexAnalyzerBase::GetAnalyzerAddress() const
```

Границы Ctags · строки 145–148

```
147 Возвращает AnalyzerAddress
```

<a id="sym-686458"></a>

## Metasound::Frontend::FVertexAnalyzerBase::GetDataReferenceId

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 150 · function

```
FDataReferenceID Metasound::Frontend::FVertexAnalyzerBase::GetDataReferenceId() const
```

Возвращает результат Metasound::GetDataReferenceID с аргументами VertexDataReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Metasound::GetDataReferenceID(VertexDataReference)
```

<a id="sym-686459"></a>

## Metasound::Frontend::FVertexAnalyzerBase::SetDataReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 155 · function

```
void Metasound::Frontend::FVertexAnalyzerBase::SetDataReference(const FAnyDataReference & NewDataRef)
```

Выполняет присваивание VertexDataReference из NewDataRef. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 155–158

```
157 Записывает в VertexDataReference значение NewDataRef
```

<a id="sym-686460"></a>

## Metasound::Frontend::FVertexAnalyzerBase::MarkOutputDirty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 166 · function

```
void Metasound::Frontend::FVertexAnalyzerBase::MarkOutputDirty()
```

AST · строки 166–176

```
168 Перебор — for (TPair<FName, FBoundOutputDataPtr>& Pair : BoundOutputData)
170   Вызывает Pair.Value->PushData()
171   Если (OnOutputDataChanged.IsBound())
173     Вызывает OnOutputDataChanged.Execute(Pair.Key, Pair.Value->CreateOutputData())
```

<a id="sym-686461"></a>

## Metasound::Frontend::FVertexAnalyzerBase::UnbindOutputData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 179 · function

```
bool Metasound::Frontend::FVertexAnalyzerBase::UnbindOutputData(FName InAnalyzerOutputName)
```

AST · строки 179–182

```
181 Возвращает BoundOutputData.Remove(InAnalyzerOutputName) > 0
```

<a id="sym-686462"></a>

## Metasound::Frontend::FVertexAnalyzerBase::BindOutputData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 186 · function

```
void Metasound::Frontend::FVertexAnalyzerBase::BindOutputData(FName InAnalyzerOutputName,const FOperatorSettings & InOperatorSettings,TDataReadReference<DataType> InData)
```

AST · строки 186–193

```
188 Объявляет — FAnalyzerAddress OutputAddress = AnalyzerAddress;
189 Записывает в OutputAddress.AnalyzerMemberName значение InAnalyzerOutputName
190 Записывает в OutputAddress.DataType значение GetMetasoundDataTypeName<DataType>()
191 Объявляет — FBoundOutputDataPtr BoundOutputDataPtr = FBoundOutputDataPtr(new TBoundAnalyzerOutput<DataType>(OutputAddress, InOperatorSettings, InData));
192 Вызывает BoundOutputData.Emplace(InAnalyzerOutputName, MoveTemp(BoundOutputDataPtr))
```

<a id="sym-686463"></a>

## Metasound::Frontend::FVertexAnalyzerBase::GetVertexData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzer.h, строка 197 · function

```
const DataType & Metasound::Frontend::FVertexAnalyzerBase::GetVertexData() const
```

Границы Ctags · строки 197–200

```
199 Возвращает *VertexDataReference.GetDataReadReference<DataType>()
```

<a id="sym-686464"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.h, строка 19 · prototype

```
UE_API const FName & Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0683.md#sym-682435)

<a id="sym-686465"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.h, строка 20 · prototype

```
UE_API const FName & Metasound::Frontend::FVertexAnalyzerAudioBuffer::GetDataType()
```

[Разбор связанной реализации](symbols-0683.md#sym-682436)

<a id="sym-686466"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.h, строка 24 · prototype

```
UE_API const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerAudioBuffer::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0683.md#sym-682434)

<a id="sym-686467"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.h, строка 30 · function

```
const TArray<FAnalyzerOutput> & Metasound::Frontend::FVertexAnalyzerAudioBuffer::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 30–34

```
32 Объявляет — static const TArray<FAnalyzerOutput> Outputs { FOutputs::GetValue() };
33 Возвращает Outputs
```

<a id="sym-686468"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::FVertexAnalyzerAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.h, строка 37 · prototype

```
UE_API Metasound::Frontend::FVertexAnalyzerAudioBuffer::FVertexAnalyzerAudioBuffer(const FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0683.md#sym-682437)

<a id="sym-686469"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::~FVertexAnalyzerAudioBuffer

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.h, строка 38 · prototype

```
Metasound::Frontend::FVertexAnalyzerAudioBuffer::~FVertexAnalyzerAudioBuffer()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686470"></a>

## Metasound::Frontend::FVertexAnalyzerAudioBuffer::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerAudioBuffer.h, строка 40 · prototype

```
UE_API void Metasound::Frontend::FVertexAnalyzerAudioBuffer::Execute()
```

[Разбор связанной реализации](symbols-0683.md#sym-682438)

<a id="sym-686471"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.h, строка 22 · prototype

```
UE_API const FName & Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0683.md#sym-682440)

<a id="sym-686472"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.h, строка 23 · prototype

```
UE_API const FName & Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::GetDataType()
```

[Разбор связанной реализации](symbols-0683.md#sym-682441)

<a id="sym-686473"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.h, строка 27 · prototype

```
UE_API const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0683.md#sym-682439)

<a id="sym-686474"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.h, строка 33 · function

```
const TArray<FAnalyzerOutput> & Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 33–37

```
35 Объявляет — static const TArray<FAnalyzerOutput> Outputs { FOutputs::GetValue() };
36 Возвращает Outputs
```

<a id="sym-686475"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FVertexAnalyzerEnvelopeFollower

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.h, строка 40 · prototype

```
UE_API Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::FVertexAnalyzerEnvelopeFollower(const FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0683.md#sym-682442)

<a id="sym-686476"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::~FVertexAnalyzerEnvelopeFollower

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.h, строка 41 · prototype

```
Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::~FVertexAnalyzerEnvelopeFollower()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686477"></a>

## Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerEnvelopeFollower.h, строка 43 · prototype

```
UE_API void Metasound::Frontend::FVertexAnalyzerEnvelopeFollower::Execute()
```

[Разбор связанной реализации](symbols-0683.md#sym-682443)

<a id="sym-686478"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 30 · function

```
const FName & Metasound::Frontend::TVertexAnalyzerForwardValue::GetDataType()
```

Границы Ctags · строки 30–33

```
32 Возвращает GetMetasoundDataTypeName<DataType>()
```

<a id="sym-686479"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 37 · function

```
const FAnalyzerOutput & Metasound::Frontend::TVertexAnalyzerForwardValue::FOutputs::GetValue()
```

Границы Ctags · строки 37–46

```
39 Объявляет — auto MakeValue = []() { return FAnalyzerOutput { "Value", GetMetasoundDataTypeName<DataType>() }; };
44 Объявляет — static FAnalyzerOutput Value = MakeValue();
45 Возвращает Value
```

<a id="sym-686480"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::FOutputs::GetValue::__anon5ff041a40102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 40 · function

```
Metasound::Frontend::TVertexAnalyzerForwardValue::FOutputs::GetValue::__anon5ff041a40102()
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — []
41 Возвращает FAnalyzerOutput { "Value", GetMetasoundDataTypeName<DataType>() }
```

<a id="sym-686481"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 52 · function

```
const TArray<FAnalyzerOutput> & Metasound::Frontend::TVertexAnalyzerForwardValue::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 52–56

```
54 Объявляет — static const TArray<FAnalyzerOutput> Outputs { ChildClass::FOutputs::GetValue() };
55 Возвращает Outputs
```

<a id="sym-686482"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::TVertexAnalyzerForwardValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 59 · function

```
Metasound::Frontend::TVertexAnalyzerForwardValue::TVertexAnalyzerForwardValue(const FCreateAnalyzerParams & InParams)
```

AST · строки 59–64

```
60 Инициализирует — : FVertexAnalyzerBase(InParams.AnalyzerAddress, InParams.VertexDataReference)
62 Объявляет — TDataReadReference<DataType> DataRef = InParams.VertexDataReference.GetDataReadReference<DataType>();
63 Вызывает FVertexAnalyzerBase::BindOutputData<DataType>(ChildClass::FOutputs::GetValue().Name, InParams.OperatorSettings, MoveTemp(DataRef))
```

<a id="sym-686483"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::~TVertexAnalyzerForwardValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 66 · prototype

```
Metasound::Frontend::TVertexAnalyzerForwardValue::~TVertexAnalyzerForwardValue()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686484"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 68 · function

```
void Metasound::Frontend::TVertexAnalyzerForwardValue::Execute()
```

AST · строки 68–81

```
70 Объявляет — const DataType& Value = GetVertexData<DataType>();
72 Если (!HasExecuted)
74   Записывает в HasExecuted значение true
75   Вызывает UpdateValue(Value)
77 Иначе
77   Если (LastValue != Value)
79     Вызывает UpdateValue(Value)
```

<a id="sym-686485"></a>

## Metasound::Frontend::TVertexAnalyzerForwardValue::UpdateValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerForwardValue.h, строка 84 · function

```
void Metasound::Frontend::TVertexAnalyzerForwardValue::UpdateValue(const DataType & Value)
```

AST · строки 84–88

```
86 Записывает в LastValue значение Value
87 Вызывает MarkOutputDirty()
```

<a id="sym-686486"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.h, строка 19 · prototype

```
const FName & Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0683.md#sym-682445)

<a id="sym-686487"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.h, строка 20 · prototype

```
const FName & Metasound::Frontend::FVertexAnalyzerTriggerDensity::GetDataType()
```

[Разбор связанной реализации](symbols-0683.md#sym-682446)

<a id="sym-686488"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.h, строка 24 · prototype

```
const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerTriggerDensity::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0683.md#sym-682444)

<a id="sym-686489"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.h, строка 30 · function

```
const TArray<FAnalyzerOutput> & Metasound::Frontend::FVertexAnalyzerTriggerDensity::FFactory::GetAnalyzerOutputs() const
```

Границы Ctags · строки 30–34

```
32 Объявляет — static const TArray<FAnalyzerOutput> Outputs { FOutputs::GetValue() };
33 Возвращает Outputs
```

<a id="sym-686490"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::FVertexAnalyzerTriggerDensity

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.h, строка 37 · prototype

```
Metasound::Frontend::FVertexAnalyzerTriggerDensity::FVertexAnalyzerTriggerDensity(const FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0683.md#sym-682447)

<a id="sym-686491"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::~FVertexAnalyzerTriggerDensity

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.h, строка 38 · prototype

```
Metasound::Frontend::FVertexAnalyzerTriggerDensity::~FVertexAnalyzerTriggerDensity()
```

[Разбор связанной реализации](symbols-0683.md#sym-682448)

<a id="sym-686492"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerDensity::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerDensity.h, строка 40 · prototype

```
void Metasound::Frontend::FVertexAnalyzerTriggerDensity::Execute()
```

[Разбор связанной реализации](symbols-0683.md#sym-682449)

<a id="sym-686493"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetAnalyzerName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.h, строка 17 · prototype

```
UE_API const FName & Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetAnalyzerName()
```

[Разбор связанной реализации](symbols-0683.md#sym-682450)

<a id="sym-686494"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.h, строка 18 · prototype

```
UE_API const FName & Metasound::Frontend::FVertexAnalyzerTriggerToTime::GetDataType()
```

[Разбор связанной реализации](symbols-0683.md#sym-682451)

<a id="sym-686495"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::FOutputs::GetValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.h, строка 22 · prototype

```
UE_API const FAnalyzerOutput & Metasound::Frontend::FVertexAnalyzerTriggerToTime::FOutputs::GetValue()
```

[Разбор связанной реализации](symbols-0683.md#sym-682452)

<a id="sym-686496"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::FFactory::GetAnalyzerOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.h, строка 28 · prototype

```
UE_API const TArray<FAnalyzerOutput> & Metasound::Frontend::FVertexAnalyzerTriggerToTime::FFactory::GetAnalyzerOutputs() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682453)

<a id="sym-686497"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::FVertexAnalyzerTriggerToTime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.h, строка 31 · prototype

```
UE_API Metasound::Frontend::FVertexAnalyzerTriggerToTime::FVertexAnalyzerTriggerToTime(const FCreateAnalyzerParams & InParams)
```

[Разбор связанной реализации](symbols-0683.md#sym-682454)

<a id="sym-686498"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::~FVertexAnalyzerTriggerToTime

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.h, строка 32 · prototype

```
Metasound::Frontend::FVertexAnalyzerTriggerToTime::~FVertexAnalyzerTriggerToTime()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686499"></a>

## Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Analysis/MetasoundFrontendVertexAnalyzerTriggerToTime.h, строка 34 · prototype

```
UE_API void Metasound::Frontend::FVertexAnalyzerTriggerToTime::Execute()
```

[Разбор связанной реализации](symbols-0683.md#sym-682455)

<a id="sym-686500"></a>

## Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 24 · prototype

```
Metasound::Frontend::DECLARE_MULTICAST_DELEGATE_OneParam(FOnConfigPropertyChangedDelegate,const FPropertyChangedEvent &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConfigPropertyChangedDelegate,const FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-686501"></a>

## FMetaSoundFrontendDocumentTemplate::~FMetaSoundFrontendDocumentTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 38 · prototype

```
FMetaSoundFrontendDocumentTemplate::~FMetaSoundFrontendDocumentTemplate()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686502"></a>

## FMetaSoundFrontendDocumentTemplate::ConfigureDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 42 · prototype

```
UE_INTERNAL UE_API bool FMetaSoundFrontendDocumentTemplate::ConfigureDocument(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Комментарий исходника

```
Executes procedural configuration of document template. Returns true if template applied
to document, false if not (resulting in a follow-up call to reset the document).
```

<a id="sym-686503"></a>

## FMetaSoundFrontendDocumentTemplate::FEditorOptions::GetDefaultOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 88 · prototype

```
UE_API const FEditorOptions & FMetaSoundFrontendDocumentTemplate::FEditorOptions::GetDefaultOptions()
```

Комментарий исходника

```
Default options if none are specified
```

<a id="sym-686504"></a>

## FMetaSoundFrontendDocumentTemplate::GetEditorOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 92 · prototype

```
FMetaSoundFrontendDocumentTemplate::GetEditorOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-686505"></a>

## FMetaSoundFrontendDocumentTemplate::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 94 · prototype

```
UE_API EDataValidationResult FMetaSoundFrontendDocumentTemplate::IsDataValid(const FMetaSoundFrontendDocumentBuilder & Builder,FDataValidationContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682462)

<a id="sym-686506"></a>

## FMetaSoundFrontendDocumentTemplate::OnAssetInitialized

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 97 · prototype

```
FMetaSoundFrontendDocumentTemplate::OnAssetInitialized(TArray<UObject * > SelectedObjects,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-686507"></a>

## FMetaSoundFrontendDocumentTemplate::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 100 · prototype

```
FMetaSoundFrontendDocumentTemplate::OnPropertyChanged(const FPropertyChangedEvent & InEvent,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-686508"></a>

## FMetaSoundFrontendDocumentTemplate::GetPropertyChangedDelegate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentTemplate.h, строка 102 · prototype

```
UE_API Metasound::Frontend::FOnConfigPropertyChangedDelegate & FMetaSoundFrontendDocumentTemplate::GetPropertyChangedDelegate() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682459)

<a id="sym-686509"></a>

## FMetaSoundFrontendDocumentTemplateVertexMetadata::FMetaSoundFrontendDocumentTemplateVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 22 · prototype

```
FMetaSoundFrontendDocumentTemplateVertexMetadata::FMetaSoundFrontendDocumentTemplateVertexMetadata()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686510"></a>

## FMetaSoundFrontendDocumentTemplateVertexMetadata::~FMetaSoundFrontendDocumentTemplateVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 24 · prototype

```
FMetaSoundFrontendDocumentTemplateVertexMetadata::~FMetaSoundFrontendDocumentTemplateVertexMetadata()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686511"></a>

## FMetaSoundFrontendDocumentTemplateVertexMetadata::IsDefaultEditable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 29 · function

```
UE_EXPERIMENTAL (5.8,"MetaSound Templates are in active development and subject to change")bool FMetaSoundFrontendDocumentTemplateVertexMetadata::IsDefaultEditable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-686512"></a>

## FMetaSoundFrontendDocumentTemplateVertexMetadata::OnDefaultReset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 33 · function

```
UE_EXPERIMENTAL (5.8,"MetaSound Templates are in active development and subject to change")void FMetaSoundFrontendDocumentTemplateVertexMetadata::OnDefaultReset(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-686513"></a>

## FMetaSoundFrontendDocumentTemplateVertexMetadata::OnDefaultUpdated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 36 · function

```
UE_EXPERIMENTAL (5.8,"MetaSound Templates are in active development and subject to change")void FMetaSoundFrontendDocumentTemplateVertexMetadata::OnDefaultUpdated(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-686514"></a>

## FMetaSoundFrontendDocumentTemplateVertexMetadata::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 40 · function

```
UE_EXPERIMENTAL (5.8,"MetaSound Templates are in active development and subject to change")void FMetaSoundFrontendDocumentTemplateVertexMetadata::OnPropertyChanged(const FPropertyChangedEvent & InEvent,FMetaSoundFrontendDocumentBuilder & OutBuilder,const FMetasoundFrontendClassVertex & InVertex)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-686515"></a>

## FMetaSoundFrontendDocumentVertexTemplate::~FMetaSoundFrontendDocumentVertexTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 50 · prototype

```
FMetaSoundFrontendDocumentVertexTemplate::~FMetaSoundFrontendDocumentVertexTemplate()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686516"></a>

## FMetaSoundFrontendDocumentVertexTemplate::AddVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 54 · prototype

```
UE_INTERNAL FMetaSoundFrontendDocumentTemplateVertexMetadata * FMetaSoundFrontendDocumentVertexTemplate::AddVertexMetadata(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

Комментарий исходника

```
Creates and stores new VertexMetadata. Overwrites if metadata already exists with
default constructed VertexMetadata if template supports Metadata.
```

<a id="sym-686517"></a>

## FMetaSoundFrontendDocumentVertexTemplate::AddVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 60 · function

```
UE_INTERNAL TTemplateVertexMetadata * FMetaSoundFrontendDocumentVertexTemplate::AddVertexMetadata(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

Границы Ctags с фрагментами · строки 60–77

```
62 Если (TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata>* Entry = VertexMetadata.Find(InVertex.NodeID))
64   Возвращает &Entry->GetMutable<TTemplateVertexMetadata>()
67 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata> NewMetadata = ConstructVertexMetadata(Builder, InVertex);
69 Объявляет — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS if (NewMetadata.IsValid())
73 Возвращает &VertexMetadata.Add(InVertex.NodeID, MoveTemp(NewMetadata)).GetMutable<TTemplateVertexMetadata>()
76 Возвращает nullptr
```

<a id="sym-686518"></a>

## FMetaSoundFrontendDocumentVertexTemplate::ContainsVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 80 · prototype

```
UE_API bool FMetaSoundFrontendDocumentVertexTemplate::ContainsVertexMetadata(const FGuid & NodeID) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682480)

Комментарий исходника

```
Returns whether or not there is existing Metadata with the given NodeID.
```

<a id="sym-686519"></a>

## FMetaSoundFrontendDocumentVertexTemplate::FindVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 84 · function

```
UE_INTERNAL TTemplateVertexMetadata * FMetaSoundFrontendDocumentVertexTemplate::FindVertexMetadata(const FGuid & NodeID)
```

Границы Ctags · строки 84–92

```
86 Если (TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata>* Entry = VertexMetadata.Find(NodeID))
88   Возвращает Entry->GetMutablePtr<TTemplateVertexMetadata>()
91 Возвращает nullptr
```

<a id="sym-686520"></a>

## FMetaSoundFrontendDocumentVertexTemplate::FindConstVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 96 · function

```
const TTemplateVertexMetadata * FMetaSoundFrontendDocumentVertexTemplate::FindConstVertexMetadata(const FGuid & NodeID) const
```

AST · строки 96–104

```
98 Если (const TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata>* Entry = VertexMetadata.Find(NodeID))
100   Возвращает Entry->GetPtr<TTemplateVertexMetadata>()
103 Возвращает nullptr
```

<a id="sym-686521"></a>

## FMetaSoundFrontendDocumentVertexTemplate::GetVertexMetadataStruct

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 106 · function

```
const UScriptStruct * FMetaSoundFrontendDocumentVertexTemplate::GetVertexMetadataStruct(const FGuid & NodeID) const
```

AST · строки 106–114

```
108 Если (const TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata>* Entry = VertexMetadata.Find(NodeID))
110   Возвращает Entry->GetScriptStruct()
113 Возвращает nullptr
```

<a id="sym-686522"></a>

## FMetaSoundFrontendDocumentVertexTemplate::RemoveVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 118 · prototype

```
FMetaSoundFrontendDocumentVertexTemplate::RemoveVertexMetadata(const FGuid & NodeID)
```

Реализация для этой записи пока не установлена.

<a id="sym-686523"></a>

## FMetaSoundFrontendDocumentVertexTemplate::ConstructVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendDocumentVertexTemplate.h, строка 122 · prototype

```
FMetaSoundFrontendDocumentVertexTemplate::ConstructVertexMetadata(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-686524"></a>

## FMetaSoundFrontendPresetTemplate::~FMetaSoundFrontendPresetTemplate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 23 · prototype

```
FMetaSoundFrontendPresetTemplate::~FMetaSoundFrontendPresetTemplate()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686525"></a>

## FMetaSoundFrontendPresetTemplate::ConfigureDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 26 · prototype

```
UE_INTERNAL UE_API bool FMetaSoundFrontendPresetTemplate::ConfigureDocument(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-686526"></a>

## FMetaSoundFrontendPresetTemplate::GetEditorOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 31 · prototype

```
FMetaSoundFrontendPresetTemplate::GetEditorOptions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-686527"></a>

## FMetaSoundFrontendPresetTemplate::IsDataValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 34 · prototype

```
FMetaSoundFrontendPresetTemplate::IsDataValid(const FMetaSoundFrontendDocumentBuilder & Builder,FDataValidationContext & InOutContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-686528"></a>

## FMetaSoundFrontendPresetTemplate::OnAssetInitialized

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 37 · prototype

```
FMetaSoundFrontendPresetTemplate::OnAssetInitialized(TArray<UObject * > SelectedObjects,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-686529"></a>

## FMetaSoundFrontendPresetTemplate::OnPropertyChanged

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 40 · prototype

```
FMetaSoundFrontendPresetTemplate::OnPropertyChanged(const FPropertyChangedEvent & InEvent,FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Реализация для этой записи пока не установлена.

<a id="sym-686530"></a>

## FMetaSoundFrontendPresetTemplate::ConstructVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 44 · prototype

```
UE_INTERNAL UE_API TInstancedStruct<FMetaSoundFrontendDocumentTemplateVertexMetadata> FMetaSoundFrontendPresetTemplate::ConstructVertexMetadata(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-686531"></a>

## FMetaSoundFrontendPresetVertexMetadata::~FMetaSoundFrontendPresetVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 56 · prototype

```
FMetaSoundFrontendPresetVertexMetadata::~FMetaSoundFrontendPresetVertexMetadata()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686532"></a>

## FMetaSoundFrontendPresetVertexMetadata::IsDefaultEditable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 59 · prototype

```
bool FMetaSoundFrontendPresetVertexMetadata::IsDefaultEditable() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682475)

<a id="sym-686533"></a>

## FMetaSoundFrontendPresetVertexMetadata::OnDefaultReset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 62 · prototype

```
void FMetaSoundFrontendPresetVertexMetadata::OnDefaultReset(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

[Разбор связанной реализации](symbols-0683.md#sym-682476)

<a id="sym-686534"></a>

## FMetaSoundFrontendPresetVertexMetadata::OnDefaultUpdated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/DocumentTemplates/MetasoundFrontendPresetTemplate.h, строка 63 · prototype

```
void FMetaSoundFrontendPresetVertexMetadata::OnDefaultUpdated(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendClassVertex & InVertex)
```

[Разбор связанной реализации](symbols-0683.md#sym-682477)

<a id="sym-686535"></a>

## Metasound::Frontend::IsSubsetOfInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 11 · prototype

```
bool Metasound::Frontend::IsSubsetOfInterface(const FMetasoundFrontendInterface & InSubsetInterface,const FMetasoundFrontendInterface & InSupersetInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682490)

<a id="sym-686536"></a>

## Metasound::Frontend::IsSubsetOfClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 13 · prototype

```
bool Metasound::Frontend::IsSubsetOfClassInterface(const FMetasoundFrontendInterface & InSubsetInterface,const FMetasoundFrontendClassInterface & InSupersetClassInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682492)

<a id="sym-686537"></a>

## Metasound::Frontend::IsSubsetOfClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 16 · prototype

```
bool Metasound::Frontend::IsSubsetOfClass(const FMetasoundFrontendInterface & InSubsetInterface,const FMetasoundFrontendClass & InSupersetClass)
```

[Разбор связанной реализации](symbols-0683.md#sym-682491)

<a id="sym-686538"></a>

## Metasound::Frontend::IsEquivalentInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 19 · prototype

```
bool Metasound::Frontend::IsEquivalentInterface(const FMetasoundFrontendInterface & InInputInterface,const FMetasoundFrontendInterface & InTargetInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682493)

<a id="sym-686539"></a>

## Metasound::Frontend::IsEqualInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 21 · prototype

```
bool Metasound::Frontend::IsEqualInterface(const FMetasoundFrontendInterface & InInputInterface,const FMetasoundFrontendInterface & InTargetInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682494)

<a id="sym-686540"></a>

## Metasound::Frontend::InputOutputDifferenceCount

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 24 · prototype

```
int32 Metasound::Frontend::InputOutputDifferenceCount(const FMetasoundFrontendClass & InClass,const FMetasoundFrontendInterface & InInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682496)

<a id="sym-686541"></a>

## Metasound::Frontend::InputOutputDifferenceCount

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 26 · prototype

```
int32 Metasound::Frontend::InputOutputDifferenceCount(const FMetasoundFrontendClassInterface & InClass,const FMetasoundFrontendInterface & InInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682497)

<a id="sym-686542"></a>

## Metasound::Frontend::InputOutputDifferenceCount

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 28 · prototype

```
int32 Metasound::Frontend::InputOutputDifferenceCount(const FMetasoundFrontendInterface & InInterfaceA,const FMetasoundFrontendInterface & InInterfaceB)
```

[Разбор связанной реализации](symbols-0683.md#sym-682498)

<a id="sym-686543"></a>

## Metasound::Frontend::DeclaredInterfaceVersionsMatch

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 31 · prototype

```
bool Metasound::Frontend::DeclaredInterfaceVersionsMatch(const FMetasoundFrontendDocument & InDocumentA,const FMetasoundFrontendDocument & InDocumentB)
```

[Разбор связанной реализации](symbols-0683.md#sym-682495)

<a id="sym-686544"></a>

## Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 34 · prototype

```
const FMetasoundFrontendInterface * Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment(const FMetasoundFrontendGraphClass & InRootGraph,const TArray<FMetasoundFrontendClass> & InDependencies,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendInterface> & InCandidateInterfaces)
```

[Разбор связанной реализации](symbols-0683.md#sym-682502)

<a id="sym-686545"></a>

## Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterface.h, строка 36 · prototype

```
const FMetasoundFrontendInterface * Metasound::Frontend::FindMostSimilarInterfaceSupportingEnvironment(const FMetasoundFrontendDocument & InDocument,const TArray<FMetasoundFrontendInterface> & InCandidateInterfaces)
```

[Разбор связанной реализации](symbols-0683.md#sym-682505)

<a id="sym-686546"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::FInterfaceBindingRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 20 · prototype

```
UE_API Metasound::Frontend::FInterfaceBindingRegistryEntry::FInterfaceBindingRegistryEntry(const FMetasoundFrontendInterfaceBinding & InBinding)
```

[Разбор связанной реализации](symbols-0683.md#sym-682506)

<a id="sym-686547"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::~FInterfaceBindingRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 21 · prototype

```
Metasound::Frontend::FInterfaceBindingRegistryEntry::~FInterfaceBindingRegistryEntry()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686548"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::GetOutputInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 24 · prototype

```
UE_API const FMetasoundFrontendVersion & Metasound::Frontend::FInterfaceBindingRegistryEntry::GetOutputInterfaceVersion() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682507)

Комментарий исходника

```
Returns the output interface version corresponding with the given binding entry.
```

<a id="sym-686549"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::GetVertexBindings

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 27 · prototype

```
UE_API const TArray<FMetasoundFrontendInterfaceVertexBinding> & Metasound::Frontend::FInterfaceBindingRegistryEntry::GetVertexBindings() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682508)

Комментарий исходника

```
Returns array of FName pairs that describe how the output and input interfaces are to bind
```

<a id="sym-686550"></a>

## Metasound::Frontend::FInterfaceBindingRegistryEntry::GetBindingPriority

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 31 · prototype

```
UE_API int32 Metasound::Frontend::FInterfaceBindingRegistryEntry::GetBindingPriority() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682509)

Комментарий исходника

```
If two binding registry entries match output & input interfaces versions, integer corresponds
to which binding takes priority for a given bind operation. Lower numbers are higher priority.
```

<a id="sym-686551"></a>

## Metasound::Frontend::IInterfaceBindingRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 43 · prototype

```
UE_API IInterfaceBindingRegistry & Metasound::Frontend::IInterfaceBindingRegistry::Get()
```

[Разбор связанной реализации](symbols-0683.md#sym-682515)

Комментарий исходника

```
Returns binding registry singleton.
```

<a id="sym-686552"></a>

## Metasound::Frontend::IInterfaceBindingRegistry::FindInterfaceBindingEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 46 · prototype

```
bool Metasound::Frontend::IInterfaceBindingRegistry::FindInterfaceBindingEntries(const FMetasoundFrontendVersion & InInputInterfaceVersion,TArray<const FInterfaceBindingRegistryEntry * > & OutEntries) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686553"></a>

## Metasound::Frontend::IInterfaceBindingRegistry::RegisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 49 · prototype

```
void Metasound::Frontend::IInterfaceBindingRegistry::RegisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,TUniquePtr<FInterfaceBindingRegistryEntry> && InEntry)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686554"></a>

## Metasound::Frontend::IInterfaceBindingRegistry::UnregisterInterfaceBinding

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 52 · prototype

```
bool Metasound::Frontend::IInterfaceBindingRegistry::UnregisterInterfaceBinding(const FMetasoundFrontendVersion & InInputInterfaceVersion,const FMetasoundFrontendVersion & InOutputInterfaceVersion)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686555"></a>

## Metasound::Frontend::IInterfaceBindingRegistry::UnregisterAllInterfaceBindings

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceBindingRegistry.h, строка 55 · prototype

```
bool Metasound::Frontend::IInterfaceBindingRegistry::UnregisterAllInterfaceBindings(const FMetasoundFrontendVersion & InInputInterfaceVersion)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686556"></a>

## Metasound::Frontend::IsValidInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 23 · prototype

```
UE_API bool Metasound::Frontend::IsValidInterfaceRegistryKey(const FInterfaceRegistryKey & InKey)
```

[Разбор связанной реализации](symbols-0683.md#sym-682534)

<a id="sym-686557"></a>

## Metasound::Frontend::GetInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 26 · prototype

```
UE_API FInterfaceRegistryKey Metasound::Frontend::GetInterfaceRegistryKey(const FMetasoundFrontendVersion & InInterfaceVersion)
```

[Разбор связанной реализации](symbols-0683.md#sym-682535)

<a id="sym-686558"></a>

## Metasound::Frontend::GetInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 29 · prototype

```
UE_API FInterfaceRegistryKey Metasound::Frontend::GetInterfaceRegistryKey(const FMetasoundFrontendInterface & InInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682536)

<a id="sym-686559"></a>

## Metasound::Frontend::IInterfaceRegistryEntry::~IInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 34 · prototype

```
Metasound::Frontend::IInterfaceRegistryEntry::~IInterfaceRegistryEntry()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686560"></a>

## Metasound::Frontend::IInterfaceRegistryEntry::GetInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 37 · prototype

```
const FMetasoundFrontendInterface & Metasound::Frontend::IInterfaceRegistryEntry::GetInterface() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686561"></a>

## Metasound::Frontend::IInterfaceRegistryEntry::IsDeprecated

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 40 · function

```
bool Metasound::Frontend::IInterfaceRegistryEntry::IsDeprecated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-686562"></a>

## Metasound::Frontend::IInterfaceRegistryEntry::GetRouterName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 43 · prototype

```
FName Metasound::Frontend::IInterfaceRegistryEntry::GetRouterName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686563"></a>

## Metasound::Frontend::IInterfaceRegistryEntry::UpdateRootGraphInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 46 · function

```
bool Metasound::Frontend::IInterfaceRegistryEntry::UpdateRootGraphInterface(FDocumentHandle InDocument) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-686564"></a>

## Metasound::Frontend::IInterfaceRegistryEntry::UpdateRootGraphInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 49 · function

```
bool Metasound::Frontend::IInterfaceRegistryEntry::UpdateRootGraphInterface(FMetaSoundFrontendDocumentBuilder & InDocumentBuilder) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–49

```
49 Возвращает false
```

<a id="sym-686565"></a>

## Metasound::Frontend::IInterfaceRegistryEntry::GetUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 53 · prototype

```
TSharedRef<IBuilderVersionTransform> Metasound::Frontend::IInterfaceRegistryEntry::GetUpdateTransform() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686566"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 70 · prototype

```
UE_API Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction(ETransactionType InType,const FInterfaceRegistryKey & InKey,const FMetasoundFrontendVersion & InInterfaceVersion,FTimeType InTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-686567"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 72 · prototype

```
UE_API Metasound::Frontend::FInterfaceRegistryTransaction::FInterfaceRegistryTransaction(ETransactionType InType,const FMetasoundFrontendVersion & InInterfaceVersion,FTimeType InTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-686568"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetTransactionType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 74 · prototype

```
UE_API ETransactionType Metasound::Frontend::FInterfaceRegistryTransaction::GetTransactionType() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682539)

<a id="sym-686569"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 75 · prototype

```
UE_API const FMetasoundFrontendVersion & Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceVersion() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682540)

<a id="sym-686570"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 78 · prototype

```
UE_API const FInterfaceRegistryKey & Metasound::Frontend::FInterfaceRegistryTransaction::GetInterfaceRegistryKey() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682541)

<a id="sym-686571"></a>

## Metasound::Frontend::FInterfaceRegistryTransaction::GetTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 80 · prototype

```
UE_API FTimeType Metasound::Frontend::FInterfaceRegistryTransaction::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682542)

<a id="sym-686572"></a>

## Metasound::Frontend::IInterfaceRegistry::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 91 · prototype

```
UE_API IInterfaceRegistry & Metasound::Frontend::IInterfaceRegistry::Get()
```

[Разбор связанной реализации](symbols-0683.md#sym-682545)

<a id="sym-686573"></a>

## Metasound::Frontend::IInterfaceRegistry::~IInterfaceRegistry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 93 · prototype

```
Metasound::Frontend::IInterfaceRegistry::~IInterfaceRegistry()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686574"></a>

## Metasound::Frontend::IInterfaceRegistry::RegisterInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 96 · prototype

```
bool Metasound::Frontend::IInterfaceRegistry::RegisterInterface(TUniquePtr<IInterfaceRegistryEntry> && InEntry)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686575"></a>

## Metasound::Frontend::IInterfaceRegistry::ContainsInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 98 · prototype

```
bool Metasound::Frontend::IInterfaceRegistry::ContainsInput(const FMetasoundFrontendVersion & InVersion,const FMetasoundFrontendVertex & InInput) const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686576"></a>

## Metasound::Frontend::IInterfaceRegistry::ContainsInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 100 · prototype

```
bool Metasound::Frontend::IInterfaceRegistry::ContainsInterface(const FMetasoundFrontendVersion & InVersion) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686577"></a>

## Metasound::Frontend::IInterfaceRegistry::ContainsOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 102 · prototype

```
bool Metasound::Frontend::IInterfaceRegistry::ContainsOutput(const FMetasoundFrontendVersion & InVersion,const FMetasoundFrontendVertex & InOutput) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686578"></a>

## Metasound::Frontend::IInterfaceRegistry::FindInterfaceRegistryEntry

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 105 · function

```
const IInterfaceRegistryEntry * Metasound::Frontend::IInterfaceRegistry::FindInterfaceRegistryEntry(const FInterfaceRegistryKey & InKey) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 105–105

```
105 Возвращает nullptr
```

<a id="sym-686579"></a>

## Metasound::Frontend::IInterfaceRegistry::FindInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 108 · function

```
bool Metasound::Frontend::IInterfaceRegistry::FindInterface(const FInterfaceRegistryKey & InKey,FMetasoundFrontendInterface & OutInterface) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-686580"></a>

## Metasound::Frontend::IInterfaceRegistry::FindInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 111 · prototype

```
bool Metasound::Frontend::IInterfaceRegistry::FindInterface(const FMetasoundFrontendVersion & InVersion,FMetasoundFrontendInterface & OutInterface) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686581"></a>

## Metasound::Frontend::IInterfaceRegistry::FindInterfaceRouter

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 114 · prototype

```
bool Metasound::Frontend::IInterfaceRegistry::FindInterfaceRouter(const FMetasoundFrontendVersion & InVersion,FName & OutRouter) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686582"></a>

## Metasound::Frontend::IInterfaceRegistry::FindInterfaceUpdateTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendInterfaceRegistry.h, строка 117 · prototype

```
TSharedPtr<IBuilderVersionTransform> Metasound::Frontend::IInterfaceRegistry::FindInterfaceUpdateTransform(const FMetasoundFrontendVersion & InVersion) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686583"></a>

## Metasound::Frontend::SourceOneShotInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 26 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceOneShotInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0683.md#sym-682559)

<a id="sym-686584"></a>

## Metasound::Frontend::SourceOneShotInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 28 · prototype

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceOneShotInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0683.md#sym-682560)

<a id="sym-686585"></a>

## Metasound::Frontend::SourceStartTimeInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 38 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceStartTimeInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0683.md#sym-682562)

<a id="sym-686586"></a>

## Metasound::Frontend::SourceStartTimeInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 40 · prototype

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceStartTimeInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0683.md#sym-682563)

<a id="sym-686587"></a>

## Metasound::Frontend::SourceInterfaceV1_0::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 64 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceInterfaceV1_0::GetVersion()
```

[Разбор связанной реализации](symbols-0683.md#sym-682565)

<a id="sym-686588"></a>

## Metasound::Frontend::SourceInterfaceV1_0::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 66 · prototype

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceInterfaceV1_0::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0683.md#sym-682566)

<a id="sym-686589"></a>

## Metasound::Frontend::SourceInterface::GetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 88 · prototype

```
const FMetasoundFrontendVersion & Metasound::Frontend::SourceInterface::GetVersion()
```

[Разбор связанной реализации](symbols-0683.md#sym-682568)

<a id="sym-686590"></a>

## Metasound::Frontend::SourceInterface::CreateInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 90 · prototype

```
Audio::FParameterInterfacePtr Metasound::Frontend::SourceInterface::CreateInterface(const UClass & InClass)
```

[Разбор связанной реализации](symbols-0683.md#sym-682569)

<a id="sym-686591"></a>

## Metasound::Frontend::SourceInterface::FUpdateInterface::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/Interfaces/MetasoundFrontendSourceInterface.h, строка 95 · prototype

```
UE_API bool Metasound::Frontend::SourceInterface::FUpdateInterface::Transform(Frontend::FDocumentHandle InDocument) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682571)

<a id="sym-686592"></a>

## Metasound::Frontend::TAccessPtr::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 64 · function

```
Type * Metasound::Frontend::TAccessPtr::Get() const
```

AST · строки 64–72

```
66 Ветка препроцессора — #if METASOUND_FRONTEND_ACCESSPTR_DEBUG_INFO
67   Записывает в CachedObjectPtr значение GetObject()
68   Возвращает CachedObjectPtr
69   Ветка препроцессора — #else
70     Возвращает GetObject()
```

<a id="sym-686593"></a>

## Metasound::Frontend::TAccessPtr::GetMemberAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 82 · function

```
AccessPtrType Metasound::Frontend::TAccessPtr::GetMemberAccessPtr(FunctionType InGetMember) const
```

AST · строки 82–96

```
84 Операция — using MemberType = typename AccessPtrType::ObjectType;
86 Объявляет — TFunction<MemberType*()> GetMemberFromObject = [GetObject=this->GetObject, GetMember=MoveTemp(InGetMember)]() -> MemberType* { if (Type* Object = GetObject()) { return GetMember(*Object); } return static_cast<MemberType*>(nullptr); };
95 Возвращает AccessPtrType(GetMemberFromObject)
```

<a id="sym-686594"></a>

## Metasound::Frontend::TAccessPtr::GetMemberAccessPtr::__anon326c17c30102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 87 · function

```
MemberType * Metasound::Frontend::TAccessPtr::GetMemberAccessPtr::__anon326c17c30102()
```

Лямбда AST · строки 87–93

```
86 Захват лямбды — [GetObject=this->GetObject, GetMember=MoveTemp(InGetMember)]
88 Если (Type* Object = GetObject())
90   Возвращает GetMember(*Object)
92 Возвращает static_cast<MemberType*>(nullptr)
```

<a id="sym-686595"></a>

## Metasound::Frontend::TAccessPtr::__anon326c17c30202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 99 · function

```
Metasound::Frontend::TAccessPtr::__anon326c17c30202()
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — []
99 Возвращает static_cast<Type*>(nullptr)
```

<a id="sym-686596"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 98 · function

```
Metasound::Frontend::TAccessPtr::TAccessPtr()
```

AST · строки 98–104

```
99 Инициализирует — : GetObject([]() { return static_cast<Type*>(nullptr); })
101 Ветка препроцессора — #if METASOUND_FRONTEND_ACCESSPTR_DEBUG_INFO
102   Вызывает Get()
```

<a id="sym-686597"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 107 · function

```
Metasound::Frontend::TAccessPtr::TAccessPtr(TWeakPtr<FTokenType> AccessToken,Type & InRef)
```

AST · строки 107–123

```
109 Объявляет — Type* RefPtr = &InRef;
111 Записывает в GetObject значение [AccessToken=MoveTemp(AccessToken), RefPtr]() -> Type* { Type* Object = nullptr; if (AccessToken.IsValid()) { Object = RefPtr; } return Object; }
120 Ветка препроцессора — #if METASOUND_FRONTEND_ACCESSPTR_DEBUG_INFO
121   Вызывает Get()
```

<a id="sym-686598"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr::__anon326c17c30302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 112 · function

```
Type * Metasound::Frontend::TAccessPtr::TAccessPtr::__anon326c17c30302()
```

Лямбда AST · строки 112–119

```
111 Захват лямбды — [AccessToken=MoveTemp(AccessToken), RefPtr]
113 Объявляет — Type* Object = nullptr;
114 Если (AccessToken.IsValid())
116   Записывает в Object значение RefPtr
118 Возвращает Object
```

<a id="sym-686599"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 128 · function

```
Metasound::Frontend::TAccessPtr::TAccessPtr(const TAccessPtr<OtherType> & InOther,EConstCast InTag)
```

AST · строки 128–137

```
130 Записывает в GetObject значение [GetOtherObject=InOther.GetObject]() -> Type* { return const_cast<Type*>(GetOtherObject()); }
134 Ветка препроцессора — #if METASOUND_FRONTEND_ACCESSPTR_DEBUG_INFO
135   Вызывает Get()
```

<a id="sym-686600"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr::__anon326c17c30402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 131 · function

```
Type * Metasound::Frontend::TAccessPtr::TAccessPtr::__anon326c17c30402()
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [GetOtherObject=InOther.GetObject]
132 Возвращает const_cast<Type*>(GetOtherObject())
```

<a id="sym-686601"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 144 · function

```
Metasound::Frontend::TAccessPtr::TAccessPtr(const TAccessPtr<OtherType> & InOther,EDerivedCopy InTag=EDerivedCopy::Tag)
```

AST · строки 144–153

```
146 Записывает в GetObject значение [GetOtherObject=InOther.GetObject]() -> Type* { return static_cast<Type*>(GetOtherObject()); }
150 Ветка препроцессора — #if METASOUND_FRONTEND_ACCESSPTR_DEBUG_INFO
151   Вызывает Get()
```

<a id="sym-686602"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr::__anon326c17c30502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 147 · function

```
Type * Metasound::Frontend::TAccessPtr::TAccessPtr::__anon326c17c30502()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [GetOtherObject=InOther.GetObject]
148 Возвращает static_cast<Type*>(GetOtherObject())
```

<a id="sym-686603"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 155 · prototype

```
Metasound::Frontend::TAccessPtr::TAccessPtr(const TAccessPtr<Type> & InOther)
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686604"></a>

## Metasound::Frontend::TAccessPtr::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 156 · prototype

```
TAccessPtr<Type> & Metasound::Frontend::TAccessPtr::operator =(const TAccessPtr<Type> & InOther)
```

Явное объявление · строки 156–156

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-686605"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 158 · prototype

```
Metasound::Frontend::TAccessPtr::TAccessPtr(TAccessPtr<Type> && InOther)
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686606"></a>

## Metasound::Frontend::TAccessPtr::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 159 · prototype

```
TAccessPtr & Metasound::Frontend::TAccessPtr::operator =(TAccessPtr<Type> && InOther)
```

Явное объявление · строки 159–159

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-686607"></a>

## Metasound::Frontend::TAccessPtr::TAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 177 · function

```
Metasound::Frontend::TAccessPtr::TAccessPtr(TFunction<Type * ()> InGetObject)
```

AST · строки 177–183

```
178 Инициализирует — : GetObject(InGetObject)
180 Ветка препроцессора — #if METASOUND_FRONTEND_ACCESSPTR_DEBUG_INFO
181   Вызывает Get()
```

<a id="sym-686608"></a>

## Metasound::Frontend::FAccessPoint::FAccessPoint

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 199 · function

```
Metasound::Frontend::FAccessPoint::FAccessPoint()
```

AST · строки 199–202

```
201 Записывает в Token значение MakeShared<FTokenType>()
```

<a id="sym-686609"></a>

## Metasound::Frontend::FAccessPoint::FAccessPoint

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 204 · function

```
Metasound::Frontend::FAccessPoint::FAccessPoint(const FAccessPoint &)
```

AST · строки 204–208

```
207 Записывает в Token значение MakeShared<FTokenType>()
```

<a id="sym-686610"></a>

## Metasound::Frontend::FAccessPoint::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 211 · function

```
FAccessPoint & Metasound::Frontend::FAccessPoint::operator =(const FAccessPoint &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 211–214

```
213 Возвращает *this
```

<a id="sym-686611"></a>

## Metasound::Frontend::FAccessPoint::FAccessPoint

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 220 · prototype

```
Metasound::Frontend::FAccessPoint::FAccessPoint(FAccessPoint &&)
```

Явное объявление · строки 220–220

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-686612"></a>

## Metasound::Frontend::FAccessPoint::operator =

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 221 · prototype

```
FAccessPoint & Metasound::Frontend::FAccessPoint::operator =(FAccessPoint &&)
```

Явное объявление · строки 221–221

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-686613"></a>

## Metasound::Frontend::MakeAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 227 · function

```
AccessPtrType Metasound::Frontend::MakeAccessPtr(const FAccessPoint & InAccessPoint,Type & InRef)
```

Возвращает результат AccessPtrType с аргументами InAccessPoint.Token, InRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает AccessPtrType(InAccessPoint.Token, InRef)
```

<a id="sym-686614"></a>

## Metasound::Frontend::ConstCastAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAccessPtr.h, строка 233 · function

```
ToAccessPtrType Metasound::Frontend::ConstCastAccessPtr(const FromAccessPtrType & InAccessPtr)
```

Возвращает результат ToAccessPtrType с аргументами InAccessPtr, ToAccessPtrType::EConstCast::Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает ToAccessPtrType(InAccessPtr, ToAccessPtrType::EConstCast::Tag)
```

<a id="sym-686615"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 29 · prototype

```
FNodeClassName Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassName(const FName & InOperatorName,const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682574)

Комментарий исходника

```
Convenience function for make FNodeClassMetadata of array nodes.
```

<a id="sym-686616"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 30 · prototype

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayNodeClassMetadata(const FName & InDataTypeName,const FName & InOperatorName,const FText & InDisplayName,const FText & InDescription,const FVertexInterface & InDefaultInterface,int32 MajorVersion=1,int32 MinorVersion=0,bool bIsDeprecated=false)
```

[Разбор связанной реализации](symbols-0683.md#sym-682575)

<a id="sym-686617"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNumInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 32 · prototype

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayNumInterface(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682576)

<a id="sym-686618"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayGetInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 33 · prototype

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayGetInterface(const FName & InArrayDataTypeName,const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682577)

<a id="sym-686619"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySetInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 34 · prototype

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArraySetInterface(const FName & InArrayDataTypeName,const FName & InDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682578)

<a id="sym-686620"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 35 · prototype

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetInterface(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682580)

<a id="sym-686621"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 36 · prototype

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatInterface(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682579)

<a id="sym-686622"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 37 · prototype

```
FVertexInterface Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexInterface(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682581)

<a id="sym-686623"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 39 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682582)

<a id="sym-686624"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 40 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682583)

<a id="sym-686625"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 41 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682584)

<a id="sym-686626"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 42 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682585)

<a id="sym-686627"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 43 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682586)

<a id="sym-686628"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 44 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682587)

<a id="sym-686629"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 46 · prototype

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayNumNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682588)

<a id="sym-686630"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 47 · prototype

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayGetNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682589)

<a id="sym-686631"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 48 · prototype

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArraySetNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682590)

<a id="sym-686632"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 49 · prototype

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArraySubsetNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682591)

<a id="sym-686633"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 50 · prototype

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayConcatNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682592)

<a id="sym-686634"></a>

## Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 51 · prototype

```
FNodeClassMetadata Metasound::MetasoundArrayNodesPrivate::CreateArrayLastIndexNodeClassMetadata(const FName & InArrayDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682593)

<a id="sym-686635"></a>

## Metasound::TArrayNumOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 102 · function

```
const FNodeClassMetadata & Metasound::TArrayNumOperator::GetNodeInfo()
```

Границы Ctags · строки 102–109

```
104 Объявляет — using namespace MetasoundArrayNodesPrivate;
106 Объявляет — static const FNodeClassMetadata Metadata = MetasoundArrayNodesPrivate::CreateArrayNumNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
108 Возвращает Metadata
```

<a id="sym-686636"></a>

## Metasound::TArrayNumOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 111 · function

```
TUniquePtr<IOperator> Metasound::TArrayNumOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 111–122

```
113 Объявляет — using namespace ArrayNodeVertexNames;
114 Объявляет — using namespace MetasoundArrayNodesPrivate;
116 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
119 Объявляет — FArrayDataReadReference Array = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputArray), InParams.OperatorSettings);
121 Возвращает MakeUnique<TArrayNumOperator>(Array)
```

<a id="sym-686637"></a>

## Metasound::TArrayNumOperator::TArrayNumOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 124 · function

```
Metasound::TArrayNumOperator::TArrayNumOperator(FArrayDataReadReference InArray)
```

AST · строки 124–130

```
125 Инициализирует — : Array(InArray) , Num(TDataWriteReference<int32>::CreateNew())
129 Записывает в *Num значение Array->Num()
```

<a id="sym-686638"></a>

## Metasound::TArrayNumOperator::~TArrayNumOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 132 · prototype

```
Metasound::TArrayNumOperator::~TArrayNumOperator()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686639"></a>

## Metasound::TArrayNumOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 134 · function

```
void Metasound::TArrayNumOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 134–138

```
136 Объявляет — using namespace ArrayNodeVertexNames;
137 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputArray), Array)
```

<a id="sym-686640"></a>

## Metasound::TArrayNumOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 140 · function

```
void Metasound::TArrayNumOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 140–145

```
142 Объявляет — using namespace ArrayNodeVertexNames;
144 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputNum), Num)
```

<a id="sym-686641"></a>

## Metasound::TArrayNumOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 147 · function

```
void Metasound::TArrayNumOperator::Execute()
```

AST · строки 147–150

```
149 Записывает в *Num значение Array->Num()
```

<a id="sym-686642"></a>

## Metasound::TArrayNumOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 152 · function

```
void Metasound::TArrayNumOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Execute()
```

<a id="sym-686643"></a>

## Metasound::TArrayGetOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 178 · function

```
const FNodeClassMetadata & Metasound::TArrayGetOperator::GetNodeInfo()
```

Границы Ctags · строки 178–185

```
180 Объявляет — using namespace MetasoundArrayNodesPrivate;
182 Объявляет — static FNodeClassMetadata Metadata = CreateArrayGetNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeName<ElementType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
184 Возвращает Metadata
```

<a id="sym-686644"></a>

## Metasound::TArrayGetOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 197 · function

```
TUniquePtr<IOperator> Metasound::TArrayGetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST с фрагментами · строки 197–231

```
199 Объявляет — using namespace ArrayNodeVertexNames;
200 Объявляет — using namespace MetasoundArrayNodesPrivate;
202 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
205 Объявляет — TDataReadReference<FTrigger> Trigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerGet), InParams.OperatorSettings);
208 Объявляет — FArrayDataReadReference Array = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputArray), InParams.OperatorSettings);
211 Объявляет — TDataReadReference<int32> Index = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputIndex), InParams.OperatorSettings);
212 Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
213   Объявляет — FString GraphName;
214   Если (InParams.Environment.Contains<FString>(Frontend::SourceInterface::Environment::GraphName))
216     Записывает в GraphName значение InParams.Environment.GetValue<FString>(Frontend::SourceInterface::Environment::GraphName)
220 Вложенное определение — FInitParams OperatorInitParams
```

<a id="sym-686645"></a>

## Metasound::TArrayGetOperator::TArrayGetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 235 · function

```
Metasound::TArrayGetOperator::TArrayGetOperator(const FOperatorSettings & InSettings,FInitParams && InParams)
```

AST · строки 235–251

```
236 Инициализирует — : Trigger(InParams.Trigger) , Array(InParams.Array) , Index(InParams.Index) , Value(TDataWriteReferenceFactory<ElementType>::CreateExplicitArgs(InSettings)) #if WITH_METASOUND_DEBUG_ENVIRONMENT , GraphName(InParams.GraphName)
244 Объявляет — const int32 IndexValue = *Index;
245 Объявляет — const ArrayType& ArrayRef = *Array;
247 Если ((IndexValue >= 0) && (IndexValue < ArrayRef.Num()))
249   Записывает в *Value значение ArrayRef[IndexValue]
```

<a id="sym-686646"></a>

## Metasound::TArrayGetOperator::~TArrayGetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 253 · prototype

```
Metasound::TArrayGetOperator::~TArrayGetOperator()
```

Явное объявление · строки 253–253

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686647"></a>

## Metasound::TArrayGetOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 255 · function

```
void Metasound::TArrayGetOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 255–262

```
257 Объявляет — using namespace ArrayNodeVertexNames;
259 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerGet), Trigger)
260 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputArray), Array)
261 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputIndex), Index)
```

<a id="sym-686648"></a>

## Metasound::TArrayGetOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 264 · function

```
void Metasound::TArrayGetOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 264–269

```
266 Объявляет — using namespace ArrayNodeVertexNames;
268 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputValue), Value)
```

<a id="sym-686649"></a>

## Metasound::TArrayGetOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 271 · function

```
void Metasound::TArrayGetOperator::Execute()
```

AST с фрагментами · строки 271–290

```
274 Если (*Trigger)
276   Объявляет — const int32 IndexValue = *Index;
277   Объявляет — const ArrayType& ArrayRef = *Array;
279   Если ((IndexValue >= 0) && (IndexValue < ArrayRef.Num()))
281     Записывает в *Value значение ArrayRef[IndexValue]
283   Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
284     Операция — else { UE_LOGF(LogMetaSound, Warning, "Attempt to get value at invalid index [ArraySize:%d, Index:%d] in MetaSound Graph \"%ls\".", ArrayRef.Num(), IndexValue, *GraphName); }
```

<a id="sym-686650"></a>

## Metasound::TArrayGetOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 292 · function

```
void Metasound::TArrayGetOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 292–305

```
294 Объявляет — const int32 IndexValue = *Index;
295 Объявляет — const ArrayType& ArrayRef = *Array;
297 Если ((IndexValue >= 0) && (IndexValue < ArrayRef.Num()))
299   Записывает в *Value значение ArrayRef[IndexValue]
301 Иначе
303   Записывает в *Value значение TDataTypeFactory<ElementType>::CreateExplicitArgs(InParams.OperatorSettings)
```

<a id="sym-686651"></a>

## Metasound::TArraySetOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 332 · function

```
const FNodeClassMetadata & Metasound::TArraySetOperator::GetNodeInfo()
```

Границы Ctags · строки 332–339

```
334 Объявляет — using namespace MetasoundArrayNodesPrivate;
336 Объявляет — static FNodeClassMetadata Metadata = CreateArraySetNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeName<ElementType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
338 Возвращает Metadata
```

<a id="sym-686652"></a>

## Metasound::TArraySetOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 353 · function

```
TUniquePtr<IOperator> Metasound::TArraySetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST с фрагментами · строки 353–389

```
355 Объявляет — using namespace ArrayNodeVertexNames;
356 Объявляет — using namespace MetasoundArrayNodesPrivate;
358 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
360 Объявляет — TDataReadReference<FTrigger> Trigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerSet), InParams.OperatorSettings);
362 Объявляет — FArrayDataReadReference InitArray = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(InputInitialArrayName, InParams.OperatorSettings);
363 Объявляет — FArrayDataWriteReference Array = TDataWriteReferenceFactory<ArrayType>::CreateExplicitArgs(InParams.OperatorSettings, *InitArray);
365 Объявляет — TDataReadReference<int32> Index = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputIndex), InParams.OperatorSettings);
367 Объявляет — TDataReadReference<ElementType> Value = InputData.GetOrCreateDefaultDataReadReference<ElementType>(METASOUND_GET_PARAM_NAME(InputValue), InParams.OperatorSettings);
368 Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
369   Объявляет — FString GraphName;
370   Если (InParams.Environment.Contains<FString>(Frontend::SourceInterface::Environment::GraphName))
372     Записывает в GraphName значение InParams.Environment.GetValue<FString>(Frontend::SourceInterface::Environment::GraphName)
376 Вложенное определение — FInitParams OperatorInitParams
```

<a id="sym-686653"></a>

## Metasound::TArraySetOperator::TArraySetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 391 · function

```
Metasound::TArraySetOperator::TArraySetOperator(const FOperatorSettings & InSettings,FInitParams && InParams)
```

AST · строки 391–402

```
392 Инициализирует — : OperatorSettings(InSettings) , Trigger(InParams.Trigger) , InitArray(InParams.InitArray) , Array(InParams.Array) , Index(InParams.Index) , Value(InParams.Value) #if WITH_METASOUND_DEBUG_ENVIRONMENT , GraphName(InParams.GraphName)
401 Пустое тело функции.
```

<a id="sym-686654"></a>

## Metasound::TArraySetOperator::~TArraySetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 404 · prototype

```
Metasound::TArraySetOperator::~TArraySetOperator()
```

Явное объявление · строки 404–404

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686655"></a>

## Metasound::TArraySetOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 406 · function

```
void Metasound::TArraySetOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 406–414

```
408 Объявляет — using namespace ArrayNodeVertexNames;
410 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerSet), Trigger)
411 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputArray), InitArray)
412 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputIndex), Index)
413 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputValue), Value)
```

<a id="sym-686656"></a>

## Metasound::TArraySetOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 416 · function

```
void Metasound::TArraySetOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 416–421

```
418 Объявляет — using namespace ArrayNodeVertexNames;
420 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputArraySet), Array)
```

<a id="sym-686657"></a>

## Metasound::TArraySetOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 423 · function

```
void Metasound::TArraySetOperator::Execute()
```

AST с фрагментами · строки 423–441

```
425 Если (*Trigger)
427   Объявляет — const int32 IndexValue = *Index;
428   Объявляет — ArrayType& ArrayRef = *Array;
430   Если ((IndexValue >= 0) && (IndexValue < ArrayRef.Num()))
432     Записывает в ArrayRef[IndexValue] значение *Value
434   Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
435     Операция — else { UE_LOGF(LogMetaSound, Warning, "Attempt to set value at invalid index [ArraySize:%d, Index:%d] in MetaSound Graph \"%ls\".", ArrayRef.Num(), IndexValue, *GraphName); }
```

<a id="sym-686658"></a>

## Metasound::TArraySetOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 443 · function

```
void Metasound::TArraySetOperator::Reset(const IOperator::FResetParams & Inparams)
```

AST · строки 443–446

```
445 Записывает в *Array значение *InitArray
```

<a id="sym-686659"></a>

## Metasound::TArrayConcatOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 475 · function

```
const FNodeClassMetadata & Metasound::TArrayConcatOperator::GetNodeInfo()
```

Границы Ctags · строки 475–482

```
477 Объявляет — using namespace MetasoundArrayNodesPrivate;
479 Объявляет — static const FNodeClassMetadata Metadata = CreateArrayConcatNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
481 Возвращает Metadata
```

<a id="sym-686660"></a>

## Metasound::TArrayConcatOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 484 · function

```
TUniquePtr<IOperator> Metasound::TArrayConcatOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 484–497

```
486 Объявляет — using namespace ArrayNodeVertexNames;
487 Объявляет — using namespace MetasoundArrayNodesPrivate;
489 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
491 Объявляет — TDataReadReference<FTrigger> Trigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerGet), InParams.OperatorSettings);
493 Объявляет — FArrayDataReadReference LeftArray = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputLeftArray), InParams.OperatorSettings);
494 Объявляет — FArrayDataReadReference RightArray = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputRightArray), InParams.OperatorSettings);
496 Возвращает MakeUnique<TArrayConcatOperator>(Trigger, LeftArray, RightArray)
```

<a id="sym-686661"></a>

## Metasound::TArrayConcatOperator::TArrayConcatOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 500 · function

```
Metasound::TArrayConcatOperator::TArrayConcatOperator(TDataReadReference<FTrigger> InTrigger,FArrayDataReadReference InLeftArray,FArrayDataReadReference InRightArray)
```

AST · строки 500–506

```
501 Инициализирует — : Trigger(InTrigger) , LeftArray(InLeftArray) , RightArray(InRightArray) , OutArray(TDataWriteReference<ArrayType>::CreateNew())
505 Пустое тело функции.
```

<a id="sym-686662"></a>

## Metasound::TArrayConcatOperator::~TArrayConcatOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 508 · prototype

```
Metasound::TArrayConcatOperator::~TArrayConcatOperator()
```

Явное объявление · строки 508–508

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686663"></a>

## Metasound::TArrayConcatOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 510 · function

```
void Metasound::TArrayConcatOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 510–517

```
512 Объявляет — using namespace ArrayNodeVertexNames;
514 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerGet), Trigger)
515 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputLeftArray), LeftArray)
516 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputRightArray), RightArray)
```

<a id="sym-686664"></a>

## Metasound::TArrayConcatOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 519 · function

```
void Metasound::TArrayConcatOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 519–524

```
521 Объявляет — using namespace ArrayNodeVertexNames;
523 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputArrayConcat), OutArray)
```

<a id="sym-686665"></a>

## Metasound::TArrayConcatOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 526 · function

```
void Metasound::TArrayConcatOperator::Execute()
```

AST · строки 526–533

```
528 Если (*Trigger)
530   Записывает в *OutArray значение *LeftArray
531   Вызывает OutArray->Append(*RightArray)
```

<a id="sym-686666"></a>

## Metasound::TArrayConcatOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 535 · function

```
void Metasound::TArrayConcatOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление OutArray->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 535–538

```
537 Вызывает OutArray->Reset()
```

<a id="sym-686667"></a>

## Metasound::TArraySubsetOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 560 · function

```
const FNodeClassMetadata & Metasound::TArraySubsetOperator::GetNodeInfo()
```

Границы Ctags · строки 560–567

```
562 Объявляет — using namespace MetasoundArrayNodesPrivate;
564 Объявляет — static const FNodeClassMetadata Metadata = CreateArraySubsetNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
566 Возвращает Metadata
```

<a id="sym-686668"></a>

## Metasound::TArraySubsetOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 569 · function

```
TUniquePtr<IOperator> Metasound::TArraySubsetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 569–586

```
571 Объявляет — using namespace ArrayNodeVertexNames;
572 Объявляет — using namespace MetasoundArrayNodesPrivate;
574 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
576 Объявляет — TDataReadReference<FTrigger> Trigger = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerGet), InParams.OperatorSettings);
578 Объявляет — FArrayDataReadReference InArray = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputArray), InParams.OperatorSettings);
580 Объявляет — TDataReadReference<int32> StartIndex = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputStartIndex), InParams.OperatorSettings);
581 Объявляет — TDataReadReference<int32> EndIndex = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputEndIndex), InParams.OperatorSettings);
583 Объявляет — TDataWriteReference<ArrayType> OutputArray = TDataWriteReferenceFactory<ArrayType>::CreateExplicitArgs(InParams.OperatorSettings);
585 Возвращает MakeUnique<TArraySubsetOperator>(Trigger, InArray, StartIndex, EndIndex, OutputArray)
```

<a id="sym-686669"></a>

## Metasound::TArraySubsetOperator::TArraySubsetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 589 · function

```
Metasound::TArraySubsetOperator::TArraySubsetOperator(TDataReadReference<FTrigger> InTrigger,FArrayDataReadReference InInputArray,TDataReadReference<int32> InStartIndex,TDataReadReference<int32> InEndIndex,TDataWriteReference<ArrayType> InOutputArray)
```

AST · строки 589–596

```
590 Инициализирует — : Trigger(InTrigger) , InputArray(InInputArray) , StartIndex(InStartIndex) , EndIndex(InEndIndex) , OutputArray(InOutputArray)
595 Пустое тело функции.
```

<a id="sym-686670"></a>

## Metasound::TArraySubsetOperator::~TArraySubsetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 598 · prototype

```
Metasound::TArraySubsetOperator::~TArraySubsetOperator()
```

Явное объявление · строки 598–598

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686671"></a>

## Metasound::TArraySubsetOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 600 · function

```
void Metasound::TArraySubsetOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 600–608

```
602 Объявляет — using namespace ArrayNodeVertexNames;
604 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerGet), Trigger)
605 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputArray), InputArray)
606 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputStartIndex), StartIndex)
607 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEndIndex), EndIndex)
```

<a id="sym-686672"></a>

## Metasound::TArraySubsetOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 610 · function

```
void Metasound::TArraySubsetOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 610–615

```
612 Объявляет — using namespace ArrayNodeVertexNames;
614 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputArraySubset), OutputArray)
```

<a id="sym-686673"></a>

## Metasound::TArraySubsetOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 617 · function

```
void Metasound::TArraySubsetOperator::Execute()
```

AST · строки 617–633

```
619 Если (*Trigger)
621   Вызывает OutputArray->Reset()
623   Объявляет — const ArrayType& InputArrayRef = *InputArray;
624   Объявляет — const int32 StartIndexValue = FMath::Max(0, *StartIndex);
625   Объявляет — const int32 EndIndexValue = FMath::Min(InputArrayRef.Num(), *EndIndex + 1);
627   Если (StartIndexValue < EndIndexValue)
629     Объявляет — const int32 Num = EndIndexValue - StartIndexValue;
630     Вызывает OutputArray->Append(&InputArrayRef[StartIndexValue], Num)
```

<a id="sym-686674"></a>

## Metasound::TArraySubsetOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 635 · function

```
void Metasound::TArraySubsetOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление OutputArray->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 635–638

```
637 Вызывает OutputArray->Reset()
```

<a id="sym-686675"></a>

## Metasound::TArrayLastIndexOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 659 · function

```
const FNodeClassMetadata & Metasound::TArrayLastIndexOperator::GetNodeInfo()
```

Границы Ctags · строки 659–666

```
661 Объявляет — using namespace MetasoundArrayNodesPrivate;
663 Объявляет — static const FNodeClassMetadata Metadata = CreateArrayLastIndexNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
665 Возвращает Metadata
```

<a id="sym-686676"></a>

## Metasound::TArrayLastIndexOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 668 · function

```
TUniquePtr<IOperator> Metasound::TArrayLastIndexOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 668–679

```
670 Объявляет — using namespace ArrayNodeVertexNames;
671 Объявляет — using namespace MetasoundArrayNodesPrivate;
673 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
676 Объявляет — FArrayDataReadReference Array = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputArray), InParams.OperatorSettings);
678 Возвращает MakeUnique<TArrayLastIndexOperator>(Array)
```

<a id="sym-686677"></a>

## Metasound::TArrayLastIndexOperator::TArrayLastIndexOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 681 · function

```
Metasound::TArrayLastIndexOperator::TArrayLastIndexOperator(FArrayDataReadReference InArray)
```

AST · строки 681–687

```
682 Инициализирует — : Array(InArray) , LastIndex(TDataWriteReference<int32>::CreateNew())
686 Записывает в *LastIndex значение Array->Num() - 1
```

<a id="sym-686678"></a>

## Metasound::TArrayLastIndexOperator::~TArrayLastIndexOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 689 · prototype

```
Metasound::TArrayLastIndexOperator::~TArrayLastIndexOperator()
```

Явное объявление · строки 689–689

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686679"></a>

## Metasound::TArrayLastIndexOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 691 · function

```
void Metasound::TArrayLastIndexOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 691–695

```
693 Объявляет — using namespace ArrayNodeVertexNames;
694 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputArray), Array)
```

<a id="sym-686680"></a>

## Metasound::TArrayLastIndexOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 697 · function

```
void Metasound::TArrayLastIndexOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 697–702

```
699 Объявляет — using namespace ArrayNodeVertexNames;
701 Вызывает InVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputLastIndex), LastIndex)
```

<a id="sym-686681"></a>

## Metasound::TArrayLastIndexOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 704 · function

```
void Metasound::TArrayLastIndexOperator::Execute()
```

AST · строки 704–707

```
706 Записывает в *LastIndex значение Array->Num() - 1
```

<a id="sym-686682"></a>

## Metasound::TArrayLastIndexOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodes.h, строка 709 · function

```
void Metasound::TArrayLastIndexOperator::Reset(const IOperator::FResetParams & InParams)
```

Передаёт управление Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает Execute()
```

<a id="sym-686683"></a>

## Metasound::Frontend::RegisterArrayNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodesRegistration.h, строка 75 · function

```
bool Metasound::Frontend::RegisterArrayNodes(const FModuleInfo & InModuleInfo)
```

AST · строки 75–128

```
77 Объявляет — using namespace MetasoundArrayNodesPrivate;
79 Объявляет — bool bSuccess = true;
81 Если (TArrayNodeSupport<ArrayType>::bIsArrayNumSupported)
83   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<Metasound::TArrayNumNode<ArrayType>>(InModuleInfo)
86 Если (TArrayNodeSupport<ArrayType>::bIsArrayGetSupported)
88   Операция — using FGetNodeType = typename Metasound::TArrayGetNode<ArrayType>;
89   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<FGetNodeType>(InModuleInfo)
92 Если (TArrayNodeSupport<ArrayType>::bIsArraySetSupported)
94   Операция — using FSetNodeType = typename Metasound::TArraySetNode<ArrayType>;
95   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<FSetNodeType>(InModuleInfo)
98 Если (TArrayNodeSupport<ArrayType>::bIsArraySubsetSupported)
100   Операция — using FSubsetNodeType = typename Metasound::TArraySubsetNode<ArrayType>;
101   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<FSubsetNodeType>(InModuleInfo)
104 Если (TArrayNodeSupport<ArrayType>::bIsArrayConcatSupported)
106   Операция — using FConcatNodeType = typename Metasound::TArrayConcatNode<ArrayType>;
107   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<FConcatNodeType>(InModuleInfo)
110 Если (TArrayNodeSupport<ArrayType>::bIsArrayShuffleSupported)
112   Операция — using FShuffleNodeType = typename Metasound::TArrayShuffleNode<ArrayType>;
113   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<FShuffleNodeType>(InModuleInfo)
116 Если (TArrayNodeSupport<ArrayType>::bIsArrayRandomGetSupported)
118   Операция — using FRandomGetNodeType = typename Metasound::TArrayRandomGetNode<ArrayType>;
119   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<FRandomGetNodeType>(InModuleInfo)
122 Если (TArrayNodeSupport<ArrayType>::bIsArrayLastIndexSupported)
124   Записывает в bSuccess значение bSuccess && Frontend::RegisterNode<Metasound::TArrayLastIndexNode<ArrayType>>(InModuleInfo)
127 Возвращает bSuccess
```

<a id="sym-686684"></a>

## Metasound::Frontend::UnregisterArrayNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayNodesRegistration.h, строка 131 · prototype

```
UE_INTERNAL bool Metasound::Frontend::UnregisterArrayNodes(const FName & InArrayDataTypeName,const FModuleInfo & InModuleInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-686685"></a>

## MetasoundArrayHashPrivate::GetArrayContentHashGuid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 24 · function

```
FGuid MetasoundArrayHashPrivate::GetArrayContentHashGuid(const TArray<ElementType> & InArray)
```

AST · строки 24–56

```
26 Если (TModels_V<CGetTypeHashable, ElementType>)
28   Объявляет — uint32 A = GetTypeHash(Metasound::GetMetasoundDataTypeName<ElementType>());
29   Объявляет — uint32 B = A;
29   Объявляет — uint32 C = A;
29   Объявляет — uint32 D = A;
30   Цикл — for (int32 i = 0; i < InArray.Num(); i++)
32     Объявляет — const int32 Pos = i % 4;
33     Выбор ветви — switch (Pos)
35       Ветка 0
36         Записывает в A значение HashCombineFast(A, GetTypeHash(InArray[i]))
37         Выходит из ближайшего цикла или switch — break;
38       Ветка 1
39         Записывает в B значение HashCombineFast(B, GetTypeHash(InArray[i]))
40         Выходит из ближайшего цикла или switch — break;
41       Ветка 2
42         Записывает в C значение HashCombineFast(C, GetTypeHash(InArray[i]))
43         Выходит из ближайшего цикла или switch — break;
44       Ветка 3
45         Записывает в D значение HashCombineFast(D, GetTypeHash(InArray[i]))
46         Выходит из ближайшего цикла или switch — break;
49   Возвращает FGuid(A, B, C, D)
51 Иначе
53   Вызывает UE_LOGF(LogMetaSound, Warning, "Array Random Get: Please implement \"uint32 GetTypeHash(const T&)\" for type %ls to use Same Data for Shared State Behavior.", *Metasound::GetMetasoundDataTypeString<ElementType>())
54   Возвращает FGuid()
```

<a id="sym-686686"></a>

## Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 79 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682596)

<a id="sym-686687"></a>

## Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 80 · prototype

```
FVertexInterface Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeInterface(const FName & InArrayDataTypeName,const FName & InElementDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682597)

<a id="sym-686688"></a>

## Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 81 · prototype

```
FNodeClassMetadata Metasound::ArrayRandomNodePrivate::CreateArrayRandomNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682598)

<a id="sym-686689"></a>

## Metasound::FArrayRandomGet::FArrayRandomGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 97 · prototype

```
Metasound::FArrayRandomGet::FArrayRandomGet()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686690"></a>

## Metasound::FArrayRandomGet::FArrayRandomGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 98 · prototype

```
UE_API Metasound::FArrayRandomGet::FArrayRandomGet(int32 InSeed,int32 InMaxIndex,const TArray<float> & InWeights,int32 InNoRepeatOrder)
```

[Разбор связанной реализации](symbols-0683.md#sym-682599)

<a id="sym-686691"></a>

## Metasound::FArrayRandomGet::~FArrayRandomGet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 99 · prototype

```
Metasound::FArrayRandomGet::~FArrayRandomGet()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686692"></a>

## Metasound::FArrayRandomGet::Init

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 102 · prototype

```
UE_API void Metasound::FArrayRandomGet::Init(int32 InSeed,int32 InMaxIndex,const TArray<float> & InWeights,int32 InNoRepeatOrder)
```

[Разбор связанной реализации](symbols-0683.md#sym-682600)

<a id="sym-686693"></a>

## Metasound::FArrayRandomGet::UpdateState

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 103 · prototype

```
UE_API void Metasound::FArrayRandomGet::UpdateState(int32 InSeed,int32 InMaxIndex,const TArray<float> & InWeights,int32 InNoRepeatOrder)
```

[Разбор связанной реализации](symbols-0683.md#sym-682601)

<a id="sym-686694"></a>

## Metasound::FArrayRandomGet::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 104 · prototype

```
UE_API void Metasound::FArrayRandomGet::SetSeed(int32 InSeed)
```

[Разбор связанной реализации](symbols-0683.md#sym-682602)

<a id="sym-686695"></a>

## Metasound::FArrayRandomGet::SetNoRepeatOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 105 · prototype

```
UE_API void Metasound::FArrayRandomGet::SetNoRepeatOrder(int32 InNoRepeatOrder)
```

[Разбор связанной реализации](symbols-0683.md#sym-682603)

<a id="sym-686696"></a>

## Metasound::FArrayRandomGet::SetRandomWeights

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 106 · prototype

```
UE_API void Metasound::FArrayRandomGet::SetRandomWeights(const TArray<float> & InRandomWeights)
```

[Разбор связанной реализации](symbols-0683.md#sym-682604)

<a id="sym-686697"></a>

## Metasound::FArrayRandomGet::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 107 · prototype

```
UE_API void Metasound::FArrayRandomGet::ResetSeed()
```

[Разбор связанной реализации](symbols-0683.md#sym-682605)

<a id="sym-686698"></a>

## Metasound::FArrayRandomGet::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 108 · prototype

```
UE_API int32 Metasound::FArrayRandomGet::NextValue()
```

[Разбор связанной реализации](symbols-0683.md#sym-682607)

<a id="sym-686699"></a>

## Metasound::FArrayRandomGet::GetNoRepeatOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 110 · function

```
int32 Metasound::FArrayRandomGet::GetNoRepeatOrder() const
```

AST · строки 110–110

```
110 Возвращает NoRepeatOrder
```

<a id="sym-686700"></a>

## Metasound::FArrayRandomGet::GetMaxIndex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 111 · function

```
int32 Metasound::FArrayRandomGet::GetMaxIndex() const
```

AST · строки 111–111

```
111 Возвращает MaxIndex
```

<a id="sym-686701"></a>

## Metasound::FArrayRandomGet::ComputeTotalWeight

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 114 · prototype

```
UE_API float Metasound::FArrayRandomGet::ComputeTotalWeight()
```

[Разбор связанной реализации](symbols-0683.md#sym-682606)

<a id="sym-686702"></a>

## Metasound::FSharedStateRandomGetManager::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 144 · prototype

```
UE_API FSharedStateRandomGetManager & Metasound::FSharedStateRandomGetManager::Get()
```

[Разбор связанной реализации](symbols-0683.md#sym-682608)

<a id="sym-686703"></a>

## Metasound::FSharedStateRandomGetManager::InitSharedState

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 146 · prototype

```
UE_API void Metasound::FSharedStateRandomGetManager::InitSharedState(InitSharedStateArgs & InArgs)
```

[Разбор связанной реализации](symbols-0683.md#sym-682610)

<a id="sym-686704"></a>

## Metasound::FSharedStateRandomGetManager::InitOrUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 148 · prototype

```
UE_API void Metasound::FSharedStateRandomGetManager::InitOrUpdate(InitSharedStateArgs & InStateArgs)
```

[Разбор связанной реализации](symbols-0683.md#sym-682618)

Комментарий исходника

```
Initialize or update state for a given shared state id. No lock, so call this function within one if needed
```

<a id="sym-686705"></a>

## Metasound::FSharedStateRandomGetManager::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 152 · prototype

```
UE_API int32 Metasound::FSharedStateRandomGetManager::NextValue(const FGuid & InSharedStateId,InitSharedStateArgs & InStateArgs)
```

[Разбор связанной реализации](symbols-0683.md#sym-682612)

Комментарий исходника

```
Get the next array index
Init or update state with the given args, then return next value (within a single lock operation)
```

<a id="sym-686706"></a>

## Metasound::FSharedStateRandomGetManager::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 153 · prototype

```
UE_API int32 Metasound::FSharedStateRandomGetManager::NextValue(const FGuid & InSharedStateId)
```

[Разбор связанной реализации](symbols-0683.md#sym-682611)

<a id="sym-686707"></a>

## Metasound::FSharedStateRandomGetManager::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 155 · prototype

```
UE_API void Metasound::FSharedStateRandomGetManager::SetSeed(const FGuid & InSharedStateId,int32 InSeed)
```

[Разбор связанной реализации](symbols-0683.md#sym-682613)

<a id="sym-686708"></a>

## Metasound::FSharedStateRandomGetManager::SetNoRepeatOrder

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 156 · prototype

```
UE_API void Metasound::FSharedStateRandomGetManager::SetNoRepeatOrder(const FGuid & InSharedStateId,int32 InNoRepeatOrder)
```

[Разбор связанной реализации](symbols-0683.md#sym-682614)

<a id="sym-686709"></a>

## Metasound::FSharedStateRandomGetManager::SetRandomWeights

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 157 · prototype

```
UE_API void Metasound::FSharedStateRandomGetManager::SetRandomWeights(const FGuid & InSharedStateId,const TArray<float> & InRandomWeights)
```

[Разбор связанной реализации](symbols-0683.md#sym-682615)

<a id="sym-686710"></a>

## Metasound::FSharedStateRandomGetManager::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 160 · prototype

```
UE_API void Metasound::FSharedStateRandomGetManager::ResetSeed(const FGuid & InSharedStateId,InitSharedStateArgs & InStateArgs)
```

[Разбор связанной реализации](symbols-0683.md#sym-682617)

Комментарий исходника

```
Init or update state with the given args, then reset seed (within a single lock operation)
```

<a id="sym-686711"></a>

## Metasound::FSharedStateRandomGetManager::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 161 · prototype

```
UE_API void Metasound::FSharedStateRandomGetManager::ResetSeed(const FGuid & InSharedStateId)
```

[Разбор связанной реализации](symbols-0683.md#sym-682616)

<a id="sym-686712"></a>

## Metasound::FSharedStateRandomGetManager::FSharedStateRandomGetManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 165 · prototype

```
Metasound::FSharedStateRandomGetManager::FSharedStateRandomGetManager()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686713"></a>

## Metasound::FSharedStateRandomGetManager::~FSharedStateRandomGetManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 166 · prototype

```
Metasound::FSharedStateRandomGetManager::~FSharedStateRandomGetManager()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686714"></a>

## Metasound::TArrayRandomGetOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 183 · function

```
const FVertexInterface & Metasound::TArrayRandomGetOperator::GetDefaultInterface()
```

Границы Ctags · строки 183–191

```
185 Объявляет — using namespace ArrayNodeRandomGetVertexNames;
186 Объявляет — using namespace ArrayRandomNodePrivate;
188 Объявляет — static const FVertexInterface DefaultInterface = CreateArrayRandomNodeInterface(GetMetasoundDataTypeName<ArrayType>,GetMetasoundDataTypeName<ElementType>());
190 Возвращает DefaultInterface
```

<a id="sym-686715"></a>

## Metasound::TArrayRandomGetOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 193 · function

```
const FNodeClassMetadata & Metasound::TArrayRandomGetOperator::GetNodeInfo()
```

Границы Ctags · строки 193–199

```
195 Объявляет — using namespace ArrayRandomNodePrivate;
196 Объявляет — static const FNodeClassMetadata Metadata = CreateArrayRandomNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeName<ElementType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
198 Возвращает Metadata
```

<a id="sym-686716"></a>

## Metasound::TArrayRandomGetOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 201 · function

```
TUniquePtr<IOperator> Metasound::TArrayRandomGetOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 201–218

```
203 Объявляет — using namespace ArrayNodeRandomGetVertexNames;
204 Объявляет — using namespace MetasoundArrayNodesPrivate;
206 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
208 Объявляет — FTriggerReadRef InTriggerNext = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerNextValue), InParams.OperatorSettings);
209 Объявляет — FTriggerReadRef InTriggerReset = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerResetSeed), InParams.OperatorSettings);
210 Объявляет — FArrayDataReadReference InInputArray = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputRandomArray), InParams.OperatorSettings);
211 Объявляет — FArrayWeightReadReference InInputWeightsArray = InputData.GetOrCreateDefaultDataReadReference<WeightsArrayType>(METASOUND_GET_PARAM_NAME(InputWeights), InParams.OperatorSettings);
212 Объявляет — FInt32ReadRef InSeedValue = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputSeed), InParams.OperatorSettings);
213 Объявляет — FInt32ReadRef InNoRepeatOrder = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputNoRepeatOrder), InParams.OperatorSettings);
214 Объявляет — FBoolReadRef bInEnableSharedState = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputEnableSharedState), InParams.OperatorSettings);
215 Объявляет — FEnumSharedStateBehaviorType InSharedStateBehavior = InputData.GetOrCreateDefaultValue<FEnumSharedStateBehaviorType>(METASOUND_GET_PARAM_NAME(InputSharedStateBehavior), InParams.OperatorSettings);
217 Возвращает MakeUnique<TArrayRandomGetOperator<ArrayType>>(InParams, InTriggerNext, InTriggerReset, InInputArray, InInputWeightsArray, InSeedValue, InNoRepeatOrder, bInEnableSharedState, InSharedStateBehavior)
```

<a id="sym-686717"></a>

## Metasound::TArrayRandomGetOperator::TArrayRandomGetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 220 · function

```
Metasound::TArrayRandomGetOperator::TArrayRandomGetOperator(const FBuildOperatorParams & InParams,const FTriggerReadRef & InTriggerNext,const FTriggerReadRef & InTriggerReset,const FArrayDataReadReference & InInputArray,const TDataReadReference<WeightsArrayType> & InInputWeightsArray,const FInt32ReadRef & InSeedValue,const FInt32ReadRef & InNoRepeatOrder,const FBoolReadRef & bInEnableSharedState,const FEnumSharedStateBehaviorType InSharedStateBehavior)
```

AST · строки 220–245

```
230 Инициализирует — : TriggerNext(InTriggerNext) , TriggerReset(InTriggerReset) , InputArray(InInputArray) , InputWeightsArray(InInputWeightsArray) , SeedValue(InSeedValue) , NoRepeatOrder(InNoRepeatOrder) , bEnableSharedState(bInEnableSharedState) , SharedStateBehavior(InSharedStateBehavior) , TriggerOnNext(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , TriggerOnReset(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OutValue(TDataWriteReferenceFactory<ElementType>::CreateAny(InParams.OperatorSettings)) , OutIndex(FInt32WriteRef::CreateNew(INDEX_NONE))
243 Записывает в NodeId значение InParams.Node.GetInstanceID()
244 Вызывает Reset(InParams)
```

<a id="sym-686718"></a>

## Metasound::TArrayRandomGetOperator::~TArrayRandomGetOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 247 · prototype

```
Metasound::TArrayRandomGetOperator::~TArrayRandomGetOperator()
```

Явное объявление · строки 247–247

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686719"></a>

## Metasound::TArrayRandomGetOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 249 · function

```
void Metasound::TArrayRandomGetOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 249–260

```
251 Объявляет — using namespace ArrayNodeRandomGetVertexNames;
252 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerNextValue), TriggerNext)
253 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerResetSeed), TriggerReset)
254 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputRandomArray), InputArray)
255 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputWeights), InputWeightsArray)
256 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputSeed), SeedValue)
257 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputNoRepeatOrder), NoRepeatOrder)
258 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputEnableSharedState), bEnableSharedState)
259 Вызывает InOutVertexData.SetValue(METASOUND_GET_PARAM_NAME(InputSharedStateBehavior), SharedStateBehavior)
```

<a id="sym-686720"></a>

## Metasound::TArrayRandomGetOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 262 · function

```
void Metasound::TArrayRandomGetOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 262–269

```
264 Объявляет — using namespace ArrayNodeRandomGetVertexNames;
265 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnNext), TriggerOnNext)
266 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnReset), TriggerOnReset)
267 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(ShuffleOutputValue), OutValue)
268 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputIndex), OutIndex)
```

<a id="sym-686721"></a>

## Metasound::TArrayRandomGetOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 271 · function

```
void Metasound::TArrayRandomGetOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 271–326

```
273 Объявляет — using namespace Frontend;
274 Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
275   Если (InParams.Environment.Contains<FString>(SourceInterface::Environment::GraphName))
277     Записывает в GraphName значение *InParams.Environment.GetValue<FString>(SourceInterface::Environment::GraphName)
280   Объявляет — TOptional<FName> EnumName = FEnumSharedStateBehaviorType::ToName(SharedStateBehavior);
281   Если (EnumName.IsSet())
283     Записывает в DebugSharedStateBehaviorString значение EnumName.GetValue().ToString()
286 Если (InParams.Environment.Contains<bool>(SourceInterface::Environment::IsPreview))
288   Записывает в bIsPreviewSound значение InParams.Environment.GetValue<bool>(SourceInterface::Environment::IsPreview)
290 Иначе
292   Записывает в bIsPreviewSound значение false
295 Записывает в *OutValue значение TDataTypeFactory<ElementType>::CreateAny(InParams.OperatorSettings)
296 Записывает в *OutIndex значение INDEX_NONE
297 Вызывает TriggerOnNext->Reset()
298 Вызывает TriggerOnReset->Reset()
301 Если (InParams.Environment.Contains<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy))
303   Объявляет — const TArray<FGuid>& GraphHierarchy = InParams.Environment.GetValue<TArray<FGuid>>(CoreInterface::Environment::GraphHierarchy);
304   Если (SharedStateBehavior == ESharedStateBehaviorType::SameNode)
306     Вызывает check(GraphHierarchy.Num() > 0)
309     Записывает в SharedStateId значение GetSameNodeSharedStateId(NodeId, GraphHierarchy.Last())
311   Иначе
311     Если (SharedStateBehavior == ESharedStateBehaviorType::SameNodeInComposition)
313       Записывает в SharedStateId значение GetSameNodeInCompositionId(NodeId, GraphHierarchy)
316 Иначе
318   Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
319     Если (!bHasLoggedMissingGraphHierarchyWarning)
321       Вызывает UE_LOGF(LogMetaSound, Warning, "Array Random Get: Graph Hierarchy environment variable needed for Same Node or Same Node in Composition shared state id not found (Graph '%ls')", *GraphName)
322       Записывает в bHasLoggedMissingGraphHierarchyWarning значение true
```

<a id="sym-686722"></a>

## Metasound::TArrayRandomGetOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 328 · function

```
void Metasound::TArrayRandomGetOperator::Execute()
```

AST · строки 328–386

```
330 Вызывает TriggerOnNext->AdvanceBlock()
331 Вызывает TriggerOnReset->AdvanceBlock()
333 Объявляет — const ArrayType& InputArrayRef = *InputArray;
334 Если (InputArrayRef.Num() == 0)
336   Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
337     Если (!bHasLoggedEmptyArrayWarning)
339       Вызывает UE_LOGF(LogMetaSound, Verbose, "Array Random Get: empty array input (Graph '%ls')", *GraphName)
340       Записывает в bHasLoggedEmptyArrayWarning значение true
344   Вызывает TriggerReset->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { TriggerOnReset->TriggerFrame(StartFrame); } )
354   Вызывает TriggerNext->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { TriggerOnNext->TriggerFrame(StartFrame); } )
364   Завершает вызов без значения
367 Вызывает TriggerReset->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { ExecuteTriggerReset(StartFrame); } )
377 Вызывает TriggerNext->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { ExecuteTriggerNext(StartFrame); } )
```

<a id="sym-686723"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 346 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10102(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 346–347

```
345 Захват лямбды — [&]
346 Пустое тело функции.
```

<a id="sym-686724"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 349 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [this]
350 Вызывает TriggerOnReset->TriggerFrame(StartFrame)
```

<a id="sym-686725"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 356 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 356–357

```
355 Захват лямбды — [&]
356 Пустое тело функции.
```

<a id="sym-686726"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 359 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 359–361

```
358 Захват лямбды — [this]
360 Вызывает TriggerOnNext->TriggerFrame(StartFrame)
```

<a id="sym-686727"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 369 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10502(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 369–370

```
368 Захват лямбды — [&]
369 Пустое тело функции.
```

<a id="sym-686728"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 372 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10602(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [this]
373 Вызывает ExecuteTriggerReset(StartFrame)
```

<a id="sym-686729"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 379 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10702(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 379–380

```
378 Захват лямбды — [&]
379 Пустое тело функции.
```

<a id="sym-686730"></a>

## Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 382 · function

```
Metasound::TArrayRandomGetOperator::Execute::__anonf95cc9c10802(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [this]
383 Вызывает ExecuteTriggerNext(StartFrame)
```

<a id="sym-686731"></a>

## Metasound::TArrayRandomGetOperator::CreateSharedStateArgs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 389 · function

```
void Metasound::TArrayRandomGetOperator::CreateSharedStateArgs(InitSharedStateArgs & InOutStateArgs)
```

AST · строки 389–397

```
391 Записывает в InOutStateArgs.SharedStateId значение SharedStateId
392 Записывает в InOutStateArgs.Seed значение *SeedValue
393 Записывает в InOutStateArgs.NumElements значение (*InputArray).Num()
394 Записывает в InOutStateArgs.NoRepeatOrder значение *NoRepeatOrder
395 Записывает в InOutStateArgs.bIsPreviewSound значение bIsPreviewSound
396 Записывает в InOutStateArgs.Weights значение *InputWeightsArray
```

<a id="sym-686732"></a>

## Metasound::TArrayRandomGetOperator::ExecuteTriggerReset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 399 · function

```
void Metasound::TArrayRandomGetOperator::ExecuteTriggerReset(int32 StartFrame)
```

AST · строки 399–430

```
401 Объявляет — const ArrayType& InputArrayRef = *InputArray;
402 Если (*bEnableSharedState && !bIsPreviewSound)
405   Если (SharedStateBehavior == ESharedStateBehaviorType::SameData)
407     Записывает в SharedStateId значение MetasoundArrayHashPrivate::GetArrayContentHashGuid(*InputArray)
410   Объявляет — FSharedStateRandomGetManager& RGM = FSharedStateRandomGetManager::Get();
411   Объявляет — InitSharedStateArgs StateArgs;
412   Вызывает CreateSharedStateArgs(StateArgs)
415   Вызывает RGM.ResetSeed(SharedStateId, StateArgs)
417 Иначе
419   Если (!ArrayRandomGet.IsValid())
421     Записывает в ArrayRandomGet значение MakeUnique<FArrayRandomGet>(*SeedValue, InputArrayRef.Num(), *InputWeightsArray, *NoRepeatOrder)
423   Иначе
425     Вызывает ArrayRandomGet->UpdateState(*SeedValue, InputArrayRef.Num(), *InputWeightsArray, *NoRepeatOrder)
427   Вызывает ArrayRandomGet->ResetSeed()
429 Вызывает TriggerOnReset->TriggerFrame(StartFrame)
```

<a id="sym-686733"></a>

## Metasound::TArrayRandomGetOperator::ExecuteTriggerNext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 432 · function

```
void Metasound::TArrayRandomGetOperator::ExecuteTriggerNext(int32 StartFrame)
```

AST с фрагментами · строки 432–478

```
434 Объявляет — const ArrayType& InputArrayRef = *InputArray;
435 Если (*bEnableSharedState && !bIsPreviewSound)
438   Если (SharedStateBehavior == ESharedStateBehaviorType::SameData)
440     Записывает в SharedStateId значение MetasoundArrayHashPrivate::GetArrayContentHashGuid(*InputArray)
443   Объявляет — FSharedStateRandomGetManager& RGM = FSharedStateRandomGetManager::Get();
444   Объявляет — InitSharedStateArgs StateArgs;
445   Вызывает CreateSharedStateArgs(StateArgs)
448   Записывает в *OutIndex значение RGM.NextValue(SharedStateId, StateArgs)
450 Иначе
453   Если (!ArrayRandomGet.IsValid())
455     Записывает в ArrayRandomGet значение MakeUnique<FArrayRandomGet>(*SeedValue, InputArrayRef.Num(), *InputWeightsArray, *NoRepeatOrder)
457   Иначе
459     Вызывает ArrayRandomGet->UpdateState(*SeedValue, InputArrayRef.Num(), *InputWeightsArray, *NoRepeatOrder)
462   Записывает в *OutIndex значение ArrayRandomGet->NextValue()
465 Вызывает check(*OutIndex != INDEX_NONE)
466 Ветка препроцессора — #if WITH_METASOUND_DEBUG_ENVIRONMENT
467   Вызывает UE_LOG(LogMetaSound, VeryVerbose, TEXT("Array Random Get Execute Next: \
				Index chosen: %u, Graph: '%s', NumRepeats: %d, Array Size: %u, Seed: %d, Type: %s\
				 Node Id: %s, Shared State Enabled: %u, Shared State Behavior: %s, Shared State Id: %s"), \ *OutIndex, *GraphName, *NoRepeatOrder, InputArrayRef.Num(), *SeedValue, *Metasound::GetMetasoundDataTypeString<ElementType>(), \ *NodeId.ToString(), *bEnableSharedState, *DebugSharedStateBehaviorString, *SharedStateId.ToString())
475 Записывает в *OutValue значение InputArrayRef[*OutIndex % InputArrayRef.Num()]
477 Вызывает TriggerOnNext->TriggerFrame(StartFrame)
```

<a id="sym-686734"></a>

## Metasound::TArrayRandomGetOperator::GetSameNodeSharedStateId

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 481 · function

```
FGuid Metasound::TArrayRandomGetOperator::GetSameNodeSharedStateId(const FGuid & InNodeId,const FGuid & InOtherId) const
```

AST · строки 481–489

```
483 Возвращает FGuid( HashCombineFast(InNodeId.A, InOtherId.A), HashCombineFast(InNodeId.B, InOtherId.B), HashCombineFast(InNodeId.C, InOtherId.C), HashCombineFast(InNodeId.D, InOtherId.D) )
```

<a id="sym-686735"></a>

## Metasound::TArrayRandomGetOperator::GetSameNodeInCompositionId

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayRandomNode.h, строка 492 · function

```
FGuid Metasound::TArrayRandomGetOperator::GetSameNodeInCompositionId(const FGuid & InNodeId,const TArray<FGuid> & InGraphHierarchy) const
```

AST · строки 492–503

```
494 Объявляет — uint32 A = InNodeId.A;
494 Объявляет — uint32 B = InNodeId.B;
494 Объявляет — uint32 C = InNodeId.C;
494 Объявляет — uint32 D = InNodeId.D;
495 Цикл — for (int i = 0; i < InGraphHierarchy.Num(); ++i)
497   Записывает в A значение HashCombineFast(A, InGraphHierarchy[i].A)
498   Записывает в B значение HashCombineFast(B, InGraphHierarchy[i].B)
499   Записывает в C значение HashCombineFast(C, InGraphHierarchy[i].C)
500   Записывает в D значение HashCombineFast(D, InGraphHierarchy[i].D)
502 Возвращает FGuid(A, B, C, D)
```

<a id="sym-686736"></a>

## Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 49 · prototype

```
UE_API Frontend::FNodeClassRegistryKey Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassRegistryKey(const FName & InArrayDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682619)

<a id="sym-686737"></a>

## Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 50 · prototype

```
UE_API FVertexInterface Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeInterface(const FName & InArrayDataTypeName,const FName & InElementDataTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682620)

<a id="sym-686738"></a>

## Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 51 · prototype

```
UE_API FNodeClassMetadata Metasound::ArrayShuffleNodePrivate::CreateArrayShuffleNodeClassMetadata(const FName & InArrayDataTypeName,const FName & InElementDataTypeName,const FText & InArrayDataTypeDisplayText)
```

[Разбор связанной реализации](symbols-0683.md#sym-682621)

<a id="sym-686739"></a>

## Metasound::FArrayIndexShuffler::FArrayIndexShuffler

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 57 · prototype

```
Metasound::FArrayIndexShuffler::FArrayIndexShuffler()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686740"></a>

## Metasound::FArrayIndexShuffler::FArrayIndexShuffler

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 58 · prototype

```
UE_API Metasound::FArrayIndexShuffler::FArrayIndexShuffler(int32 InSeed,int32 MaxIndices)
```

[Разбор связанной реализации](symbols-0683.md#sym-682622)

<a id="sym-686741"></a>

## Metasound::FArrayIndexShuffler::Init

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 60 · prototype

```
UE_API void Metasound::FArrayIndexShuffler::Init(int32 InSeed,int32 MaxIndices)
```

[Разбор связанной реализации](symbols-0683.md#sym-682623)

<a id="sym-686742"></a>

## Metasound::FArrayIndexShuffler::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 61 · prototype

```
UE_API void Metasound::FArrayIndexShuffler::SetSeed(int32 InSeed)
```

[Разбор связанной реализации](symbols-0683.md#sym-682624)

<a id="sym-686743"></a>

## Metasound::FArrayIndexShuffler::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 62 · prototype

```
UE_API void Metasound::FArrayIndexShuffler::ResetSeed()
```

[Разбор связанной реализации](symbols-0683.md#sym-682625)

<a id="sym-686744"></a>

## Metasound::FArrayIndexShuffler::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 65 · prototype

```
UE_API bool Metasound::FArrayIndexShuffler::NextValue(bool bAutoShuffle,int32 & OutIndex)
```

[Разбор связанной реализации](symbols-0683.md#sym-682626)

Комментарий исходника

```
Returns the next value in the array indices. Returns true if the array was re-shuffled automatically.
```

<a id="sym-686745"></a>

## Metasound::FArrayIndexShuffler::ShuffleArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 68 · prototype

```
UE_API void Metasound::FArrayIndexShuffler::ShuffleArray()
```

[Разбор связанной реализации](symbols-0683.md#sym-682627)

Комментарий исходника

```
Shuffle the array with the given max indices
```

<a id="sym-686746"></a>

## Metasound::FArrayIndexShuffler::RandomSwap

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 72 · prototype

```
UE_API void Metasound::FArrayIndexShuffler::RandomSwap(int32 InCurrentIndex,int32 InStartIndex,int32 InEndIndex)
```

[Разбор связанной реализации](symbols-0683.md#sym-682628)

Комментарий исходника

```
Helper function to swap the current index with a random index
```

<a id="sym-686747"></a>

## Metasound::FSharedStateShuffleManager::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 90 · function

```
FSharedStateShuffleManager & Metasound::FSharedStateShuffleManager::Get()
```

Границы Ctags · строки 90–94

```
92 Объявляет — static FSharedStateShuffleManager GSM;
93 Возвращает GSM
```

<a id="sym-686748"></a>

## Metasound::FSharedStateShuffleManager::InitSharedState

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 96 · function

```
void Metasound::FSharedStateShuffleManager::InitSharedState(uint32 InSharedStateId,int32 InSeed,int32 InNumElements)
```

AST · строки 96–104

```
98 Объявляет — FScopeLock Lock(&CritSect);
100 Если (!Shufflers.Contains(InSharedStateId))
102   Вызывает Shufflers.Add(InSharedStateId, MakeUnique<FArrayIndexShuffler>(InSeed, InNumElements))
```

<a id="sym-686749"></a>

## Metasound::FSharedStateShuffleManager::NextValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 106 · function

```
bool Metasound::FSharedStateShuffleManager::NextValue(uint32 InSharedStateId,bool bAutoShuffle,int32 & OutIndex)
```

AST · строки 106–111

```
108 Объявляет — FScopeLock Lock(&CritSect);
109 Объявляет — TUniquePtr<FArrayIndexShuffler>* Shuffler = Shufflers.Find(InSharedStateId);
110 Возвращает (*Shuffler)->NextValue(bAutoShuffle, OutIndex)
```

<a id="sym-686750"></a>

## Metasound::FSharedStateShuffleManager::SetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 113 · function

```
void Metasound::FSharedStateShuffleManager::SetSeed(uint32 InSharedStateId,int32 InSeed)
```

AST · строки 113–118

```
115 Объявляет — FScopeLock Lock(&CritSect);
116 Объявляет — TUniquePtr<FArrayIndexShuffler>* Shuffler = Shufflers.Find(InSharedStateId);
117 Вызывает (*Shuffler)->SetSeed(InSeed)
```

<a id="sym-686751"></a>

## Metasound::FSharedStateShuffleManager::ResetSeed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 120 · function

```
void Metasound::FSharedStateShuffleManager::ResetSeed(uint32 InSharedStateId)
```

AST · строки 120–125

```
122 Объявляет — FScopeLock Lock(&CritSect);
123 Объявляет — TUniquePtr<FArrayIndexShuffler>* Shuffler = Shufflers.Find(InSharedStateId);
124 Вызывает (*Shuffler)->ResetSeed()
```

<a id="sym-686752"></a>

## Metasound::FSharedStateShuffleManager::ShuffleArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 127 · function

```
void Metasound::FSharedStateShuffleManager::ShuffleArray(uint32 InSharedStateId)
```

AST · строки 127–132

```
129 Объявляет — FScopeLock Lock(&CritSect);
130 Объявляет — TUniquePtr<FArrayIndexShuffler>* Shuffler = Shufflers.Find(InSharedStateId);
131 Вызывает (*Shuffler)->ShuffleArray()
```

<a id="sym-686753"></a>

## Metasound::FSharedStateShuffleManager::FSharedStateShuffleManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 135 · prototype

```
Metasound::FSharedStateShuffleManager::FSharedStateShuffleManager()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686754"></a>

## Metasound::FSharedStateShuffleManager::~FSharedStateShuffleManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 136 · prototype

```
Metasound::FSharedStateShuffleManager::~FSharedStateShuffleManager()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686755"></a>

## Metasound::TArrayShuffleOperator::GetDefaultInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 152 · function

```
const FVertexInterface & Metasound::TArrayShuffleOperator::GetDefaultInterface()
```

Границы Ctags · строки 152–160

```
154 Объявляет — using namespace ArrayNodeShuffleVertexNames;
155 Объявляет — using namespace ArrayShuffleNodePrivate;
157 Объявляет — static const FVertexInterface DefaultInterface = CreateArrayShuffleNodeInterface(GetMetasoundDataTypeName<ArrayType>,GetMetasoundDataTypeName<ElementType>());
159 Возвращает DefaultInterface
```

<a id="sym-686756"></a>

## Metasound::TArrayShuffleOperator::GetNodeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 162 · function

```
const FNodeClassMetadata & Metasound::TArrayShuffleOperator::GetNodeInfo()
```

Границы Ctags · строки 162–168

```
164 Объявляет — using namespace ArrayShuffleNodePrivate;
165 Объявляет — static const FNodeClassMetadata Metadata = CreateArrayShuffleNodeClassMetadata(GetMetasoundDataTypeName<ArrayType>(), GetMetasoundDataTypeName<ElementType>(), GetMetasoundDataTypeDisplayText<ArrayType>());
167 Возвращает Metadata
```

<a id="sym-686757"></a>

## Metasound::TArrayShuffleOperator::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 170 · function

```
TUniquePtr<IOperator> Metasound::TArrayShuffleOperator::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 170–186

```
172 Объявляет — using namespace ArrayNodeShuffleVertexNames;
173 Объявляет — using namespace MetasoundArrayNodesPrivate;
175 Объявляет — const FInputVertexInterfaceData& InputData = InParams.InputData;
177 Объявляет — TDataReadReference<FTrigger> InTriggerNext = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerNext), InParams.OperatorSettings);
178 Объявляет — TDataReadReference<FTrigger> InTriggerShuffle = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerShuffle), InParams.OperatorSettings);
179 Объявляет — TDataReadReference<FTrigger> InTriggerReset = InputData.GetOrCreateDefaultDataReadReference<FTrigger>(METASOUND_GET_PARAM_NAME(InputTriggerReset), InParams.OperatorSettings);
180 Объявляет — FArrayDataReadReference InInputArray = InputData.GetOrCreateDefaultDataReadReference<ArrayType>(METASOUND_GET_PARAM_NAME(InputShuffleArray), InParams.OperatorSettings);
181 Объявляет — TDataReadReference<int32> InSeedValue = InputData.GetOrCreateDefaultDataReadReference<int32>(METASOUND_GET_PARAM_NAME(InputShuffleSeed), InParams.OperatorSettings);
182 Объявляет — TDataReadReference<bool> bInAutoShuffle = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputAutoShuffle), InParams.OperatorSettings);
183 Объявляет — TDataReadReference<bool> bInEnableSharedState = InputData.GetOrCreateDefaultDataReadReference<bool>(METASOUND_GET_PARAM_NAME(InputShuffleEnableSharedState), InParams.OperatorSettings);
185 Возвращает MakeUnique<TArrayShuffleOperator>(InParams, InTriggerNext, InTriggerShuffle, InTriggerReset, InInputArray, InSeedValue, bInAutoShuffle, bInEnableSharedState)
```

<a id="sym-686758"></a>

## Metasound::TArrayShuffleOperator::TArrayShuffleOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 188 · function

```
Metasound::TArrayShuffleOperator::TArrayShuffleOperator(const FBuildOperatorParams & InParams,const TDataReadReference<FTrigger> & InTriggerNext,const TDataReadReference<FTrigger> & InTriggerShuffle,const TDataReadReference<FTrigger> & InTriggerReset,const FArrayDataReadReference & InInputArray,const TDataReadReference<int32> & InSeedValue,const TDataReadReference<bool> & bInAutoShuffle,const TDataReadReference<bool> & bInEnableSharedState)
```

AST · строки 188–208

```
197 Инициализирует — : TriggerNext(InTriggerNext) , TriggerShuffle(InTriggerShuffle) , TriggerReset(InTriggerReset) , InputArray(InInputArray) , SeedValue(InSeedValue) , bAutoShuffle(bInAutoShuffle) , bEnableSharedState(bInEnableSharedState) , TriggerOnShuffle(FTriggerWriteRef::CreateNew(InParams.OperatorSettings)) , OutValue(TDataWriteReferenceFactory<ElementType>::CreateAny(InParams.OperatorSettings))
207 Вызывает Reset(InParams)
```

<a id="sym-686759"></a>

## Metasound::TArrayShuffleOperator::~TArrayShuffleOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 210 · prototype

```
Metasound::TArrayShuffleOperator::~TArrayShuffleOperator()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686760"></a>

## Metasound::TArrayShuffleOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 212 · function

```
void Metasound::TArrayShuffleOperator::BindInputs(FInputVertexInterfaceData & InOutVertexData)
```

AST · строки 212–223

```
214 Объявляет — using namespace ArrayNodeShuffleVertexNames;
216 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerNext), TriggerNext)
217 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerShuffle), TriggerShuffle)
218 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputTriggerReset), TriggerReset)
219 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputShuffleArray), InputArray)
220 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputShuffleSeed), SeedValue)
221 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputAutoShuffle), bAutoShuffle)
222 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(InputShuffleEnableSharedState), bEnableSharedState)
```

<a id="sym-686761"></a>

## Metasound::TArrayShuffleOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 225 · function

```
void Metasound::TArrayShuffleOperator::BindOutputs(FOutputVertexInterfaceData & InOutVertexData)
```

AST · строки 225–233

```
227 Объявляет — using namespace ArrayNodeShuffleVertexNames;
229 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnNext), TriggerNext)
230 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnShuffle), TriggerOnShuffle)
231 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputTriggerOnResetSeed), TriggerReset)
232 Вызывает InOutVertexData.BindReadVertex(METASOUND_GET_PARAM_NAME(OutputShuffledValue), OutValue)
```

<a id="sym-686762"></a>

## Metasound::TArrayShuffleOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 235 · function

```
void Metasound::TArrayShuffleOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 235–252

```
237 Объявляет — using namespace Frontend;
239 Записывает в SharedStateUniqueId значение INDEX_NONE
240 Если (InParams.Environment.Contains<uint32>(SourceInterface::Environment::SoundUniqueID))
243   Записывает в SharedStateUniqueId значение InParams.Environment.GetValue<uint32>(SourceInterface::Environment::SoundUniqueID)
246 Записывает в PrevSeedValue значение *SeedValue
248 Вызывает InitializeShufflers(InputArray->Num())
250 Вызывает TriggerOnShuffle->Reset()
251 Записывает в *OutValue значение TDataTypeFactory<ElementType>::CreateAny(InParams.OperatorSettings)
```

<a id="sym-686763"></a>

## Metasound::TArrayShuffleOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 254 · function

```
void Metasound::TArrayShuffleOperator::Execute()
```

AST · строки 254–319

```
256 Вызывает TriggerOnShuffle->AdvanceBlock()
258 Объявляет — const ArrayType& InputArrayRef = *InputArray;
260 Если (InputArrayRef.Num() == 0)
262   Завершает вызов без значения
265 Если (PrevArraySize != InputArrayRef.Num())
267   Вызывает InitializeShufflers(InputArrayRef.Num())
271 Если (PrevSeedValue != *SeedValue)
273   Вызывает Seed(*SeedValue)
276 Вызывает TriggerReset->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { Reset(); } )
286 Вызывает TriggerShuffle->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { Shuffle(); TriggerOnShuffle->TriggerFrame(StartFrame); } )
298 Вызывает TriggerNext->ExecuteBlock( [&](int32 StartFrame, int32 EndFrame) { }, [this](int32 StartFrame, int32 EndFrame) { const ArrayType& InputArrayRef = *InputArray; int32 OutShuffleIndex = INDEX_NONE; bool bShuffleTriggered = GetNextIndex(OutShuffleIndex); // The input array size may have changed, so make sure it's wrapped into range of the input array *OutValue = InputArrayRef[OutShuffleIndex % InputArrayRef.Num()]; // Trigger out if the array was auto-shuffled if (bShuffleTriggered) { TriggerOnShuffle->TriggerFrame(StartFrame); } } )
```

<a id="sym-686764"></a>

## Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 278 · function

```
Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0102(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 278–279

```
277 Захват лямбды — [&]
278 Пустое тело функции.
```

<a id="sym-686765"></a>

## Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 281 · function

```
Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0202(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this]
282 Вызывает Reset()
```

<a id="sym-686766"></a>

## Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 288 · function

```
Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0302(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 288–289

```
287 Захват лямбды — [&]
288 Пустое тело функции.
```

<a id="sym-686767"></a>

## Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 291 · function

```
Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0402(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 291–295

```
290 Захват лямбды — [this]
292 Вызывает Shuffle()
294 Вызывает TriggerOnShuffle->TriggerFrame(StartFrame)
```

<a id="sym-686768"></a>

## Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 300 · function

```
Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0502(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 300–301

```
299 Захват лямбды — [&]
300 Пустое тело функции.
```

<a id="sym-686769"></a>

## Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 303 · function

```
Metasound::TArrayShuffleOperator::Execute::__anon12417ecd0602(int32 StartFrame, int32 EndFrame)
```

Лямбда AST · строки 303–317

```
302 Захват лямбды — [this]
304 Объявляет — const ArrayType& InputArrayRef = *InputArray;
306 Объявляет — int32 OutShuffleIndex = INDEX_NONE;
307 Объявляет — bool bShuffleTriggered = GetNextIndex(OutShuffleIndex);
310 Записывает в *OutValue значение InputArrayRef[OutShuffleIndex % InputArrayRef.Num()]
313 Если (bShuffleTriggered)
315   Вызывает TriggerOnShuffle->TriggerFrame(StartFrame)
```

<a id="sym-686770"></a>

## Metasound::TArrayShuffleOperator::InitializeShufflers

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 322 · function

```
void Metasound::TArrayShuffleOperator::InitializeShufflers(int32 InSize)
```

AST · строки 322–335

```
324 Записывает в PrevArraySize значение InSize
326 Если (InSize > 0)
328   Если (SharedStateUniqueId != INDEX_NONE)
330     Объявляет — FSharedStateShuffleManager& SM = FSharedStateShuffleManager::Get();
331     Вызывает SM.InitSharedState(SharedStateUniqueId, PrevSeedValue, InSize)
333   Записывает в ArrayIndexShuffler значение MakeUnique<FArrayIndexShuffler>(PrevSeedValue, InSize)
```

<a id="sym-686771"></a>

## Metasound::TArrayShuffleOperator::Seed

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 338 · function

```
void Metasound::TArrayShuffleOperator::Seed(int32 InNewSeed)
```

AST · строки 338–352

```
340 Записывает в PrevSeedValue значение InNewSeed
342 Если (SharedStateUniqueId != INDEX_NONE)
344   Объявляет — FSharedStateShuffleManager& SM = FSharedStateShuffleManager::Get();
345   Вызывает SM.SetSeed(SharedStateUniqueId, InNewSeed)
348 Если (ArrayIndexShuffler.IsValid())
350   Вызывает ArrayIndexShuffler->SetSeed(InNewSeed)
```

<a id="sym-686772"></a>

## Metasound::TArrayShuffleOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 354 · function

```
void Metasound::TArrayShuffleOperator::Reset()
```

AST · строки 354–366

```
356 Если (SharedStateUniqueId != INDEX_NONE)
358   Объявляет — FSharedStateShuffleManager& SM = FSharedStateShuffleManager::Get();
359   Вызывает SM.ResetSeed(SharedStateUniqueId)
362 Если (ArrayIndexShuffler.IsValid())
364   Вызывает ArrayIndexShuffler->ResetSeed()
```

<a id="sym-686773"></a>

## Metasound::TArrayShuffleOperator::GetNextIndex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 368 · function

```
bool Metasound::TArrayShuffleOperator::GetNextIndex(int32 & OutIndex)
```

AST · строки 368–385

```
370 Если (*bEnableSharedState && SharedStateUniqueId != INDEX_NONE)
372   Объявляет — FSharedStateShuffleManager& SM = FSharedStateShuffleManager::Get();
373   Возвращает SM.NextValue(SharedStateUniqueId, *bAutoShuffle, OutIndex)
375 Иначе
375   Если (ArrayIndexShuffler.IsValid())
377     Возвращает ArrayIndexShuffler->NextValue(*bAutoShuffle, OutIndex)
379   Иначе
381     Вызывает checkNoEntry()
382     Записывает в OutIndex значение 0
383     Возвращает false
```

<a id="sym-686774"></a>

## Metasound::TArrayShuffleOperator::Shuffle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundArrayShuffleNode.h, строка 387 · function

```
void Metasound::TArrayShuffleOperator::Shuffle()
```

AST · строки 387–399

```
389 Если (SharedStateUniqueId != INDEX_NONE)
391   Объявляет — FSharedStateShuffleManager& SM = FSharedStateShuffleManager::Get();
392   Вызывает SM.ShuffleArray(SharedStateUniqueId)
395 Если (ArrayIndexShuffler.IsValid())
397   Вызывает ArrayIndexShuffler->ShuffleArray()
```

<a id="sym-686775"></a>

## Metasound::Frontend::GetBlockRateClampRange

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 40 · prototype

```
TRange<float> Metasound::Frontend::GetBlockRateClampRange()
```

[Разбор связанной реализации](symbols-0683.md#sym-682650)

<a id="sym-686776"></a>

## Metasound::Frontend::GetBlockRateOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 41 · prototype

```
float Metasound::Frontend::GetBlockRateOverride()
```

[Разбор связанной реализации](symbols-0683.md#sym-682646)

<a id="sym-686777"></a>

## Metasound::Frontend::GetBlockRateOverrideChangedDelegate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 42 · prototype

```
FConsoleVariableMulticastDelegate & Metasound::Frontend::GetBlockRateOverrideChangedDelegate()
```

[Разбор связанной реализации](symbols-0683.md#sym-682647)

<a id="sym-686778"></a>

## Metasound::Frontend::GetSampleRateClampRange

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 44 · prototype

```
TRange<int32> Metasound::Frontend::GetSampleRateClampRange()
```

[Разбор связанной реализации](symbols-0683.md#sym-682651)

<a id="sym-686779"></a>

## Metasound::Frontend::GetSampleRateOverride

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 45 · prototype

```
int32 Metasound::Frontend::GetSampleRateOverride()
```

[Разбор связанной реализации](symbols-0683.md#sym-682648)

<a id="sym-686780"></a>

## Metasound::Frontend::GetSampleRateOverrideChangedDelegate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 46 · prototype

```
FConsoleVariableMulticastDelegate & Metasound::Frontend::GetSampleRateOverrideChangedDelegate()
```

[Разбор связанной реализации](symbols-0683.md#sym-682649)

<a id="sym-686781"></a>

## FMetasoundAssetBase::CreateProxyData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 62 · prototype

```
UE_API TSharedPtr<Audio::IProxyData> FMetasoundAssetBase::CreateProxyData(const Audio::FProxyDataInitParams & InitParams)
```

[Разбор связанной реализации](symbols-0683.md#sym-682652)

<a id="sym-686782"></a>

## FMetasoundAssetBase::FMetasoundAssetBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 66 · prototype

```
FMetasoundAssetBase::FMetasoundAssetBase()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686783"></a>

## FMetasoundAssetBase::~FMetasoundAssetBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 67 · prototype

```
FMetasoundAssetBase::~FMetasoundAssetBase()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686784"></a>

## FMetasoundAssetBase::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 70 · prototype

```
FText FMetasoundAssetBase::GetDisplayName() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686785"></a>

## FMetasoundAssetBase::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 75 · prototype

```
UEdGraph * FMetasoundAssetBase::GetGraph() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686786"></a>

## FMetasoundAssetBase::GetGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 76 · prototype

```
UEdGraph & FMetasoundAssetBase::GetGraphChecked() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686787"></a>

## FMetasoundAssetBase::MigrateEditorGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 77 · prototype

```
void FMetasoundAssetBase::MigrateEditorGraph(FMetaSoundFrontendDocumentBuilder & OutBuilder)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686788"></a>

## FMetasoundAssetBase::SetGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 82 · prototype

```
void FMetasoundAssetBase::SetGraph(UEdGraph * InGraph)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686789"></a>

## FMetasoundAssetBase::SetRegistryAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 85 · function

```
void FMetasoundAssetBase::SetRegistryAssetClassInfo(const Metasound::Frontend::FNodeClassInfo & InClassInfo)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-686790"></a>

## FMetasoundAssetBase::UpdateAndRegisterForExecution

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 89 · prototype

```
UE_API void FMetasoundAssetBase::UpdateAndRegisterForExecution()
```

[Разбор связанной реализации](symbols-0683.md#sym-682653)

<a id="sym-686791"></a>

## FMetasoundAssetBase::UpdateAndRegisterForExecution

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 93 · prototype

```
UE_API void FMetasoundAssetBase::UpdateAndRegisterForExecution(const Metasound::Frontend::FMetaSoundAssetRegistrationOptions & InRegistrationOptions)
```

[Разбор связанной реализации](symbols-0683.md#sym-682654)

Комментарий исходника

```
Registers the root graph of the given asset with the MetaSound Frontend. Unlike 'UpdateAndRegisterForSerialization", this call
generates all necessary runtime data to execute the given graph (i.e. INodes).
```

<a id="sym-686792"></a>

## FMetasoundAssetBase::UnregisterGraphWithFrontend

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 96 · prototype

```
UE_API void FMetasoundAssetBase::UnregisterGraphWithFrontend()
```

[Разбор связанной реализации](symbols-0683.md#sym-682658)

Комментарий исходника

```
Unregisters the root graph of the given asset with the MetaSound Frontend.
```

<a id="sym-686793"></a>

## FMetasoundAssetBase::UpdateAndRegisterForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 103 · prototype

```
UE_API void FMetasoundAssetBase::UpdateAndRegisterForSerialization(FName CookPlatformName={ })
```

[Разбор связанной реализации](symbols-0683.md#sym-682655)

Комментарий исходника

```
Updates and registers this and referenced MetaSound document objects with the NodeClass Registry. AutoUpdates and
optimizes aforementioned documents for serialization. Unlike 'UpdateAndRegisterForRuntime', does not generate required
runtime data for graph execution.
```

<a id="sym-686794"></a>

## FMetasoundAssetBase::UpdateAndRegisterForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 108 · prototype

```
UE_API void FMetasoundAssetBase::UpdateAndRegisterForSerialization(const Metasound::Frontend::FMetaSoundAssetCookOptions & InCookOptions)
```

[Разбор связанной реализации](symbols-0683.md#sym-682656)

Комментарий исходника

```
Updates and registers this and referenced MetaSound document objects with the NodeClass Registry. AutoUpdates and
optimizes aforementioned documents for serialization. Unlike 'UpdateAndRegisterForRuntime', does not generate required
runtime data for graph execution.
```

<a id="sym-686795"></a>

## FMetasoundAssetBase::RebuildReferencedAssetClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 113 · prototype

```
UE_API void FMetasoundAssetBase::RebuildReferencedAssetClasses()
```

[Разбор связанной реализации](symbols-0683.md#sym-682683)

Комментарий исходника

```
Rebuild dependent asset classes
```

<a id="sym-686796"></a>

## FMetasoundAssetBase::IsInterfaceDeclared

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 117 · prototype

```
UE_API bool FMetasoundAssetBase::IsInterfaceDeclared(const FMetasoundFrontendVersion & InVersion) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682659)

Комментарий исходника

```
Returns whether an interface with the given version is declared by the given asset's document.
```

<a id="sym-686797"></a>

## FMetasoundAssetBase::GetReferencedAssetClassKeys

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 120 · prototype

```
const TSet<FString> & FMetasoundAssetBase::GetReferencedAssetClassKeys() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686798"></a>

## FMetasoundAssetBase::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 124 · prototype

```
TArray<FMetasoundAssetBase * > FMetasoundAssetBase::GetReferencedAssets() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686799"></a>

## FMetasoundAssetBase::GetAsyncReferencedAssetClassPaths

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 128 · function

```
const TSet<FSoftObjectPath> & FMetasoundAssetBase::GetAsyncReferencedAssetClassPaths() const
```

Границы Ctags · строки 128–132

```
130 Объявляет — static TSet<FSoftObjectPath> Empty;
131 Возвращает Empty
```

<a id="sym-686800"></a>

## FMetasoundAssetBase::OnAsyncReferencedAssetsLoaded

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 137 · function

```
void FMetasoundAssetBase::OnAsyncReferencedAssetsLoaded(const TArray<FMetasoundAssetBase * > & InAsyncReferences)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-686801"></a>

## FMetasoundAssetBase::AddingReferenceCausesLoop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 140 · prototype

```
UE_API bool FMetasoundAssetBase::AddingReferenceCausesLoop(const FMetasoundAssetBase & InMetaSound) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682668)

<a id="sym-686802"></a>

## FMetasoundAssetBase::IsReferencedAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 142 · prototype

```
UE_API bool FMetasoundAssetBase::IsReferencedAsset(const FMetasoundAssetBase & InAssetToCheck) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682665)

<a id="sym-686803"></a>

## FMetasoundAssetBase::IsRegistered

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 144 · prototype

```
UE_API bool FMetasoundAssetBase::IsRegistered() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682664)

<a id="sym-686804"></a>

## FMetasoundAssetBase::ImportFromJSON

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 147 · prototype

```
UE_API bool FMetasoundAssetBase::ImportFromJSON(const FString & InJSON)
```

[Разбор связанной реализации](symbols-0683.md#sym-682677)

<a id="sym-686805"></a>

## FMetasoundAssetBase::ImportFromJSONAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 150 · prototype

```
UE_API bool FMetasoundAssetBase::ImportFromJSONAsset(const FString & InAbsolutePath)
```

[Разбор связанной реализации](symbols-0683.md#sym-682678)

<a id="sym-686806"></a>

## FMetasoundAssetBase::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 153 · prototype

```
UE_API Metasound::Frontend::FDocumentHandle FMetasoundAssetBase::GetDocumentHandle(bool bReloadBuilder=true)
```

[Разбор связанной реализации](symbols-0683.md#sym-682673)

Комментарий исходника

```
Soft Deprecated in favor of DocumentBuilder API. Returns handle for the root metasound graph of this asset.
```

<a id="sym-686807"></a>

## FMetasoundAssetBase::GetDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 154 · prototype

```
UE_API Metasound::Frontend::FConstDocumentHandle FMetasoundAssetBase::GetDocumentHandle() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682674)

<a id="sym-686808"></a>

## FMetasoundAssetBase::GetRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 157 · prototype

```
UE_API Metasound::Frontend::FGraphHandle FMetasoundAssetBase::GetRootGraphHandle()
```

[Разбор связанной реализации](symbols-0683.md#sym-682675)

Комментарий исходника

```
Soft Deprecated in favor of DocumentBuilder API. Returns handle for the root metasound graph of this asset.
```

<a id="sym-686809"></a>

## FMetasoundAssetBase::GetRootGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 158 · prototype

```
UE_API Metasound::Frontend::FConstGraphHandle FMetasoundAssetBase::GetRootGraphHandle() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682676)

<a id="sym-686810"></a>

## FMetasoundAssetBase::GetConstDocumentChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 160 · prototype

```
UE_API const FMetasoundFrontendDocument & FMetasoundAssetBase::GetConstDocumentChecked() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682679)

<a id="sym-686811"></a>

## FMetasoundAssetBase::GetDocumentChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 164 · prototype

```
UE_API FMetasoundFrontendDocument & FMetasoundAssetBase::GetDocumentChecked()
```

[Разбор связанной реализации](symbols-0683.md#sym-682680)

Комментарий исходника

```
Soft deprecated.  Document layer should not be directly mutated via asset base in anticipation
of moving all mutable document calls to the Frontend/Subsystem Document Builder API.
```

<a id="sym-686812"></a>

## FMetasoundAssetBase::GetGraphRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 166 · prototype

```
UE_API const Metasound::Frontend::FGraphRegistryKey & FMetasoundAssetBase::GetGraphRegistryKey() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682681)

<a id="sym-686813"></a>

## FMetasoundAssetBase::VersionAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 170 · prototype

```
UE_API bool FMetasoundAssetBase::VersionAsset(FMetaSoundFrontendDocumentBuilder & Builder)
```

[Разбор связанной реализации](symbols-0683.md#sym-682660)

<a id="sym-686814"></a>

## FMetasoundAssetBase::CacheRegistryMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 175 · prototype

```
UE_API void FMetasoundAssetBase::CacheRegistryMetadata()
```

[Разбор связанной реализации](symbols-0683.md#sym-682661)

<a id="sym-686815"></a>

## FMetasoundAssetBase::GetModifyContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 177 · prototype

```
UE_API FMetasoundFrontendDocumentModifyContext & FMetasoundAssetBase::GetModifyContext()
```

[Разбор связанной реализации](symbols-0683.md#sym-682662)

<a id="sym-686816"></a>

## FMetasoundAssetBase::GetConstModifyContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 179 · prototype

```
UE_API const FMetasoundFrontendDocumentModifyContext & FMetasoundAssetBase::GetConstModifyContext() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682663)

<a id="sym-686817"></a>

## FMetasoundAssetBase::MarkMetasoundDocumentDirty

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 183 · prototype

```
UE_API bool FMetasoundAssetBase::MarkMetasoundDocumentDirty() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682672)

Комментарий исходника

```
Calls the outermost package and marks it dirty.
```

<a id="sym-686818"></a>

## FMetasoundAssetBase::GetOwningAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 192 · prototype

```
UObject * FMetasoundAssetBase::GetOwningAsset()
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686819"></a>

## FMetasoundAssetBase::GetOwningAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 195 · prototype

```
const UObject * FMetasoundAssetBase::GetOwningAsset() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686820"></a>

## FMetasoundAssetBase::GetOwningAssetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 197 · prototype

```
UE_API FString FMetasoundAssetBase::GetOwningAssetName() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682682)

<a id="sym-686821"></a>

## FMetasoundAssetBase::ClearVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 200 · prototype

```
UE_API void FMetasoundAssetBase::ClearVersionedOnLoad()
```

[Разбор связанной реализации](symbols-0683.md#sym-682687)

<a id="sym-686822"></a>

## FMetasoundAssetBase::GetVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 201 · prototype

```
UE_API bool FMetasoundAssetBase::GetVersionedOnLoad() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682686)

<a id="sym-686823"></a>

## FMetasoundAssetBase::SetVersionedOnLoad

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 202 · prototype

```
UE_API void FMetasoundAssetBase::SetVersionedOnLoad()
```

[Разбор связанной реализации](symbols-0683.md#sym-682688)

<a id="sym-686824"></a>

## FMetasoundAssetBase::OnNotifyBeginDestroy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 206 · prototype

```
UE_API void FMetasoundAssetBase::OnNotifyBeginDestroy()
```

[Разбор связанной реализации](symbols-0683.md#sym-682657)

<a id="sym-686825"></a>

## FMetasoundAssetBase::SetReferencedAssetClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 211 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FMetasoundAssetBase::SetReferencedAssetClasses(TSet<Metasound::Frontend::IMetaSoundAssetManager::FAssetInfo> && InAssetClasses)
```

AST · строки 211–211

```
211 Пустое тело функции.
```

<a id="sym-686826"></a>

## FMetasoundAssetBase::SetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 214 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMetasoundAssetBase::SetReferencedAssets(TSet<Metasound::Frontend::IMetaSoundAssetManager::FAssetRef> && InAssetRefs)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686827"></a>

## FMetasoundAssetBase::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 218 · prototype

```
UE_API FText FMetasoundAssetBase::GetDisplayName(FString && InTypeName) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682671)

<a id="sym-686828"></a>

## FMetasoundAssetBase::GetDocumentAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 224 · prototype

```
Metasound::Frontend::FDocumentAccessPtr FMetasoundAssetBase::GetDocumentAccessPtr(bool bReloadBuilder=true)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686829"></a>

## FMetasoundAssetBase::GetDocumentConstAccessPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 227 · prototype

```
Metasound::Frontend::FConstDocumentAccessPtr FMetasoundAssetBase::GetDocumentConstAccessPtr() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686830"></a>

## FMetasoundAssetBase::RegisterAssetDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 230 · prototype

```
UE_API void FMetasoundAssetBase::RegisterAssetDependencies(const Metasound::Frontend::FMetaSoundAssetRegistrationOptions & InRegistrationOptions)
```

[Разбор связанной реализации](symbols-0683.md#sym-682684)

Комментарий исходника

```
Ensures all referenced graph classes are registered (or re-registers depending on options).
```

<a id="sym-686831"></a>

## FMetasoundAssetBase::UpdateAndRegisterReferencesForSerialization

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 234 · prototype

```
UE_API void FMetasoundAssetBase::UpdateAndRegisterReferencesForSerialization(const Metasound::Frontend::FMetaSoundAssetCookOptions & InCookOptions)
```

[Разбор связанной реализации](symbols-0683.md#sym-682685)

<a id="sym-686832"></a>

## FMetasoundAssetProxy::IMPL_AUDIOPROXY_CLASS

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 247 · prototype

```
FMetasoundAssetProxy::IMPL_AUDIOPROXY_CLASS(FMetasoundAssetProxy)
```

[Одноимённые определения макроса](macros.md#macro-684)

<a id="sym-686833"></a>

## FMetasoundAssetProxy::FMetasoundAssetProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 255 · prototype

```
UE_API FMetasoundAssetProxy::FMetasoundAssetProxy(const FParameters & InParams)
```

[Разбор связанной реализации](symbols-0683.md#sym-682689)

<a id="sym-686834"></a>

## FMetasoundAssetProxy::FMetasoundAssetProxy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 257 · prototype

```
UE_API FMetasoundAssetProxy::FMetasoundAssetProxy(const FMetasoundAssetProxy & Other)
```

[Разбор связанной реализации](symbols-0683.md#sym-682690)

<a id="sym-686835"></a>

## FMetasoundAssetProxy::GetGraphRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 259 · prototype

```
UE_API const Metasound::Frontend::FGraphRegistryKey & FMetasoundAssetProxy::GetGraphRegistryKey() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682691)

<a id="sym-686836"></a>

## FMetasoundAssetProxy::GetGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 261 · prototype

```
UE_API const Metasound::IGraph * FMetasoundAssetProxy::GetGraph() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682692)

<a id="sym-686837"></a>

## FMetasoundAssetProxy::GetInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetBase.h, строка 263 · prototype

```
UE_API const TSet<FMetasoundFrontendVersion> & FMetasoundAssetProxy::GetInterfaces() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682693)

<a id="sym-686838"></a>

## FMetaSoundAssetKey::FMetaSoundAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 29 · prototype

```
FMetaSoundAssetKey::FMetaSoundAssetKey()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686839"></a>

## FMetaSoundAssetKey::FMetaSoundAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 30 · prototype

```
UE_API FMetaSoundAssetKey::FMetaSoundAssetKey(const FMetasoundFrontendClassName & InClassName,const FMetasoundFrontendVersionNumber & InVersion)
```

[Разбор связанной реализации](symbols-0683.md#sym-682714)

<a id="sym-686840"></a>

## FMetaSoundAssetKey::FMetaSoundAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 31 · prototype

```
UE_API FMetaSoundAssetKey::FMetaSoundAssetKey(const Metasound::Frontend::FNodeClassRegistryKey & RegKey)
```

[Разбор связанной реализации](symbols-0683.md#sym-682715)

<a id="sym-686841"></a>

## FMetaSoundAssetKey::FMetaSoundAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 32 · prototype

```
UE_API FMetaSoundAssetKey::FMetaSoundAssetKey(const FMetasoundFrontendClassMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0683.md#sym-682716)

<a id="sym-686842"></a>

## operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 34 · function

```
bool operator ==(const FMetaSoundAssetKey & InLHS,const FMetaSoundAssetKey & InRHS)
```

AST · строки 34–37

```
36 Возвращает (InLHS.ClassName == InRHS.ClassName) && (InLHS.Version == InRHS.Version)
```

<a id="sym-686843"></a>

## operator <

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 39 · function

```
bool operator <(const FMetaSoundAssetKey & InLHS,const FMetaSoundAssetKey & InRHS)
```

AST · строки 39–47

```
41 Если (InLHS.ClassName == InRHS.ClassName)
43   Возвращает InLHS.Version < InRHS.Version
46 Возвращает InLHS.ClassName < InRHS.ClassName
```

<a id="sym-686844"></a>

## GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 49 · function

```
uint32 GetTypeHash(const FMetaSoundAssetKey & InKey)
```

AST · строки 49–52

```
51 Возвращает HashCombineFast(GetTypeHash(InKey.ClassName), GetTypeHash(InKey.Version))
```

<a id="sym-686845"></a>

## FMetaSoundAssetKey::GetInvalid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 55 · prototype

```
UE_API const FMetaSoundAssetKey & FMetaSoundAssetKey::GetInvalid()
```

[Разбор связанной реализации](symbols-0683.md#sym-682717)

Комментарий исходника

```
Returns invalid asset key.
```

<a id="sym-686846"></a>

## FMetaSoundAssetKey::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 58 · prototype

```
UE_API bool FMetaSoundAssetKey::IsValid() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682718)

Комментарий исходника

```
Returns whether or not key is valid.
```

<a id="sym-686847"></a>

## FMetaSoundAssetKey::IsValidType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 61 · prototype

```
UE_API bool FMetaSoundAssetKey::IsValidType(EMetasoundFrontendClassType ClassType)
```

[Разбор связанной реализации](symbols-0683.md#sym-682719)

Комментарий исходника

```
Returns whether or not ClassType is supported by asset/asset key.
```

<a id="sym-686848"></a>

## FMetaSoundAssetKey::ToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetKey.h, строка 64 · prototype

```
UE_API FString FMetaSoundAssetKey::ToString() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682720)

Комментарий исходника

```
Returns string representation of asset key.
```

<a id="sym-686849"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 41 · prototype

```
UE_API FMetaSoundDocumentInfo::FMetaSoundDocumentInfo()
```

[Разбор связанной реализации](symbols-0683.md#sym-682695)

<a id="sym-686850"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 42 · prototype

```
UE_API FMetaSoundDocumentInfo::FMetaSoundDocumentInfo(const IMetaSoundDocumentInterface & InDocInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682696)

<a id="sym-686851"></a>

## FMetaSoundDocumentInfo::FMetaSoundDocumentInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 43 · prototype

```
UE_API FMetaSoundDocumentInfo::FMetaSoundDocumentInfo(const FAssetData & InAssetData,bool & bOutIsValid)
```

[Разбор связанной реализации](symbols-0683.md#sym-682699)

<a id="sym-686852"></a>

## FMetaSoundDocumentInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 45 · prototype

```
UE_API void FMetaSoundDocumentInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682700)

<a id="sym-686853"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 123 · prototype

```
Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686854"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 124 · prototype

```
UE_API Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo(const IMetaSoundDocumentInterface & InDocInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682701)

<a id="sym-686855"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 129 · prototype

```
UE_API Metasound::Frontend::FMetaSoundAssetClassInfo::FMetaSoundAssetClassInfo(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0683.md#sym-682702)

Комментарий исходника

```
Attempts to transform AssetTag data from the given AssetData to this class info (asset may or
may not be loaded). bIsValid set to false if object isn't loaded and any fields fail to load/are
not serialized (i.e. tags are out-of-date).
```

<a id="sym-686856"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::ExportToContext

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 132 · prototype

```
UE_API void Metasound::Frontend::FMetaSoundAssetClassInfo::ExportToContext(FAssetRegistryTagsContext & OutContext) const
```

[Разбор связанной реализации](symbols-0683.md#sym-682703)

Комментарий исходника

```
Exports tag data to the given RegistryContext
```

<a id="sym-686857"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 137 · prototype

```
UE_API bool Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetKey(const FAssetData & InAssetData,FMetaSoundAssetKey & OutKey)
```

[Разбор связанной реализации](symbols-0683.md#sym-682705)

Комментарий исходника

```
If asset is loaded, retrieves asset key from loaded data. Otherwise, parses just the
tag data necessary to get the given asset's asset key. Does not attempt to load asset,
and will fail if data is not found and asset isn't loaded.
```

<a id="sym-686858"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 142 · prototype

```
UE_API bool Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassName(const FAssetData & InAssetData,FMetasoundFrontendClassName & OutClassName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682706)

Комментарий исходника

```
If asset is loaded, retrieves asset class name from loaded data. Otherwise, parses just the
tag data necessary to get the given asset's class name. Does not attempt to load asset,
and will fail if data is not found and asset isn't loaded.
```

<a id="sym-686859"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::InitFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 145 · prototype

```
UE_API void Metasound::Frontend::FMetaSoundAssetClassInfo::InitFromDocument(const IMetaSoundDocumentInterface & InDocInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682704)

<a id="sym-686860"></a>

## Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassTag

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 148 · prototype

```
UE_API bool Metasound::Frontend::FMetaSoundAssetClassInfo::TryGetAssetClassTag(const FAssetData & InAssetData,FString & OutClassIDString)
```

[Разбор связанной реализации](symbols-0683.md#sym-682707)

<a id="sym-686861"></a>

## Metasound::Frontend::IMetaSoundAssetManager::~IMetaSoundAssetManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 163 · prototype

```
Metasound::Frontend::IMetaSoundAssetManager::~IMetaSoundAssetManager()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686862"></a>

## Metasound::Frontend::IMetaSoundAssetManager::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 165 · prototype

```
UE_API IMetaSoundAssetManager * Metasound::Frontend::IMetaSoundAssetManager::Get()
```

[Разбор связанной реализации](symbols-0683.md#sym-682708)

<a id="sym-686863"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 166 · prototype

```
UE_API IMetaSoundAssetManager & Metasound::Frontend::IMetaSoundAssetManager::GetChecked()
```

[Разбор связанной реализации](symbols-0683.md#sym-682709)

<a id="sym-686864"></a>

## Metasound::Frontend::IMetaSoundAssetManager::Deinitialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 167 · prototype

```
UE_API void Metasound::Frontend::IMetaSoundAssetManager::Deinitialize()
```

[Разбор связанной реализации](symbols-0683.md#sym-682710)

<a id="sym-686865"></a>

## Metasound::Frontend::IMetaSoundAssetManager::Initialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 168 · prototype

```
UE_API void Metasound::Frontend::IMetaSoundAssetManager::Initialize(TUniquePtr<IMetaSoundAssetManager> && InInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682711)

<a id="sym-686866"></a>

## Metasound::Frontend::IMetaSoundAssetManager::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 180 · function

```
bool Metasound::Frontend::IMetaSoundAssetManager::operator ==(const FAssetRef & InLHS,const FAssetRef & InRHS)
```

AST · строки 180–183

```
182 Возвращает (InLHS.Key == InRHS.Key) && (InLHS.Path == InRHS.Path)
```

<a id="sym-686867"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 185 · function

```
uint32 Metasound::Frontend::IMetaSoundAssetManager::GetTypeHash(const FAssetRef & InInfo)
```

AST · строки 185–188

```
187 Возвращает HashCombineFast(GetTypeHash(InInfo.Key), GetTypeHash(InInfo.Path))
```

<a id="sym-686868"></a>

## Metasound::Frontend::IMetaSoundAssetManager::operator ==

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 196 · function

```
bool Metasound::Frontend::IMetaSoundAssetManager::operator ==(const FAssetInfo & InLHS,const FAssetInfo & InRHS)
```

AST · строки 196–199

```
198 Возвращает (InLHS.RegistryKey == InRHS.RegistryKey) && (InLHS.AssetPath == InRHS.AssetPath)
```

<a id="sym-686869"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetTypeHash

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 201 · function

```
uint32 Metasound::Frontend::IMetaSoundAssetManager::GetTypeHash(const FAssetInfo & InInfo)
```

AST · строки 201–204

```
203 Возвращает HashCombineFast(GetTypeHash(InInfo.RegistryKey), GetTypeHash(InInfo.AssetPath))
```

<a id="sym-686870"></a>

## Metasound::Frontend::IMetaSoundAssetManager::FVersionAssetResults::DocumentsFoundInPackages

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 215 · function

```
bool Metasound::Frontend::IMetaSoundAssetManager::FVersionAssetResults::DocumentsFoundInPackages() const
```

AST · строки 215–218

```
217 Возвращает !PackagesToReserialize.IsEmpty() || !PackagesUpToDate.IsEmpty() || !FailedPackages.IsEmpty()
```

<a id="sym-686871"></a>

## Metasound::Frontend::IMetaSoundAssetManager::AddAssetReferences

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 224 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::AddAssetReferences(FMetasoundAssetBase & InAssetBase)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686872"></a>

## Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 228 · function

```
FMetaSoundAssetKey Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateAsset(const UObject & InObject)
```

AST · строки 228–228

```
228 Возвращает { }
```

<a id="sym-686873"></a>

## Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 231 · function

```
FMetaSoundAssetKey Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateAsset(const FAssetData & InAssetData)
```

AST · строки 231–231

```
231 Возвращает { }
```

<a id="sym-686874"></a>

## Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateFromObject

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 234 · prototype

```
FMetaSoundAssetKey Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateFromObject(const UObject & InObject)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686875"></a>

## Metasound::Frontend::IMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 239 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::AddOrLoadAndUpdateFromObjectAsync(const FAssetData & InAssetData,FOnUpdatedAssetLoaded && OnUpdatedAssetLoaded)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686876"></a>

## Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateFromAssetData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 243 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::AddOrUpdateFromAssetData(const FAssetData & InAssetData)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686877"></a>

## Metasound::Frontend::IMetaSoundAssetManager::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 246 · function

```
bool Metasound::Frontend::IMetaSoundAssetManager::CanAutoUpdate(const FMetasoundFrontendClassName & InClassName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 246–246

```
246 Возвращает true
```

<a id="sym-686878"></a>

## Metasound::Frontend::IMetaSoundAssetManager::ContainsKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 249 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::ContainsKey(const FMetaSoundAssetKey & InAssetKey) const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686879"></a>

## Metasound::Frontend::IMetaSoundAssetManager::ContainsKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 253 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::ContainsKey(const Metasound::Frontend::FNodeRegistryKey & InRegistryKey) const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686880"></a>

## Metasound::Frontend::IMetaSoundAssetManager::FindAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 257 · prototype

```
FMetasoundAssetBase * Metasound::Frontend::IMetaSoundAssetManager::FindAsset(const FMetaSoundAssetKey & InAssetKey) const
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686881"></a>

## Metasound::Frontend::IMetaSoundAssetManager::FindRegisteredClassInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 263 · prototype

```
TArray<Frontend::FMetaSoundClassInfo> Metasound::Frontend::IMetaSoundAssetManager::FindRegisteredClassInfo(const FMetaSoundAssetKey & InKey) const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686882"></a>

## Metasound::Frontend::IMetaSoundAssetManager::FindAssetAsDocumentInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 266 · prototype

```
TScriptInterface<IMetaSoundDocumentInterface> Metasound::Frontend::IMetaSoundAssetManager::FindAssetAsDocumentInterface(const FMetaSoundAssetKey & InKey) const
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686883"></a>

## Metasound::Frontend::IMetaSoundAssetManager::FindAssetPath

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 270 · prototype

```
FTopLevelAssetPath Metasound::Frontend::IMetaSoundAssetManager::FindAssetPath(const FMetaSoundAssetKey & InAssetKey) const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686884"></a>

## Metasound::Frontend::IMetaSoundAssetManager::FindAssetPaths

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 273 · prototype

```
TArray<FTopLevelAssetPath> Metasound::Frontend::IMetaSoundAssetManager::FindAssetPaths(const FMetaSoundAssetKey & InAssetKey) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686885"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetAsAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 276 · prototype

```
FMetasoundAssetBase * Metasound::Frontend::IMetaSoundAssetManager::GetAsAsset(UObject & InObject) const
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686886"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetAsAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 277 · prototype

```
const FMetasoundAssetBase * Metasound::Frontend::IMetaSoundAssetManager::GetAsAsset(const UObject & InObject) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686887"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetReferencedAssetClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 282 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSet<FAssetInfo> Metasound::Frontend::IMetaSoundAssetManager::GetReferencedAssetClasses(const FMetasoundAssetBase & InAssetBase) const
```

AST · строки 282–282

```
282 Возвращает { }
```

<a id="sym-686888"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 286 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSet<FAssetRef> Metasound::Frontend::IMetaSoundAssetManager::GetReferencedAssets(const FMetasoundAssetBase & InAssetBase) const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686889"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetReferencedPresetHierarchy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 292 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::GetReferencedPresetHierarchy(FMetasoundAssetBase & InAsset,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686890"></a>

## Metasound::Frontend::IMetaSoundAssetManager::GetRegistrationOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 296 · prototype

```
UE_INTERNAL Frontend::FMetaSoundAssetRegistrationOptions Metasound::Frontend::IMetaSoundAssetManager::GetRegistrationOptions() const
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686891"></a>

## Metasound::Frontend::IMetaSoundAssetManager::IsAssetClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 299 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::IsAssetClass(const FMetasoundFrontendClassMetadata & ClassMetadata) const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686892"></a>

## Metasound::Frontend::IMetaSoundAssetManager::IterateAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 302 · function

```
void Metasound::Frontend::IMetaSoundAssetManager::IterateAssets(TFunctionRef<void (const FMetaSoundAssetKey,const TArray<FTopLevelAssetPath> &)> Iter) const
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-686893"></a>

## Metasound::Frontend::IMetaSoundAssetManager::SetLogActiveAssetsOnShutdown

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 305 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::SetLogActiveAssetsOnShutdown(bool bLogActiveAssetsOnShutdown)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686894"></a>

## Metasound::Frontend::IMetaSoundAssetManager::TryGetAssetIDFromClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 308 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::TryGetAssetIDFromClassName(const FMetasoundFrontendClassName & InClassName,FGuid & OutGuid) const
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686895"></a>

## Metasound::Frontend::IMetaSoundAssetManager::TryLoadAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 311 · prototype

```
FMetasoundAssetBase * Metasound::Frontend::IMetaSoundAssetManager::TryLoadAsset(const FSoftObjectPath & InObjectPath) const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686896"></a>

## Metasound::Frontend::IMetaSoundAssetManager::TryLoadAssetFromKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 314 · prototype

```
FMetasoundAssetBase * Metasound::Frontend::IMetaSoundAssetManager::TryLoadAssetFromKey(const FMetaSoundAssetKey & InAssetKey) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686897"></a>

## Metasound::Frontend::IMetaSoundAssetManager::TryLoadReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 318 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::TryLoadReferencedAssets(const FMetasoundAssetBase & InAssetBase,TArray<FMetasoundAssetBase * > & OutReferencedAssets) const
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686898"></a>

## Metasound::Frontend::IMetaSoundAssetManager::ReassignClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 323 · prototype

```
bool Metasound::Frontend::IMetaSoundAssetManager::ReassignClassName(TScriptInterface<IMetaSoundDocumentInterface> DocInterface)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686899"></a>

## Metasound::Frontend::IMetaSoundAssetManager::RequestAsyncLoadReferencedAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 328 · function

```
void Metasound::Frontend::IMetaSoundAssetManager::RequestAsyncLoadReferencedAssets(FMetasoundAssetBase & InAssetBase,const TSet<FSoftObjectPath> * Paths=nullptr)
```

AST · строки 328–328

```
328 Пустое тело функции.
```

<a id="sym-686900"></a>

## Metasound::Frontend::IMetaSoundAssetManager::ReloadMetaSoundAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 332 · function

```
void Metasound::Frontend::IMetaSoundAssetManager::ReloadMetaSoundAssets() const
```

Передаёт управление ReregisterLoadedAssets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–332

```
332 Вызывает ReregisterLoadedAssets()
```

<a id="sym-686901"></a>

## Metasound::Frontend::IMetaSoundAssetManager::RemoveAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 335 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::RemoveAsset(const UObject & InObject)
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686902"></a>

## Metasound::Frontend::IMetaSoundAssetManager::RemoveAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 338 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::RemoveAsset(const FAssetData & InAssetData)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686903"></a>

## Metasound::Frontend::IMetaSoundAssetManager::RenameAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 341 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::RenameAsset(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686904"></a>

## Metasound::Frontend::IMetaSoundAssetManager::ReregisterLoadedAssets

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 345 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::ReregisterLoadedAssets() const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686905"></a>

## Metasound::Frontend::IMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 351 · prototype

```
FVersionAssetResults Metasound::Frontend::IMetaSoundAssetManager::SetAccessFlagsOnAssetsInFolders(const TArray<FString> & FolderPaths,EMetasoundFrontendClassAccessFlags Flags,bool bRecursePaths) const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686906"></a>

## Metasound::Frontend::IMetaSoundAssetManager::VersionAssetsInFolders

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 356 · prototype

```
FVersionAssetResults Metasound::Frontend::IMetaSoundAssetManager::VersionAssetsInFolders(const TArray<FString> & FolderPaths,bool bRecursePaths=true) const
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686907"></a>

## Metasound::Frontend::IMetaSoundAssetManager::WaitUntilAsyncLoadReferencedAssetsComplete

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 359 · prototype

```
void Metasound::Frontend::IMetaSoundAssetManager::WaitUntilAsyncLoadReferencedAssetsComplete(const FMetasoundAssetBase & InAssetBase)
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686908"></a>

## Metasound::Frontend::FMetaSoundAssetManagerBase::FMetaSoundAssetManagerBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 366 · prototype

```
UE_API Metasound::Frontend::FMetaSoundAssetManagerBase::FMetaSoundAssetManagerBase()
```

[Разбор связанной реализации](symbols-0683.md#sym-682712)

<a id="sym-686909"></a>

## Metasound::Frontend::FMetaSoundAssetManagerBase::~FMetaSoundAssetManagerBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 367 · prototype

```
Metasound::Frontend::FMetaSoundAssetManagerBase::~FMetaSoundAssetManagerBase()
```

Явное объявление · строки 367–367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686910"></a>

## Metasound::Frontend::FMetaSoundAssetManagerBase::GetTransactor

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManager.h, строка 369 · prototype

```
UE_API IMetaSoundAssetTransactor & Metasound::Frontend::FMetaSoundAssetManagerBase::GetTransactor()
```

[Разбор связанной реализации](symbols-0683.md#sym-682713)

<a id="sym-686911"></a>

## Metasound::Frontend::FAssetManagerTransaction::LexToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 27 · prototype

```
FString Metasound::Frontend::FAssetManagerTransaction::LexToString(ETransactionType InTransactionType)
```

Реализация для этой записи пока не установлена.

<a id="sym-686912"></a>

## Metasound::Frontend::FAssetManagerTransaction::FAssetManagerTransaction

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 29 · prototype

```
Metasound::Frontend::FAssetManagerTransaction::FAssetManagerTransaction(ETransactionType InType,const FMetaSoundAssetKey & InKey,FTimeType InTimestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-686913"></a>

## Metasound::Frontend::FAssetManagerTransaction::GetTransactionType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 31 · prototype

```
ETransactionType Metasound::Frontend::FAssetManagerTransaction::GetTransactionType() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682723)

<a id="sym-686914"></a>

## Metasound::Frontend::FAssetManagerTransaction::GetNodeRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 32 · prototype

```
FNodeClassRegistryKey Metasound::Frontend::FAssetManagerTransaction::GetNodeRegistryKey() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682724)

<a id="sym-686915"></a>

## Metasound::Frontend::FAssetManagerTransaction::GetTimestamp

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 33 · prototype

```
FTimeType Metasound::Frontend::FAssetManagerTransaction::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682725)

<a id="sym-686916"></a>

## Metasound::Frontend::IMetaSoundAssetTransactor::~IMetaSoundAssetTransactor

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 44 · prototype

```
Metasound::Frontend::IMetaSoundAssetTransactor::~IMetaSoundAssetTransactor()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686917"></a>

## Metasound::Frontend::IMetaSoundAssetTransactor::RegisterAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 46 · prototype

```
void Metasound::Frontend::IMetaSoundAssetTransactor::RegisterAsset(FMetaSoundAssetKey Key)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686918"></a>

## Metasound::Frontend::IMetaSoundAssetTransactor::UnregisterAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAssetManagerTransaction.h, строка 47 · prototype

```
void Metasound::Frontend::IMetaSoundAssetTransactor::UnregisterAsset(FMetaSoundAssetKey Key)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-686919"></a>

## Metasound::AutoConverterNodePrivate::GetInputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 34 · prototype

```
FVertexName Metasound::AutoConverterNodePrivate::GetInputName(const FConvertDataTypeInfo & InInfo)
```

[Разбор связанной реализации](symbols-0683.md#sym-682734)

<a id="sym-686920"></a>

## Metasound::AutoConverterNodePrivate::GetOutputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 36 · prototype

```
FVertexName Metasound::AutoConverterNodePrivate::GetOutputName(const FConvertDataTypeInfo & InInfo)
```

[Разбор связанной реализации](symbols-0683.md#sym-682735)

<a id="sym-686921"></a>

## Metasound::AutoConverterNodePrivate::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 38 · prototype

```
FVertexInterface Metasound::AutoConverterNodePrivate::CreateVertexInterface(const FConvertDataTypeInfo & InInfo)
```

[Разбор связанной реализации](symbols-0683.md#sym-682736)

<a id="sym-686922"></a>

## Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 40 · prototype

```
FNodeClassName Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassName(const FName & InFromDataType,const FName & InToDataType)
```

[Разбор связанной реализации](symbols-0683.md#sym-682737)

<a id="sym-686923"></a>

## Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassRegistryKey

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 41 · prototype

```
Frontend::FNodeClassRegistryKey Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeClassRegistryKey(const FName & InFromDataType,const FName & InToDataType)
```

[Разбор связанной реализации](symbols-0683.md#sym-682738)

<a id="sym-686924"></a>

## Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 42 · prototype

```
FNodeClassMetadata Metasound::AutoConverterNodePrivate::CreateAutoConverterNodeMetadata(const FConvertDataTypeInfo & InInfo)
```

[Разбор связанной реализации](symbols-0683.md#sym-682739)

<a id="sym-686925"></a>

## Metasound::AutoConverterNodePrivate::MakeConvertDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 45 · function

```
FConvertDataTypeInfo Metasound::AutoConverterNodePrivate::MakeConvertDataTypeInfo()
```

AST · строки 45–56

```
47 Возвращает FConvertDataTypeInfo { GetMetasoundDataTypeName<FromDataType>(), GetMetasoundDataTypeDisplayText<FromDataType>(), GetMetasoundDataTypeName<ToDataType>(), GetMetasoundDataTypeDisplayText<ToDataType>(), TEnumTraits<FromDataType>::bIsEnum, TEnumTraits<ToDataType>::bIsEnum }
```

<a id="sym-686926"></a>

## Metasound::TAutoConverterNode::GetInputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 82 · function

```
const FVertexName & Metasound::TAutoConverterNode::GetInputName()
```

Границы Ctags · строки 82–86

```
84 Объявляет — static const FVertexName InputName = GetMetasoundDataTypeName<FromDataType>();
85 Возвращает InputName
```

<a id="sym-686927"></a>

## Metasound::TAutoConverterNode::GetOutputName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 88 · function

```
const FVertexName & Metasound::TAutoConverterNode::GetOutputName()
```

Границы Ctags · строки 88–92

```
90 Объявляет — static const FVertexName OutputName = GetMetasoundDataTypeName<ToDataType>();
91 Возвращает OutputName
```

<a id="sym-686928"></a>

## Metasound::TAutoConverterNode::DeclareVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 94 · function

```
FVertexInterface Metasound::TAutoConverterNode::DeclareVertexInterface()
```

AST · строки 94–98

```
96 Объявляет — using namespace AutoConverterNodePrivate;
97 Возвращает CreateVertexInterface(MakeConvertDataTypeInfo<FromDataType, ToDataType>())
```

<a id="sym-686929"></a>

## Metasound::TAutoConverterNode::GetAutoConverterNodeMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 100 · function

```
const FNodeClassMetadata & Metasound::TAutoConverterNode::GetAutoConverterNodeMetadata()
```

Границы Ctags · строки 100–106

```
102 Объявляет — using namespace AutoConverterNodePrivate;
103 Объявляет — static const FNodeClassMetadata Info = CreateAutoConverterNodeMetadata(MakeConvertDataTypeInfo<FromDataType, ToDataType>());
105 Возвращает Info
```

<a id="sym-686930"></a>

## Metasound::TAutoConverterNode::FConverterOperator::FConverterOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 116 · function

```
Metasound::TAutoConverterNode::FConverterOperator::FConverterOperator(TDataReadReference<FromDataType> InFromDataReference,TDataWriteReference<ToDataType> InToDataReference)
```

AST · строки 116–121

```
117 Инициализирует — : FromData(InFromDataReference) , ToData(InToDataReference)
120 Вызывает Execute()
```

<a id="sym-686931"></a>

## Metasound::TAutoConverterNode::FConverterOperator::~FConverterOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 123 · prototype

```
Metasound::TAutoConverterNode::FConverterOperator::~FConverterOperator()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686932"></a>

## Metasound::TAutoConverterNode::FConverterOperator::BindInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 125 · function

```
void Metasound::TAutoConverterNode::FConverterOperator::BindInputs(FInputVertexInterfaceData & InVertexData)
```

AST · строки 125–128

```
127 Вызывает InVertexData.BindReadVertex(GetInputName(), FromData)
```

<a id="sym-686933"></a>

## Metasound::TAutoConverterNode::FConverterOperator::BindOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 130 · function

```
void Metasound::TAutoConverterNode::FConverterOperator::BindOutputs(FOutputVertexInterfaceData & InVertexData)
```

AST · строки 130–133

```
132 Вызывает InVertexData.BindReadVertex(GetOutputName(), ToData)
```

<a id="sym-686934"></a>

## Metasound::TAutoConverterNode::FConverterOperator::Execute

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 135 · function

```
void Metasound::TAutoConverterNode::FConverterOperator::Execute()
```

AST · строки 135–179

```
138 Если (TIsAutoConvertible<FromDataType, ToDataType>::bIsEnumToIntConversion)
141   Объявляет — typename TEnumTraits<FromDataType>::InnerType InnerEnum = static_cast<typename TEnumTraits<FromDataType>::InnerType>(*FromData);
142   Записывает в *ToData значение static_cast<ToDataType>(InnerEnum)
145 Иначе
145   Если (TIsAutoConvertible<FromDataType, ToDataType>::bIsIntToEnumConversion)
147     Объявляет — const int32 FromInt = *FromData;
149     Объявляет — typename TEnumTraits<ToDataType>::InnerType InnerEnum = static_cast<typename TEnumTraits<ToDataType>::InnerType>(FromInt);
152     Если (FromInt != PreviousIntValueForEnumConversion)
154       Записывает в PreviousIntValueForEnumConversion значение FromInt
155       Записывает в bHasLoggedInvalidEnum значение false
159     Объявляет — TOptional<FName> EnumName = ToDataType::ToName(InnerEnum);
160     Если (!EnumName.IsSet())
162       Если (!bHasLoggedInvalidEnum)
164         Вызывает UE_LOGF(LogMetaSound, Warning, "Cannot convert int32 value '%d' to enum type '%ls'. No valid corresponding enum value exists, so returning enum default value instead.", FromInt, *GetMetasoundDataTypeDisplayText<ToDataType>().ToString())
165         Записывает в bHasLoggedInvalidEnum значение true
167       Записывает в *ToData значение static_cast<ToDataType>(TEnumTraits<ToDataType>::DefaultValue)
169     Иначе
172       Записывает в *ToData значение static_cast<ToDataType>(InnerEnum)
175   Иначе
177     Записывает в *ToData значение static_cast<ToDataType>(*FromData)
```

<a id="sym-686935"></a>

## Metasound::TAutoConverterNode::FConverterOperator::Reset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 181 · function

```
void Metasound::TAutoConverterNode::FConverterOperator::Reset(const IOperator::FResetParams & InParams)
```

AST · строки 181–186

```
183 Записывает в PreviousIntValueForEnumConversion значение 0
184 Записывает в bHasLoggedInvalidEnum значение false
185 Вызывает Execute()
```

<a id="sym-686936"></a>

## Metasound::TAutoConverterNode::FCoverterOperatorFactory::FCoverterOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 204 · prototype

```
Metasound::TAutoConverterNode::FCoverterOperatorFactory::FCoverterOperatorFactory()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686937"></a>

## Metasound::TAutoConverterNode::FCoverterOperatorFactory::CreateOperator

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 206 · function

```
TUniquePtr<IOperator> Metasound::TAutoConverterNode::FCoverterOperatorFactory::CreateOperator(const FBuildOperatorParams & InParams,FBuildResults & OutResults)
```

AST · строки 206–212

```
208 Объявляет — TDataWriteReference<ToDataType> WriteReference = TDataWriteReferenceFactory<ToDataType>::CreateExplicitArgs(InParams.OperatorSettings);
209 Объявляет — TDataReadReference<FromDataType> ReadReference = InParams.InputData.GetOrCreateDefaultDataReadReference<FromDataType>(GetInputName(), InParams.OperatorSettings);
211 Возвращает MakeUnique<FConverterOperator>(MoveTemp(ReadReference), MoveTemp(WriteReference))
```

<a id="sym-686938"></a>

## Metasound::TAutoConverterNode::TAutoConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 217 · function

```
Metasound::TAutoConverterNode::TAutoConverterNode(const FNodeInitData & InInitData)
```

AST · строки 217–220

```
218 Инициализирует — : TAutoConverterNode(FNodeData(InInitData.InstanceName, InInitData.InstanceID, DeclareVertexInterface()), MakeShared<const FNodeClassMetadata>(GetAutoConverterNodeMetadata()))
219 Пустое тело функции.
```

<a id="sym-686939"></a>

## Metasound::TAutoConverterNode::TAutoConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 222 · function

```
Metasound::TAutoConverterNode::TAutoConverterNode(FNodeData InNodeData,TSharedRef<const FNodeClassMetadata> InClassMetadata)
```

AST · строки 222–226

```
223 Инициализирует — : FBasicNode(MoveTemp(InNodeData), MoveTemp(InClassMetadata)) , Factory(MakeOperatorFactoryRef<FCoverterOperatorFactory>())
225 Пустое тело функции.
```

<a id="sym-686940"></a>

## Metasound::TAutoConverterNode::~TAutoConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 228 · prototype

```
Metasound::TAutoConverterNode::~TAutoConverterNode()
```

Явное объявление · строки 228–228

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-686941"></a>

## Metasound::TAutoConverterNode::GetDefaultOperatorFactory

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundAutoConverterNode.h, строка 230 · function

```
FOperatorFactorySharedRef Metasound::TAutoConverterNode::GetDefaultOperatorFactory() const
```

AST · строки 230–233

```
232 Возвращает Factory
```

<a id="sym-686942"></a>

## Metasound::LoadChannelAgnosticDataSchemas

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticDataSchemas.h, строка 12 · prototype

```
Metasound::LoadChannelAgnosticDataSchemas(const FString & InContentPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-686943"></a>

## Metasound::UnloadChannelAgnosticDataSchemas

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticDataSchemas.h, строка 15 · prototype

```
UE_EXPERIMENTAL (5.8,"Channel Angostic Types are Experimental")void Metasound::UnloadChannelAgnosticDataSchemas(const TArray<FName> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-686944"></a>

## Metasound::AddNamespaceToName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticDataSchemas.h, строка 19 · prototype

```
Metasound::AddNamespaceToName(const FName InDatatype,const FName InNamespace)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 931](symbols-0683.md#sym-682814)

<a id="sym-686945"></a>

## Metasound::AddCatNamespaceToName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticDataSchemas.h, строка 22 · prototype

```
Metasound::AddCatNamespaceToName(const FName InDatatype)
```

Реализация для этой записи пока не установлена.

<a id="sym-686946"></a>

## Metasound::FChannelAgnosticType::GetRegisteredTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 19 · function

```
FName Metasound::FChannelAgnosticType::GetRegisteredTypeName()
```

AST · строки 19–23

```
21 Объявляет — static const FName Name("Cat");
22 Возвращает Name
```

<a id="sym-686947"></a>

## Metasound::FChannelAgnosticType::GetDataTypeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 28 · function

```
PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS const FName & Metasound::FChannelAgnosticType::GetDataTypeName() const
```

Границы Ctags · строки 28–28

```
28 Возвращает GetType().GetName()
```

<a id="sym-686948"></a>

## Metasound::FChannelAgnosticType::GetDataTypeId

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 29 · function

```
const void * Metasound::FChannelAgnosticType::GetDataTypeId() const
```

AST · строки 29–29

```
29 Возвращает &GetType()
```

<a id="sym-686949"></a>

## Metasound::FChannelAgnosticType::CreateWriteReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 33 · prototype

```
Metasound::FChannelAgnosticType::CreateWriteReference(const FName InDerivedType,const FOperatorSettings & InOpSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-686950"></a>

## Metasound::FChannelAgnosticType::GetCatDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 35 · prototype

```
UE_API FName Metasound::FChannelAgnosticType::GetCatDefaultCatFormat()
```

[Разбор связанной реализации](symbols-0683.md#sym-682816)

<a id="sym-686951"></a>

## Metasound::FChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 37 · prototype

```
UE_API TSharedRef<FChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType=GetCatDefaultCatFormat ())
```

[Разбор связанной реализации](symbols-0683.md#sym-682817)

<a id="sym-686952"></a>

## Metasound::FChannelAgnosticType::FChannelAgnosticType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 42 · prototype

```
UE_API Metasound::FChannelAgnosticType::FChannelAgnosticType(const int32 InNumFramesPerBlock,const FName & InChannelTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682827)

<a id="sym-686953"></a>

## Metasound::FChannelAgnosticType::FChannelAgnosticType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 43 · prototype

```
UE_API Metasound::FChannelAgnosticType::FChannelAgnosticType(const FOperatorSettings & InSettings,const FName & InChannelTypeName)
```

[Разбор связанной реализации](symbols-0683.md#sym-682825)

<a id="sym-686954"></a>

## Metasound::FDiscreteChannelAgnosticType::UE_NONCOPYABLE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 51 · function

```
Metasound::FDiscreteChannelAgnosticType::UE_NONCOPYABLE(FDiscreteChannelAgnosticType)
```

Границы Ctags · строки 51–57

```
55 Объявляет — static const FName Name("Cat:Discrete");
56 Возвращает Name
```

<a id="sym-686955"></a>

## Metasound::FDiscreteChannelAgnosticType::CreateWriteReference

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 61 · prototype

```
Metasound::FDiscreteChannelAgnosticType::CreateWriteReference(const FName InDerivedType,const FOperatorSettings & InOpSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-686956"></a>

## Metasound::FDiscreteChannelAgnosticType::GetDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 63 · prototype

```
UE_API FName Metasound::FDiscreteChannelAgnosticType::GetDefaultCatFormat()
```

[Разбор связанной реализации](symbols-0683.md#sym-682823)

<a id="sym-686957"></a>

## Metasound::FDiscreteChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 66 · prototype

```
UE_API TSharedRef<FDiscreteChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FDiscreteChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType=GetDefaultCatFormat ())
```

[Разбор связанной реализации](symbols-0683.md#sym-682818)

Комментарий исходника

```
Factory function for the default case.
```

<a id="sym-686958"></a>

## Metasound::FDiscreteChannelAgnosticType::FDiscreteChannelAgnosticType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 72 · function

```
Metasound::FDiscreteChannelAgnosticType::FDiscreteChannelAgnosticType(const FOperatorSettings & InSettings,const FName InDerivedType)
```

AST · строки 72–73

```
73 Инициализирует — : Super(InSettings, InDerivedType)
73 Пустое тело функции.
```

<a id="sym-686959"></a>

## Metasound::FSoundfieldChannelAgnosticType::UE_NONCOPYABLE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 78 · function

```
Metasound::FSoundfieldChannelAgnosticType::UE_NONCOPYABLE(FSoundfieldChannelAgnosticType)
```

Границы Ctags · строки 78–84

```
82 Объявляет — static const FName Name("Cat:Soundfield");
83 Возвращает Name
```

<a id="sym-686960"></a>

## Metasound::FSoundfieldChannelAgnosticType::GetDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 87 · prototype

```
UE_API FName Metasound::FSoundfieldChannelAgnosticType::GetDefaultCatFormat()
```

[Разбор связанной реализации](symbols-0683.md#sym-682821)

<a id="sym-686961"></a>

## Metasound::FSoundfieldChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 88 · prototype

```
UE_API TSharedRef<FSoundfieldChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FSoundfieldChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType=GetDefaultCatFormat ())
```

[Разбор связанной реализации](symbols-0683.md#sym-682820)

<a id="sym-686962"></a>

## Metasound::FSoundfieldChannelAgnosticType::FSoundfieldChannelAgnosticType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 91 · function

```
Metasound::FSoundfieldChannelAgnosticType::FSoundfieldChannelAgnosticType(const FOperatorSettings & InSettings,const FName InDerivedType)
```

AST · строки 91–93

```
92 Инициализирует — : Super(InSettings, InDerivedType)
93 Пустое тело функции.
```

<a id="sym-686963"></a>

## Metasound::FCompositeChannelAgnosticType::UE_NONCOPYABLE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 101 · function

```
Metasound::FCompositeChannelAgnosticType::UE_NONCOPYABLE(FCompositeChannelAgnosticType)
```

Границы Ctags · строки 101–107

```
105 Объявляет — static const FName Name("Cat:Composite");
106 Возвращает Name
```

<a id="sym-686964"></a>

## Metasound::FCompositeChannelAgnosticType::GetDefaultCatFormat

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 110 · prototype

```
UE_API FName Metasound::FCompositeChannelAgnosticType::GetDefaultCatFormat()
```

[Разбор связанной реализации](symbols-0683.md#sym-682822)

<a id="sym-686965"></a>

## Metasound::FCompositeChannelAgnosticType::CreateNew

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 111 · prototype

```
UE_API TSharedRef<FCompositeChannelAgnosticType,ESPMode::NotThreadSafe> Metasound::FCompositeChannelAgnosticType::CreateNew(const FOperatorSettings & InSettings,const FName InDerivedType=GetDefaultCatFormat ())
```

[Разбор связанной реализации](symbols-0683.md#sym-682819)

<a id="sym-686966"></a>

## Metasound::FCompositeChannelAgnosticType::FCompositeChannelAgnosticType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 113 · function

```
Metasound::FCompositeChannelAgnosticType::FCompositeChannelAgnosticType(const FOperatorSettings & InSettings,const FName InDerivedType)
```

AST · строки 113–115

```
114 Инициализирует — : Super(InSettings, InDerivedType)
115 Пустое тело функции.
```

<a id="sym-686967"></a>

## Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 126 · prototype

```
Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES(Metasound::FChannelAgnosticType,UE_API,FChannelAgnosticTypeTypeInfo,FChannelAgnosticTypeReadRef,FChannelAgnosticTypeWriteRef)
```

[Одноимённые определения макроса](macros.md#macro-331)

Комментарий исходника

```
Declare Metasound Data reference Types.
```

<a id="sym-686968"></a>

## Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 127 · prototype

```
Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES(Metasound::FCompositeChannelAgnosticType,UE_API,FCompositeChannelAgnosticTypeTypeInfo,FCompositeChannelAgnosticTypeReadRef,FCompositeChannelAgnosticTypeWriteRef)
```

[Одноимённые определения макроса](macros.md#macro-331)

<a id="sym-686969"></a>

## Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 128 · prototype

```
Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES(Metasound::FDiscreteChannelAgnosticType,UE_API,FDiscreteChannelAgnosticTypeTypeInfo,FDiscreteChannelAgnosticTypeReadRef,FDiscreteChannelAgnosticTypeWriteRef)
```

[Одноимённые определения макроса](macros.md#macro-331)

<a id="sym-686970"></a>

## Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 129 · prototype

```
Metasound::DECLARE_METASOUND_DATA_REFERENCE_TYPES(Metasound::FSoundfieldChannelAgnosticType,UE_API,FSoundfieldChannelAgnosticTypeTypeInfo,FSoundfieldChannelAgnosticTypeReadRef,FSoundChannelAgnosticTypeWriteRef)
```

[Одноимённые определения макроса](macros.md#macro-331)

<a id="sym-686971"></a>

## Metasound::DECLARE_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 132 · prototype

```
Metasound::DECLARE_METASOUND_POLY_TYPE(Metasound::FChannelAgnosticType,void,true)
```

[Одноимённые определения макроса](macros.md#macro-334)

Комментарий исходника

```
Declare Polymorphic DataTypes.
```

<a id="sym-686972"></a>

## Metasound::DECLARE_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 133 · prototype

```
Metasound::DECLARE_METASOUND_POLY_TYPE(Metasound::FCompositeChannelAgnosticType,Metasound::FChannelAgnosticType,true)
```

[Одноимённые определения макроса](macros.md#macro-334)

<a id="sym-686973"></a>

## Metasound::DECLARE_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 134 · prototype

```
Metasound::DECLARE_METASOUND_POLY_TYPE(Metasound::FDiscreteChannelAgnosticType,Metasound::FChannelAgnosticType,true)
```

[Одноимённые определения макроса](macros.md#macro-334)

<a id="sym-686974"></a>

## Metasound::DECLARE_METASOUND_POLY_TYPE

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 135 · prototype

```
Metasound::DECLARE_METASOUND_POLY_TYPE(Metasound::FSoundfieldChannelAgnosticType,Metasound::FChannelAgnosticType,true)
```

[Одноимённые определения макроса](macros.md#macro-334)

<a id="sym-686975"></a>

## Metasound::IsExperimentalPluginEnabled

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundChannelAgnosticType.h, строка 144 · prototype

```
UE_API bool Metasound::IsExperimentalPluginEnabled()
```

[Разбор связанной реализации](symbols-0683.md#sym-682833)

Комментарий исходника

```
Public helper.
```

<a id="sym-686976"></a>

## RegisterConversionNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundConverterNodeRegistrationMacro.h, строка 19 · function

```
bool RegisterConversionNode(const Metasound::FVertexName & FromPin,const Metasound::FVertexName & ToPin,const Metasound::FNodeClassMetadata & InNodeMetadata)
```

AST с фрагментами · строки 19–49

```
21 Операция — using FConverterNodeRegistryKey = ::Metasound::Frontend::FConverterNodeRegistryKey;
22 Операция — using FConverterNodeInfo = ::Metasound::Frontend::FConverterNodeInfo;
26 Объявляет — static bool bAlreadyRegisteredThisConverter = false;
27 Если (bAlreadyRegisteredThisConverter)
29   Вызывает UE_LOGF(LogMetaSound, Error, "Tried to call REGISTER_METASOUND_CONVERTER twice with the same class. ignoring the second call. Likely because REGISTER_METASOUND_CONVERTER is in a header that's used in multiple modules. Consider moving it to a private header or cpp file.")
30   Возвращает false
33 Записывает в bAlreadyRegisteredThisConverter значение true
36 Объявляет — FName FromType = ::Metasound::TDataReferenceTypeInfo<TFromType>::TypeName;
37 Объявляет — FName ToType = ::Metasound::TDataReferenceTypeInfo<TToType>::TypeName;
39 Объявляет — FConverterNodeRegistryKey RegistryKey = { FromType, ToType };
41 Объявляет — FConverterNodeInfo ConverterNodeInfo = { FromPin, ToPin, Metasound::Frontend::FNodeRegistryKey(InNodeMetadata) };
48 Возвращает FMetasoundFrontendRegistryContainer::Get()->RegisterConversionNode(RegistryKey, ConverterNodeInfo)
```

<a id="sym-686977"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::RegisterSendAndReceiveNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 106 · function

```
void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::RegisterSendAndReceiveNodes(const FModuleInfo & InModuleInfo)
```

AST · строки 106–113

```
108 Если (TIsTransmittable<TDataType>::Value && TEnableTransmissionNodeRegistration<TDataType>::Value)
110   Вызывает RegisterNode<Metasound::TSendNode<TDataType>>(InModuleInfo)
111   Вызывает RegisterNode<Metasound::TReceiveNode<TDataType>>(InModuleInfo)
```

<a id="sym-686978"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterSendAndReceiveNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 118 · prototype

```
UE_INTERNAL UE_API void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterSendAndReceiveNodes(const FName & InDataTypeName,const FModuleInfo & InModuleInfo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 233](symbols-0683.md#sym-682866)

<a id="sym-686979"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::RegisterAutoConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 122 · function

```
void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::RegisterAutoConverterNode(INodeClassRegistry & InRegistry,const FModuleInfo & InModuleInfo)
```

AST · строки 122–149

```
124 Если (TIsAutoConvertible<TFromDataType, TToDataType>::Value && TEnableAutoConverterNodeRegistration<TFromDataType, TToDataType>::Value && !std::is_same<TFromDataType, TToDataType>::value)
126   Объявляет — using namespace AutoConverterNodePrivate;
128   Объявляет — const FName& FromDataTypeName = GetMetasoundDataTypeName<TFromDataType>();
129   Объявляет — const FName& ToDataTypeName = GetMetasoundDataTypeName<TToDataType>();
131   Объявляет — FConvertDataTypeInfo ConvertInfo = MakeConvertDataTypeInfo<TFromDataType, TToDataType>();
132   Объявляет — const FNodeClassMetadata Metadata = CreateAutoConverterNodeMetadata(ConvertInfo);
133   Объявляет — const Metasound::Frontend::FNodeClassRegistryKey Key{Metadata};
135   Если (!InRegistry.IsNodeRegistered(Key))
137     Операция — using FConverterNode = Metasound::TAutoConverterNode<TFromDataType, TToDataType>;
138     Вызывает RegisterNode<FConverterNode>(Metadata, InModuleInfo)
140     Объявляет — FConverterNodeInfo ConverterNodeInfo { FConverterNode::GetInputName(), FConverterNode::GetOutputName(), FNodeClassRegistryKey{Metadata} };
146     Вызывает InRegistry.RegisterConversionNode(FConverterNodeClassRegistryKey{FromDataTypeName, ToDataTypeName}, ConverterNodeInfo)
```

<a id="sym-686980"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 153 · prototype

```
UE_INTERNAL UE_API void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNode(INodeClassRegistry & InRegistry,const FName & InFromDataTypeName,const FName & InToDataTypeName,const FModuleInfo & InModuleInfo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 30](symbols-0683.md#sym-682837)

<a id="sym-686981"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::RegisterAutoConverterNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 157 · function

```
void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::RegisterAutoConverterNodes(const FModuleInfo & InModuleInfo)
```

AST · строки 157–171

```
159 Объявляет — INodeClassRegistry& Registry = INodeClassRegistry::GetChecked();
161 Вызывает RegisterAutoConverterNode<bool, TDataType>(Registry, InModuleInfo)
162 Вызывает RegisterAutoConverterNode<int32, TDataType>(Registry, InModuleInfo)
163 Вызывает RegisterAutoConverterNode<float, TDataType>(Registry, InModuleInfo)
164 Вызывает RegisterAutoConverterNode<FString, TDataType>(Registry, InModuleInfo)
167 Вызывает RegisterAutoConverterNode<TDataType, bool>(Registry, InModuleInfo)
168 Вызывает RegisterAutoConverterNode<TDataType, int32>(Registry, InModuleInfo)
169 Вызывает RegisterAutoConverterNode<TDataType, float>(Registry, InModuleInfo)
170 Вызывает RegisterAutoConverterNode<TDataType, FString>(Registry, InModuleInfo)
```

<a id="sym-686982"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 175 · prototype

```
UE_INTERNAL UE_API void Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::UnregisterAutoConverterNodes(const FName & InDataTypeName,const FModuleInfo & InModuleInfo)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 234](symbols-0683.md#sym-682866)

<a id="sym-686983"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::CreateDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 184 · function

```
Frontend::FDataTypeRegistryInfo Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::CreateDataTypeInfo()
```

AST · строки 184–236

```
186 Объявляет — Frontend::FDataTypeRegistryInfo RegistryInfo;
188 Записывает в RegistryInfo.DataTypeName значение GetMetasoundDataTypeName<TDataType>()
189 Записывает в RegistryInfo.DataTypeDisplayText значение GetMetasoundDataTypeDisplayText<TDataType>()
190 Записывает в RegistryInfo.PreferredLiteralType значение PreferredArgType
192 Записывает в RegistryInfo.bIsParsable значение TLiteralTraits<TDataType>::bIsParsableFromAnyLiteralType
193 Записывает в RegistryInfo.bIsArrayParseable значение TLiteralTraits<TDataType>::bIsParseableFromAnyArrayLiteralType
195 Записывает в RegistryInfo.bIsArrayType значение TIsArrayType<TDataType>::Value
197 Записывает в RegistryInfo.bIsDefaultParsable значение TIsParsable<TDataType, FLiteral::FNone>::Value
198 Записывает в RegistryInfo.bIsBoolParsable значение TIsParsable<TDataType, bool>::Value
199 Записывает в RegistryInfo.bIsIntParsable значение TIsParsable<TDataType, int32>::Value
200 Записывает в RegistryInfo.bIsFloatParsable значение TIsParsable<TDataType, float>::Value
201 Записывает в RegistryInfo.bIsStringParsable значение TIsParsable<TDataType, FString>::Value
202 Записывает в RegistryInfo.bIsProxyParsable значение TIsParsable<TDataType, const TSharedPtr<Audio::IProxyData>&>::Value
204 Записывает в RegistryInfo.bIsUniquePtrProxyParsable_DEPRECATED значение TIsParsable<TDataType, const TUniquePtr<Audio::IProxyData>&>::Value
206 Записывает в RegistryInfo.bIsDefaultArrayParsable значение TIsParsable<TDataType, TArray<FLiteral::FNone>>::Value
207 Записывает в RegistryInfo.bIsBoolArrayParsable значение TIsParsable<TDataType, TArray<bool>>::Value
208 Записывает в RegistryInfo.bIsIntArrayParsable значение TIsParsable<TDataType, TArray<int32>>::Value
209 Записывает в RegistryInfo.bIsFloatArrayParsable значение TIsParsable<TDataType, TArray<float>>::Value
210 Записывает в RegistryInfo.bIsStringArrayParsable значение TIsParsable<TDataType, TArray<FString>>::Value
211 Записывает в RegistryInfo.bIsProxyArrayParsable значение TIsParsable<TDataType, const TArray<TSharedPtr<Audio::IProxyData>>& >::Value
213 Записывает в RegistryInfo.bIsUniquePtrProxyArrayParsable_DEPRECATED значение TIsParsable<TDataType, const TArray<TUniquePtr<Audio::IProxyData>>& >::Value
215 Записывает в RegistryInfo.bIsEnum значение TEnumTraits<TDataType>::bIsEnum
216 Записывает в RegistryInfo.bIsExplicit значение TIsExplicit<TDataType>::Value
217 Записывает в RegistryInfo.bIsVariable значение TIsVariable<TDataType>::Value
218 Записывает в RegistryInfo.bIsTransmittable значение TIsTransmittable<TDataType>::Value
219 Записывает в RegistryInfo.bIsConstructorType значение TIsConstructorVertexSupported<TDataType>::Value
221 Если (std::is_base_of<UObject, UClassToUse>::value)
223   Записывает в RegistryInfo.ProxyGeneratorClass значение UClassToUse::StaticClass()
225 Иначе
227   Операция — static_assert(std::is_same<UClassToUse, void>::value, "Only UObject derived classes can supply proxy interfaces.");
228   Записывает в RegistryInfo.ProxyGeneratorClass значение nullptr
231 Операция — using Base = typename TPolymorphicTraits<TDataType>::BaseType;
232 Записывает в RegistryInfo.bIsPolymorphic значение TPolymorphicTraits<TDataType>::bIsPolymorphic
233 Записывает в RegistryInfo.bIsAbstract значение TPolymorphicTraits<TDataType>::bIsAbstract
234 Записывает в RegistryInfo.ParentDataTypeName значение GetMetasoundDataTypeName<Base>()
235 Возвращает RegistryInfo
```

<a id="sym-686984"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 248 · function

```
TSharedPtr<Frontend::IEnumDataTypeInterface> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface()
```

AST · строки 248–294

```
250 Объявляет — TSharedPtr<Frontend::IEnumDataTypeInterface> EnumInterfacePtr;
252 Операция — using FEnumTraits = TEnumTraits<TDataType>;
255 Если (FEnumTraits::bIsEnum)
257   Операция — using InnerType = typename FEnumTraits::InnerType;
258   Операция — using FStringHelper = TEnumStringHelper<InnerType>;
260   Операция — struct FEnumHandler : Metasound::Frontend::IEnumDataTypeInterface { FName GetNamespace() const override { return FStringHelper::GetNamespace(); } int32 GetDefaultValue() const override { return static_cast<int32>(TEnumTraits<TDataType>::DefaultValue); } const TArray<FGenericInt32Entry>& GetAllEntries() const override { auto BuildIntEntries = []() { // Convert to int32 representation TArray<FGenericInt32Entry> IntEntries; IntEntries.Reserve(FStringHelper::GetAllEntries().Num()); for (const TEnumEntry<InnerType>& i : FStringHelper::GetAllEntries()) { IntEntries.Emplace(i); } return IntEntries; }; static const TArray<FGenericInt32Entry> IntEntries = BuildIntEntries(); return IntEntries; } }
290   Записывает в EnumInterfacePtr значение MakeShared<FEnumHandler>()
293 Возвращает EnumInterfacePtr
```

<a id="sym-686985"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetNamespace

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 262 · function

```
FName Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetNamespace() const
```

Возвращает результат FStringHelper::GetNamespace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FStringHelper::GetNamespace()
```

<a id="sym-686986"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetDefaultValue

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 267 · function

```
int32 Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetDefaultValue() const
```

AST · строки 267–270

```
269 Возвращает static_cast<int32>(TEnumTraits<TDataType>::DefaultValue)
```

<a id="sym-686987"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetAllEntries

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 272 · function

```
const TArray<FGenericInt32Entry> & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetAllEntries() const
```

Границы Ctags · строки 272–287

```
274 Объявляет — auto BuildIntEntries = []() { // Convert to int32 representation TArray<FGenericInt32Entry> IntEntries; IntEntries.Reserve(FStringHelper::GetAllEntries().Num()); for (const TEnumEntry<InnerType>& i : FStringHelper::GetAllEntries()) { IntEntries.Emplace(i); } return IntEntries; };
285 Объявляет — static const TArray<FGenericInt32Entry> IntEntries = BuildIntEntries();
286 Возвращает IntEntries
```

<a id="sym-686988"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetAllEntries::__anon632cc6840102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 275 · function

```
Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::GetEnumDataTypeInterface::FEnumHandler::GetAllEntries::__anon632cc6840102()
```

Лямбда AST · строки 275–284

```
274 Захват лямбды — []
277 Объявляет — TArray<FGenericInt32Entry> IntEntries;
278 Вызывает IntEntries.Reserve(FStringHelper::GetAllEntries().Num())
279 Перебор — for (const TEnumEntry<InnerType>& i : FStringHelper::GetAllEntries())
281   Вызывает IntEntries.Emplace(i)
283 Возвращает IntEntries
```

<a id="sym-686989"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::FDataTypeRegistryEntryBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 306 · prototype

```
UE_API Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::FDataTypeRegistryEntryBase(const Frontend::FDataTypeRegistryInfo & Info,const TSharedPtr<Frontend::IEnumDataTypeInterface> & EnumInterface)
```

[Разбор связанной реализации](symbols-0683.md#sym-682838)

<a id="sym-686990"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::~FDataTypeRegistryEntryBase

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 307 · prototype

```
UE_API Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::~FDataTypeRegistryEntryBase()
```

[Разбор связанной реализации](symbols-0683.md#sym-682839)

<a id="sym-686991"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetDataTypeInfo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 309 · prototype

```
UE_API const Frontend::FDataTypeRegistryInfo & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetDataTypeInfo() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682840)

<a id="sym-686992"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetEnumInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 310 · prototype

```
UE_API TSharedPtr<const Frontend::IEnumDataTypeInterface> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetEnumInterface() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682841)

<a id="sym-686993"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetPolymorphicInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 311 · prototype

```
UE_API TSharedPtr<IPolymorphicDataTypeInterface> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetPolymorphicInterface() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682842)

<a id="sym-686994"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 312 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendInputClass() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682843)

<a id="sym-686995"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetInputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 313 · prototype

```
UE_API TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetInputClassMetadata() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682844)

<a id="sym-686996"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendConstructorInputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 314 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendConstructorInputClass() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682845)

<a id="sym-686997"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetConstructorInputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 315 · prototype

```
UE_API TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetConstructorInputClassMetadata() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682846)

<a id="sym-686998"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendLiteralClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 316 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendLiteralClass() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682847)

<a id="sym-686999"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendOutputClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 317 · prototype

```
UE_API const FMetasoundFrontendClass & Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetFrontendOutputClass() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682848)

<a id="sym-687000"></a>

## Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetOutputClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Public/MetasoundDataTypeRegistrationMacro.h, строка 318 · prototype

```
UE_API TSharedPtr<const FNodeClassMetadata> Metasound::Frontend::MetasoundDataTypeRegistrationPrivate::FDataTypeRegistryEntryBase::GetOutputClassMetadata() const
```

[Разбор связанной реализации](symbols-0683.md#sym-682849)

