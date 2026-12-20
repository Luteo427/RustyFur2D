# Записи 684001–685000

[По модулям](README.md) · [Предыдущий том](symbols-0684.md) · [Следующий том](symbols-0686.md)

<a id="sym-684001"></a>

## Metasound::Frontend::FDocumentController::FindDependencyWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 223 · function

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindDependencyWithID(FGuid InClassID) const
```

Возвращает результат DocumentPtr.GetDependencyWithID с аргументами InClassID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает DocumentPtr.GetDependencyWithID(InClassID)
```

<a id="sym-684002"></a>

## Metasound::Frontend::FDocumentController::FindSubgraphWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 228 · function

```
FConstGraphClassAccessPtr Metasound::Frontend::FDocumentController::FindSubgraphWithID(FGuid InClassID) const
```

Возвращает результат DocumentPtr.GetSubgraphWithID с аргументами InClassID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает DocumentPtr.GetSubgraphWithID(InClassID)
```

<a id="sym-684003"></a>

## Metasound::Frontend::FDocumentController::FindClassWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 233 · function

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindClassWithID(FGuid InClassID) const
```

AST · строки 233–243

```
235 Объявляет — FConstClassAccessPtr MetasoundClass = FindDependencyWithID(InClassID);
237 Если (nullptr == MetasoundClass.Get())
239   Записывает в MetasoundClass значение FindSubgraphWithID(InClassID)
242 Возвращает MetasoundClass
```

<a id="sym-684004"></a>

## Metasound::Frontend::FDocumentController::SetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 245 · function

```
void Metasound::Frontend::FDocumentController::SetMetadata(const FMetasoundFrontendDocumentMetadata & InMetadata)
```

AST · строки 245–251

```
247 Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
249   Записывает в Document->Metadata значение InMetadata
```

<a id="sym-684005"></a>

## Metasound::Frontend::FDocumentController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 253 · function

```
const FMetasoundFrontendDocumentMetadata & Metasound::Frontend::FDocumentController::GetMetadata() const
```

Границы Ctags · строки 253–261

```
255 Если (const FMetasoundFrontendDocument* Document = DocumentPtr.Get())
257   Возвращает Document->Metadata
260 Возвращает Invalid::GetInvalidDocumentMetadata()
```

<a id="sym-684006"></a>

## Metasound::Frontend::FDocumentController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 263 · function

```
FMetasoundFrontendDocumentMetadata * Metasound::Frontend::FDocumentController::GetMetadata()
```

AST · строки 263–271

```
265 Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
267   Возвращает &Document->Metadata
270 Возвращает nullptr
```

<a id="sym-684007"></a>

## Metasound::Frontend::FDocumentController::FindClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 273 · function

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindClass(const FNodeRegistryKey & InKey) const
```

Возвращает результат DocumentPtr.GetClassWithRegistryKey с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает DocumentPtr.GetClassWithRegistryKey(InKey)
```

<a id="sym-684008"></a>

## Metasound::Frontend::FDocumentController::FindOrAddClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 278 · function

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindOrAddClass(const FNodeRegistryKey & InKey,bool bInRefreshFromRegistry)
```

AST · строки 278–333

```
280 Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
282   Объявляет — FClassAccessPtr ClassPtr = DocumentPtr.GetClassWithRegistryKey(InKey);
284   Объявляет — auto AddClass = [this, InKey, Document](FMetasoundFrontendClass&& NewClassDescription, const FGuid& NewClassID) { FConstClassAccessPtr NewClassPtr; // Cannot add a subgraph using this method because dependencies // of external graph are not added in this method. check(EMetasoundFrontendClassType::Graph != NewClassDescription.Metadata.GetType()); NewClassDescription.ID = NewClassID; Document->Dependencies.Add(MoveTemp(NewClassDescription)); NewClassPtr = FindClass(InKey); return NewClassPtr; };
299   Если (FMetasoundFrontendClass* MetasoundClass = ClassPtr.Get())
302     Если (MetasoundClass->Metadata.GetType() == EMetasoundFrontendClassType::Template || MetasoundClass->Metadata.GetType() == EMetasoundFrontendClassType::External)
308       Объявляет — FMetasoundFrontendClass NewClass = GenerateClass(InKey);
309       Если (NewClass.Metadata.GetVersion().Major != MetasoundClass->Metadata.GetVersion().Major)
311         Объявляет — const FGuid ClassId = FDocumentIDGenerator::Get().CreateClassID(*Document);
312         Возвращает AddClass(MoveTemp(NewClass), ClassId)
316     Если (bInRefreshFromRegistry)
318       Объявляет — FGuid ClassID = MetasoundClass->ID;
319       Записывает в *MetasoundClass значение GenerateClass(InKey)
320       Записывает в MetasoundClass->ID значение ClassID
321       Возвращает FindClass(InKey)
324     Возвращает ClassPtr
327   Объявляет — FMetasoundFrontendClass NewClass = GenerateClass(InKey);
328   Объявляет — const FGuid ClassId = FDocumentIDGenerator::Get().CreateClassID(*Document);
329   Возвращает AddClass(MoveTemp(NewClass), ClassId)
332 Возвращает FConstClassAccessPtr()
```

<a id="sym-684009"></a>

## Metasound::Frontend::FDocumentController::FindOrAddClass::__anon07f8dfd50202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 285 · function

```
Metasound::Frontend::FDocumentController::FindOrAddClass::__anon07f8dfd50202(FMetasoundFrontendClass&& NewClassDescription, const FGuid& NewClassID)
```

Лямбда AST · строки 285–297

```
284 Захват лямбды — [this, InKey, Document]
286 Объявляет — FConstClassAccessPtr NewClassPtr;
290 Вызывает check(EMetasoundFrontendClassType::Graph != NewClassDescription.Metadata.GetType())
291 Записывает в NewClassDescription.ID значение NewClassID
293 Вызывает Document->Dependencies.Add(MoveTemp(NewClassDescription))
294 Записывает в NewClassPtr значение FindClass(InKey)
296 Возвращает NewClassPtr
```

<a id="sym-684010"></a>

## Metasound::Frontend::FDocumentController::FindClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 335 · function

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindClass(const FMetasoundFrontendClassMetadata & InMetadata) const
```

Возвращает результат DocumentPtr.GetClassWithMetadata с аргументами InMetadata. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает DocumentPtr.GetClassWithMetadata(InMetadata)
```

<a id="sym-684011"></a>

## Metasound::Frontend::FDocumentController::FindOrAddClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 340 · function

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindOrAddClass(const FMetasoundFrontendClassMetadata & InMetadata)
```

AST · строки 340–427

```
342 Операция — using FRegistry = FMetasoundFrontendRegistryContainer;
344 Объявляет — FConstClassAccessPtr ClassPtr = FindClass(InMetadata);
346 Если (const FMetasoundFrontendClass* Class = ClassPtr.Get())
349   Если (EMetasoundFrontendClassType::External == InMetadata.GetType() || EMetasoundFrontendClassType::Template == InMetadata.GetType())
352     Если (InMetadata.GetVersion().Major != Class->Metadata.GetVersion().Major)
355       Записывает в ClassPtr значение FConstClassAccessPtr()
361 Объявляет — const bool bNoMatchingClassFoundInDocument = (nullptr == ClassPtr.Get());
362 Если (bNoMatchingClassFoundInDocument)
365   Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
367     Выбор ветви — switch (InMetadata.GetType())
369       Ветка EMetasoundFrontendClassType::External
370       Ветка EMetasoundFrontendClassType::Template
371       Ветка EMetasoundFrontendClassType::Input
372       Ветка EMetasoundFrontendClassType::Output
374         Объявляет — FMetasoundFrontendClass NewClass;
375         Объявляет — FNodeRegistryKey Key = FNodeRegistryKey(InMetadata);
377         Если (FRegistry::GetFrontendClassFromRegistered(Key, NewClass))
379           Записывает в NewClass.ID значение FGuid::NewGuid()
380           Вызывает Document->Dependencies.Add(NewClass)
382         Иначе
384           Ветка препроцессора — #if WITH_EDITOR
385             Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add external dependency. No Metasound class found with matching registry key [Key:%ls, Name:%ls, Version:%ls]. Suggested solution \"%ls\" by %ls.", *Key.ToString(), *InMetadata.GetClassName().ToString(), *InMetadata.GetVersion().ToString(), *InMetadata.GetPromptIfMissing().ToString(), *InMetadata.GetAuthor())
392             Ветка препроцессора — #else
393               Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add external dependency. No Metasound class found with matching registry key [Key:%ls, Name:%ls, Version:%ls].", *Key.ToString(), *InMetadata.GetClassName().ToString(), *InMetadata.GetVersion().ToString())
401         Выходит из ближайшего цикла или switch — break;
403       Ветка EMetasoundFrontendClassType::Graph
405         Объявляет — FMetasoundFrontendGraphClass NewClass;
406         Записывает в NewClass.ID значение FGuid::NewGuid()
407         Записывает в NewClass.Metadata значение InMetadata
408         Вызывает NewClass.InitDefaultGraphPage()
409         Вызывает Document->Subgraphs.Add(NewClass)
411         Выходит из ближайшего цикла или switch — break;
413       Ветка default
415         Вызывает UE_LOGF(LogMetaSound, Error, "Unsupported metasound class type for node: \"%ls\" (%ls).", *InMetadata.GetClassName().ToString(), *InMetadata.GetVersion().ToString())
418         Вызывает checkNoEntry()
422     Записывает в ClassPtr значение FindClass(InMetadata)
426 Возвращает ClassPtr
```

<a id="sym-684012"></a>

## Metasound::Frontend::FDocumentController::DeduplicateDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 429 · function

```
void Metasound::Frontend::FDocumentController::DeduplicateDependencies()
```

AST · строки 429–472

```
431 Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
433   Объявляет — auto CompareForUnique = [&](const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS) { return InLHS.ID == InRHS.ID; };
439   Объявляет — auto CompareForSort = [&](const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS) { // Sort by ID if (InLHS.ID < InRHS.ID) { return true; } else if (InRHS.ID < InLHS.ID) { return false; } // If IDs are equal, sort by version number descending else if (InLHS.Metadata.GetVersion() > InRHS.Metadata.GetVersion()) { return true; } else if (InLHS.Metadata.GetVersion() < InRHS.Metadata.GetVersion()) { return false ; } else { // if IDs and version numbers are equal, sort by number of inputs & outputs descending const int32 NumLHSVertices = InLHS.GetDefaultInterface().Inputs.Num() + InLHS.GetDefaultInterface().Outputs.Num(); const int32 NumRHSVertices = InRHS.GetDefaultInterface().Inputs.Num() + InRHS.GetDefaultInterface().Outputs.Num(); return NumLHSVertices > NumRHSVertices; } };
469   Вызывает Algo::Sort(Document->Dependencies, CompareForSort)
470   Вызывает Document->Dependencies.SetNum(Algo::Unique(Document->Dependencies, CompareForUnique))
```

<a id="sym-684013"></a>

## Metasound::Frontend::FDocumentController::DeduplicateDependencies::__anon07f8dfd50302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 434 · function

```
Metasound::Frontend::FDocumentController::DeduplicateDependencies::__anon07f8dfd50302(const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS)
```

Лямбда AST · строки 434–436

```
433 Захват лямбды — [&]
435 Возвращает InLHS.ID == InRHS.ID
```

<a id="sym-684014"></a>

## Metasound::Frontend::FDocumentController::DeduplicateDependencies::__anon07f8dfd50402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 440 · function

```
Metasound::Frontend::FDocumentController::DeduplicateDependencies::__anon07f8dfd50402(const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS)
```

Лямбда AST · строки 440–467

```
439 Захват лямбды — [&]
442 Если (InLHS.ID < InRHS.ID)
444   Возвращает true
446 Иначе
446   Если (InRHS.ID < InLHS.ID)
448     Возвращает false
451   Иначе
451     Если (InLHS.Metadata.GetVersion() > InRHS.Metadata.GetVersion())
453       Возвращает true
455     Иначе
455       Если (InLHS.Metadata.GetVersion() < InRHS.Metadata.GetVersion())
457         Возвращает false
459       Иначе
462         Объявляет — const int32 NumLHSVertices = InLHS.GetDefaultInterface().Inputs.Num() + InLHS.GetDefaultInterface().Outputs.Num();
463         Объявляет — const int32 NumRHSVertices = InRHS.GetDefaultInterface().Inputs.Num() + InRHS.GetDefaultInterface().Outputs.Num();
465         Возвращает NumLHSVertices > NumRHSVertices
```

<a id="sym-684015"></a>

## Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 473 · function

```
void Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies()
```

AST · строки 473–513

```
475 Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
478   Вызывает DeduplicateDependencies()
480   Объявляет — int32 NumDependenciesRemovedThisItr = 0;
484   Тело цикла — do
486     Объявляет — TSet<FGuid> ReferencedDependencyIDs;
487     Объявляет — auto AddGraphNodeClassIDsToSet = [&ReferencedDependencyIDs](const FMetasoundFrontendGraphClass& GraphClass) { GraphClass.IterateGraphPages([&ReferencedDependencyIDs](const FMetasoundFrontendGraph& Graph) { auto AddNodeClassIDToSet = [&ReferencedDependencyIDs](const FMetasoundFrontendNode& Node) { ReferencedDependencyIDs.Add(Node.ClassID); }; Algo::ForEach(Graph.Nodes, AddNodeClassIDToSet); }); };
500     Вызывает AddGraphNodeClassIDsToSet(Document->RootGraph)
503     Вызывает Algo::ForEach(Document->Subgraphs, AddGraphNodeClassIDsToSet)
505     Объявляет — auto IsDependencyUnreferenced = [&ReferencedDependencyIDs](const FMetasoundFrontendClass& ClassDependency) { return !ReferencedDependencyIDs.Contains(ClassDependency.ID); };
510     Записывает в NumDependenciesRemovedThisItr значение Document->Dependencies.RemoveAllSwap(IsDependencyUnreferenced)
484   Условие продолжения — (NumDependenciesRemovedThisItr > 0)
```

<a id="sym-684016"></a>

## Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 488 · function

```
Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50502(const FMetasoundFrontendGraphClass& GraphClass)
```

Лямбда AST · строки 488–497

```
487 Захват лямбды — [&ReferencedDependencyIDs]
489 Вызывает GraphClass.IterateGraphPages([&ReferencedDependencyIDs](const FMetasoundFrontendGraph& Graph) { auto AddNodeClassIDToSet = [&ReferencedDependencyIDs](const FMetasoundFrontendNode& Node) { ReferencedDependencyIDs.Add(Node.ClassID); }; Algo::ForEach(Graph.Nodes, AddNodeClassIDToSet); })
```

<a id="sym-684017"></a>

## Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50502::__anon07f8dfd50602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 490 · function

```
Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50502::__anon07f8dfd50602(const FMetasoundFrontendGraph& Graph)
```

Лямбда AST · строки 490–496

```
489 Захват лямбды — [&ReferencedDependencyIDs]
491 Объявляет — auto AddNodeClassIDToSet = [&ReferencedDependencyIDs](const FMetasoundFrontendNode& Node) { ReferencedDependencyIDs.Add(Node.ClassID); };
495 Вызывает Algo::ForEach(Graph.Nodes, AddNodeClassIDToSet)
```

<a id="sym-684018"></a>

## Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50502::__anon07f8dfd50602::__anon07f8dfd50702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 492 · function

```
Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50502::__anon07f8dfd50602::__anon07f8dfd50702(const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [&ReferencedDependencyIDs]
493 Вызывает ReferencedDependencyIDs.Add(Node.ClassID)
```

<a id="sym-684019"></a>

## Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 506 · function

```
Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies::__anon07f8dfd50802(const FMetasoundFrontendClass& ClassDependency)
```

Лямбда AST · строки 506–508

```
505 Захват лямбды — [&ReferencedDependencyIDs]
507 Возвращает !ReferencedDependencyIDs.Contains(ClassDependency.ID)
```

<a id="sym-684020"></a>

## Metasound::Frontend::FDocumentController::SynchronizeDependencyMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 515 · function

```
TArray<FConstClassAccessPtr> Metasound::Frontend::FDocumentController::SynchronizeDependencyMetadata()
```

AST · строки 515–537

```
517 Объявляет — TArray<FConstClassAccessPtr> UpdatedClassPtrs;
519 Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
521   Перебор — for (FMetasoundFrontendClass& Class : Document->Dependencies)
523     Объявляет — FMetasoundFrontendClass RegistryVersion;
524     Объявляет — FNodeRegistryKey RegistryKey(Class.Metadata);
525     Если (FMetasoundFrontendRegistryContainer::Get()->FindFrontendClassFromRegistered(RegistryKey, RegistryVersion))
527       Если (Class.Metadata.GetChangeID() != RegistryVersion.Metadata.GetChangeID())
529         Записывает в Class.Metadata значение MoveTemp(RegistryVersion.Metadata)
530         Вызывает UpdatedClassPtrs.Add(FindClass(RegistryKey))
536 Возвращает UpdatedClassPtrs
```

<a id="sym-684021"></a>

## Metasound::Frontend::FDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 539 · function

```
FGraphHandle Metasound::Frontend::FDocumentController::GetRootGraph()
```

AST · строки 539–548

```
541 Если (IsValid())
543   Объявляет — FGraphClassAccessPtr GraphClass = DocumentPtr.GetRootGraph();
544   Возвращает FGraphController::CreateGraphHandle(FGraphController::FInitParams{GraphClass, this->AsShared()})
547 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684022"></a>

## Metasound::Frontend::FDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 550 · function

```
FConstGraphHandle Metasound::Frontend::FDocumentController::GetRootGraph() const
```

AST · строки 550–562

```
552 Если (IsValid())
554   Объявляет — FConstGraphClassAccessPtr GraphClass = DocumentPtr.GetRootGraph();
555   Возвращает FGraphController::CreateConstGraphHandle(FGraphController::FInitParams { ConstCastAccessPtr<FGraphClassAccessPtr>(GraphClass), ConstCastSharedRef<IDocumentController>(this->AsShared()) })
561 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684023"></a>

## Metasound::Frontend::FDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 564 · function

```
FDocumentAccessPtr Metasound::Frontend::FDocumentController::GetDocumentPtr()
```

AST · строки 564–567

```
566 Возвращает DocumentPtr
```

<a id="sym-684024"></a>

## Metasound::Frontend::FDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 569 · function

```
const FDocumentAccessPtr Metasound::Frontend::FDocumentController::GetDocumentPtr() const
```

AST · строки 569–572

```
571 Возвращает DocumentPtr
```

<a id="sym-684025"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 574 · function

```
TArray<FGraphHandle> Metasound::Frontend::FDocumentController::GetSubgraphHandles()
```

AST · строки 574–587

```
576 Объявляет — TArray<FGraphHandle> Subgraphs;
578 Если (FMetasoundFrontendDocument* Document = DocumentPtr.Get())
580   Перебор — for (FMetasoundFrontendGraphClass& GraphClass : Document->Subgraphs)
582     Вызывает Subgraphs.Add(GetSubgraphWithClassID(GraphClass.ID))
586 Возвращает Subgraphs
```

<a id="sym-684026"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 589 · function

```
TArray<FConstGraphHandle> Metasound::Frontend::FDocumentController::GetSubgraphHandles() const
```

AST · строки 589–602

```
591 Объявляет — TArray<FConstGraphHandle> Subgraphs;
593 Если (const FMetasoundFrontendDocument* Document = DocumentPtr.Get())
595   Перебор — for (const FMetasoundFrontendGraphClass& GraphClass : Document->Subgraphs)
597     Вызывает Subgraphs.Add(GetSubgraphWithClassID(GraphClass.ID))
601 Возвращает Subgraphs
```

<a id="sym-684027"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphWithClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 604 · function

```
FGraphHandle Metasound::Frontend::FDocumentController::GetSubgraphWithClassID(FGuid InClassID)
```

AST · строки 604–609

```
606 Объявляет — FGraphClassAccessPtr GraphClassPtr = DocumentPtr.GetSubgraphWithID(InClassID);
608 Возвращает FGraphController::CreateGraphHandle(FGraphController::FInitParams{GraphClassPtr, this->AsShared()})
```

<a id="sym-684028"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphWithClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 611 · function

```
FConstGraphHandle Metasound::Frontend::FDocumentController::GetSubgraphWithClassID(FGuid InClassID) const
```

AST · строки 611–616

```
613 Объявляет — FConstGraphClassAccessPtr GraphClassPtr = DocumentPtr.GetSubgraphWithID(InClassID);
615 Возвращает FGraphController::CreateConstGraphHandle(FGraphController::FInitParams{ConstCastAccessPtr<FGraphClassAccessPtr>(GraphClassPtr), ConstCastSharedRef<IDocumentController>(this->AsShared())})
```

<a id="sym-684029"></a>

## Metasound::Frontend::FDocumentController::ExportToJSONAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 618 · function

```
bool Metasound::Frontend::FDocumentController::ExportToJSONAsset(const FString & InAbsolutePath) const
```

AST · строки 618–638

```
620 Если (const FMetasoundFrontendDocument* Document = DocumentPtr.Get())
622   Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*InAbsolutePath)))
624     Объявляет — TJsonStructSerializerBackend<DefaultCharType> Backend(*FileWriter, EStructSerializerBackendFlags::Default);
625     Вызывает FStructSerializer::Serialize<FMetasoundFrontendDocument>(*Document, Backend)
627     Вызывает FileWriter->Close()
629     Возвращает true
631   Иначе
633     Вызывает UE_LOGF(LogMetaSound, Error, "Failed to export Metasound json asset. Could not write to path \"%ls\".", *InAbsolutePath)
637 Возвращает false
```

<a id="sym-684030"></a>

## Metasound::Frontend::FDocumentController::ExportToJSON

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 640 · function

```
FString Metasound::Frontend::FDocumentController::ExportToJSON() const
```

AST · строки 640–661

```
642 Объявляет — FString Output;
644 Если (const FMetasoundFrontendDocument* Document = DocumentPtr.Get())
646   Объявляет — TArray<uint8> WriterBuffer;
647   Объявляет — FMemoryWriter MemWriter(WriterBuffer);
649   Объявляет — Metasound::TJsonStructSerializerBackend<Metasound::DefaultCharType> Backend(MemWriter, EStructSerializerBackendFlags::Default);
650   Вызывает FStructSerializer::Serialize<FMetasoundFrontendDocument>(*Document, Backend)
652   Вызывает MemWriter.Close()
655   Вызывает WriterBuffer.AddZeroed(sizeof(ANSICHAR))
657   Вызывает Output.AppendChars(reinterpret_cast<ANSICHAR*>(WriterBuffer.GetData()), WriterBuffer.Num() / sizeof(ANSICHAR))
660 Возвращает Output
```

<a id="sym-684031"></a>

## Metasound::Frontend::FDocumentController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 663 · function

```
FDocumentAccess Metasound::Frontend::FDocumentController::ShareAccess()
```

AST · строки 663–671

```
665 Объявляет — FDocumentAccess Access;
667 Записывает в Access.Document значение DocumentPtr
668 Записывает в Access.ConstDocument значение DocumentPtr
670 Возвращает Access
```

<a id="sym-684032"></a>

## Metasound::Frontend::FDocumentController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.cpp, строка 673 · function

```
FConstDocumentAccess Metasound::Frontend::FDocumentController::ShareAccess() const
```

AST · строки 673–680

```
675 Объявляет — FConstDocumentAccess Access;
677 Записывает в Access.ConstDocument значение DocumentPtr
679 Возвращает Access
```

<a id="sym-684033"></a>

## Metasound::Frontend::FDocumentController::FDocumentController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 23 · prototype

```
Metasound::Frontend::FDocumentController::FDocumentController(FDocumentAccessPtr InDocumentPtr)
```

[Разбор связанной реализации](symbols-0684.md#sym-683986)

Комментарий исходника

```
Construct a FDocumentController.

@param InDocument - Document to be manipulated.
```

<a id="sym-684034"></a>

## Metasound::Frontend::FDocumentController::CreateDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 25 · function

```
FDocumentHandle Metasound::Frontend::FDocumentController::CreateDocumentHandle(FDocumentAccessPtr InDocument,bool bReloadBuilder=true)
```

AST · строки 25–39

```
30 Если (bReloadBuilder)
32   Если (IDocumentBuilderRegistry* Registry = IDocumentBuilderRegistry::Get())
34     Объявляет — const FMetasoundFrontendClassName& ClassName = InDocument.Get()->RootGraph.Metadata.GetClassName();
35     Вызывает Registry->ReloadBuilder(ClassName)
38 Возвращает MakeShared<FDocumentController>(InDocument)
```

<a id="sym-684035"></a>

## Metasound::Frontend::FDocumentController::CreateDocumentHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 47 · function

```
FConstDocumentHandle Metasound::Frontend::FDocumentController::CreateDocumentHandle(FConstDocumentAccessPtr InDocument)
```

AST · строки 47–50

```
49 Возвращает MakeShared<const FDocumentController>(ConstCastAccessPtr<FDocumentAccessPtr>(InDocument))
```

<a id="sym-684036"></a>

## Metasound::Frontend::FDocumentController::~FDocumentController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 52 · prototype

```
Metasound::Frontend::FDocumentController::~FDocumentController()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684037"></a>

## Metasound::Frontend::FDocumentController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 54 · prototype

```
bool Metasound::Frontend::FDocumentController::IsValid() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683987)

<a id="sym-684038"></a>

## Metasound::Frontend::FDocumentController::GetDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 56 · prototype

```
const TArray<FMetasoundFrontendClass> & Metasound::Frontend::FDocumentController::GetDependencies() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683988)

<a id="sym-684039"></a>

## Metasound::Frontend::FDocumentController::IterateDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 57 · prototype

```
void Metasound::Frontend::FDocumentController::IterateDependencies(TFunctionRef<void (FMetasoundFrontendClass &)> InFunction)
```

[Разбор связанной реализации](symbols-0684.md#sym-683989)

<a id="sym-684040"></a>

## Metasound::Frontend::FDocumentController::IterateDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 58 · prototype

```
void Metasound::Frontend::FDocumentController::IterateDependencies(TFunctionRef<void (const FMetasoundFrontendClass &)> InFunction) const
```

[Разбор связанной реализации](symbols-0684.md#sym-683990)

<a id="sym-684041"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 59 · prototype

```
const TArray<FMetasoundFrontendGraphClass> & Metasound::Frontend::FDocumentController::GetSubgraphs() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683991)

<a id="sym-684042"></a>

## Metasound::Frontend::FDocumentController::GetRootGraphClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 60 · prototype

```
const FMetasoundFrontendGraphClass & Metasound::Frontend::FDocumentController::GetRootGraphClass() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683992)

<a id="sym-684043"></a>

## Metasound::Frontend::FDocumentController::SetRootGraphClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 61 · prototype

```
void Metasound::Frontend::FDocumentController::SetRootGraphClass(FMetasoundFrontendGraphClass && InClass)
```

[Разбор связанной реализации](symbols-0684.md#sym-683993)

<a id="sym-684044"></a>

## Metasound::Frontend::FDocumentController::FindDependencyWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 63 · prototype

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindDependencyWithID(FGuid InClassID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684001)

<a id="sym-684045"></a>

## Metasound::Frontend::FDocumentController::FindSubgraphWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 64 · prototype

```
FConstGraphClassAccessPtr Metasound::Frontend::FDocumentController::FindSubgraphWithID(FGuid InClassID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684002)

<a id="sym-684046"></a>

## Metasound::Frontend::FDocumentController::FindClassWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 65 · prototype

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindClassWithID(FGuid InClassID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684003)

<a id="sym-684047"></a>

## Metasound::Frontend::FDocumentController::FindClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 67 · prototype

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindClass(const FNodeRegistryKey & InKey) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684007)

<a id="sym-684048"></a>

## Metasound::Frontend::FDocumentController::FindClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 68 · prototype

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindClass(const FMetasoundFrontendClassMetadata & InMetadata) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684010)

<a id="sym-684049"></a>

## Metasound::Frontend::FDocumentController::FindOrAddClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 70 · prototype

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindOrAddClass(const FNodeRegistryKey & InKey,bool bInRefreshFromRegistry)
```

[Разбор связанной реализации](symbols-0685.md#sym-684008)

<a id="sym-684050"></a>

## Metasound::Frontend::FDocumentController::FindOrAddClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 71 · prototype

```
FConstClassAccessPtr Metasound::Frontend::FDocumentController::FindOrAddClass(const FMetasoundFrontendClassMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0685.md#sym-684011)

<a id="sym-684051"></a>

## Metasound::Frontend::FDocumentController::AddDuplicateSubgraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 73 · prototype

```
FGraphHandle Metasound::Frontend::FDocumentController::AddDuplicateSubgraph(const IGraphController & InGraph)
```

[Разбор связанной реализации](symbols-0684.md#sym-684000)

<a id="sym-684052"></a>

## Metasound::Frontend::FDocumentController::GetInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 75 · prototype

```
const TSet<FMetasoundFrontendVersion> & Metasound::Frontend::FDocumentController::GetInterfaceVersions() const
```

[Разбор связанной реализации](symbols-0684.md#sym-683996)

<a id="sym-684053"></a>

## Metasound::Frontend::FDocumentController::AddInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 76 · prototype

```
void Metasound::Frontend::FDocumentController::AddInterfaceVersion(const FMetasoundFrontendVersion & InVersion)
```

[Разбор связанной реализации](symbols-0684.md#sym-683997)

<a id="sym-684054"></a>

## Metasound::Frontend::FDocumentController::RemoveInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 77 · prototype

```
void Metasound::Frontend::FDocumentController::RemoveInterfaceVersion(const FMetasoundFrontendVersion & InVersion)
```

[Разбор связанной реализации](symbols-0684.md#sym-683998)

<a id="sym-684055"></a>

## Metasound::Frontend::FDocumentController::ClearInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 78 · prototype

```
void Metasound::Frontend::FDocumentController::ClearInterfaceVersions()
```

[Разбор связанной реализации](symbols-0684.md#sym-683999)

<a id="sym-684056"></a>

## Metasound::Frontend::FDocumentController::SetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 80 · prototype

```
void Metasound::Frontend::FDocumentController::SetMetadata(const FMetasoundFrontendDocumentMetadata & InMetadata)
```

[Разбор связанной реализации](symbols-0685.md#sym-684004)

<a id="sym-684057"></a>

## Metasound::Frontend::FDocumentController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 81 · prototype

```
const FMetasoundFrontendDocumentMetadata & Metasound::Frontend::FDocumentController::GetMetadata() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684005)

<a id="sym-684058"></a>

## Metasound::Frontend::FDocumentController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 82 · prototype

```
FMetasoundFrontendDocumentMetadata * Metasound::Frontend::FDocumentController::GetMetadata()
```

[Разбор связанной реализации](symbols-0685.md#sym-684006)

<a id="sym-684059"></a>

## Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 84 · prototype

```
void Metasound::Frontend::FDocumentController::RemoveUnreferencedDependencies()
```

[Разбор связанной реализации](symbols-0685.md#sym-684015)

<a id="sym-684060"></a>

## Metasound::Frontend::FDocumentController::SynchronizeDependencyMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 85 · prototype

```
TArray<FConstClassAccessPtr> Metasound::Frontend::FDocumentController::SynchronizeDependencyMetadata()
```

[Разбор связанной реализации](symbols-0685.md#sym-684020)

<a id="sym-684061"></a>

## Metasound::Frontend::FDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 87 · prototype

```
FGraphHandle Metasound::Frontend::FDocumentController::GetRootGraph()
```

[Разбор связанной реализации](symbols-0685.md#sym-684021)

<a id="sym-684062"></a>

## Metasound::Frontend::FDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 88 · prototype

```
FConstGraphHandle Metasound::Frontend::FDocumentController::GetRootGraph() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684022)

<a id="sym-684063"></a>

## Metasound::Frontend::FDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 90 · prototype

```
FDocumentAccessPtr Metasound::Frontend::FDocumentController::GetDocumentPtr()
```

[Разбор связанной реализации](symbols-0685.md#sym-684023)

<a id="sym-684064"></a>

## Metasound::Frontend::FDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 91 · prototype

```
const FDocumentAccessPtr Metasound::Frontend::FDocumentController::GetDocumentPtr() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684024)

<a id="sym-684065"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 94 · prototype

```
TArray<FGraphHandle> Metasound::Frontend::FDocumentController::GetSubgraphHandles()
```

[Разбор связанной реализации](symbols-0685.md#sym-684025)

Комментарий исходника

```
Returns an array of all subgraphs for this document.
```

<a id="sym-684066"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 97 · prototype

```
TArray<FConstGraphHandle> Metasound::Frontend::FDocumentController::GetSubgraphHandles() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684026)

Комментарий исходника

```
Returns an array of all subgraphs for this document.
```

<a id="sym-684067"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphWithClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 100 · prototype

```
FGraphHandle Metasound::Frontend::FDocumentController::GetSubgraphWithClassID(FGuid InClassID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684027)

Комментарий исходника

```
Returns a graphs in the document with the given class ID.
```

<a id="sym-684068"></a>

## Metasound::Frontend::FDocumentController::GetSubgraphWithClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 103 · prototype

```
FConstGraphHandle Metasound::Frontend::FDocumentController::GetSubgraphWithClassID(FGuid InClassID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684028)

Комментарий исходника

```
Returns a graphs in the document with the given class ID.
```

<a id="sym-684069"></a>

## Metasound::Frontend::FDocumentController::ExportToJSONAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 105 · prototype

```
bool Metasound::Frontend::FDocumentController::ExportToJSONAsset(const FString & InAbsolutePath) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684029)

<a id="sym-684070"></a>

## Metasound::Frontend::FDocumentController::ExportToJSON

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 106 · prototype

```
FString Metasound::Frontend::FDocumentController::ExportToJSON() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684030)

<a id="sym-684071"></a>

## Metasound::Frontend::FDocumentController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 109 · prototype

```
FDocumentAccess Metasound::Frontend::FDocumentController::ShareAccess()
```

[Разбор связанной реализации](symbols-0685.md#sym-684031)

<a id="sym-684072"></a>

## Metasound::Frontend::FDocumentController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 110 · prototype

```
FConstDocumentAccess Metasound::Frontend::FDocumentController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684032)

<a id="sym-684073"></a>

## Metasound::Frontend::FDocumentController::DeduplicateDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 113 · prototype

```
void Metasound::Frontend::FDocumentController::DeduplicateDependencies()
```

[Разбор связанной реализации](symbols-0685.md#sym-684012)

<a id="sym-684074"></a>

## Metasound::Frontend::FDocumentController::AddDuplicateSubgraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentController.h, строка 114 · prototype

```
bool Metasound::Frontend::FDocumentController::AddDuplicateSubgraph(const FMetasoundFrontendGraphClass & InGraphToCopy,const FMetasoundFrontendDocument & InOtherDocument)
```

[Разбор связанной реализации](symbols-0684.md#sym-683994)

<a id="sym-684075"></a>

## Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::FScopeDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 17 · function

```
Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::FScopeDeterminism(bool bInIsDeterministic)
```

Границы Ctags · строки 17–22

```
19 Объявляет — FDocumentIDGenerator& IDGen = Get();
20 Записывает в bOriginalValue значение IDGen.GetDeterminism()
21 Вызывает IDGen.SetDeterminism(bInIsDeterministic)
```

<a id="sym-684076"></a>

## Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::GetDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 24 · function

```
bool Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::GetDeterminism() const
```

Границы Ctags · строки 24–27

```
26 Возвращает Get().GetDeterminism()
```

<a id="sym-684077"></a>

## Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::~FScopeDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 29 · function

```
Metasound::Frontend::FDocumentIDGenerator::FScopeDeterminism::~FScopeDeterminism()
```

Границы Ctags · строки 29–32

```
31 Вызывает Get().SetDeterminism(bOriginalValue)
```

<a id="sym-684078"></a>

## Metasound::Frontend::FDocumentIDGenerator::SetDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 34 · function

```
void Metasound::Frontend::FDocumentIDGenerator::SetDeterminism(bool bInIsDeterministic)
```

Выполняет присваивание bIsDeterministic из bInIsDeterministic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в bIsDeterministic значение bInIsDeterministic
```

<a id="sym-684079"></a>

## Metasound::Frontend::FDocumentIDGenerator::GetDeterminism

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 39 · function

```
bool Metasound::Frontend::FDocumentIDGenerator::GetDeterminism() const
```

AST · строки 39–42

```
41 Возвращает bIsDeterministic
```

<a id="sym-684080"></a>

## Metasound::Frontend::FDocumentIDGenerator::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 44 · function

```
FDocumentIDGenerator & Metasound::Frontend::FDocumentIDGenerator::Get()
```

Границы Ctags · строки 44–48

```
46 Объявляет — thread_local FDocumentIDGenerator IDGenerator;
47 Возвращает IDGenerator
```

<a id="sym-684081"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 50 · function

```
FGuid Metasound::Frontend::FDocumentIDGenerator::CreateNodeID(const FMetasoundFrontendDocument & InDocument) const
```

Возвращает результат CreateIDFromDocument с аргументами InDocument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает CreateIDFromDocument(InDocument)
```

<a id="sym-684082"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 55 · function

```
FGuid Metasound::Frontend::FDocumentIDGenerator::CreateVertexID(const FMetasoundFrontendDocument & InDocument) const
```

Возвращает результат CreateIDFromDocument с аргументами InDocument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает CreateIDFromDocument(InDocument)
```

<a id="sym-684083"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 60 · function

```
FGuid Metasound::Frontend::FDocumentIDGenerator::CreateClassID(const FMetasoundFrontendDocument & InDocument) const
```

Возвращает результат CreateIDFromDocument с аргументами InDocument. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает CreateIDFromDocument(InDocument)
```

<a id="sym-684084"></a>

## Metasound::Frontend::FDocumentIDGenerator::CreateIDFromDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 65 · function

```
FGuid Metasound::Frontend::FDocumentIDGenerator::CreateIDFromDocument(const FMetasoundFrontendDocument & InDocument) const
```

AST · строки 65–87

```
67 Если (bIsDeterministic)
71   Объявляет — constexpr FGuid BaseGuid(0x8BC4C7C3, 0x591449C4, 0xA35830F8, 0xE7F9052E);
73   Объявляет — const uint32 Value = InDocument.GetNextIdCounter();
74   Объявляет — const FGuid CounterGuid = FGuid(Value << 6, Value << 4, Value << 2, Value);
75   Объявляет — const FGuid UpdatedGuid = FGuid::Combine(CounterGuid, BaseGuid);
77   Объявляет — FGuid ClassID;
78   Объявляет — const FMetasoundFrontendClassName& ClassName = InDocument.RootGraph.Metadata.GetClassName();
79   Вызывает ensureAlwaysMsgf(IMetaSoundAssetManager::GetChecked().TryGetAssetIDFromClassName(ClassName, ClassID), TEXT("Failed to retrieve AssetID from MetaSoundClassName"))
81   Возвращает FGuid::Combine(ClassID, UpdatedGuid)
83 Иначе
85   Возвращает FGuid::NewGuid()
```

<a id="sym-684085"></a>

## Metasound::Frontend::FClassIDGenerator::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 89 · function

```
FClassIDGenerator & Metasound::Frontend::FClassIDGenerator::Get()
```

Границы Ctags · строки 89–93

```
91 Объявляет — static FClassIDGenerator IDGenerator;
92 Возвращает IDGenerator
```

<a id="sym-684086"></a>

## Metasound::Frontend::FClassIDGenerator::CreateInputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 95 · function

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateInputID(const FMetasoundFrontendClassInput & Input) const
```

AST · строки 95–101

```
97 Объявляет — constexpr FGuid ClassInputNamespaceGuid = FGuid(0x149FEB6E, 0xB9F947A6, 0xAD4FB786, 0x55F6EBE8);
98 Объявляет — FString NameToHash = FString::Printf(TEXT("ClassInput.%s.%s.%s"), *Input.Name.ToString(), *Input.TypeName.ToString(), LexToString(Input.AccessType));
100 Возвращает CreateNamespacedIDFromString(ClassInputNamespaceGuid, NameToHash)
```

<a id="sym-684087"></a>

## Metasound::Frontend::FClassIDGenerator::CreateInputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 103 · function

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateInputID(const Audio::FParameterInterface::FInput & Input) const
```

AST · строки 103–109

```
105 Объявляет — constexpr FGuid ParameterInterfaceInputNamespaceGuid(0xD9E893C0, 0x92B34CB4, 0x83064525, 0xABEACADD);
106 Объявляет — FString NameToHash = FString::Printf(TEXT("ParameterInterfaceInput.%s.%s"), *Input.InitValue.ParamName.ToString(), *Input.DataType.ToString());
108 Возвращает CreateNamespacedIDFromString(ParameterInterfaceInputNamespaceGuid, NameToHash)
```

<a id="sym-684088"></a>

## Metasound::Frontend::FClassIDGenerator::CreateOutputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 111 · function

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateOutputID(const FMetasoundFrontendClassOutput & Output) const
```

AST · строки 111–117

```
113 Объявляет — constexpr FGuid ClassOutputNamespaceGuid(0xC7B3ED2C, 0x44074B2A, 0x91447F11, 0x08387EBB);
114 Объявляет — FString NameToHash = FString::Printf(TEXT("ClassOutput.%s.%s.%s"), *Output.Name.ToString(), *Output.TypeName.ToString(), LexToString(Output.AccessType));
116 Возвращает CreateNamespacedIDFromString(ClassOutputNamespaceGuid, NameToHash)
```

<a id="sym-684089"></a>

## Metasound::Frontend::FClassIDGenerator::CreateOutputID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 119 · function

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateOutputID(const Audio::FParameterInterface::FOutput & Output) const
```

AST · строки 119–125

```
121 Объявляет — constexpr FGuid ParameterInterfaceOutputNamespaceGuid(0x6F41342A, 0x24364462, 0x81A08517, 0x887BB729);
122 Объявляет — FString NameToHash = FString::Printf(TEXT("ParameterInterfaceOutput.%s.%s"), *Output.ParamName.ToString(), *Output.DataType.ToString());
124 Возвращает CreateNamespacedIDFromString(ParameterInterfaceOutputNamespaceGuid, NameToHash)
```

<a id="sym-684090"></a>

## Metasound::Frontend::FClassIDGenerator::CreateNamespacedIDFromString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 127 · function

```
FGuid Metasound::Frontend::FClassIDGenerator::CreateNamespacedIDFromString(const FGuid & NamespaceGuid,const FString & StringToHash) const
```

AST · строки 127–136

```
129 Объявляет — FSHA1 Hasher;
130 Вызывает Hasher.Update(reinterpret_cast<const uint8*>(&NamespaceGuid), sizeof(FGuid))
131 Вызывает Hasher.UpdateWithString(*StringToHash, StringToHash.Len())
132 Объявляет — FSHAHash HashValue = Hasher.Finalize();
133 Объявляет — const uint32* HashUint32 = reinterpret_cast<const uint32*>(HashValue.Hash);
135 Возвращает FGuid(HashUint32[0], HashUint32[1], HashUint32[2], HashUint32[3])
```

<a id="sym-684091"></a>

## Metasound::Frontend::CreateLocallyUniqueId

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentIdGenerator.cpp, строка 138 · function

```
FGuid Metasound::Frontend::CreateLocallyUniqueId()
```

AST · строки 138–143

```
140 Объявляет — using namespace DocumentIDGeneratorPrivate;
141 Объявляет — uint64 NextId = GlobalAtomicMetasoundIdCounter.fetch_add(1, std::memory_order_relaxed);
142 Возвращает FGuid(0, 0, NextId >> 32, NextId & 0xFFFFFFFF)
```

<a id="sym-684092"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 11 · function

```
Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates()
```

Границы Ctags · строки 11–16

```
15 Пустое тело функции.
```

<a id="sym-684093"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 18 · function

```
Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates(const FMetasoundFrontendDocument & Document)
```

AST · строки 18–40

```
20 Инициализирует — : OnPresetStateChanged()
23 Вызывает Document.RootGraph.IterateGraphPages([this](const FMetasoundFrontendGraph& Graph) { AddPageDelegates(Graph.PageID); })
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
32   Если (Document.Metadata.Version.Number < FVersioningManager::GetPageMigrationVersion())
34     Если (Document.RootGraph.GetConstGraphPages().IsEmpty())
36       Вызывает AddPageDelegates(Frontend::DefaultPageID)
```

<a id="sym-684094"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates::__anon1e48e1470102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 24 · function

```
Metasound::Frontend::FDocumentModifyDelegates::FDocumentModifyDelegates::__anon1e48e1470102(const FMetasoundFrontendGraph& Graph)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [this]
25 Вызывает AddPageDelegates(Graph.PageID)
```

<a id="sym-684095"></a>

## Metasound::Frontend::FDocumentModifyDelegates::AddPageDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 42 · function

```
void Metasound::Frontend::FDocumentModifyDelegates::AddPageDelegates(const FGuid & InPageID)
```

AST · строки 42–49

```
44 Если (!GraphDelegates.Contains(InPageID))
46   Вызывает GraphDelegates.Add(InPageID, FGraphModifyDelegates())
47   Вызывает PageDelegates.OnPageAdded.Broadcast(FDocumentMutatePageArgs{ InPageID })
```

<a id="sym-684096"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FindNodeDelegatesChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 51 · function

```
FNodeModifyDelegates & Metasound::Frontend::FDocumentModifyDelegates::FindNodeDelegatesChecked(const FGuid & InPageID)
```

Границы Ctags · строки 51–54

```
53 Возвращает GraphDelegates.FindChecked(InPageID).NodeDelegates
```

<a id="sym-684097"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FindEdgeDelegatesChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 56 · function

```
FEdgeModifyDelegates & Metasound::Frontend::FDocumentModifyDelegates::FindEdgeDelegatesChecked(const FGuid & InPageID)
```

Границы Ctags · строки 56–59

```
58 Возвращает GraphDelegates.FindChecked(InPageID).EdgeDelegates
```

<a id="sym-684098"></a>

## Metasound::Frontend::FDocumentModifyDelegates::FindGraphDelegatesChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 61 · function

```
FGraphModifyDelegates & Metasound::Frontend::FDocumentModifyDelegates::FindGraphDelegatesChecked(const FGuid & InPageID)
```

Возвращает результат GraphDelegates.FindChecked с аргументами InPageID. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 61–64

```
63 Возвращает GraphDelegates.FindChecked(InPageID)
```

<a id="sym-684099"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphEdgeDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 66 · function

```
void Metasound::Frontend::FDocumentModifyDelegates::IterateGraphEdgeDelegates(TFunctionRef<void (FEdgeModifyDelegates &)> Func)
```

AST · строки 66–72

```
68 Вызывает IterateGraphDelegates([&](FGraphModifyDelegates& GraphDelegates) { Func(GraphDelegates.EdgeDelegates); })
```

<a id="sym-684100"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphEdgeDelegates::__anon1e48e1470202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 69 · function

```
Metasound::Frontend::FDocumentModifyDelegates::IterateGraphEdgeDelegates::__anon1e48e1470202(FGraphModifyDelegates& GraphDelegates)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&]
70 Вызывает Func(GraphDelegates.EdgeDelegates)
```

<a id="sym-684101"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphNodeDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 74 · function

```
void Metasound::Frontend::FDocumentModifyDelegates::IterateGraphNodeDelegates(TFunctionRef<void (FNodeModifyDelegates &)> Func)
```

AST · строки 74–80

```
76 Вызывает IterateGraphDelegates([&](FGraphModifyDelegates& GraphDelegates) { Func(GraphDelegates.NodeDelegates); })
```

<a id="sym-684102"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphNodeDelegates::__anon1e48e1470302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 77 · function

```
Metasound::Frontend::FDocumentModifyDelegates::IterateGraphNodeDelegates::__anon1e48e1470302(FGraphModifyDelegates& GraphDelegates)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — [&]
78 Вызывает Func(GraphDelegates.NodeDelegates)
```

<a id="sym-684103"></a>

## Metasound::Frontend::FDocumentModifyDelegates::IterateGraphDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 82 · function

```
void Metasound::Frontend::FDocumentModifyDelegates::IterateGraphDelegates(TFunctionRef<void (FGraphModifyDelegates &)> Func)
```

AST · строки 82–88

```
84 Перебор — for (TPair<FGuid, FGraphModifyDelegates>& Pair : GraphDelegates)
86   Вызывает Func(Pair.Value)
```

<a id="sym-684104"></a>

## Metasound::Frontend::FDocumentModifyDelegates::RemovePageDelegates

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentModifyDelegates.cpp, строка 90 · function

```
void Metasound::Frontend::FDocumentModifyDelegates::RemovePageDelegates(const FGuid & InPageID,bool bBroadcastNotify)
```

AST · строки 90–100

```
92 Если (GraphDelegates.Contains(InPageID))
94   Если (bBroadcastNotify)
96     Вызывает PageDelegates.OnRemovingPage.Broadcast(FDocumentMutatePageArgs{ InPageID })
98   Вызывает GraphDelegates.Remove(InPageID)
```

<a id="sym-684105"></a>

## Metasound::Frontend::VersioningPrivate::GetTargetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 43 · function

```
FMetasoundFrontendVersion Metasound::Frontend::VersioningPrivate::GetTargetInterfaceVersion(const FMetaSoundFrontendDocumentBuilder & Builder,const FMetasoundFrontendVersion & InterfaceVersion)
```

AST · строки 43–66

```
45 Объявляет — using namespace Metasound::Frontend;
48 Объявляет — FMetasoundFrontendVersion TargetInterfaceVersion;
49 Объявляет — bool bFoundTargetInterface = ISearchEngine::Get().FindHighestInterfaceVersion(InterfaceVersion.Name, TargetInterfaceVersion);
50 Если (!bFoundTargetInterface)
52   Вызывает METASOUND_VERSIONING_LOG(Warning, TEXT("Could not check for interface updates. Target interface is not registered [InterfaceVersion:%s] when attempting to update root graph of asset (%s). " "Ensure that the module which registers the interface has been loaded before the asset is loaded."), *InterfaceVersion.ToString(), *Builder.GetDebugName())
57   Возвращает { }
60 Если (TargetInterfaceVersion == InterfaceVersion)
62   Возвращает { }
65 Возвращает TargetInterfaceVersion
```

<a id="sym-684106"></a>

## Metasound::Frontend::VersioningPrivate::GetUpdatePathForDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 68 · function

```
void Metasound::Frontend::VersioningPrivate::GetUpdatePathForDocument(const FMetasoundFrontendVersion & InCurrentVersion,const FMetasoundFrontendVersion & InTargetVersion,TArray<TSharedPtr<IBuilderVersionTransform>> & OutUpgradePath)
```

AST · строки 68–97

```
70 Вызывает OutUpgradePath.Reset()
72 Если (InCurrentVersion.Name == InTargetVersion.Name)
75   Объявляет — TArray<FMetasoundFrontendVersion> RegisteredVersions = ISearchEngine::Get().FindAllRegisteredInterfacesWithName(InTargetVersion.Name);
78   Объявляет — auto FilterRegistryEntries = [&InCurrentVersion, &InTargetVersion](const FMetasoundFrontendVersion& InVersion) { const bool bIsGreaterThanCurrent = InVersion.Number > InCurrentVersion.Number; const bool bIsLessThanOrEqualToTarget = InVersion.Number <= InTargetVersion.Number; return bIsGreaterThanCurrent && bIsLessThanOrEqualToTarget; };
85   Записывает в RegisteredVersions значение RegisteredVersions.FilterByPredicate(FilterRegistryEntries)
88   Вызывает RegisteredVersions.Sort()
91   Объявляет — auto GetUpdateTransform = [](const FMetasoundFrontendVersion& InVersion) { return IInterfaceRegistry::Get().FindInterfaceUpdateTransform(InVersion); };
95   Вызывает Algo::Transform(RegisteredVersions, OutUpgradePath, GetUpdateTransform)
```

<a id="sym-684107"></a>

## Metasound::Frontend::VersioningPrivate::GetUpdatePathForDocument::__anon73e4c1750102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 79 · function

```
Metasound::Frontend::VersioningPrivate::GetUpdatePathForDocument::__anon73e4c1750102(const FMetasoundFrontendVersion& InVersion)
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [&InCurrentVersion, &InTargetVersion]
80 Объявляет — const bool bIsGreaterThanCurrent = InVersion.Number > InCurrentVersion.Number;
81 Объявляет — const bool bIsLessThanOrEqualToTarget = InVersion.Number <= InTargetVersion.Number;
83 Возвращает bIsGreaterThanCurrent && bIsLessThanOrEqualToTarget
```

<a id="sym-684108"></a>

## Metasound::Frontend::VersioningPrivate::GetUpdatePathForDocument::__anon73e4c1750202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 92 · function

```
Metasound::Frontend::VersioningPrivate::GetUpdatePathForDocument::__anon73e4c1750202(const FMetasoundFrontendVersion& InVersion)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — []
93 Возвращает IInterfaceRegistry::Get().FindInterfaceUpdateTransform(InVersion)
```

<a id="sym-684109"></a>

## Metasound::Frontend::VersioningPrivate::UpdateDocumentInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 99 · function

```
bool Metasound::Frontend::VersioningPrivate::UpdateDocumentInterface(const TArray<TSharedPtr<IBuilderVersionTransform>> & InUpgradePath,const FMetasoundFrontendVersion & InterfaceVersion,FMetaSoundFrontendDocumentBuilder & Builder)
```

AST · строки 99–130

```
101 Объявляет — const FMetasoundFrontendVersionNumber* LastVersionUpdated = nullptr;
102 Перебор — for (const TSharedPtr<IBuilderVersionTransform>& Transform : InUpgradePath)
104   Если (ensureAlwaysMsgf(Transform.IsValid(), TEXT("Transform should always be provided, even if referencing the default transform, by this point in updating document interfaces")))
106     Если (Transform->Transform(Builder))
108       Записывает в LastVersionUpdated значение &Transform->GetVersion().Number
113 Если (LastVersionUpdated)
115   Объявляет — const FMetasoundFrontendClassMetadata& Metadata = Builder.GetMetasoundAsset().GetDocumentChecked().RootGraph.Metadata;
116   Ветка препроцессора — #if WITH_EDITOR
117     Объявляет — const FString AssetName = *Metadata.GetDisplayName().ToString();
118     Ветка препроцессора — #else
119       Объявляет — const FString AssetName = *Metadata.GetClassName().ToString();
121   Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Asset '%s' interface '%s' updated: '%s' --> '%s'"), *AssetName, *InterfaceVersion.Name.ToString(), *InterfaceVersion.Number.ToString(), *LastVersionUpdated->ToString())
126   Возвращает true
129 Возвращает false
```

<a id="sym-684110"></a>

## Metasound::Frontend::VersioningPrivate::TryUpdateInterfaceFromVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 133 · function

```
bool Metasound::Frontend::VersioningPrivate::TryUpdateInterfaceFromVersion(const FMetasoundFrontendVersion & Version,FMetaSoundFrontendDocumentBuilder & Builder)
```

AST · строки 133–148

```
135 Объявляет — using namespace Metasound::Frontend;
137 Объявляет — const FMetasoundFrontendVersion TargetInterfaceVersion = GetTargetInterfaceVersion(Builder, Version);
138 Если (TargetInterfaceVersion.IsValid())
140   Объявляет — TArray<TSharedPtr<IBuilderVersionTransform>> UpgradePath;
141   Вызывает GetUpdatePathForDocument(Version, TargetInterfaceVersion, UpgradePath)
142   Объявляет — const bool bUpdated = UpdateDocumentInterface(UpgradePath, Version, Builder);
143   Вызывает ensureMsgf(bUpdated, TEXT("Target interface '%s' was out-of-date but interface failed to be updated"), *TargetInterfaceVersion.ToString())
144   Возвращает bUpdated
147 Возвращает false
```

<a id="sym-684111"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::~FMigratePagePropertiesTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 153 · prototype

```
Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::~FMigratePagePropertiesTransform()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684112"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 155 · function

```
bool Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST с фрагментами · строки 155–289

```
157 Объявляет — using namespace Metasound;
159 Объявляет — bool bUpdated = false;
160 Объявляет — auto MigrateInterfaceInputDefaults = [&](FMetasoundFrontendClassInterface& OutInterface) { for (FMetasoundFrontendClassInput& Input : OutInterface.Inputs) { PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Input.DefaultLiteral.IsValid()) { // There were cases where the default literal may have // been set to 'None' incorrectly on struct initialization // instead of invalid after versioning. In this case, don't
							// port the input default as a paged value if valid data
							// already exists.
							if (Input.GetDefaults().IsEmpty())
							{
								Input.AddDefault(Frontend::DefaultPageID) = MoveTemp(Input.DefaultLiteral);
							}

							// Always set default literal to invalid due to a minor versioning issue
							// where the input default used to initialize its type set to 'None' incorrectly. Input.DefaultLiteral = FMetasoundFrontendLiteral::GetInvalid(); bUpdated = true; } PRAGMA_ENABLE_DEPRECATION_WARNINGS } };
186 Объявляет — FMetasoundFrontendDocument& Document = GetDocumentUnsafe(OutBuilder);
187 Объявляет — FMetasoundFrontendGraphClass& GraphClass = Document.RootGraph;
188 Вызывает MigrateInterfaceInputDefaults(GraphClass.GetDefaultInterface())
189 Перебор — for (FMetasoundFrontendClass& Dependency : Document.Dependencies)
191   Вызывает MigrateInterfaceInputDefaults(Dependency.GetDefaultInterface())
194 Если (bUpdated)
196   Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Migrated Class Interface paged input defaults for MetaSound '%s'"), *OutBuilder.GetDebugName())
199 Операция — struct FMigratePageGraphs : public FMetasoundFrontendGraphClass::IPropertyVersionTransform { const UObject& PageGraphMS; public: FMigratePageGraphs(const UObject& InMetaSound) : PageGraphMS(InMetaSound) { } virtual ~FMigratePageGraphs() = default; virtual bool Transform(FMetasoundFrontendGraphClass& OutClass) const override { PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FMetasoundFrontendGraph>& Pages = GetPagesUnsafe(OutClass); if (Pages.IsEmpty()) { Pages.Add(MoveTemp(OutClass.Graph)); OutClass.Graph = { }; METASOUND_VERSIONING_LOG(Display, TEXT("Migrated Class Interface paged graph for MetaSound '%s'"), *PageGraphMS.GetPathName()); return true; } PRAGMA_ENABLE_DEPRECATION_WARNINGS return false; } }
227 Обновляет bUpdated операцией |= с FMigratePageGraphs(OutBuilder.CastDocumentObjectChecked<UObject>()).Transform(GraphClass)
229 Операция — struct FMigrateNodeIds : public FMetasoundFrontendGraphClass::IPropertyVersionTransform { const UObject& NodeIDMS; const FMetasoundFrontendDocument& NodeIDDoc; public: FMigrateNodeIds(const UObject& InMetaSound, const FMetasoundFrontendDocument& InDocument) : NodeIDMS(InMetaSound) , NodeIDDoc(InDocument) { } virtual ~FMigrateNodeIds() = default; virtual bool Transform(FMetasoundFrontendGraphClass& OutClass) const override { TArray<FMetasoundFrontendGraph>& Pages = GetPagesUnsafe(OutClass); bool bNodeIDModified = false; for (FMetasoundFrontendGraph& Graph : Pages) { FGuid NewNodeID; for (FMetasoundFrontendNode& Node : Graph.Nodes) { if (!Node.GetID().IsValid()) { checkf(!NewNodeID.IsValid(), TEXT("More than one node found with zero guid in %s: page %s.  Cannot recover from document corrupted with nodes of the same invalid id"), *NodeIDMS.GetPathName(), *Graph.PageID.ToString()); NewNodeID = FDocumentIDGenerator::Get().CreateNodeID(NodeIDDoc); Node.UpdateID(NewNodeID); METASOUND_VERSIONING_LOG(Display, TEXT("Found node (in '%s': page %s) with zero ID. Updating to '%s'"), *NodeIDMS.GetPathName(), *Graph.PageID.ToString(), *NewNodeID.ToString()) bNodeIDModified = true; for (FMetasoundFrontendEdge& Edge : Graph.Edges) { if (!Edge.ToNodeID.IsValid()) { Edge.ToNodeID = NewNodeID; } if (!Edge.FromNodeID.IsValid()) { Edge.FromNodeID = NewNodeID; } } } } } return bNodeIDModified; } }
286 Обновляет bUpdated операцией |= с FMigrateNodeIds(OutBuilder.CastDocumentObjectChecked<UObject>(), Document).Transform(GraphClass)
288 Возвращает bUpdated
```

<a id="sym-684113"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::__anon73e4c1750302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 161 · function

```
Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::__anon73e4c1750302(FMetasoundFrontendClassInterface& OutInterface)
```

Лямбда AST с фрагментами · строки 161–184

```
160 Захват лямбды — [&]
162 Перебор — for (FMetasoundFrontendClassInput& Input : OutInterface.Inputs)
164   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Input.DefaultLiteral.IsValid())
172   Если (Input.GetDefaults().IsEmpty())
174     Записывает в Input.AddDefault(Frontend::DefaultPageID) значение MoveTemp(Input.DefaultLiteral)
179   Записывает в Input.DefaultLiteral значение FMetasoundFrontendLiteral::GetInvalid()
180   Записывает в bUpdated значение true
182   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-684114"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigratePageGraphs::FMigratePageGraphs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 203 · function

```
Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigratePageGraphs::FMigratePageGraphs(const UObject & InMetaSound)
```

AST · строки 203–206

```
204 Инициализирует — : PageGraphMS(InMetaSound)
205 Пустое тело функции.
```

<a id="sym-684115"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigratePageGraphs::~FMigratePageGraphs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 208 · prototype

```
Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigratePageGraphs::~FMigratePageGraphs()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684116"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigratePageGraphs::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 210 · function

```
bool Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigratePageGraphs::Transform(FMetasoundFrontendGraphClass & OutClass) const
```

AST с фрагментами · строки 210–224

```
212 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FMetasoundFrontendGraph>& Pages = GetPagesUnsafe(OutClass);
214 Если (Pages.IsEmpty())
216   Вызывает Pages.Add(MoveTemp(OutClass.Graph))
217   Записывает в OutClass.Graph значение { }
218   Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Migrated Class Interface paged graph for MetaSound '%s'"), *PageGraphMS.GetPathName())
219   Возвращает true
221 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return false;
```

<a id="sym-684117"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigrateNodeIds::FMigrateNodeIds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 235 · function

```
Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigrateNodeIds::FMigrateNodeIds(const UObject & InMetaSound,const FMetasoundFrontendDocument & InDocument)
```

AST · строки 235–239

```
236 Инициализирует — : NodeIDMS(InMetaSound) , NodeIDDoc(InDocument)
238 Пустое тело функции.
```

<a id="sym-684118"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigrateNodeIds::~FMigrateNodeIds

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 241 · prototype

```
Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigrateNodeIds::~FMigrateNodeIds()
```

Явное объявление · строки 241–241

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684119"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigrateNodeIds::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 243 · function

```
bool Metasound::Frontend::VersioningPrivate::FMigratePagePropertiesTransform::Transform::FMigrateNodeIds::Transform(FMetasoundFrontendGraphClass & OutClass) const
```

AST с фрагментами · строки 243–284

```
245 Объявляет — TArray<FMetasoundFrontendGraph>& Pages = GetPagesUnsafe(OutClass);
247 Объявляет — bool bNodeIDModified = false;
249 Перебор — for (FMetasoundFrontendGraph& Graph : Pages)
251   Объявляет — FGuid NewNodeID;
252   Перебор — for (FMetasoundFrontendNode& Node : Graph.Nodes)
254     Если (!Node.GetID().IsValid())
256       Вызывает checkf(!NewNodeID.IsValid(), TEXT("More than one node found with zero guid in %s: page %s.  Cannot recover from document corrupted with nodes of the same invalid id"), *NodeIDMS.GetPathName(), *Graph.PageID.ToString())
259       Записывает в NewNodeID значение FDocumentIDGenerator::Get().CreateNodeID(NodeIDDoc)
260       Вызывает Node.UpdateID(NewNodeID)
261       Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Found node (in '%s': page %s) with zero ID. Updating to '%s'"), *NodeIDMS.GetPathName(), *Graph.PageID.ToString(), *NewNodeID.ToString())
266       Записывает в bNodeIDModified значение true
267       Перебор — for (FMetasoundFrontendEdge& Edge : Graph.Edges)
269         Если (!Edge.ToNodeID.IsValid())
271           Записывает в Edge.ToNodeID значение NewNodeID
274         Если (!Edge.FromNodeID.IsValid())
276           Записывает в Edge.FromNodeID значение NewNodeID
283 Возвращает bNodeIDModified
```

<a id="sym-684120"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePropertiesTransform::~FMigratePropertiesTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 295 · prototype

```
Metasound::Frontend::VersioningPrivate::FMigratePropertiesTransform::~FMigratePropertiesTransform()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684121"></a>

## Metasound::Frontend::VersioningPrivate::FMigratePropertiesTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 297 · function

```
bool Metasound::Frontend::VersioningPrivate::FMigratePropertiesTransform::Transform(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST · строки 297–306

```
299 Объявляет — const bool bMigratedProperties = GetDocumentUnsafe(OutBuilder).MigrateProperties();
303 Объявляет — const bool bMigratedPages = FMigratePagePropertiesTransform().Transform(OutBuilder);
305 Возвращает bMigratedProperties || bMigratedPages
```

<a id="sym-684122"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::~FVersionDocumentTransform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 312 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::~FVersionDocumentTransform()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684123"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 315 · prototype

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::GetTargetVersion() const
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-684124"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 317 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::TransformInternal(FDocumentHandle) const
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает checkNoEntry()
```

<a id="sym-684125"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 322 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::TransformInternal(FMetasoundFrontendDocument & OutDocument) const
```

AST · строки 322–326

```
324 Объявляет — FDocumentAccessPtr DocAccessPtr = MakeAccessPtr<FDocumentAccessPtr>(OutDocument.AccessPoint, OutDocument);
325 Возвращает TransformInternal(FDocumentController::CreateDocumentHandle(DocAccessPtr))
```

<a id="sym-684126"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 328 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::TransformInternal(FMetaSoundFrontendDocumentBuilder &) const
```

AST · строки 328–330

```
329 Пустое тело функции.
```

<a id="sym-684127"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 333 · function

```
bool Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::Transform(FDocumentHandle InDocument) const
```

AST · строки 333–347

```
335 Если (FMetasoundFrontendDocumentMetadata* Metadata = InDocument->GetMetadata())
337   Объявляет — const FMetasoundFrontendVersionNumber TargetVersion = GetTargetVersion();
338   Если (Metadata->Version.Number < TargetVersion)
340     Вызывает TransformInternal(InDocument)
341     Записывает в Metadata->Version.Number значение TargetVersion
342     Возвращает true
346 Возвращает false
```

<a id="sym-684128"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::Transform

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 349 · function

```
bool Metasound::Frontend::VersioningPrivate::FVersionDocumentTransform::Transform(FMetaSoundFrontendDocumentBuilder & OutDocumentBuilder) const
```

AST · строки 349–362

```
351 Объявляет — const FMetasoundFrontendDocumentMetadata& Metadata = OutDocumentBuilder.GetConstDocumentChecked().Metadata;
353 Объявляет — const FMetasoundFrontendVersionNumber TargetVersion = GetTargetVersion();
354 Если (Metadata.Version.Number < TargetVersion)
356   Вызывает TransformInternal(OutDocumentBuilder)
357   Вызывает OutDocumentBuilder.SetVersionNumber(TargetVersion)
358   Возвращает true
361 Возвращает false
```

<a id="sym-684129"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::~FVersionDocument_1_1

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 372 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::~FVersionDocument_1_1()
```

Явное объявление · строки 372–372

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684130"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::FVersionDocument_1_1

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 374 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::FVersionDocument_1_1(FName InName,const FString & InPath)
```

AST · строки 374–378

```
375 Инициализирует — : Name(InName) , Path(InPath)
377 Пустое тело функции.
```

<a id="sym-684131"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 380 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::GetTargetVersion() const
```

AST · строки 380–383

```
382 Возвращает { 1, 1 }
```

<a id="sym-684132"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 385 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_1::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 385–437

```
387 Ветка препроцессора — #if WITH_EDITOR
388   Объявляет — FGraphHandle GraphHandle = InDocument->GetRootGraph();
389   Объявляет — TArray<FNodeHandle> FrontendNodes = GraphHandle->GetNodes();
390   Объявляет — TArray<FGuid> PageOrder({DefaultPageID});
396   Перебор — for (FNodeHandle& NodeHandle : FrontendNodes)
398     Объявляет — const bool bIsHiddenNode = NodeHandle->GetNodeStyle().Display.Visibility == EMetasoundFrontendNodeStyleDisplayVisibility::Hidden;
399     Объявляет — const bool bIsInputNode = EMetasoundFrontendClassType::Input == NodeHandle->GetClassMetadata().GetType();
400     Объявляет — const bool bIsHiddenInputNode = bIsHiddenNode && bIsInputNode;
402     Если (bIsHiddenInputNode)
405       Объявляет — const FGuid VertexID = GraphHandle->GetVertexIDForInputVertex(NodeHandle->GetNodeName());
406       Объявляет — const FMetasoundFrontendLiteral DefaultLiteral = GraphHandle->GetDefaultInput(VertexID, PageOrder);
409       Объявляет — TArray<FOutputHandle> OutputHandles = NodeHandle->GetOutputs();
410       Если (ensure(OutputHandles.Num() == 1))
412         Объявляет — FOutputHandle OutputHandle = OutputHandles[0];
413         Объявляет — TArray<FInputHandle> Inputs = OutputHandle->GetConnectedInputs();
414         Вызывает OutputHandle->Disconnect()
416         Перебор — for (FInputHandle& Input : Inputs)
418           Если (const FMetasoundFrontendLiteral* Literal = Input->GetClassDefaultLiteral())
420             Если (!Literal->IsEqual(DefaultLiteral))
422               Вызывает Input->SetLiteral(DefaultLiteral)
425           Иначе
427             Вызывает Input->SetLiteral(DefaultLiteral)
431       Вызывает GraphHandle->RemoveNode(*NodeHandle)
434   Ветка препроцессора — #else
435     Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Asset '%s' at '%s' must be saved with editor enabled in order to version document to target version '%s'."), *Name.ToString(), *Path, *GetTargetVersion().ToString())
```

<a id="sym-684133"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::FVersionDocument_1_2

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 448 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::FVersionDocument_1_2(const FName InName,const FString & InPath)
```

AST · строки 448–452

```
449 Инициализирует — : Name(InName) , Path(InPath)
451 Пустое тело функции.
```

<a id="sym-684134"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::~FVersionDocument_1_2

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 453 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::~FVersionDocument_1_2()
```

Явное объявление · строки 453–453

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684135"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 455 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::GetTargetVersion() const
```

AST · строки 455–458

```
457 Возвращает { 1, 2 }
```

<a id="sym-684136"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 460 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_2::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 460–472

```
462 Ветка препроцессора — #if WITH_EDITOR
463   Объявляет — const FMetasoundFrontendGraphClass& GraphClass = InDocument->GetRootGraphClass();
464   Объявляет — FMetasoundFrontendClassMetadata Metadata = GraphClass.Metadata;
466   Вызывает Metadata.SetClassName({ "GraphAsset", Name, *Path })
467   Вызывает Metadata.SetDisplayName(FText::FromString(Name.ToString()))
468   Вызывает InDocument->GetRootGraph()->SetGraphMetadata(Metadata)
469   Ветка препроцессора — #else
470     Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Asset '%s' at '%s' must be saved with editor enabled in order to version document to target version '%s'."), *Name.ToString(), *Path, *GetTargetVersion().ToString())
```

<a id="sym-684137"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_3::~FVersionDocument_1_3

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 479 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_3::~FVersionDocument_1_3()
```

Явное объявление · строки 479–479

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684138"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_3::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 481 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_3::GetTargetVersion() const
```

AST · строки 481–484

```
483 Возвращает {1, 3}
```

<a id="sym-684139"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_3::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 486 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_3::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 486–496

```
488 Объявляет — const FMetasoundFrontendGraphClass& GraphClass = InDocument->GetRootGraphClass();
489 Объявляет — FMetasoundFrontendClassMetadata Metadata = GraphClass.Metadata;
491 Объявляет — FMetasoundFrontendDocument* Document = InDocument->GetDocumentPtr().Get();
492 Вызывает check(Document)
494 Вызывает Metadata.SetClassName(FMetasoundFrontendClassName { FName(), *FDocumentIDGenerator::Get().CreateClassID(*Document).ToString(), FName() })
495 Вызывает InDocument->GetRootGraph()->SetGraphMetadata(Metadata)
```

<a id="sym-684140"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_4::~FVersionDocument_1_4

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 503 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_4::~FVersionDocument_1_4()
```

Явное объявление · строки 503–503

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684141"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_4::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 505 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_4::GetTargetVersion() const
```

AST · строки 505–508

```
507 Возвращает {1, 4}
```

<a id="sym-684142"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_4::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 510 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_4::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 510–563

```
512 Объявляет — FMetasoundFrontendDocumentMetadata* Metadata = InDocument->GetMetadata();
513 Вызывает check(Metadata)
514 Вызывает check(Metadata->Version.Number.Major == 1)
515 Вызывает check(Metadata->Version.Number.Minor == 3)
517 Объявляет — const TSet<FMetasoundFrontendVersion>& Interfaces = InDocument->GetInterfaceVersions();
522 Если (ensure(Interfaces.IsEmpty()))
526   Объявляет — static const FMetasoundFrontendVersion PreexistingInterfaceVersions[] = { FMetasoundFrontendVersion{"MetaSound", {1, 0}}, FMetasoundFrontendVersion{"MonoSource", {1, 0}}, FMetasoundFrontendVersion{"StereoSource", {1, 0}}, FMetasoundFrontendVersion{"MonoSource", {1, 1}}, FMetasoundFrontendVersion{"StereoSource", {1, 1}} };
533   Объявляет — static const int32 NumPreexistingInterfaceVersions = sizeof(PreexistingInterfaceVersions) / sizeof(PreexistingInterfaceVersions[0]);
535   Объявляет — TArray<FMetasoundFrontendInterface> CandidateInterfaces;
536   Объявляет — IInterfaceRegistry& InterfaceRegistry = IInterfaceRegistry::Get();
537   Цикл — for (int32 i = 0; i < NumPreexistingInterfaceVersions; i++)
539     Объявляет — FMetasoundFrontendInterface Interface;
540     Если (InterfaceRegistry.FindInterface(PreexistingInterfaceVersions[i], Interface))
542       Вызывает CandidateInterfaces.Add(Interface)
546   Объявляет — const FMetasoundFrontendGraphClass& RootGraph = InDocument->GetRootGraphClass();
547   Объявляет — const TArray<FMetasoundFrontendClass>& Dependencies = InDocument->GetDependencies();
548   Объявляет — const TArray<FMetasoundFrontendGraphClass>& Subgraphs = InDocument->GetSubgraphs();
550   Если (const FMetasoundFrontendInterface* Interface = FindMostSimilarInterfaceSupportingEnvironment(RootGraph, Dependencies, Subgraphs, CandidateInterfaces))
552     Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Assigned interface [InterfaceVersion:%s] to document [RootGraphClassName:%s]"), *Interface->Metadata.Version.ToString(), *RootGraph.Metadata.GetClassName().ToString())
555     Вызывает InDocument->AddInterfaceVersion(Interface->Metadata.Version)
557   Иначе
559     Вызывает METASOUND_VERSIONING_LOG(Warning, TEXT("Failed to find interface for document [RootGraphClassName:%s]"), *RootGraph.Metadata.GetClassName().ToString())
```

<a id="sym-684143"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::FVersionDocument_1_5

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 573 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::FVersionDocument_1_5(FName InName,const FString & InPath)
```

AST · строки 573–577

```
574 Инициализирует — : Name(InName) , Path(InPath)
576 Пустое тело функции.
```

<a id="sym-684144"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::~FVersionDocument_1_5

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 578 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::~FVersionDocument_1_5()
```

Явное объявление · строки 578–578

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684145"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 580 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::GetTargetVersion() const
```

AST · строки 580–583

```
582 Возвращает { 1, 5 }
```

<a id="sym-684146"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 585 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_5::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 585–599

```
587 Ветка препроцессора — #if WITH_EDITOR
588   Объявляет — const FMetasoundFrontendClassMetadata& Metadata = InDocument->GetRootGraphClass().Metadata;
589   Объявляет — const FText NewAssetName = FText::FromString(Name.ToString());
590   Если (Metadata.GetDisplayName().CompareTo(NewAssetName) != 0)
592     Объявляет — FMetasoundFrontendClassMetadata NewMetadata = Metadata;
593     Вызывает NewMetadata.SetDisplayName(NewAssetName)
594     Вызывает InDocument->GetRootGraph()->SetGraphMetadata(NewMetadata)
596   Ветка препроцессора — #else
597     Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Asset '%s' at '%s' must be saved with editor enabled in order to version document to target version '%s'."), *Name.ToString(), *Path, *GetTargetVersion().ToString())
```

<a id="sym-684147"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::FVersionDocument_1_6

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 606 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::FVersionDocument_1_6()
```

Явное объявление · строки 606–606

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684148"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::~FVersionDocument_1_6

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 607 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::~FVersionDocument_1_6()
```

Явное объявление · строки 607–607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684149"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 609 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::GetTargetVersion() const
```

AST · строки 609–612

```
611 Возвращает { 1, 6 }
```

<a id="sym-684150"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 614 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_6::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 614–621

```
616 Объявляет — FMetasoundFrontendDocument* Document = InDocument->GetDocumentPtr().Get();
617 Вызывает check(Document)
618 Объявляет — const FGuid NewAssetClassID = FDocumentIDGenerator::Get().CreateClassID(*Document);
619 Объявляет — const FMetasoundFrontendGraphClass& Class = InDocument->GetRootGraphClass();
620 Вызывает const_cast<FMetasoundFrontendGraphClass&>(Class).Metadata.SetClassName(FMetasoundFrontendClassName({ }, FName(*NewAssetClassID.ToString()), { }))
```

<a id="sym-684151"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::FVersionDocument_1_7

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 631 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::FVersionDocument_1_7(FName InName,const FString & InPath)
```

AST · строки 631–635

```
632 Инициализирует — : Name(InName) , Path(InPath)
634 Пустое тело функции.
```

<a id="sym-684152"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::~FVersionDocument_1_7

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 636 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::~FVersionDocument_1_7()
```

Явное объявление · строки 636–636

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684153"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 638 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::GetTargetVersion() const
```

AST · строки 638–641

```
640 Возвращает { 1, 7 }
```

<a id="sym-684154"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 643 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 643–675

```
645 Ветка препроцессора — #if WITH_EDITOR
646   Объявляет — auto RenameTransform = [](FNodeHandle NodeHandle) { // Required nodes are all (at the point of this transform) providing // unique names and customized display names (ex. 'Audio' for both mono & // L/R output, On Play, & 'On Finished'), so do not replace them by nulling // out the guid as a name and using the converted FName of the FText DisplayName. if (!NodeHandle->IsInterfaceMember()) { const FName NewNodeName = *NodeHandle->GetDisplayName().ToString(); NodeHandle->IterateInputs([&](FInputHandle InputHandle) { InputHandle->SetName(NewNodeName); }); NodeHandle->IterateOutputs([&](FOutputHandle OutputHandle) { OutputHandle->SetName(NewNodeName); }); NodeHandle->SetDisplayName(FText()); NodeHandle->SetNodeName(NewNodeName); } };
670   Вызывает InDocument->GetRootGraph()->IterateNodes(RenameTransform, EMetasoundFrontendClassType::Input)
671   Вызывает InDocument->GetRootGraph()->IterateNodes(RenameTransform, EMetasoundFrontendClassType::Output)
672   Ветка препроцессора — #else
673     Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Asset '%s' at '%s' must be saved with editor enabled in order to version document to target version '%s'."), *Name.ToString(), *Path, *GetTargetVersion().ToString())
```

<a id="sym-684155"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal::__anon73e4c1750402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 647 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal::__anon73e4c1750402(FNodeHandle NodeHandle)
```

Лямбда AST · строки 647–668

```
646 Захват лямбды — []
652 Если (!NodeHandle->IsInterfaceMember())
654   Объявляет — const FName NewNodeName = *NodeHandle->GetDisplayName().ToString();
655   Вызывает NodeHandle->IterateInputs([&](FInputHandle InputHandle) { InputHandle->SetName(NewNodeName); })
660   Вызывает NodeHandle->IterateOutputs([&](FOutputHandle OutputHandle) { OutputHandle->SetName(NewNodeName); })
665   Вызывает NodeHandle->SetDisplayName(FText())
666   Вызывает NodeHandle->SetNodeName(NewNodeName)
```

<a id="sym-684156"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal::__anon73e4c1750402::__anon73e4c1750502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 656 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal::__anon73e4c1750402::__anon73e4c1750502(FInputHandle InputHandle)
```

Лямбда AST · строки 656–658

```
655 Захват лямбды — [&]
657 Вызывает InputHandle->SetName(NewNodeName)
```

<a id="sym-684157"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal::__anon73e4c1750402::__anon73e4c1750602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 661 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_7::TransformInternal::__anon73e4c1750402::__anon73e4c1750602(FOutputHandle OutputHandle)
```

Лямбда AST · строки 661–663

```
660 Захват лямбды — [&]
662 Вызывает OutputHandle->SetName(NewNodeName)
```

<a id="sym-684158"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::FVersionDocument_1_8

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 685 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::FVersionDocument_1_8(FName InName,const FString & InPath)
```

AST · строки 685–689

```
686 Инициализирует — : Name(InName) , Path(InPath)
688 Пустое тело функции.
```

<a id="sym-684159"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::~FVersionDocument_1_8

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 690 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::~FVersionDocument_1_8()
```

Явное объявление · строки 690–690

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684160"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 692 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::GetTargetVersion() const
```

AST · строки 692–695

```
694 Возвращает { 1, 8 }
```

<a id="sym-684161"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 697 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 697–766

```
699 Ветка препроцессора — #if WITH_EDITOR
703   Вызывает checkf(InDocument->GetMetadata()->Version.Number <= FMetasoundFrontendVersionNumber(1, 14), TEXT("Migration of page properties needs to happen before the introduction of node configuration to the document"))
707   Вызывает InDocument->IterateDependencies([](FMetasoundFrontendClass& Dependency) { constexpr bool bSerializeText = false; Dependency.Metadata.SetSerializeText(bSerializeText); for (FMetasoundFrontendClassInput& Input : Dependency.GetDefaultInterface().Inputs) { Input.Metadata.SetSerializeText(false); } for (FMetasoundFrontendClassOutput& Output : Dependency.GetDefaultInterface().Outputs) { Output.Metadata.SetSerializeText(false); } })
723   Объявляет — const TSet<FMetasoundFrontendVersion>& InterfaceVersions = InDocument->GetInterfaceVersions();
725   Операция — using FNameDataTypePair = TPair<FName, FName>;
726   Объявляет — TSet<FNameDataTypePair> InterfaceInputs;
727   Объявляет — TSet<FNameDataTypePair> InterfaceOutputs;
729   Перебор — for (const FMetasoundFrontendVersion& Version : InterfaceVersions)
731     Объявляет — FMetasoundFrontendInterface Interface;
732     Объявляет — const bool bFound = IInterfaceRegistry::Get().FindInterface(Version, Interface);
733     Если (ensure(bFound))
735       Вызывает Algo::Transform(Interface.Inputs, InterfaceInputs, [](const FMetasoundFrontendClassInput& Input) { return FNameDataTypePair(Input.Name, Input.TypeName); })
740       Вызывает Algo::Transform(Interface.Outputs, InterfaceOutputs, [](const FMetasoundFrontendClassOutput& Output) { return FNameDataTypePair(Output.Name, Output.TypeName); })
748   Объявляет — FMetasoundFrontendGraphClass RootGraphClass = InDocument->GetRootGraphClass();
749   Перебор — for (FMetasoundFrontendClassInput& Input : RootGraphClass.GetDefaultInterface().Inputs)
751     Объявляет — const bool bSerializeText = !InterfaceInputs.Contains(FNameDataTypePair(Input.Name, Input.TypeName));
752     Вызывает Input.Metadata.SetSerializeText(bSerializeText)
756   Перебор — for (FMetasoundFrontendClassOutput& Output : RootGraphClass.GetDefaultInterface().Outputs)
758     Объявляет — const bool bSerializeText = !InterfaceOutputs.Contains(FNameDataTypePair(Output.Name, Output.TypeName));
759     Вызывает Output.Metadata.SetSerializeText(bSerializeText)
762   Вызывает InDocument->SetRootGraphClass(MoveTemp(RootGraphClass))
763   Ветка препроцессора — #else
764     Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Asset '%s' at '%s' must be saved with editor enabled in order to version document to target version '%s'."), *Name.ToString(), *Path, *GetTargetVersion().ToString())
```

<a id="sym-684162"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal::__anon73e4c1750702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 708 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal::__anon73e4c1750702(FMetasoundFrontendClass& Dependency)
```

Лямбда AST · строки 708–721

```
707 Захват лямбды — []
709 Объявляет — constexpr bool bSerializeText = false;
710 Вызывает Dependency.Metadata.SetSerializeText(bSerializeText)
712 Перебор — for (FMetasoundFrontendClassInput& Input : Dependency.GetDefaultInterface().Inputs)
714   Вызывает Input.Metadata.SetSerializeText(false)
717 Перебор — for (FMetasoundFrontendClassOutput& Output : Dependency.GetDefaultInterface().Outputs)
719   Вызывает Output.Metadata.SetSerializeText(false)
```

<a id="sym-684163"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal::__anon73e4c1750802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 736 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal::__anon73e4c1750802(const FMetasoundFrontendClassInput& Input)
```

Лямбда AST · строки 736–738

```
735 Захват лямбды — []
737 Возвращает FNameDataTypePair(Input.Name, Input.TypeName)
```

<a id="sym-684164"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal::__anon73e4c1750902

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 741 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_8::TransformInternal::__anon73e4c1750902(const FMetasoundFrontendClassOutput& Output)
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — []
742 Возвращает FNameDataTypePair(Output.Name, Output.TypeName)
```

<a id="sym-684165"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::FVersionDocument_1_9

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 776 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::FVersionDocument_1_9(FName InName,const FString & InPath)
```

AST · строки 776–780

```
777 Инициализирует — : Name(InName) , Path(InPath)
779 Пустое тело функции.
```

<a id="sym-684166"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::~FVersionDocument_1_9

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 781 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::~FVersionDocument_1_9()
```

Явное объявление · строки 781–781

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684167"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 783 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::GetTargetVersion() const
```

AST · строки 783–786

```
785 Возвращает { 1, 9 }
```

<a id="sym-684168"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 788 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_9::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 788–800

```
790 Ветка препроцессора — #if WITH_EDITOR
794   Объявляет — FMetasoundFrontendGraphClass RootGraphClass = InDocument->GetRootGraphClass();
795   Вызывает RootGraphClass.Metadata.SetDisplayName(FText())
796   Вызывает InDocument->SetRootGraphClass(MoveTemp(RootGraphClass))
797   Ветка препроцессора — #else
798     Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Asset '%s' at '%s' must be saved with editor enabled in order to version document to target version '%s'."), *Name.ToString(), *Path, *GetTargetVersion().ToString())
```

<a id="sym-684169"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_10::~FVersionDocument_1_10

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 807 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_10::~FVersionDocument_1_10()
```

Явное объявление · строки 807–807

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684170"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_10::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 809 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_10::GetTargetVersion() const
```

AST · строки 809–812

```
811 Возвращает { 1, 10 }
```

<a id="sym-684171"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_10::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 814 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_10::TransformInternal(FDocumentHandle InDocument) const
```

AST с фрагментами · строки 814–824

```
816 Объявляет — FMetasoundFrontendGraphClass Class = InDocument->GetRootGraphClass();
817 Объявляет — FMetasoundFrontendGraphClassPresetOptions PresetOptions = Class.PresetOptions;
819 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Class.PresetOptions.bIsPreset = Class.Metadata.GetAndClearAutoUpdateManagesInterface_Deprecated();
821 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InDocument->SetRootGraphClass(MoveTemp(Class));
```

<a id="sym-684172"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::~FVersionDocument_1_11

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 831 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::~FVersionDocument_1_11()
```

Явное объявление · строки 831–831

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684173"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 833 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::GetTargetVersion() const
```

AST · строки 833–836

```
835 Возвращает { 1, 11 }
```

<a id="sym-684174"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 838 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::TransformInternal(FDocumentHandle InDocument) const
```

AST · строки 838–850

```
842 Вызывает InDocument->GetRootGraph()->IterateNodes([](FNodeHandle NodeHandle) { TArray<FInputHandle> NodeInputs = NodeHandle->GetInputs(); for (FInputHandle NodeInput : NodeInputs) { NodeInput->ClearConnectedObjectLiterals(); } })
```

<a id="sym-684175"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::TransformInternal::__anon73e4c1750a02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 843 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_11::TransformInternal::__anon73e4c1750a02(FNodeHandle NodeHandle)
```

Лямбда AST · строки 843–849

```
842 Захват лямбды — []
844 Объявляет — TArray<FInputHandle> NodeInputs = NodeHandle->GetInputs();
845 Перебор — for (FInputHandle NodeInput : NodeInputs)
847   Вызывает NodeInput->ClearConnectedObjectLiterals()
```

<a id="sym-684176"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::FVersionDocument_1_12

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 860 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::FVersionDocument_1_12(FName InName,const FSoftObjectPath & InAssetPath)
```

AST · строки 860–864

```
861 Инициализирует — : Name(InName) , Path(&InAssetPath)
863 Пустое тело функции.
```

<a id="sym-684177"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::~FVersionDocument_1_12

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 865 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::~FVersionDocument_1_12()
```

Явное объявление · строки 865–865

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684178"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 867 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::GetTargetVersion() const
```

AST · строки 867–870

```
869 Возвращает { 1, 12 }
```

<a id="sym-684179"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 872 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_12::TransformInternal(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST · строки 872–892

```
874 Объявляет — using namespace VersioningPrivate;
876 Если (IsRunningCookCommandlet())
878   Если (DocumentTransform::GetVersioningLoggingEnabled())
880     Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Resave recommended: Asset '%s' at '%s' skipped migrated editor data/creation of input template nodes during cook to target document version '%s'."), *Name.ToString(), *Path->ToString(), *GetTargetVersion().ToString())
883 Иначе
889   Вызывает OutBuilder.GetMetasoundAsset().MigrateEditorGraph(OutBuilder)
890   Вызывает METASOUND_VERSIONING_LOG(Display, TEXT("Resave recommended: Asset '%s' at '%s' successfully migrated editor data in target document version '%s'."), *Name.ToString(), *Path->ToString(), *GetTargetVersion().ToString())
```

<a id="sym-684180"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_13::~FVersionDocument_1_13

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 899 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_13::~FVersionDocument_1_13()
```

Явное объявление · строки 899–899

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684181"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_13::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 901 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_13::GetTargetVersion() const
```

AST · строки 901–904

```
903 Возвращает { 1, 13 }
```

<a id="sym-684182"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_13::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 906 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_13::TransformInternal(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST · строки 906–912

```
907 Пустое тело функции.
```

<a id="sym-684183"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_14::~FVersionDocument_1_14

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 919 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_14::~FVersionDocument_1_14()
```

Явное объявление · строки 919–919

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684184"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_14::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 921 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_14::GetTargetVersion() const
```

AST · строки 921–924

```
923 Возвращает { 1, 14 }
```

<a id="sym-684185"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_14::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 926 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_14::TransformInternal(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST · строки 926–966

```
932 Объявляет — FMetasoundFrontendDocument& Document = const_cast<FMetasoundFrontendDocument&>(OutBuilder.GetConstDocumentChecked());
937 Вызывает checkf(Document.Metadata.Version.Number <= FMetasoundFrontendVersionNumber(1, 14), TEXT("Migration of page properties needs to happen before the introduction of node configuration to the document"))
939 Перебор — for (FMetasoundFrontendClassInput& Input : Document.RootGraph.GetDefaultInterface().Inputs)
941   Объявляет — int32 PageIDIndex = INDEX_NONE;
942   Объявляет — TArray<FMetasoundFrontendClassInputDefault>& Defaults = const_cast<TArray<FMetasoundFrontendClassInputDefault>&>(Input.GetDefaults());
943   Цикл — for (int32 Index = 0; Index < Defaults.Num(); ++Index)
945     Объявляет — FMetasoundFrontendClassInputDefault& Default = Defaults[Index];
946     Объявляет — const bool bIsDefault = Default.PageID == Frontend::DefaultPageID;
947     Если (bIsDefault)
949       Если (PageIDIndex == INDEX_NONE)
951         Записывает в PageIDIndex значение Index
953       Иначе
955         Вызывает Defaults.RemoveAt(PageIDIndex)
956         Выходит из ближайшего цикла или switch — break;
965 Вызывает OutBuilder.Reload()
```

<a id="sym-684186"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::~FVersionDocument_1_15

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 973 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::~FVersionDocument_1_15()
```

Явное объявление · строки 973–973

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684187"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 975 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::GetTargetVersion() const
```

AST · строки 975–978

```
977 Возвращает { 1, 15 }
```

<a id="sym-684188"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 980 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::TransformInternal(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST · строки 980–1030

```
986 Объявляет — FMetasoundFrontendDocument& Document = const_cast<FMetasoundFrontendDocument&>(OutBuilder.GetConstDocumentChecked());
988 Объявляет — auto CompareForUnique = [&](const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS) { return InLHS.ID == InRHS.ID; };
993 Объявляет — auto CompareForSort = [&](const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS) { // Sort by ID if (InLHS.ID < InRHS.ID) { return true; } else if (InRHS.ID < InLHS.ID) { return false; } // If IDs are equal, sort by version number descending else if (InLHS.Metadata.GetVersion() > InRHS.Metadata.GetVersion()) { return true; } else if (InLHS.Metadata.GetVersion() < InRHS.Metadata.GetVersion()) { return false; } else { // if IDs and version numbers are equal, sort by number of inputs & outputs descending const int32 NumLHSVertices = InLHS.GetDefaultInterface().Inputs.Num() + InLHS.GetDefaultInterface().Outputs.Num(); const int32 NumRHSVertices = InRHS.GetDefaultInterface().Inputs.Num() + InRHS.GetDefaultInterface().Outputs.Num(); return NumLHSVertices > NumRHSVertices; } };
1023 Вызывает Algo::Sort(Document.Dependencies, CompareForSort)
1024 Вызывает Document.Dependencies.SetNum(Algo::Unique(Document.Dependencies, CompareForUnique))
1029 Вызывает OutBuilder.Reload()
```

<a id="sym-684189"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::TransformInternal::__anon73e4c1750b02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 989 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::TransformInternal::__anon73e4c1750b02(const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS)
```

Лямбда AST · строки 989–991

```
988 Захват лямбды — [&]
990 Возвращает InLHS.ID == InRHS.ID
```

<a id="sym-684190"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::TransformInternal::__anon73e4c1750c02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 994 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_15::TransformInternal::__anon73e4c1750c02(const FMetasoundFrontendClass& InLHS, const FMetasoundFrontendClass& InRHS)
```

Лямбда AST · строки 994–1021

```
993 Захват лямбды — [&]
996 Если (InLHS.ID < InRHS.ID)
998   Возвращает true
1000 Иначе
1000   Если (InRHS.ID < InLHS.ID)
1002     Возвращает false
1005   Иначе
1005     Если (InLHS.Metadata.GetVersion() > InRHS.Metadata.GetVersion())
1007       Возвращает true
1009     Иначе
1009       Если (InLHS.Metadata.GetVersion() < InRHS.Metadata.GetVersion())
1011         Возвращает false
1013       Иначе
1016         Объявляет — const int32 NumLHSVertices = InLHS.GetDefaultInterface().Inputs.Num() + InLHS.GetDefaultInterface().Outputs.Num();
1017         Объявляет — const int32 NumRHSVertices = InRHS.GetDefaultInterface().Inputs.Num() + InRHS.GetDefaultInterface().Outputs.Num();
1019         Возвращает NumLHSVertices > NumRHSVertices
```

<a id="sym-684191"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_16::~FVersionDocument_1_16

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1037 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_16::~FVersionDocument_1_16()
```

Явное объявление · строки 1037–1037

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684192"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_16::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1039 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_16::GetTargetVersion() const
```

AST · строки 1039–1042

```
1041 Возвращает { 1, 16 }
```

<a id="sym-684193"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_16::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1044 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_16::TransformInternal(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST с фрагментами · строки 1044–1055

```
1046 Объявляет — const FMetasoundFrontendDocument& Document = OutBuilder.GetConstDocumentChecked();
1048 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Document.RootGraph.Metadata.GetIsDeprecated())
1051 Вызывает OutBuilder.AddAccessFlags(EMetasoundFrontendClassAccessFlags::Deprecated)
1052 Вызывает OutBuilder.RemoveAccessFlags(EMetasoundFrontendClassAccessFlags::Referenceable)
1054 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-684194"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::~FVersionDocument_1_17

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1062 · prototype

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::~FVersionDocument_1_17()
```

Явное объявление · строки 1062–1062

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684195"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::GetTargetVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1064 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::GetTargetVersion() const
```

AST · строки 1064–1067

```
1066 Возвращает { 1, 17 }
```

<a id="sym-684196"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::FindReferencedMetaSound_Legacy

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1070 · function

```
TScriptInterface<IMetaSoundDocumentInterface> Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::FindReferencedMetaSound_Legacy(const FMetaSoundFrontendDocumentBuilder & Builder)
```

AST · строки 1070–1114

```
1074 Объявляет — FMetaSoundAssetKey NodeAssetKey;
1075 Объявляет — auto FindExternalNode = [&Builder, &NodeAssetKey](const FMetasoundFrontendNode& Node) { const FMetasoundFrontendClass* Class = Builder.FindDependency(Node.ClassID); check(Class); if (Class->Metadata.GetType() == EMetasoundFrontendClassType::External) { NodeAssetKey = FMetaSoundAssetKey(Class->Metadata); return true; } return false; };
1088 Объявляет — const FMetasoundFrontendNode* Node = Builder.FindConstBuildGraphChecked().Nodes.FindByPredicate(FindExternalNode);
1089 Если (Node != nullptr)
1091   Объявляет — const TArray<FMetasoundAssetBase*> ReferencedAssets = Builder.GetMetasoundAsset().GetReferencedAssets();
1093   Если (ReferencedAssets.Num() != 1)
1095     Вызывает METASOUND_VERSIONING_LOG(Warning, TEXT("More than one asset reference found when migrating preset to configuration for asset '%s'"), *Builder.GetDebugName())
1098   Перебор — for (FMetasoundAssetBase* RefAsset : ReferencedAssets)
1100     Объявляет — TScriptInterface<IMetaSoundDocumentInterface> RefDocInterface = RefAsset->GetOwningAsset();
1101     Если (RefDocInterface.GetObject() != nullptr)
1103       Объявляет — const FMetaSoundAssetKey AssetKey(RefDocInterface->GetConstDocument().RootGraph.Metadata);
1104       Если (AssetKey == NodeAssetKey)
1106         Возвращает RefDocInterface
1112 Вызывает METASOUND_VERSIONING_LOG(Error, TEXT("Failed to find MetaSound parent for preset with key '%s' on asset '%s'"), *NodeAssetKey.ToString(), *Builder.GetDebugName())
1113 Возвращает { }
```

<a id="sym-684197"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::FindReferencedMetaSound_Legacy::__anon73e4c1750d02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1076 · function

```
Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::FindReferencedMetaSound_Legacy::__anon73e4c1750d02(const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 1076–1086

```
1075 Захват лямбды — [&Builder, &NodeAssetKey]
1077 Объявляет — const FMetasoundFrontendClass* Class = Builder.FindDependency(Node.ClassID);
1078 Вызывает check(Class)
1079 Если (Class->Metadata.GetType() == EMetasoundFrontendClassType::External)
1081   Записывает в NodeAssetKey значение FMetaSoundAssetKey(Class->Metadata)
1082   Возвращает true
1085 Возвращает false
```

<a id="sym-684198"></a>

## Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::TransformInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1117 · function

```
void Metasound::Frontend::VersioningPrivate::FVersionDocument_1_17::TransformInternal(FMetaSoundFrontendDocumentBuilder & OutBuilder) const
```

AST с фрагментами · строки 1117–1156

```
1119 Объявляет — const FMetasoundFrontendDocument& Document = OutBuilder.GetConstDocumentChecked();
1121 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FMetasoundFrontendGraphClassPresetOptions
1122 Записывает в & PresetOptions значение Document.RootGraph.PresetOptions
1123 Объявляет — bool& bIsPreset = const_cast<bool&>(PresetOptions.bIsPreset);
1124 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1155 Вызывает const_cast<TSet<FName>&>(PresetOptions.InputsInheritingDefault).Empty()
```

<a id="sym-684199"></a>

## Metasound::Frontend::VersioningPrivate::VersionBuilderDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1159 · function

```
bool Metasound::Frontend::VersioningPrivate::VersionBuilderDocument(FMetaSoundFrontendDocumentBuilder & Builder)
```

AST · строки 1159–1174

```
1161 Объявляет — UObject& DocObject = Builder.CastDocumentObjectChecked<UObject>();
1162 Объявляет — const FName Name = DocObject.GetFName();
1163 Объявляет — const FString Path = DocObject.GetPathName();
1165 Объявляет — bool bWasUpdated = false;
1166 Обновляет bWasUpdated операцией |= с FVersionDocument_1_12(Name, Path).Transform(Builder)
1167 Обновляет bWasUpdated операцией |= с FVersionDocument_1_13().Transform(Builder)
1168 Обновляет bWasUpdated операцией |= с FVersionDocument_1_14().Transform(Builder)
1169 Обновляет bWasUpdated операцией |= с FVersionDocument_1_15().Transform(Builder)
1170 Обновляет bWasUpdated операцией |= с FVersionDocument_1_16().Transform(Builder)
1171 Обновляет bWasUpdated операцией |= с FVersionDocument_1_17().Transform(Builder)
1173 Возвращает bWasUpdated
```

<a id="sym-684200"></a>

## Metasound::Frontend::FVersioningManager::~FVersioningManager

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1177 · function

```
Metasound::Frontend::FVersioningManager::~FVersioningManager()
```

AST · строки 1177–1185

```
1179 Объявляет — using namespace UE::Tasks;
1181 Объявляет — TArray<FTask> PendingTasks;
1182 Вызывает Algo::Transform(ActiveVersionTaskData, PendingTasks, [](const TPair<FUniqueId, FTaskData>& Pair) { return Pair.Value.Task; })
1183 Вызывает UE::Tasks::Wait(PendingTasks)
1184 Вызывает ActiveVersionTaskData.Reset()
```

<a id="sym-684201"></a>

## Metasound::Frontend::FVersioningManager::~FVersioningManager::__anon73e4c1750e02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1182 · function

```
Metasound::Frontend::FVersioningManager::~FVersioningManager::__anon73e4c1750e02(const TPair<FUniqueId, FTaskData>& Pair)
```

Лямбда AST · строки 1182–1182

```
1182 Захват лямбды — []
1182 Возвращает Pair.Value.Task
```

<a id="sym-684202"></a>

## Metasound::Frontend::FVersioningManager::Get

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1187 · function

```
FVersioningManager & Metasound::Frontend::FVersioningManager::Get()
```

Границы Ctags · строки 1187–1200

```
1189 Объявляет — using namespace VersioningPrivate;
1195 Если (!VersioningManager.IsValid())
1197   Записывает в VersioningManager значение MakeUnique<FVersioningManager>()
1199 Возвращает *VersioningManager
```

<a id="sym-684203"></a>

## Metasound::Frontend::FVersioningManager::Initialize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1202 · function

```
void Metasound::Frontend::FVersioningManager::Initialize()
```

AST · строки 1202–1209

```
1204 Объявляет — using namespace VersioningPrivate;
1205 Если (!VersioningManager.IsValid())
1207   Записывает в VersioningManager значение MakeUnique<FVersioningManager>()
```

<a id="sym-684204"></a>

## Metasound::Frontend::FVersioningManager::Shutdown

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1211 · function

```
void Metasound::Frontend::FVersioningManager::Shutdown()
```

AST · строки 1211–1215

```
1213 Объявляет — using namespace VersioningPrivate;
1214 Вызывает VersioningManager.Reset()
```

<a id="sym-684205"></a>

## Metasound::Frontend::FVersioningManager::ChangeIDComparisonEnabledInAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1217 · function

```
bool Metasound::Frontend::FVersioningManager::ChangeIDComparisonEnabledInAutoUpdate()
```

Результат определяет оператор != для левого операнда VersioningPrivate::MetaSoundAutoUpdateUseAssetChangeIDsCVar и правого операнда 0.

AST · строки 1217–1220

```
1219 Возвращает VersioningPrivate::MetaSoundAutoUpdateUseAssetChangeIDsCVar != 0
```

<a id="sym-684206"></a>

## Metasound::Frontend::FVersioningManager::GetMaxDocumentVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1222 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::FVersioningManager::GetMaxDocumentVersion()
```

AST · строки 1222–1225

```
1224 Возвращает FMetasoundFrontendVersionNumber { 1, 17 }
```

<a id="sym-684207"></a>

## Metasound::Frontend::FVersioningManager::GetPageMigrationVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1227 · function

```
FMetasoundFrontendVersionNumber Metasound::Frontend::FVersioningManager::GetPageMigrationVersion()
```

AST · строки 1227–1230

```
1229 Возвращает FMetasoundFrontendVersionNumber { 1, 13 }
```

<a id="sym-684208"></a>

## Metasound::Frontend::FVersioningManager::VersionAssetAsync

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1232 · function

```
void Metasound::Frontend::FVersioningManager::VersionAssetAsync(UObject & InMetaSound,bool bIsDeterministic)
```

AST · строки 1232–1341

```
1234 Объявляет — TScriptInterface<IMetaSoundDocumentInterface> DocInterface(&InMetaSound);
1235 Если (!ensureAlwaysMsgf(DocInterface.GetObject(), TEXT("Failed to version MetaSound '%s': Object does not implement MetaSound Document Interface."), *InMetaSound.GetName()))
1237   Завершает вызов без значения
1240 Если (!ensureAlwaysMsgf(InMetaSound.IsAsset(), TEXT("Failed to version MetaSound '%s': Only serialized MetaSound assets require versioning."), *InMetaSound.GetName()))
1242   Завершает вызов без значения
1245 Объявляет — const FUniqueId AssetId = InMetaSound.GetUniqueID();
1248 Объявляет — FScopeLock Lock(&ActiveVersionCritSection);
1249 Если (ActiveVersionTaskData.Contains(AssetId))
1251   Завершает вызов без значения
1257 Вызывает WaitUntilVersioningReferencesComplete(InMetaSound)
1259 Вызывает check(DocInterface.GetObject())
1260 Объявляет — const FMetasoundFrontendDocument& Document = DocInterface->GetConstDocument();
1261 Объявляет — const FMetasoundFrontendClassName& ClassName = Document.RootGraph.Metadata.GetClassName();
1262 Объявляет — const FTopLevelAssetPath AssetPath = DocInterface->GetAssetPathChecked();
1268 Если (const FMetaSoundFrontendDocumentBuilder* ExistingBuilder = IDocumentBuilderRegistry::GetChecked().FindBuilder(ClassName, AssetPath))
1270   Вызывает METASOUND_VERSIONING_LOG(Warning, TEXT("Existing builder for asset '%s' currently active prior to launching MetaSound versioning. Forcing builder to finish. " "This indicates a system is erroneously initializing a builder prior to completing versioning."), *ExistingBuilder->GetDebugName())
1273   Вызывает IDocumentBuilderRegistry::GetChecked().FinishBuilding(ClassName, AssetPath)
1277 Объявляет — FScopeLock Lock(&ActiveVersionCritSection);
1279 Если (ActiveVersionTaskData.Contains(AssetId))
1282   Завершает вызов без значения
1285 Вызывает UE_LOGF(LogMetaSound, Verbose, "Beginning async versioning for %ls", *AssetPath.ToString())
1286 Вызывает InMetaSound.SetInternalFlags(EInternalObjectFlags::Async)
1287 Объявляет — FTaskData NewTaskData { .AssetPtr = TStrongObjectPtr<UObject>(&InMetaSound), .Task = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, AssetId, bIsDeterministic]() { FTaskData TaskData; { FScopeLock VersionLock(&ActiveVersionCritSection); if (const FTaskData* TaskEntry = ActiveVersionTaskData.Find(AssetId)) { TaskData = *TaskEntry; } else { return; } } { FGCScopeGuard ScopeGuard; if (UObject* VersioningMetaSound = TaskData.AssetPtr.Get()) { FDocumentIDGenerator::FScopeDeterminism DeterminismScope(bIsDeterministic); FMetaSoundFrontendDocumentBuilder DocBuilder(VersioningMetaSound); const bool bVersionedDoc = VersionDocument(DocBuilder); const bool bVersionedInterfaces = VersionInterfacesInternal(DocBuilder); if (bVersionedDoc || bVersionedInterfaces) { DocBuilder.GetMetasoundAsset().SetVersionedOnLoad(); } ForEachObjectWithOuter(VersioningMetaSound, [](UObject* Object) { if (Object->HasAnyInternalFlags(EInternalObjectFlags::Async)) { METASOUND_VERSIONING_LOG(Verbose, TEXT("Clearing object '%s' async flag (object likely generated while MetaSound versioning)"), *Object->GetName()); Object->ClearInternalFlags(EInternalObjectFlags::Async); } }); VersioningMetaSound->ClearInternalFlags(EInternalObjectFlags::Async); } } { FScopeLock VersionLock(&ActiveVersionCritSection); ActiveVersionTaskData.Remove(AssetId); } }) };
1339 Вызывает ActiveVersionTaskData.Add(AssetId, MoveTemp(NewTaskData))
```

<a id="sym-684209"></a>

## Metasound::Frontend::FVersioningManager::VersionAssetAsync::__anon73e4c1750f02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1291 · function

```
Metasound::Frontend::FVersioningManager::VersionAssetAsync::__anon73e4c1750f02()
```

Лямбда AST · строки 1291–1336

```
1290 Захват лямбды — [this, AssetId, bIsDeterministic]
1292 Объявляет — FTaskData TaskData;
1294 Объявляет — FScopeLock VersionLock(&ActiveVersionCritSection);
1295 Если (const FTaskData* TaskEntry = ActiveVersionTaskData.Find(AssetId))
1297   Записывает в TaskData значение *TaskEntry
1299 Иначе
1301   Завершает вызов без значения
1306 Объявляет — FGCScopeGuard ScopeGuard;
1308 Если (UObject* VersioningMetaSound = TaskData.AssetPtr.Get())
1310   Объявляет — FDocumentIDGenerator::FScopeDeterminism DeterminismScope(bIsDeterministic);
1311   Объявляет — FMetaSoundFrontendDocumentBuilder DocBuilder(VersioningMetaSound);
1312   Объявляет — const bool bVersionedDoc = VersionDocument(DocBuilder);
1313   Объявляет — const bool bVersionedInterfaces = VersionInterfacesInternal(DocBuilder);
1315   Если (bVersionedDoc || bVersionedInterfaces)
1317     Вызывает DocBuilder.GetMetasoundAsset().SetVersionedOnLoad()
1320   Вызывает ForEachObjectWithOuter(VersioningMetaSound, [](UObject* Object) { if (Object->HasAnyInternalFlags(EInternalObjectFlags::Async)) { METASOUND_VERSIONING_LOG(Verbose, TEXT("Clearing object '%s' async flag (object likely generated while MetaSound versioning)"), *Object->GetName()); Object->ClearInternalFlags(EInternalObjectFlags::Async); } })
1328   Вызывает VersioningMetaSound->ClearInternalFlags(EInternalObjectFlags::Async)
1333 Объявляет — FScopeLock VersionLock(&ActiveVersionCritSection);
1334 Вызывает ActiveVersionTaskData.Remove(AssetId)
```

<a id="sym-684210"></a>

## Metasound::Frontend::FVersioningManager::VersionAssetAsync::__anon73e4c1750f02::__anon73e4c1751002

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1321 · function

```
Metasound::Frontend::FVersioningManager::VersionAssetAsync::__anon73e4c1750f02::__anon73e4c1751002(UObject* Object)
```

Лямбда AST · строки 1321–1327

```
1320 Захват лямбды — []
1322 Если (Object->HasAnyInternalFlags(EInternalObjectFlags::Async))
1324   Вызывает METASOUND_VERSIONING_LOG(Verbose, TEXT("Clearing object '%s' async flag (object likely generated while MetaSound versioning)"), *Object->GetName())
1325   Вызывает Object->ClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-684211"></a>

## Metasound::Frontend::FVersioningManager::VersionInterfaces

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1343 · function

```
bool Metasound::Frontend::FVersioningManager::VersionInterfaces(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

AST · строки 1343–1347

```
1345 Вызывает WaitUntilVersioningComplete(DocBuilder.CastDocumentObjectChecked<UObject>())
1346 Возвращает VersionInterfacesInternal(DocBuilder)
```

<a id="sym-684212"></a>

## Metasound::Frontend::FVersioningManager::VersionInterfacesInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1349 · function

```
bool Metasound::Frontend::FVersioningManager::VersionInterfacesInternal(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

AST · строки 1349–1384

```
1351 Объявляет — using namespace Metasound;
1352 Объявляет — using namespace Metasound::Frontend;
1354 Объявляет — bool bDidEdit = false;
1356 Объявляет — const FMetasoundFrontendDocument& Document = DocBuilder.GetConstDocumentChecked();
1357 Объявляет — bool bInterfaceUpdated = false;
1358 Объявляет — bool bPassUpdated = true;
1362 Цикл с условием — while (bPassUpdated)
1364   Записывает в bPassUpdated значение false
1366   Объявляет — const TArray<FMetasoundFrontendVersion> Versions = Document.Interfaces.Array();
1368   Перебор — for (const FMetasoundFrontendVersion& Version : Versions)
1370     Обновляет bPassUpdated операцией |= с VersioningPrivate::TryUpdateInterfaceFromVersion(Version, DocBuilder)
1373   Обновляет bInterfaceUpdated операцией |= с bPassUpdated
1376 Если (bInterfaceUpdated)
1378   Вызывает DocBuilder.ConformObjectToDocument()
1380 Обновляет bDidEdit операцией |= с bInterfaceUpdated
1382 Возвращает bDidEdit
```

<a id="sym-684213"></a>

## Metasound::Frontend::FVersioningManager::VersionDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1386 · function

```
bool Metasound::Frontend::FVersioningManager::VersionDocument(FMetaSoundFrontendDocumentBuilder & DocBuilder) const
```

AST · строки 1386–1440

```
1388 Объявляет — using namespace VersioningPrivate;
1390 Вызывает METASOUND_TRACE_CPUPROFILER_EVENT_SCOPE(FVersioningManager::VersionDocument)
1394 Объявляет — bool bWasUpdated = FMigratePropertiesTransform().Transform(DocBuilder);
1396 Объявляет — UObject& MetaSoundObject = DocBuilder.CastDocumentObjectChecked<UObject>();
1397 Объявляет — const FName Name(*MetaSoundObject.GetName());
1398 Объявляет — const FString Path = MetaSoundObject.GetPathName();
1401 Объявляет — const FMetasoundFrontendVersionNumber InitVersionNumber = DocBuilder.GetConstDocumentChecked().Metadata.Version.Number;
1403 Объявляет — using namespace Metasound::Frontend;
1404 Если (InitVersionNumber < GetMaxDocumentVersion())
1407   Если (InitVersionNumber.Major == 1 && InitVersionNumber.Minor < 12)
1412     Объявляет — constexpr bool bReloadRegistryBuilder = false;
1413     Объявляет — FDocumentHandle DocHandle = DocBuilder.GetMetasoundAsset().GetDocumentHandle(bReloadRegistryBuilder);
1415     Обновляет bWasUpdated операцией |= с FVersionDocument_1_1(Name, Path).Transform(DocHandle)
1416     Обновляет bWasUpdated операцией |= с FVersionDocument_1_2(Name, Path).Transform(DocHandle)
1417     Обновляет bWasUpdated операцией |= с FVersionDocument_1_3().Transform(DocHandle)
1418     Обновляет bWasUpdated операцией |= с FVersionDocument_1_4().Transform(DocHandle)
1419     Обновляет bWasUpdated операцией |= с FVersionDocument_1_5(Name, Path).Transform(DocHandle)
1420     Обновляет bWasUpdated операцией |= с FVersionDocument_1_6().Transform(DocHandle)
1421     Обновляет bWasUpdated операцией |= с FVersionDocument_1_7(Name, Path).Transform(DocHandle)
1422     Обновляет bWasUpdated операцией |= с FVersionDocument_1_8(Name, Path).Transform(DocHandle)
1423     Обновляет bWasUpdated операцией |= с FVersionDocument_1_9(Name, Path).Transform(DocHandle)
1424     Обновляет bWasUpdated операцией |= с FVersionDocument_1_10().Transform(DocHandle)
1425     Обновляет bWasUpdated операцией |= с FVersionDocument_1_11().Transform(DocHandle)
1430   Вызывает DocBuilder.Reload()
1431   Обновляет bWasUpdated операцией |= с VersionBuilderDocument(DocBuilder)
1432   Если (bWasUpdated)
1434     Объявляет — const FMetasoundFrontendVersionNumber& NewVersionNumber = DocBuilder.GetConstDocumentChecked().Metadata.Version.Number;
1435     Вызывает METASOUND_VERSIONING_LOG(Verbose, TEXT("MetaSound at '%s' Document Versioned: '%s' --> '%s'"), *Path, *InitVersionNumber.ToString(), *NewVersionNumber.ToString())
1439 Возвращает bWasUpdated
```

<a id="sym-684214"></a>

## Metasound::Frontend::FVersioningManager::WaitUntilVersioningReferencesComplete

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1442 · function

```
void Metasound::Frontend::FVersioningManager::WaitUntilVersioningReferencesComplete(const UObject & InMetaSound) const
```

AST · строки 1442–1479

```
1444 Объявляет — using namespace UE::Tasks;
1448 Если (IMetaSoundAssetManager* AssetManager = IMetaSoundAssetManager::Get())
1450   Если (const FMetasoundAssetBase* MetaSoundAsset = AssetManager->GetAsAsset(InMetaSound))
1452     Объявляет — TArray<FMetasoundAssetBase*> ReferencedAssets = MetaSoundAsset->GetReferencedAssets();
1453     Перебор — for (FMetasoundAssetBase* Reference : ReferencedAssets)
1455       Вызывает AssetManager->WaitUntilAsyncLoadReferencedAssetsComplete(*Reference)
1457       Объявляет — const UObject* RefOwner = Reference->GetOwningAsset();
1458       Вызывает check(RefOwner)
1460       Объявляет — FTask TaskToWaitFor;
1462       Объявляет — FScopeLock VersionLock(&ActiveVersionCritSection);
1463       Если (const FTaskData* TaskData = ActiveVersionTaskData.Find(RefOwner->GetUniqueID()))
1465         Записывает в TaskToWaitFor значение TaskData->Task
1467       Иначе
1469         Вызывает METASOUND_VERSIONING_LOG(Verbose, TEXT("Skipping wait for %s to versioning reference in async task: no task executing"), *InMetaSound.GetFullName())
1470         Переходит к следующей итерации — continue;
1474       Вызывает METASOUND_VERSIONING_LOG(Verbose, TEXT("Waiting for %s to finish versioning on async task..."), *InMetaSound.GetFullName())
1475       Вызывает TaskToWaitFor.Wait()
```

<a id="sym-684215"></a>

## Metasound::Frontend::FVersioningManager::WaitUntilVersioningComplete

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendDocumentVersioning.cpp, строка 1481 · function

```
void Metasound::Frontend::FVersioningManager::WaitUntilVersioningComplete(const UObject & InMetaSound) const
```

AST · строки 1481–1511

```
1483 Объявляет — using namespace UE::Tasks;
1487 Если (IMetaSoundAssetManager* AssetManager = IMetaSoundAssetManager::Get())
1489   Если (const FMetasoundAssetBase* MetaSoundAsset = AssetManager->GetAsAsset(InMetaSound))
1491     Вызывает AssetManager->WaitUntilAsyncLoadReferencedAssetsComplete(*MetaSoundAsset)
1495 Объявляет — FTask TaskToWaitFor;
1497 Объявляет — FScopeLock VersionLock(&ActiveVersionCritSection);
1498 Если (const FTaskData* TaskData = ActiveVersionTaskData.Find(InMetaSound.GetUniqueID()))
1500   Записывает в TaskToWaitFor значение TaskData->Task
1502 Иначе
1504   Вызывает METASOUND_VERSIONING_LOG(Verbose, TEXT("Skipping wait for %s to version on async task: no task executing"), *InMetaSound.GetFullName())
1505   Завершает вызов без значения
1509 Вызывает METASOUND_VERSIONING_LOG(Verbose, TEXT("Waiting for %s to finish versioning on async task..."), *InMetaSound.GetFullName())
1510 Вызывает TaskToWaitFor.Wait()
```

<a id="sym-684216"></a>

## Metasound::FFrontendGraph::FFrontendGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraph.cpp, строка 12 · function

```
Metasound::FFrontendGraph::FFrontendGraph(const FString & InInstanceName,const FGuid & InInstanceID)
```

AST · строки 12–17

```
14 Инициализирует — : FGraph(FTopLevelAssetPath(InInstanceName), InInstanceID)
16 Пустое тело функции.
```

<a id="sym-684217"></a>

## Metasound::FFrontendGraph::FFrontendGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraph.cpp, строка 19 · function

```
Metasound::FFrontendGraph::FFrontendGraph(const FTopLevelAssetPath & InAssetPath,const FGuid & InInstanceID)
```

AST · строки 19–22

```
20 Инициализирует — : FGraph(InAssetPath, InInstanceID)
21 Пустое тело функции.
```

<a id="sym-684218"></a>

## Metasound::FFrontendGraph::AddInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraph.cpp, строка 24 · function

```
void Metasound::FFrontendGraph::AddInputNode(FGuid InDependencyId,int32 InIndex,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

AST с фрагментами · строки 24–37

```
26 Если (InNode.IsValid())
29   Вызывает check(!InputNodes.Contains(InIndex))
32   Вызывает InputNodes.Add(InIndex, InNode.Get())
33   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AddInputNode(InDependencyId, InVertexName, MoveTemp(InNode));
35   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-684219"></a>

## Metasound::FFrontendGraph::AddOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraph.cpp, строка 39 · function

```
void Metasound::FFrontendGraph::AddOutputNode(FGuid InNodeID,int32 InIndex,const FVertexName & InVertexName,TSharedPtr<const INode> InNode)
```

AST с фрагментами · строки 39–52

```
41 Если (InNode.IsValid())
44   Вызывает check(!OutputNodes.Contains(InIndex))
47   Вызывает OutputNodes.Add(InIndex, InNode.Get())
48   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AddOutputNode(InNodeID, InVertexName, MoveTemp(InNode));
50   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-684220"></a>

## Metasound::FFrontendGraph::FindInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraph.cpp, строка 54 · function

```
const INode * Metasound::FFrontendGraph::FindInputNode(int32 InIndex) const
```

AST · строки 54–64

```
56 Объявляет — const INode* const* NodePtr = InputNodes.Find(InIndex);
58 Если (nullptr != NodePtr)
60   Возвращает *NodePtr
63 Возвращает nullptr
```

<a id="sym-684221"></a>

## Metasound::FFrontendGraph::FindOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraph.cpp, строка 66 · function

```
const INode * Metasound::FFrontendGraph::FindOutputNode(int32 InIndex) const
```

AST · строки 66–76

```
68 Объявляет — const INode* const* NodePtr = OutputNodes.Find(InIndex);
70 Если (nullptr != NodePtr)
72   Возвращает *NodePtr
75 Возвращает nullptr
```

<a id="sym-684222"></a>

## Metasound::Frontend::GraphBuilderPrivate::InterfacesHaveEqualSize

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 62 · function

```
bool Metasound::Frontend::GraphBuilderPrivate::InterfacesHaveEqualSize(const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendNodeInterface & InNodeInterface)
```

AST · строки 62–65

```
64 Возвращает (InClassInterface.Inputs.Num() == InNodeInterface.Inputs.Num()) && (InClassInterface.Outputs.Num() == InNodeInterface.Outputs.Num())
```

<a id="sym-684223"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindLiteralForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 67 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::GraphBuilderPrivate::FindLiteralForInputVertex(const FBuildContext & InContext,const FVertexName & InVertexName,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClassInput & InNodeClassInput)
```

AST · строки 67–106

```
69 Объявляет — using namespace Frontend;
76 Объявляет — const FMetasoundFrontendLiteral* Literal = nullptr;
79 Если (InNode.InputLiterals.Num())
81   Объявляет — const FMetasoundFrontendVertex* InputVertex = InNode.Interface.Inputs.FindByPredicate([&InVertexName](const FMetasoundFrontendVertex& Vertex) { return Vertex.Name == InVertexName; });
82   Если (ensure(InputVertex))
84     Объявляет — const FMetasoundFrontendVertexLiteral* VertexLiteral = InNode.InputLiterals.FindByPredicate([&InputVertex](const FMetasoundFrontendVertexLiteral& InVertexLiteral) { return InVertexLiteral.VertexID == InputVertex->VertexID; });
85     Если (VertexLiteral)
87       Записывает в Literal значение &VertexLiteral->Value
93 Если (nullptr == Literal)
95   Объявляет — const FMetasoundFrontendClassInputDefault* InputDefault= FindPreferredPage(InNodeClassInput.GetDefaults(), InContext.PageOrder);
96   Если (ensure(InputDefault))
98     Если (InputDefault->Literal.IsValid())
100       Записывает в Literal значение &InputDefault->Literal
105 Возвращает Literal
```

<a id="sym-684224"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindLiteralForInputVertex::__anon06c0aeab0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 81 · function

```
Metasound::Frontend::GraphBuilderPrivate::FindLiteralForInputVertex::__anon06c0aeab0102(const FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [&InVertexName]
81 Возвращает Vertex.Name == InVertexName
```

<a id="sym-684225"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindLiteralForInputVertex::__anon06c0aeab0202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 84 · function

```
Metasound::Frontend::GraphBuilderPrivate::FindLiteralForInputVertex::__anon06c0aeab0202(const FMetasoundFrontendVertexLiteral& InVertexLiteral)
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [&InputVertex]
84 Возвращает InVertexLiteral.VertexID == InputVertex->VertexID
```

<a id="sym-684226"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindInputLiteralForInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 108 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::GraphBuilderPrivate::FindInputLiteralForInputNode(const FBuildContext & InContext,const FMetasoundFrontendNode & InInputNode,const FMetasoundFrontendClassInterface & InInputNodeClassInterface,const FMetasoundFrontendClassInput & InOwningGraphClassInput)
```

AST · строки 108–167

```
110 Объявляет — using namespace Frontend;
117 Объявляет — const FMetasoundFrontendLiteral* Literal = nullptr;
120 Если (ensure(InInputNode.Interface.Inputs.Num() == 1))
122   Объявляет — const FMetasoundFrontendVertex& InputVertex = InInputNode.Interface.Inputs[0];
125   Объявляет — const FMetasoundFrontendVertexLiteral* VertexLiteral = InInputNode.InputLiterals.FindByPredicate( [&](const FMetasoundFrontendVertexLiteral& InVertexLiteral) { return InVertexLiteral.VertexID == InputVertex.VertexID; } );
132   Если (nullptr != VertexLiteral)
134     Записывает в Literal значение &VertexLiteral->Value
139 Если (nullptr == Literal)
142   Объявляет — const FMetasoundFrontendClassInputDefault* InputDefault = FindPreferredPage(InOwningGraphClassInput.GetDefaults(), InContext.PageOrder);
143   Если (ensure(InputDefault))
145     Если (InputDefault->Literal.IsValid())
147       Записывает в Literal значение &InputDefault->Literal
153 Если (nullptr == Literal && ensure(InInputNodeClassInterface.Inputs.Num() == 1))
155   Объявляет — const FMetasoundFrontendClassInput& InputNodeClassInput = InInputNodeClassInterface.Inputs.Last();
156   Объявляет — const FMetasoundFrontendClassInputDefault* InputDefault = FindPreferredPage(InputNodeClassInput.GetDefaults(), InContext.PageOrder);
157   Если (ensure(InputDefault))
159     Если (InputDefault->Literal.IsValid())
161       Записывает в Literal значение &InputDefault->Literal
166 Возвращает Literal
```

<a id="sym-684227"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindInputLiteralForInputNode::__anon06c0aeab0302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 127 · function

```
Metasound::Frontend::GraphBuilderPrivate::FindInputLiteralForInputNode::__anon06c0aeab0302(const FMetasoundFrontendVertexLiteral& InVertexLiteral)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [&]
128 Возвращает InVertexLiteral.VertexID == InputVertex.VertexID
```

<a id="sym-684228"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateEnvironmentVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 170 · function

```
FEnvironmentVertexInterface Metasound::Frontend::GraphBuilderPrivate::CreateEnvironmentVertexInterface(const FMetasoundFrontendNodeInterface & InNodeInterface)
```

AST · строки 170–189

```
172 Если (InNodeInterface.Environment.Num())
174   Объявляет — auto Convert = [](const FMetasoundFrontendVertex& InFrontendVertex) -> FEnvironmentVertex { return FEnvironmentVertex{InFrontendVertex.Name, FText::GetEmpty()}; };
179   Объявляет — TArray<FEnvironmentVertex> Vertices;
180   Вызывает Vertices.Reserve(InNodeInterface.Environment.Num())
181   Вызывает Algo::Transform(InNodeInterface.Environment, Vertices, Convert)
183   Возвращает FEnvironmentVertexInterface{MoveTemp(Vertices)}
185 Иначе
187   Возвращает FEnvironmentVertexInterface{}
```

<a id="sym-684229"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateEnvironmentVertexInterface::__anon06c0aeab0402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 175 · function

```
FEnvironmentVertex Metasound::Frontend::GraphBuilderPrivate::CreateEnvironmentVertexInterface::__anon06c0aeab0402(const FMetasoundFrontendVertex& InFrontendVertex)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Возвращает FEnvironmentVertex{InFrontendVertex.Name, FText::GetEmpty()}
```

<a id="sym-684230"></a>

## Metasound::Frontend::GraphBuilderPrivate::MakeInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 192 · function

```
FInputDataVertex Metasound::Frontend::GraphBuilderPrivate::MakeInputVertex(const FBuildContext & InContext,const FVertexName & Name,const FName & DataTypeName,EMetasoundFrontendVertexAccessType InFrontendAccessType,const FMetasoundFrontendLiteral * InFrontendLiteral)
```

AST · строки 192–201

```
194 Объявляет — EVertexAccessType AccessType = FrontendVertexAccessTypeToCoreVertexAccessType(InFrontendAccessType);
195 Если (InFrontendLiteral)
197   Объявляет — FLiteral CoreLiteral = InFrontendLiteral->ToLiteral(DataTypeName, &InContext.DataTypeRegistry, InContext.ProxyDataCache);
198   Возвращает FInputDataVertex{Name, DataTypeName, FDataVertexMetadata{}, AccessType, MoveTemp(CoreLiteral)}
200 Возвращает FInputDataVertex{Name, DataTypeName, FDataVertexMetadata{}, AccessType}
```

<a id="sym-684231"></a>

## Metasound::Frontend::GraphBuilderPrivate::OverlayAccessTypes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 207 · function

```
void Metasound::Frontend::GraphBuilderPrivate::OverlayAccessTypes(FVertexInterface & VertexInterface,const FMetasoundFrontendClassInterface & InClassInterface)
```

AST · строки 207–223

```
209 Перебор — for (const FMetasoundFrontendClassInput& ClassInput : InClassInterface.Inputs)
211   Если (FInputDataVertex* InputVertex = VertexInterface.GetInputInterface().Find(ClassInput.Name))
213     Записывает в InputVertex->AccessType значение FrontendVertexAccessTypeToCoreVertexAccessType(ClassInput.AccessType)
216 Перебор — for (const FMetasoundFrontendClassOutput& ClassOutput : InClassInterface.Outputs)
218   Если (FOutputDataVertex* OutputVertex = VertexInterface.GetOutputInterface().Find(ClassOutput.Name))
220     Записывает в OutputVertex->AccessType значение FrontendVertexAccessTypeToCoreVertexAccessType(ClassOutput.AccessType)
```

<a id="sym-684232"></a>

## Metasound::Frontend::GraphBuilderPrivate::OverlayLiteralDefaults

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 227 · function

```
void Metasound::Frontend::GraphBuilderPrivate::OverlayLiteralDefaults(FVertexInterface & VertexInterface,const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClassInterface & InClassInterface)
```

AST · строки 227–241

```
229 Перебор — for (const FMetasoundFrontendClassInput& ClassInput : InClassInterface.Inputs)
231   Объявляет — const FMetasoundFrontendLiteral* FrontendLiteral = FindLiteralForInputVertex(InContext, ClassInput.Name, InNode, ClassInput);
232   Если (FrontendLiteral)
234     Если (FInputDataVertex* InputVertex = VertexInterface.GetInputInterface().Find(ClassInput.Name))
236       Объявляет — FLiteral CoreLiteral = FrontendLiteral->ToLiteral(ClassInput.TypeName, &InContext.DataTypeRegistry, InContext.ProxyDataCache);
237       Вызывает InputVertex->SetDefaultLiteral(MoveTemp(CoreLiteral))
```

<a id="sym-684233"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateInputNodeVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 243 · function

```
FVertexInterface Metasound::Frontend::GraphBuilderPrivate::CreateInputNodeVertexInterface(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendClassInput & InOwningGraphClassInput)
```

AST · строки 243–271

```
245 Если (InNode.Interface.Inputs.Num() != 1 || InNode.Interface.Outputs.Num() != 1)
249   Вызывает UE_LOGF(LogMetaSound, Error, "The MetaSound %ls has a malformed input node %ls. Please replace the input node and resave.", *InContext.AssetPath.ToString(), *InNode.Name.ToString())
250   Возвращает {}
255 Вызывает check(InterfacesHaveEqualSize(InClassInterface, InNode.Interface))
256 Объявляет — const FMetasoundFrontendVertex& NodeInputVertex = InNode.Interface.Inputs[0];
257 Объявляет — const FMetasoundFrontendLiteral* FrontendLiteral = FindInputLiteralForInputNode(InContext, InNode, InClassInterface, InOwningGraphClassInput);
258 Объявляет — FInputVertexInterface InputInterface( MakeInputVertex(InContext, NodeInputVertex.Name, NodeInputVertex.TypeName, InOwningGraphClassInput.AccessType, FrontendLiteral));
261 Объявляет — const FMetasoundFrontendVertex& NodeOutputVertex = InNode.Interface.Outputs[0];
262 Объявляет — FOutputVertexInterface OutputInterface(FOutputDataVertex{ NodeOutputVertex.Name, NodeOutputVertex.TypeName, FDataVertexMetadata{}, FrontendVertexAccessTypeToCoreVertexAccessType(InOwningGraphClassInput.AccessType)});
268 Объявляет — FEnvironmentVertexInterface EnvironmentInterface = CreateEnvironmentVertexInterface(InNode.Interface);
270 Возвращает FVertexInterface(MoveTemp(InputInterface), MoveTemp(OutputInterface), MoveTemp(EnvironmentInterface))
```

<a id="sym-684234"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateOutputNodeVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 273 · function

```
FVertexInterface Metasound::Frontend::GraphBuilderPrivate::CreateOutputNodeVertexInterface(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendClassOutput & InOwningGraphClassOutput)
```

AST · строки 273–301

```
275 Если (InNode.Interface.Inputs.Num() != 1 || InNode.Interface.Outputs.Num() != 1)
279   Вызывает UE_LOGF(LogMetaSound, Error, "The MetaSound %ls has a malformed output node %ls. Please replace the output node and resave.", *InContext.AssetPath.ToString(), *InNode.Name.ToString())
280   Возвращает {}
284 Вызывает check(InterfacesHaveEqualSize(InClassInterface, InNode.Interface))
285 Объявляет — const FMetasoundFrontendVertex& NodeInputVertex = InNode.Interface.Inputs[0];
286 Объявляет — const FMetasoundFrontendClassInput& ClassInputVertex = InClassInterface.Inputs[0];
287 Объявляет — const FMetasoundFrontendLiteral* FrontendLiteral = FindLiteralForInputVertex(InContext, NodeInputVertex.Name, InNode, ClassInputVertex);
288 Объявляет — FInputVertexInterface InputInterface( MakeInputVertex(InContext, NodeInputVertex.Name, NodeInputVertex.TypeName, InOwningGraphClassOutput.AccessType, FrontendLiteral));
291 Объявляет — const FMetasoundFrontendVertex& NodeOutputVertex = InNode.Interface.Outputs[0];
292 Объявляет — FOutputVertexInterface OutputInterface(FOutputDataVertex{ NodeOutputVertex.Name, NodeOutputVertex.TypeName, FDataVertexMetadata{}, FrontendVertexAccessTypeToCoreVertexAccessType(InOwningGraphClassOutput.AccessType)});
298 Объявляет — FEnvironmentVertexInterface EnvironmentInterface = CreateEnvironmentVertexInterface(InNode.Interface);
300 Возвращает FVertexInterface(MoveTemp(InputInterface), MoveTemp(OutputInterface), MoveTemp(EnvironmentInterface))
```

<a id="sym-684235"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateConfiguredVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 303 · function

```
FVertexInterface Metasound::Frontend::GraphBuilderPrivate::CreateConfiguredVertexInterface(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClassInterface & InClassInterface,FClassInterface & ClassInterface)
```

AST · строки 303–350

```
305 Вызывает check(ClassInterface.ContainsSubInterfaces() || ClassInterface.ContainsVariants())
308 Объявляет — TMap<FName, uint32> SubInterfaceCounts;
309 Объявляет — TMap<FName, FName> VariantSelections;
311 Если (InNode.Configuration.IsValid())
313   Если (const FMetaSoundDynamicInterfaceNodeConfiguration* BaseConfig = InNode.Configuration.GetPtr<FMetaSoundDynamicInterfaceNodeConfiguration>())
315     Записывает в SubInterfaceCounts значение BaseConfig->SubInterfaceCounts
316     Записывает в VariantSelections значение BaseConfig->VariantSelections
321 Если (SubInterfaceCounts.IsEmpty() && ClassInterface.ContainsSubInterfaces())
323   Перебор — for (const FSubInterfaceDescription& Desc : ClassInterface.GetSubInterfaceDescriptions())
325     Вызывает SubInterfaceCounts.Add(Desc.SubInterfaceName, Desc.NumDefault)
329 Объявляет — FVertexInterface VertexInterface = ClassInterface.CreateVertexInterface(SubInterfaceCounts, VariantSelections);
331 Записывает в VertexInterface.GetEnvironmentInterface() значение CreateEnvironmentVertexInterface(InNode.Interface)
334 Если (VertexInterface.GetInputInterface().Num() != InNode.Interface.Inputs.Num() || VertexInterface.GetOutputInterface().Num() != InNode.Interface.Outputs.Num())
337   Вызывает UE_LOGF(LogMetaSound, Warning, "Vertex count mismatch for node %ls: produced %d/%d inputs/outputs, document has %d/%d. Document may be stale.", *InNode.Name.ToString(), VertexInterface.GetInputInterface().Num(), VertexInterface.GetOutputInterface().Num(), InNode.Interface.Inputs.Num(), InNode.Interface.Outputs.Num())
344 Вызывает OverlayAccessTypes(VertexInterface, InClassInterface)
347 Вызывает OverlayLiteralDefaults(VertexInterface, InContext, InNode, InClassInterface)
349 Возвращает VertexInterface
```

<a id="sym-684236"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateFlatVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 352 · function

```
FVertexInterface Metasound::Frontend::GraphBuilderPrivate::CreateFlatVertexInterface(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClassInterface & InClassInterface)
```

AST · строки 352–381

```
354 Вызывает check(InClassInterface.Inputs.Num() == InNode.Interface.Inputs.Num())
355 Вызывает check(InClassInterface.Outputs.Num() == InNode.Interface.Outputs.Num())
358 Объявляет — TArray<FInputDataVertex> InputVertices;
359 Вызывает InputVertices.Reserve(InClassInterface.Inputs.Num())
360 Перебор — for (const FMetasoundFrontendClassInput& ClassInput : InClassInterface.Inputs)
362   Объявляет — const FMetasoundFrontendLiteral* FrontendLiteral = FindLiteralForInputVertex(InContext, ClassInput.Name, InNode, ClassInput);
363   Вызывает InputVertices.Add(MakeInputVertex(InContext, ClassInput.Name, ClassInput.TypeName, ClassInput.AccessType, FrontendLiteral))
367 Объявляет — TArray<FOutputDataVertex> OutputVertices;
368 Вызывает OutputVertices.Reserve(InClassInterface.Outputs.Num())
369 Перебор — for (const FMetasoundFrontendClassOutput& ClassOutput : InClassInterface.Outputs)
371   Вызывает OutputVertices.Add(FOutputDataVertex{ClassOutput.Name, ClassOutput.TypeName, FDataVertexMetadata{}, FrontendVertexAccessTypeToCoreVertexAccessType(ClassOutput.AccessType)})
375 Объявляет — FEnvironmentVertexInterface EnvironmentInterface = CreateEnvironmentVertexInterface(InNode.Interface);
377 Возвращает FVertexInterface( FInputVertexInterface{MoveTemp(InputVertices), TArray<VertexPrivate::FSubInterfaceLayout>()}, FOutputVertexInterface{MoveTemp(OutputVertices), TArray<VertexPrivate::FSubInterfaceLayout>()}, MoveTemp(EnvironmentInterface))
```

<a id="sym-684237"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateVertexInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 383 · function

```
FVertexInterface Metasound::Frontend::GraphBuilderPrivate::CreateVertexInterface(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendClassInput * InOwningGraphClassInput,const FMetasoundFrontendClassOutput * InOwningGraphClassOutput)
```

AST · строки 383–420

```
385 Выбор ветви — switch (InClass.Metadata.GetType())
387   Ветка EMetasoundFrontendClassType::Input
389     Вызывает check(InOwningGraphClassInput != nullptr)
390     Возвращает CreateInputNodeVertexInterface(InContext, InNode, InClassInterface, *InOwningGraphClassInput)
393   Ветка EMetasoundFrontendClassType::Output
395     Вызывает check(InOwningGraphClassOutput != nullptr)
396     Возвращает CreateOutputNodeVertexInterface(InContext, InNode, InClassInterface, *InOwningGraphClassOutput)
399   Ветка EMetasoundFrontendClassType::Graph
404     Возвращает CreateFlatVertexInterface(InContext, InNode, InClassInterface)
407   Ветка default
409     Объявляет — const FNodeClassRegistryKey NodeClassKey(InClass.Metadata);
410     Объявляет — FClassInterface ClassInterface;
411     Если (INodeClassRegistry::GetChecked().FindClassInterface(NodeClassKey, ClassInterface) && (ClassInterface.ContainsSubInterfaces() || ClassInterface.ContainsVariants()))
414       Возвращает CreateConfiguredVertexInterface(InContext, InNode, InClassInterface, ClassInterface)
417     Возвращает CreateFlatVertexInterface(InContext, InNode, InClassInterface)
```

<a id="sym-684238"></a>

## Metasound::Frontend::GraphBuilderPrivate::GetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 422 · function

```
const FName & Metasound::Frontend::GraphBuilderPrivate::GetNodeName(const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClassInput * InOwningGraphClassInput=nullptr,const FMetasoundFrontendClassOutput * InOwningGraphClassOutput=nullptr)
```

Границы Ctags · строки 422–438

```
426 Если (InOwningGraphClassInput)
428   Возвращает InOwningGraphClassInput->Name
430 Иначе
430   Если (InOwningGraphClassOutput)
432     Возвращает InOwningGraphClassOutput->Name
434   Иначе
436     Возвращает InNode.Name
```

<a id="sym-684239"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateNodeData

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 440 · function

```
FNodeData Metasound::Frontend::GraphBuilderPrivate::CreateNodeData(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendClassInput * InOwningGraphClassInput=nullptr,const FMetasoundFrontendClassOutput * InOwningGraphClassOutput=nullptr)
```

AST · строки 440–451

```
442 Объявляет — TSharedPtr<const IOperatorData> Config;
443 Если (InNode.Configuration.IsValid())
445   Записывает в Config значение InNode.Configuration.Get().GetOperatorData()
448 Объявляет — const FName& NodeName = GetNodeName(InNode, InOwningGraphClassInput, InOwningGraphClassOutput);
450 Возвращает FNodeData(NodeName, InNode.GetID(), CreateVertexInterface(InContext, InNode, InClass, InClassInterface, InOwningGraphClassInput, InOwningGraphClassOutput), MoveTemp(Config))
```

<a id="sym-684240"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindVariableForVariableNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 453 · function

```
const FMetasoundFrontendVariable * Metasound::Frontend::GraphBuilderPrivate::FindVariableForVariableNode(const FMetasoundFrontendNode & InVariableNode,const FMetasoundFrontendGraph & InGraph)
```

AST · строки 453–457

```
455 Объявляет — const FGuid& DesiredID = InVariableNode.GetID();
456 Возвращает InGraph.Variables.FindByPredicate([&](const FMetasoundFrontendVariable& InVar) { return InVar.VariableNodeID == DesiredID; })
```

<a id="sym-684241"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindVariableForVariableNode::__anon06c0aeab0502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 456 · function

```
Metasound::Frontend::GraphBuilderPrivate::FindVariableForVariableNode::__anon06c0aeab0502(const FMetasoundFrontendVariable& InVar)
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — [&]
456 Возвращает InVar.VariableNodeID == DesiredID
```

<a id="sym-684242"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateVariableNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 459 · function

```
TUniquePtr<INode> Metasound::Frontend::GraphBuilderPrivate::CreateVariableNode(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendGraph & InGraph)
```

AST · строки 459–489

```
461 Вызывает check(InClass.Metadata.GetType() == EMetasoundFrontendClassType::Variable)
462 Вызывает check(InNode.ClassID == InClass.ID)
463 Вызывает check(InterfacesHaveEqualSize(InClassInterface, InNode.Interface))
466 Объявляет — const FMetasoundFrontendVariable* FrontendVariable = FindVariableForVariableNode(InNode, InGraph);
468 Если (nullptr != FrontendVariable)
470   Объявляет — const IDataTypeRegistry& DataTypeRegistry = InContext.DataTypeRegistry;
471   Объявляет — const bool IsLiteralParsableByDataType = DataTypeRegistry.IsLiteralTypeSupported(FrontendVariable->TypeName, FrontendVariable->Literal.GetType());
473   Если (IsLiteralParsableByDataType)
475     Объявляет — FLiteral Literal = FrontendVariable->Literal.ToLiteral(FrontendVariable->TypeName, &InContext.DataTypeRegistry, InContext.ProxyDataCache);
476     Возвращает DataTypeRegistry.CreateVariableNode(FrontendVariable->TypeName, MoveTemp(Literal), CreateNodeData(InContext, InNode, InClass, InClassInterface))
478   Иначе
480     Вызывает UE_LOGF(LogMetaSound, Error, "Cannot create variable node [NodeID:%ls]. [Variable:%ls] cannot be constructed with the provided literal type.", *InNode.GetID().ToString(), *FrontendVariable->Name.ToString())
483 Иначе
485   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot create variable node [NodeID:%ls]. No variable found for variable node.", *InNode.GetID().ToString())
488 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-684243"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 492 · function

```
TUniquePtr<INode> Metasound::Frontend::GraphBuilderPrivate::CreateInputNode(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendClassInput & InOwningGraphClassInput)
```

AST · строки 492–522

```
494 Вызывает check(InClass.Metadata.GetType() == EMetasoundFrontendClassType::Input)
495 Вызывает check(InNode.ClassID == InClass.ID)
496 Вызывает check(InterfacesHaveEqualSize(InClassInterface, InNode.Interface))
499 Если (InNode.Interface.Inputs.Num() != 1)
501   Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound %ls contains invalid number of inputs (%d) on input node %ls", *InContext.AssetPath.ToString(), InNode.Interface.Inputs.Num(), *InNode.Name.ToString())
502   Возвращает TUniquePtr<INode>(nullptr)
506 Объявляет — const FMetasoundFrontendVertex& InputVertex = InNode.Interface.Inputs[0];
508 Если (InOwningGraphClassInput.AccessType == EMetasoundFrontendVertexAccessType::Reference)
510   Возвращает InContext.DataTypeRegistry.CreateInputNode(InputVertex.TypeName, CreateNodeData(InContext, InNode, InClass, InClassInterface, &InOwningGraphClassInput))
512 Иначе
512   Если (InOwningGraphClassInput.AccessType == EMetasoundFrontendVertexAccessType::Value)
514     Возвращает InContext.DataTypeRegistry.CreateConstructorInputNode(InputVertex.TypeName, CreateNodeData(InContext, InNode, InClass, InClassInterface, &InOwningGraphClassInput))
516   Иначе
518     Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound %ls contains invalid input access type on input %ls", *InContext.AssetPath.ToString(), *InNode.Name.ToString())
521 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-684244"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 524 · function

```
TUniquePtr<INode> Metasound::Frontend::GraphBuilderPrivate::CreateOutputNode(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendClassInterface & InClassInterface,const FMetasoundFrontendClassOutput & InOwningGraphClassOutput)
```

AST · строки 524–552

```
526 Вызывает check(InClass.Metadata.GetType() == EMetasoundFrontendClassType::Output)
527 Вызывает check(InNode.ClassID == InClass.ID)
528 Вызывает check(InterfacesHaveEqualSize(InClassInterface, InNode.Interface))
530 Если (InNode.Interface.Outputs.Num() != 1)
532   Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound %ls contains invalid number of outputs (%d) on output node %ls", *InContext.AssetPath.ToString(), InNode.Interface.Outputs.Num(), *InNode.Name.ToString())
533   Возвращает TUniquePtr<INode>(nullptr)
536 Объявляет — const FMetasoundFrontendVertex& OutputVertex = InNode.Interface.Outputs[0];
538 Если (InClassInterface.Outputs[0].AccessType == EMetasoundFrontendVertexAccessType::Reference)
540   Возвращает InContext.DataTypeRegistry.CreateOutputNode(OutputVertex.TypeName, CreateNodeData(InContext, InNode, InClass, InClassInterface, nullptr, &InOwningGraphClassOutput))
542 Иначе
542   Если (InClassInterface.Outputs[0].AccessType == EMetasoundFrontendVertexAccessType::Value)
544     Возвращает InContext.DataTypeRegistry.CreateConstructorOutputNode(OutputVertex.TypeName, CreateNodeData(InContext, InNode, InClass, InClassInterface, nullptr, &InOwningGraphClassOutput))
546   Иначе
548     Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound %ls contains invalid output access type on output %ls", *InContext.AssetPath.ToString(), *InNode.Name.ToString())
551 Возвращает TUniquePtr<INode>(nullptr)
```

<a id="sym-684245"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateExternalNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 554 · function

```
TUniquePtr<INode> Metasound::Frontend::GraphBuilderPrivate::CreateExternalNode(const FBuildContext & InContext,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendClassInterface & InClassInterface)
```

AST · строки 554–563

```
556 Объявляет — using namespace Frontend;
558 Вызывает check(InNode.ClassID == InClass.ID)
559 Вызывает check(InterfacesHaveEqualSize(InClassInterface, InNode.Interface))
561 Объявляет — const FNodeRegistryKey Key = FNodeRegistryKey(InClass.Metadata);
562 Возвращает INodeClassRegistry::Get()->CreateNode(Key, CreateNodeData(InContext, InNode, InClass, InClassInterface))
```

<a id="sym-684246"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateSubgraphNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 565 · function

```
TUniquePtr<INode> Metasound::Frontend::GraphBuilderPrivate::CreateSubgraphNode(const FBuildContext & InContext,const TSharedRef<const IGraph> & InSubgraph,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InClass,const FMetasoundFrontendClassInterface & InClassInterface)
```

AST · строки 565–573

```
567 Объявляет — using namespace Frontend;
569 Вызывает check(InNode.ClassID == InClass.ID)
570 Вызывает check(InterfacesHaveEqualSize(InClassInterface, InNode.Interface))
572 Возвращает MakeUnique<FGraphNode>(CreateNodeData(InContext, InNode, InClass, InClassInterface), InSubgraph)
```

<a id="sym-684247"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindClassInputForInputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 575 · function

```
const FMetasoundFrontendClassInput * Metasound::Frontend::GraphBuilderPrivate::FindClassInputForInputNode(const FMetasoundFrontendGraphClass & InOwningGraph,const FMetasoundFrontendNode & InInputNode)
```

AST · строки 575–590

```
578 Если (ensure(InInputNode.Interface.Inputs.Num() == 1))
580   Объявляет — const FName& TypeName = InInputNode.Interface.Inputs[0].TypeName;
582   Объявляет — auto IsMatchingInput = [&](const FMetasoundFrontendClassInput& GraphInput) { return (InInputNode.GetID() == GraphInput.NodeID); };
587   Возвращает InOwningGraph.GetDefaultInterface().Inputs.FindByPredicate(IsMatchingInput)
589 Возвращает nullptr
```

<a id="sym-684248"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindClassInputForInputNode::__anon06c0aeab0602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 583 · function

```
Metasound::Frontend::GraphBuilderPrivate::FindClassInputForInputNode::__anon06c0aeab0602(const FMetasoundFrontendClassInput& GraphInput)
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [&]
584 Возвращает (InInputNode.GetID() == GraphInput.NodeID)
```

<a id="sym-684249"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindClassOutputForOutputNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 592 · function

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::GraphBuilderPrivate::FindClassOutputForOutputNode(const FMetasoundFrontendGraphClass & InOwningGraph,const FMetasoundFrontendNode & InOutputNode)
```

AST · строки 592–607

```
595 Если (ensure(InOutputNode.Interface.Outputs.Num() == 1))
597   Объявляет — const FName& TypeName = InOutputNode.Interface.Outputs[0].TypeName;
599   Объявляет — auto IsMatchingOutput = [&](const FMetasoundFrontendClassOutput& GraphOutput) { return (InOutputNode.GetID() == GraphOutput.NodeID); };
604   Возвращает InOwningGraph.GetDefaultInterface().Outputs.FindByPredicate(IsMatchingOutput)
606 Возвращает nullptr
```

<a id="sym-684250"></a>

## Metasound::Frontend::GraphBuilderPrivate::FindClassOutputForOutputNode::__anon06c0aeab0702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 600 · function

```
Metasound::Frontend::GraphBuilderPrivate::FindClassOutputForOutputNode::__anon06c0aeab0702(const FMetasoundFrontendClassOutput& GraphOutput)
```

Лямбда AST · строки 600–602

```
599 Захват лямбды — [&]
601 Возвращает (InOutputNode.GetID() == GraphOutput.NodeID)
```

<a id="sym-684251"></a>

## Metasound::Frontend::GraphBuilderPrivate::LogFailedToCreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 610 · function

```
void Metasound::Frontend::GraphBuilderPrivate::LogFailedToCreateNode(const FString & InAssetName,const FMetasoundFrontendNode & InNode,const FMetasoundFrontendClass & InNodeClass)
```

AST · строки 610–613

```
612 Вызывает UE_LOGF(LogMetaSound, Error, "Metasound '%ls': Failed to create node [NodeID:%ls, NodeName:%ls] from registry [Class: %ls %ls]", *InAssetName, *InNode.GetID().ToString(), *InNode.Name.ToString(), *InNodeClass.Metadata.GetClassName().ToString(), *InNodeClass.Metadata.GetVersion().ToString())
```

<a id="sym-684252"></a>

## Metasound::Frontend::GraphBuilderPrivate::AddNodesToGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 615 · function

```
bool Metasound::Frontend::GraphBuilderPrivate::AddNodesToGraph(FBuildGraphContext & InGraphContext)
```

AST · строки 615–675

```
617 Перебор — for (const FMetasoundFrontendNode& FrontendNode : InGraphContext.PagedGraph.Nodes)
619   Объявляет — const FMetasoundFrontendClass* FrontendNodeClass = InGraphContext.BuildDocumentContext.FrontendClasses.FindRef(FrontendNode.ClassID);
621   Если (ensure(nullptr != FrontendNodeClass))
623     Объявляет — const FGraphBuilder::FCreateNodeParams CreateNodeParams { .FrontendNode = FrontendNode, .FrontendNodeClass = *FrontendNodeClass, .OwningFrontendGraph = InGraphContext.PagedGraph, .OwningFrontendGraphClass = InGraphContext.GraphClass, .ProxyDataCache = InGraphContext.BuildContext.ProxyDataCache, .DataTypeRegistry= &InGraphContext.BuildContext.DataTypeRegistry, .Subgraphs = &InGraphContext.BuildDocumentContext.Graphs, .PageOrder = InGraphContext.BuildContext.PageOrder, .OwningAssetPath = InGraphContext.BuildContext.AssetPath };
635     Объявляет — TUniquePtr<INode> Node = FGraphBuilder::CreateNode(CreateNodeParams);
637     Если (!Node.IsValid())
639       Вызывает LogFailedToCreateNode(InGraphContext.BuildContext.AssetPath.ToString(), FrontendNode, *FrontendNodeClass)
640       Переходит к следующей итерации — continue;
643     Выбор ветви — switch (FrontendNodeClass->Metadata.GetType())
645       Ветка EMetasoundFrontendClassType::Input
647         Объявляет — const FName& InputName = Node->GetInstanceName();
648         Вызывает InGraphContext.Graph->AddInputNode(FrontendNode.GetID(), InputName, MoveTemp(Node))
650         Выходит из ближайшего цикла или switch — break;
652       Ветка EMetasoundFrontendClassType::Output
654         Объявляет — const FName& OutputName = Node->GetInstanceName();
655         Вызывает InGraphContext.Graph->AddOutputNode(FrontendNode.GetID(), OutputName, MoveTemp(Node))
657         Выходит из ближайшего цикла или switch — break;
659       Ветка EMetasoundFrontendClassType::Literal
660       Ветка EMetasoundFrontendClassType::Graph
661       Ветка EMetasoundFrontendClassType::Variable
662       Ветка EMetasoundFrontendClassType::Template
663       Ветка EMetasoundFrontendClassType::VariableAccessor
664       Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
665       Ветка EMetasoundFrontendClassType::VariableMutator
666       Ветка EMetasoundFrontendClassType::External
667       Ветка default
668         Вызывает InGraphContext.Graph->AddNode(FrontendNode.GetID(), MoveTemp(Node))
669         Выходит из ближайшего цикла или switch — break;
674 Возвращает true
```

<a id="sym-684253"></a>

## Metasound::Frontend::GraphBuilderPrivate::AddEdgesToGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 677 · function

```
bool Metasound::Frontend::GraphBuilderPrivate::AddEdgesToGraph(FBuildGraphContext & InGraphContext)
```

AST · строки 677–760

```
681 Операция — struct FCoreNodeAndFrontendVertex { const INode* Node = nullptr; const FMetasoundFrontendVertex* Vertex = nullptr; }
687 Объявляет — TMap<FNodeIDVertexID, FCoreNodeAndFrontendVertex> NodeSourcesByID;
688 Объявляет — TMap<FNodeIDVertexID, FCoreNodeAndFrontendVertex> NodeDestinationsByID;
691 Перебор — for (const FMetasoundFrontendNode& Node : InGraphContext.PagedGraph.Nodes)
693   Объявляет — const INode* CoreNode = InGraphContext.Graph->FindNode(Node.GetID());
694   Если (nullptr == CoreNode)
696     Вызывает UE_LOGF(LogMetaSound, Warning, "Metasound '%ls': Could not find referenced node [Name:%ls, NodeID:%ls]", *InGraphContext.BuildContext.AssetPath.ToString(), *Node.Name.ToString(), *Node.GetID().ToString())
697     Возвращает false
700   Перебор — for (const FMetasoundFrontendVertex& Vertex : Node.Interface.Inputs)
702     Вызывает NodeDestinationsByID.Add(FNodeIDVertexID(Node.GetID(), Vertex.VertexID), FCoreNodeAndFrontendVertex({CoreNode, &Vertex}))
705   Перебор — for (const FMetasoundFrontendVertex& Vertex : Node.Interface.Outputs)
707     Вызывает NodeSourcesByID.Add(FNodeIDVertexID(Node.GetID(), Vertex.VertexID), FCoreNodeAndFrontendVertex({CoreNode, &Vertex}))
709 Операция — ;
711 Перебор — for (const FMetasoundFrontendEdge& Edge : InGraphContext.PagedGraph.Edges)
713   Объявляет — const FNodeIDVertexID DestinationKey(Edge.ToNodeID, Edge.ToVertexID);
714   Объявляет — const FCoreNodeAndFrontendVertex* DestinationNodeAndVertex = NodeDestinationsByID.Find(DestinationKey);
716   Если (nullptr == DestinationNodeAndVertex)
718     Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls': Failed to add edge. Could not find destination [NodeID:%ls, VertexID:%ls]", *InGraphContext.BuildContext.AssetPath.ToString(), *Edge.ToNodeID.ToString(), *Edge.ToVertexID.ToString())
719     Возвращает false
722   Если (nullptr == DestinationNodeAndVertex->Node)
724     Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSound '%ls': 'Failed to add edge. Null destination node [NodeID:%ls]", *InGraphContext.BuildContext.AssetPath.ToString(), *Edge.ToNodeID.ToString())
725     Возвращает false
728   Объявляет — const FNodeIDVertexID SourceKey(Edge.FromNodeID, Edge.FromVertexID);
729   Объявляет — const FCoreNodeAndFrontendVertex* SourceNodeAndVertex = NodeSourcesByID.Find(SourceKey);
731   Если (nullptr == SourceNodeAndVertex)
733     Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls': Failed to add edge. Could not find source [NodeID:%ls, VertexID:%ls]", *InGraphContext.BuildContext.AssetPath.ToString(), *Edge.FromNodeID.ToString(), *Edge.FromVertexID.ToString())
734     Возвращает false
737   Если (nullptr == SourceNodeAndVertex->Node)
739     Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSound '%ls': Skipping edge. Null source node [NodeID:%ls]", *InGraphContext.BuildContext.AssetPath.ToString(), *Edge.FromNodeID.ToString())
740     Возвращает false
743   Объявляет — const INode* FromNode = SourceNodeAndVertex->Node;
744   Объявляет — const FVertexName FromVertexKey = SourceNodeAndVertex->Vertex->Name;
746   Объявляет — const INode* ToNode = DestinationNodeAndVertex->Node;
747   Объявляет — const FVertexName ToVertexKey = DestinationNodeAndVertex->Vertex->Name;
749   Объявляет — bool bSuccess = InGraphContext.Graph->AddDataEdge(*FromNode, FromVertexKey, *ToNode, ToVertexKey);
752   Если (!bSuccess)
754     Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls': Failed to connect edge from [NodeID:%ls, VertexID:%ls] to [NodeID:%ls, VertexID:%ls]", *InGraphContext.BuildContext.AssetPath.ToString(), *Edge.FromNodeID.ToString(), *Edge.FromVertexID.ToString(), *Edge.ToNodeID.ToString(), *Edge.ToVertexID.ToString())
755     Возвращает false
759 Возвращает true
```

<a id="sym-684254"></a>

## Metasound::Frontend::GraphBuilderPrivate::SortSubgraphDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 762 · function

```
bool Metasound::Frontend::GraphBuilderPrivate::SortSubgraphDependencies(TArray<const FMetasoundFrontendGraphClass * > & Subgraphs)
```

AST · строки 762–808

```
765 Операция — struct FSubgraphDependencyLookup { FSubgraphDependencyLookup(TArrayView<const FMetasoundFrontendGraphClass*> InGraphs) { // Map ClassID to graph pointer. TMap<FGuid, const FMetasoundFrontendGraphClass*> ClassIDAndGraph; for (const FMetasoundFrontendGraphClass* Graph: InGraphs) { ClassIDAndGraph.Add(Graph->ID, Graph); } // Cache subgraph dependencies. for (const FMetasoundFrontendGraphClass* GraphClass : InGraphs) { for (const FMetasoundFrontendNode& Node : GraphClass->GetConstDefaultGraph().Nodes) { if (ClassIDAndGraph.Contains(Node.ClassID)) { DependencyMap.Add(GraphClass, ClassIDAndGraph[Node.ClassID]); } } } } TArray<const FMetasoundFrontendGraphClass*> operator()(const FMetasoundFrontendGraphClass* InParent) const { TArray<const FMetasoundFrontendGraphClass*> Dependencies; DependencyMap.MultiFind(InParent, Dependencies); return Dependencies; } private: TMultiMap<const FMetasoundFrontendGraphClass*, const FMetasoundFrontendGraphClass*> DependencyMap; }
801 Объявляет — bool bSuccess = Algo::TopologicalSort(Subgraphs, FSubgraphDependencyLookup(Subgraphs));
802 Если (!bSuccess)
804   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to topologically sort subgraphs. Possible recursive subgraph dependency")
807 Возвращает bSuccess
```

<a id="sym-684255"></a>

## Metasound::Frontend::GraphBuilderPrivate::SortSubgraphDependencies::FSubgraphDependencyLookup::FSubgraphDependencyLookup

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 767 · function

```
Metasound::Frontend::GraphBuilderPrivate::SortSubgraphDependencies::FSubgraphDependencyLookup::FSubgraphDependencyLookup(TArrayView<const FMetasoundFrontendGraphClass * > InGraphs)
```

AST · строки 767–787

```
770 Объявляет — TMap<FGuid, const FMetasoundFrontendGraphClass*> ClassIDAndGraph;
771 Перебор — for (const FMetasoundFrontendGraphClass* Graph: InGraphs)
773   Вызывает ClassIDAndGraph.Add(Graph->ID, Graph)
777 Перебор — for (const FMetasoundFrontendGraphClass* GraphClass : InGraphs)
779   Перебор — for (const FMetasoundFrontendNode& Node : GraphClass->GetConstDefaultGraph().Nodes)
781     Если (ClassIDAndGraph.Contains(Node.ClassID))
783       Вызывает DependencyMap.Add(GraphClass, ClassIDAndGraph[Node.ClassID])
```

<a id="sym-684256"></a>

## Metasound::Frontend::GraphBuilderPrivate::SortSubgraphDependencies::FSubgraphDependencyLookup::operator ()

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 789 · function

```
TArray<const FMetasoundFrontendGraphClass * > Metasound::Frontend::GraphBuilderPrivate::SortSubgraphDependencies::FSubgraphDependencyLookup::operator ()(const FMetasoundFrontendGraphClass * InParent) const
```

AST · строки 789–794

```
791 Объявляет — TArray<const FMetasoundFrontendGraphClass*> Dependencies;
792 Вызывает DependencyMap.MultiFind(InParent, Dependencies)
793 Возвращает Dependencies
```

<a id="sym-684257"></a>

## Metasound::Frontend::GraphBuilderPrivate::CreateGraphInternal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 810 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::GraphBuilderPrivate::CreateGraphInternal(FBuildContext & InContext,const FBuildDocumentContext & InDocumentContext,const FMetasoundFrontendGraphClass & InGraphClass,const FGuid & InGraphId)
```

AST · строки 810–843

```
812 Объявляет — const FMetasoundFrontendGraph* PageGraph = FindPreferredPage(InGraphClass.GetConstGraphPages(), InContext.PageOrder);
813 Если (!PageGraph)
815   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot create FrontendGraph because could not find preferred graph page.")
816   Возвращает nullptr
819 Объявляет — FBuildGraphContext BuildGraphContext { MakeUnique<FFrontendGraph>(InContext.AssetPath, InGraphId), InGraphClass, *PageGraph, InContext, InDocumentContext };
828 Объявляет — bool bSuccess = AddNodesToGraph(BuildGraphContext);
830 Если (bSuccess)
832   Записывает в bSuccess значение AddEdgesToGraph(BuildGraphContext)
835 Если (bSuccess)
837   Возвращает MoveTemp(BuildGraphContext.Graph)
839 Иначе
841   Возвращает TUniquePtr<FFrontendGraph>(nullptr)
```

<a id="sym-684258"></a>

## Metasound::Frontend::FGraphBuilder::CreateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 846 · function

```
TUniquePtr<INode> Metasound::Frontend::FGraphBuilder::CreateNode(const FCreateNodeParams & InParams)
```

AST с фрагментами · строки 846–997

```
848 Объявляет — using namespace GraphBuilderPrivate;
850 Вызывает checkf(InParams.ProxyDataCache != nullptr || IsInGameThread(), TEXT("An FProxyDataCache must be used if creating nodes on a thread other than the game thread"))
853 Объявляет — TUniquePtr<INode> Node;
855 Объявляет — const FMetasoundFrontendClassInterface& ClassInterface = InParams.FrontendNodeClass.GetInterfaceForNode(InParams.FrontendNode);
857 Если (ClassInterface.Inputs.Num() != InParams.FrontendNode.Interface.Inputs.Num())
859   Вызывает UE_LOGF(LogMetaSound, Error, "Cannot create node. MetaSound %ls contains mismatched number of inputs (%d / %d) on node %ls class %ls", *InParams.OwningAssetPath.ToString(), InParams.FrontendNode.Interface.Inputs.Num(), ClassInterface.Inputs.Num(), *InParams.FrontendNode.Name.ToString(), *InParams.FrontendNodeClass.Metadata.GetClassName().ToString())
866   Возвращает Node
868 Иначе
868   Если (ClassInterface.Outputs.Num() != InParams.FrontendNode.Interface.Outputs.Num())
870     Вызывает UE_LOGF(LogMetaSound, Error, "Cannot create node. MetaSound %ls contains mismatched number of outputs (%d / %d) on node %ls class %ls", *InParams.OwningAssetPath.ToString(), InParams.FrontendNode.Interface.Outputs.Num(), ClassInterface.Outputs.Num(), *InParams.FrontendNode.Name.ToString(), *InParams.FrontendNodeClass.Metadata.GetClassName().ToString())
877     Возвращает Node
880 Объявляет — FBuildContext BuildContext { InParams.OwningAssetPath, InParams.DataTypeRegistry ? *InParams.DataTypeRegistry : IDataTypeRegistry::Get(), InParams.ProxyDataCache, InParams.PageOrder };
888 Выбор ветви — switch (InParams.FrontendNodeClass.Metadata.GetType())
890   Ветка EMetasoundFrontendClassType::Input
892     Объявляет — const FMetasoundFrontendClassInput* ClassInput = FindClassInputForInputNode(InParams.OwningFrontendGraphClass, InParams.FrontendNode);
894     Если (nullptr != ClassInput)
896       Записывает в Node значение CreateInputNode(BuildContext, InParams.FrontendNode, InParams.FrontendNodeClass, ClassInterface, *ClassInput)
898     Иначе
900       Объявляет — const FString GraphClassIDString = InParams.OwningFrontendGraphClass.ID.ToString();
901       Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls': Failed to match input node [NodeID:%ls, NodeName:%ls] to owning graph [ClassID:%ls] input.", *InParams.OwningAssetPath.ToString(), *InParams.FrontendNode.GetID().ToString(), *InParams.FrontendNode.Name.ToString(), *GraphClassIDString)
909     Выходит из ближайшего цикла или switch — break;
911   Ветка EMetasoundFrontendClassType::Output
913     Объявляет — const FMetasoundFrontendClassOutput* ClassOutput = FindClassOutputForOutputNode(InParams.OwningFrontendGraphClass, InParams.FrontendNode);
914     Если (nullptr != ClassOutput)
916       Записывает в Node значение CreateOutputNode(BuildContext, InParams.FrontendNode, InParams.FrontendNodeClass, ClassInterface, *ClassOutput)
918     Иначе
920       Объявляет — const FString GraphClassIDString = InParams.OwningFrontendGraphClass.ID.ToString();
921       Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls': Failed to match output node [NodeID:%ls, NodeName:%ls] to owning graph [ClassID:%ls] output.", *InParams.OwningAssetPath.ToString(), *InParams.FrontendNode.GetID().ToString(), *InParams.FrontendNode.Name.ToString(), *GraphClassIDString)
929     Выходит из ближайшего цикла или switch — break;
931   Ветка EMetasoundFrontendClassType::Graph
933     Если (InParams.Subgraphs == nullptr)
935       Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls': Failed to find subgraph for node [NodeID:%ls, NodeName:%ls, ClassID:%ls] because of missing subgraph map", *InParams.OwningAssetPath.ToString(), *InParams.FrontendNode.GetID().ToString(), *InParams.FrontendNode.Name.ToString(), *InParams.FrontendNode.ClassID.ToString())
942     Иначе
944       Объявляет — TSharedPtr<const IGraph> SubgraphPtr = InParams.Subgraphs->FindRef(InParams.FrontendNode.ClassID);
945       Если (SubgraphPtr.IsValid())
947         Записывает в Node значение CreateSubgraphNode(BuildContext, SubgraphPtr.ToSharedRef(), InParams.FrontendNode, InParams.FrontendNodeClass, ClassInterface)
949       Иначе
951         Вызывает UE_LOGF(LogMetaSound, Error, "MetaSound '%ls': Found invalid subgraph for node [NodeID:%ls, NodeName:%ls, ClassID:%ls]", *InParams.OwningAssetPath.ToString(), *InParams.FrontendNode.GetID().ToString(), *InParams.FrontendNode.Name.ToString(), *InParams.FrontendNode.ClassID.ToString())
961     Выходит из ближайшего цикла или switch — break;
963   Ветка EMetasoundFrontendClassType::Literal
965     Вызывает UE_LOGF(LogMetaSound, Warning, "MetaSound '%ls': Adding literal nodes is being deprecated. Please set literal values on the connected node interface directly.", *InParams.OwningAssetPath.ToString())
968     Объявляет — const FName& DataTypeName = InParams.FrontendNodeClass.Metadata.GetClassName().Name;
969     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FDefaultLiteralNodeConstructorParams InitData { InParams.FrontendNode.Name, InParams.FrontendNode.GetID(), BuildContext.DataTypeRegistry.CreateDefaultLiteral(DataTypeName)};
971     Записывает в Node значение BuildContext.DataTypeRegistry.CreateLiteralNode(DataTypeName, MoveTemp(InitData))
972     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS break;
976   Ветка EMetasoundFrontendClassType::Variable
978     Записывает в Node значение CreateVariableNode(BuildContext, InParams.FrontendNode, InParams.FrontendNodeClass, ClassInterface, InParams.OwningFrontendGraph)
980     Выходит из ближайшего цикла или switch — break;
984   Ветка EMetasoundFrontendClassType::Template
985   Ветка EMetasoundFrontendClassType::VariableAccessor
986   Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
987   Ветка EMetasoundFrontendClassType::VariableMutator
988   Ветка EMetasoundFrontendClassType::External
989   Ветка default
991     Записывает в Node значение CreateExternalNode(BuildContext, InParams.FrontendNode, InParams.FrontendNodeClass, ClassInterface)
993     Выходит из ближайшего цикла или switch — break;
996 Возвращает Node
```

<a id="sym-684259"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1000 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const Frontend::FProxyDataCache & InProxyDataCache,const FTopLevelAssetPath & InAssetPath,const FGuid InGraphId,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1000–1059

```
1009 Объявляет — using namespace GraphBuilderPrivate;
1011 Объявляет — FBuildContext Context { InAssetPath, Frontend::IDataTypeRegistry::Get(), &InProxyDataCache, InPageOrder };
1019 Объявляет — FBuildDocumentContext DocumentContext;
1022 Перебор — for (const FMetasoundFrontendClass& ExtClass : InDependencies)
1024   Вызывает DocumentContext.FrontendClasses.Add(ExtClass.ID, &ExtClass)
1026 Перебор — for (const FMetasoundFrontendClass& ExtClass : InSubgraphs)
1028   Вызывает DocumentContext.FrontendClasses.Add(ExtClass.ID, &ExtClass)
1032 Объявляет — TArray<const FMetasoundFrontendGraphClass*> FrontendSubgraphPtrs;
1033 Вызывает Algo::Transform(InSubgraphs, FrontendSubgraphPtrs, [](const FMetasoundFrontendGraphClass& InClass) { return &InClass; })
1035 Объявляет — bool bSuccess = SortSubgraphDependencies(FrontendSubgraphPtrs);
1036 Если (!bSuccess)
1038   Вызывает UE_LOGF(LogMetaSound, Error, "Failed to create graph due to failed subgraph ordering in asset '%ls'.", *InAssetPath.ToString())
1039   Возвращает TUniquePtr<FFrontendGraph>(nullptr)
1043 Перебор — for (const FMetasoundFrontendGraphClass* FrontendSubgraphPtr : FrontendSubgraphPtrs)
1045   Объявляет — TSharedPtr<const IGraph> Subgraph(CreateGraphInternal(Context, DocumentContext, *FrontendSubgraphPtr, FrontendSubgraphPtr->ID).Release());
1046   Если (!Subgraph.IsValid())
1048     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to create subgraph [SubgraphName: %ls] in asset '%ls'", *FrontendSubgraphPtr->Metadata.GetClassName().ToString(), *InAssetPath.ToString())
1050   Иначе
1053     Вызывает DocumentContext.Graphs.Add(FrontendSubgraphPtr->ID, Subgraph)
1058 Возвращает CreateGraphInternal(Context, DocumentContext, InGraph, InGraphId)
```

<a id="sym-684260"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph::__anon06c0aeab0802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1033 · function

```
Metasound::Frontend::FGraphBuilder::CreateGraph::__anon06c0aeab0802(const FMetasoundFrontendGraphClass& InClass)
```

Лямбда AST · строки 1033–1033

```
1033 Захват лямбды — []
1033 Возвращает &InClass
```

<a id="sym-684261"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1061 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const FTopLevelAssetPath & InAssetPath,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1061–1071

```
1067 Объявляет — Frontend::FProxyDataCache ProxyDataCache;
1068 Вызывает ProxyDataCache.CreateAndCacheProxies(InDocument, InPageOrder)
1070 Возвращает CreateGraph(InDocument, ProxyDataCache, InAssetPath, Frontend::CreateLocallyUniqueId(), InPageOrder)
```

<a id="sym-684262"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1073 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const FTopLevelAssetPath & InAssetPath,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1073–1095

```
1081 Объявляет — Frontend::FProxyDataCache ProxyDataCache;
1082 Вызывает ProxyDataCache.CreateAndCacheProxies(InGraph, InPageOrder)
1084 Перебор — for (const FMetasoundFrontendGraphClass& SubgraphClass : InSubgraphs)
1086   Вызывает ProxyDataCache.CreateAndCacheProxies(SubgraphClass, InPageOrder)
1089 Перебор — for (const FMetasoundFrontendClass& DependencyClass : InDependencies)
1091   Вызывает ProxyDataCache.CreateAndCacheProxies(DependencyClass, InPageOrder)
1094 Возвращает CreateGraph(InGraph, InSubgraphs, InDependencies, ProxyDataCache, InAssetPath, Frontend::CreateLocallyUniqueId(), InPageOrder)
```

<a id="sym-684263"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1097 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const Frontend::FProxyDataCache & InProxyDataCache,const FTopLevelAssetPath & InAssetPath,const FGuid InGraphId,TArrayView<const FGuid> InPageOrder)
```

Возвращает результат CreateGraph с аргументами InDocument.RootGraph, InDocument.Subgraphs, InDocument.Dependencies, InProxyDataCache, InAssetPath, InGraphId, InPageOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1105

```
1104 Возвращает CreateGraph(InDocument.RootGraph, InDocument.Subgraphs, InDocument.Dependencies, InProxyDataCache, InAssetPath, InGraphId, InPageOrder)
```

<a id="sym-684264"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1107 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const FString & InDebugAssetName,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1107–1110

```
1109 Возвращает CreateGraph(InDocument, FTopLevelAssetPath(InDebugAssetName), InPageOrder)
```

<a id="sym-684265"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1112 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendDocument & InDocument,const Frontend::FProxyDataCache & InProxies,const FString & InDebugAssetName,const FGuid InGraphId,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1112–1120

```
1119 Возвращает CreateGraph(InDocument, InProxies, FTopLevelAssetPath(InDebugAssetName), InGraphId, InPageOrder)
```

<a id="sym-684266"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1122 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const FString & InDebugAssetName,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1122–1130

```
1129 Возвращает CreateGraph(InGraph, InSubgraphs, InDependencies, FTopLevelAssetPath(InDebugAssetName), InPageOrder)
```

<a id="sym-684267"></a>

## Metasound::Frontend::FGraphBuilder::CreateGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphBuilder.cpp, строка 1132 · function

```
TUniquePtr<FFrontendGraph> Metasound::Frontend::FGraphBuilder::CreateGraph(const FMetasoundFrontendGraphClass & InGraph,const TArray<FMetasoundFrontendGraphClass> & InSubgraphs,const TArray<FMetasoundFrontendClass> & InDependencies,const Frontend::FProxyDataCache & InProxyDataCache,const FString & InDebugAssetName,const FGuid InGraphId,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1132–1142

```
1141 Возвращает CreateGraph(InGraph, InSubgraphs, InDependencies, InProxyDataCache, FTopLevelAssetPath(InDebugAssetName), InGraphId, InPageOrder)
```

<a id="sym-684268"></a>

## Metasound::Frontend::FindConstBuildGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 32 · function

```
const FMetasoundFrontendGraph & Metasound::Frontend::FindConstBuildGraphChecked(const FMetasoundFrontendGraphClass & InGraphClass)
```

Границы Ctags · строки 32–44

```
35 Если (IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
37   Если (const FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(InGraphClass.Metadata.GetClassName(), { }))
39     Возвращает Builder->FindConstBuildGraphChecked()
43 Возвращает InGraphClass.GetConstDefaultGraph()
```

<a id="sym-684269"></a>

## Metasound::Frontend::FindBuildGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 46 · function

```
FMetasoundFrontendGraph & Metasound::Frontend::FindBuildGraphChecked(FMetasoundFrontendGraphClass & InGraphClass)
```

Границы Ctags · строки 46–59

```
49 Если (IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
51   Если (FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(InGraphClass.Metadata.GetClassName(), { }))
54     Возвращает const_cast<FMetasoundFrontendGraph&>(Builder->FindConstBuildGraphChecked())
58 Возвращает InGraphClass.GetDefaultGraph()
```

<a id="sym-684270"></a>

## Metasound::Frontend::FGraphController::FGraphController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 64 · function

```
Metasound::Frontend::FGraphController::FGraphController(EPrivateToken InToken,const FGraphController::FInitParams & InParams)
```

AST · строки 64–68

```
65 Инициализирует — : GraphClassPtr(InParams.GraphClassPtr) , OwningDocument(InParams.OwningDocument)
67 Пустое тело функции.
```

<a id="sym-684271"></a>

## Metasound::Frontend::FGraphController::CreateGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 70 · function

```
FGraphHandle Metasound::Frontend::FGraphController::CreateGraphHandle(const FGraphController::FInitParams & InParams)
```

AST с фрагментами · строки 70–84

```
72 Если (FMetasoundFrontendGraphClass* GraphClass = InParams.GraphClassPtr.Get())
74   Если (GraphClass->Metadata.GetType() == EMetasoundFrontendClassType::Graph)
76     Возвращает MakeShared<FGraphController>(EPrivateToken::Token, InParams)
78   Иначе
80     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to make graph controller [ClassID:%ls]. Class must be EMeatsoundFrontendClassType::Graph.", *GraphClass->ID.ToString())
83 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684272"></a>

## Metasound::Frontend::FGraphController::CreateConstGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 86 · function

```
FConstGraphHandle Metasound::Frontend::FGraphController::CreateConstGraphHandle(const FGraphController::FInitParams & InParams)
```

AST с фрагментами · строки 86–100

```
88 Если (const FMetasoundFrontendGraphClass* GraphClass = InParams.GraphClassPtr.Get())
90   Если (GraphClass->Metadata.GetType() == EMetasoundFrontendClassType::Graph)
92     Возвращает MakeShared<FGraphController>(EPrivateToken::Token, InParams)
94   Иначе
96     Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to make graph controller [ClassID:%ls]. Class must be EMeatsoundFrontendClassType::Graph.", *GraphClass->ID.ToString())
99 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684273"></a>

## Metasound::Frontend::FGraphController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 102 · function

```
bool Metasound::Frontend::FGraphController::IsValid() const
```

AST · строки 102–105

```
104 Возвращает (nullptr != GraphClassPtr.Get()) && OwningDocument->IsValid()
```

<a id="sym-684274"></a>

## Metasound::Frontend::FGraphController::GetClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 107 · function

```
FGuid Metasound::Frontend::FGraphController::GetClassID() const
```

AST · строки 107–115

```
109 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
111   Возвращает GraphClass->ID
114 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684275"></a>

## Metasound::Frontend::FGraphController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 118 · function

```
FText Metasound::Frontend::FGraphController::GetDisplayName() const
```

AST · строки 118–126

```
120 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
122   Возвращает GraphClass->Metadata.GetDisplayName()
125 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684276"></a>

## Metasound::Frontend::FGraphController::GetInputVertexNames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 129 · function

```
TArray<FVertexName> Metasound::Frontend::FGraphController::GetInputVertexNames() const
```

AST · строки 129–142

```
131 Объявляет — TArray<FVertexName> Names;
133 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
135   Перебор — for (const FMetasoundFrontendClassInput& Input : GraphClass->GetDefaultInterface().Inputs)
137     Вызывает Names.Add(Input.Name)
141 Возвращает Names
```

<a id="sym-684277"></a>

## Metasound::Frontend::FGraphController::GetOutputVertexNames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 144 · function

```
TArray<FVertexName> Metasound::Frontend::FGraphController::GetOutputVertexNames() const
```

AST · строки 144–157

```
146 Объявляет — TArray<FVertexName> Names;
148 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
150   Перебор — for (const FMetasoundFrontendClassOutput& Output : GraphClass->GetDefaultInterface().Outputs)
152     Вызывает Names.Add(Output.Name)
156 Возвращает Names
```

<a id="sym-684278"></a>

## Metasound::Frontend::FGraphController::FindClassInputWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 159 · function

```
FConstClassInputAccessPtr Metasound::Frontend::FGraphController::FindClassInputWithName(const FVertexName & InName) const
```

Возвращает результат GraphClassPtr.GetInputWithName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает GraphClassPtr.GetInputWithName(InName)
```

<a id="sym-684279"></a>

## Metasound::Frontend::FGraphController::FindClassOutputWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 164 · function

```
FConstClassOutputAccessPtr Metasound::Frontend::FGraphController::FindClassOutputWithName(const FVertexName & InName) const
```

Возвращает результат GraphClassPtr.GetOutputWithName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает GraphClassPtr.GetOutputWithName(InName)
```

<a id="sym-684280"></a>

## Metasound::Frontend::FGraphController::GetVertexIDForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 169 · function

```
FGuid Metasound::Frontend::FGraphController::GetVertexIDForInputVertex(const FVertexName & InInputName) const
```

AST · строки 169–176

```
171 Если (const FMetasoundFrontendClassInput* Input = FindClassInputWithName(InInputName).Get())
173   Возвращает Input->VertexID
175 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684281"></a>

## Metasound::Frontend::FGraphController::GetVertexIDForOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 178 · function

```
FGuid Metasound::Frontend::FGraphController::GetVertexIDForOutputVertex(const FVertexName & InOutputName) const
```

AST · строки 178–185

```
180 Если (const FMetasoundFrontendClassOutput* Output = FindClassOutputWithName(InOutputName).Get())
182   Возвращает Output->VertexID
184 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684282"></a>

## Metasound::Frontend::FGraphController::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 187 · function

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetNodes()
```

AST · строки 187–190

```
189 Возвращает GetNodeHandles(GetNodesAndClasses())
```

<a id="sym-684283"></a>

## Metasound::Frontend::FGraphController::GetConstNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 192 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetConstNodes() const
```

AST · строки 192–195

```
194 Возвращает GetNodeHandles(GetNodesAndClasses())
```

<a id="sym-684284"></a>

## Metasound::Frontend::FGraphController::GetNodeWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 197 · function

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetNodeWithID(FGuid InNodeID) const
```

AST · строки 197–204

```
199 Объявляет — auto IsNodeWithSameID = [&](const FMetasoundFrontendClass& NodeClas, const FMetasoundFrontendNode& Node) { return Node.GetID() == InNodeID; };
203 Возвращает GetNodeByPredicate(IsNodeWithSameID)
```

<a id="sym-684285"></a>

## Metasound::Frontend::FGraphController::GetNodeWithID::__anon526048e80102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 200 · function

```
Metasound::Frontend::FGraphController::GetNodeWithID::__anon526048e80102(const FMetasoundFrontendClass& NodeClas, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [&]
201 Возвращает Node.GetID() == InNodeID
```

<a id="sym-684286"></a>

## Metasound::Frontend::FGraphController::GetNodeWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 206 · function

```
FNodeHandle Metasound::Frontend::FGraphController::GetNodeWithID(FGuid InNodeID)
```

AST · строки 206–213

```
208 Объявляет — auto IsNodeWithSameID = [&](const FMetasoundFrontendClass& NodeClas, const FMetasoundFrontendNode& Node) { return Node.GetID() == InNodeID; };
212 Возвращает GetNodeByPredicate(IsNodeWithSameID)
```

<a id="sym-684287"></a>

## Metasound::Frontend::FGraphController::GetNodeWithID::__anon526048e80202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 209 · function

```
Metasound::Frontend::FGraphController::GetNodeWithID::__anon526048e80202(const FMetasoundFrontendClass& NodeClas, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&]
210 Возвращает Node.GetID() == InNodeID
```

<a id="sym-684288"></a>

## Metasound::Frontend::FGraphController::GetGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 216 · function

```
const FMetasoundFrontendGraphStyle & Metasound::Frontend::FGraphController::GetGraphStyle() const
```

Границы Ctags · строки 216–224

```
218 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
220   Возвращает FindConstBuildGraphChecked(*GraphClass).Style
223 Возвращает Invalid::GetInvalidGraphStyle()
```

<a id="sym-684289"></a>

## Metasound::Frontend::FGraphController::GetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 226 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FGraphController::GetInputStyle() const
```

Границы Ctags · строки 226–234

```
228 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
230   Возвращает GraphClass->GetDefaultInterface().GetInputStyle()
233 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-684290"></a>

## Metasound::Frontend::FGraphController::GetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 236 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FGraphController::GetOutputStyle() const
```

Границы Ctags · строки 236–244

```
238 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
240   Возвращает GraphClass->GetDefaultInterface().GetOutputStyle()
243 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-684291"></a>

## Metasound::Frontend::FGraphController::SetGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 246 · function

```
void Metasound::Frontend::FGraphController::SetGraphStyle(FMetasoundFrontendGraphStyle Style)
```

AST · строки 246–252

```
248 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
250   Записывает в FindBuildGraphChecked(*GraphClass).Style значение MoveTemp(Style)
```

<a id="sym-684292"></a>

## Metasound::Frontend::FGraphController::SetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 254 · function

```
void Metasound::Frontend::FGraphController::SetInputStyle(FMetasoundFrontendInterfaceStyle Style)
```

AST · строки 254–267

```
256 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
258   Объявляет — TArray<FMetasoundFrontendClassInput>& Inputs = GraphClass->GetDefaultInterface().Inputs;
259   Вызывает Style.DefaultSortOrder.SetNumZeroed(Inputs.Num())
261   Цикл — for (int32 i = 0; i < Inputs.Num(); ++i)
263     Записывает в Inputs[i].Metadata.SortOrderIndex значение Style.DefaultSortOrder[i]
265   Вызывает GraphClass->GetDefaultInterface().SetInputStyle(MoveTemp(Style))
```

<a id="sym-684293"></a>

## Metasound::Frontend::FGraphController::SetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 269 · function

```
void Metasound::Frontend::FGraphController::SetOutputStyle(FMetasoundFrontendInterfaceStyle Style)
```

AST · строки 269–282

```
271 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
273   Объявляет — TArray<FMetasoundFrontendClassOutput>& Outputs = GraphClass->GetDefaultInterface().Outputs;
274   Вызывает Style.DefaultSortOrder.SetNumZeroed(Outputs.Num())
276   Цикл — for (int32 i = 0; i < Outputs.Num(); ++i)
278     Записывает в Outputs[i].Metadata.SortOrderIndex значение Style.DefaultSortOrder[i]
280   Вызывает GraphClass->GetDefaultInterface().SetOutputStyle(MoveTemp(Style))
```

<a id="sym-684294"></a>

## Metasound::Frontend::FGraphController::GetOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 285 · function

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetOutputNodes()
```

AST · строки 285–292

```
287 Объявляет — auto IsOutputNode = [](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output; };
291 Возвращает GetNodesByPredicate(IsOutputNode)
```

<a id="sym-684295"></a>

## Metasound::Frontend::FGraphController::GetOutputNodes::__anon526048e80302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 288 · function

```
Metasound::Frontend::FGraphController::GetOutputNodes::__anon526048e80302(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — []
289 Возвращает NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output
```

<a id="sym-684296"></a>

## Metasound::Frontend::FGraphController::GetInputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 294 · function

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetInputNodes()
```

AST · строки 294–301

```
296 Объявляет — auto IsInputNode = [](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input; };
300 Возвращает GetNodesByPredicate(IsInputNode)
```

<a id="sym-684297"></a>

## Metasound::Frontend::FGraphController::GetInputNodes::__anon526048e80402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 297 · function

```
Metasound::Frontend::FGraphController::GetInputNodes::__anon526048e80402(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input
```

<a id="sym-684298"></a>

## Metasound::Frontend::FGraphController::AddVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 303 · function

```
FVariableHandle Metasound::Frontend::FGraphController::AddVariable(const FName & InDataType)
```

AST · строки 303–343

```
305 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
307   Объявляет — const IDataTypeRegistry& Registry = IDataTypeRegistry::Get();
308   Объявляет — FDataTypeRegistryInfo Info;
309   Если (ensure(Registry.GetDataTypeInfo(InDataType, Info)))
311     Объявляет — FGuid VariableID = FGuid::NewGuid();
313     Объявляет — FMetasoundFrontendVariable Variable;
314     Ветка препроцессора — #if WITH_EDITORONLY_DATA
315       Записывает в Variable.DisplayName значение Info.DataTypeDisplayText
317     Записывает в Variable.TypeName значение Info.DataTypeName
318     Вызывает Variable.Literal.SetFromLiteral(Registry.CreateDefaultLiteral(InDataType))
319     Записывает в Variable.ID значение VariableID
320     Ветка препроцессора — #if WITH_EDITOR
321       Если (FMetasoundFrontendDocumentMetadata* DocMetadata = OwningDocument->GetMetadata())
323         Вызывает DocMetadata->ModifyContext.AddMemberIDModified(Variable.ID)
327     Объявляет — FMetasoundFrontendClass VariableNodeClass;
328     Если (IDataTypeRegistry::Get().GetFrontendVariableClass(Variable.TypeName, VariableNodeClass))
330       Объявляет — FNodeHandle InitNode = AddNode(VariableNodeClass.Metadata, FGuid::NewGuid());
331       Если (InitNode->IsValid())
333         Записывает в Variable.VariableNodeID значение InitNode->GetID()
334         Вызывает FindBuildGraphChecked(*GraphClass).Variables.Add(MoveTemp(Variable))
338     Возвращает FindVariable(VariableID)
342 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684299"></a>

## Metasound::Frontend::FGraphController::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 345 · function

```
FVariableHandle Metasound::Frontend::FGraphController::FindVariable(const FGuid & InVariableID)
```

AST · строки 345–349

```
347 Объявляет — FVariableAccessPtr VariablePtr = GraphClassPtr.GetVariableWithID(InVariableID);
348 Возвращает MakeShared<FVariableController>(FVariableController::FInitParams{VariablePtr, this->AsShared()})
```

<a id="sym-684300"></a>

## Metasound::Frontend::FGraphController::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 351 · function

```
FConstVariableHandle Metasound::Frontend::FGraphController::FindVariable(const FGuid & InVariableID) const
```

AST · строки 351–355

```
353 Объявляет — FConstVariableAccessPtr ConstVariablePtr = GraphClassPtr.GetVariableWithID(InVariableID);
354 Возвращает MakeShared<FVariableController>(FVariableController::FInitParams{ConstCastAccessPtr<FVariableAccessPtr>(ConstVariablePtr), ConstCastSharedRef<IGraphController>(this->AsShared())})
```

<a id="sym-684301"></a>

## Metasound::Frontend::FGraphController::FindVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 357 · function

```
FVariableHandle Metasound::Frontend::FGraphController::FindVariableContainingNode(const FGuid & InNodeID)
```

AST · строки 357–365

```
359 Объявляет — FGuid VariableID = FindVariableIDOfVariableContainingNode(InNodeID);
360 Если (VariableID.IsValid())
362   Возвращает FindVariable(VariableID)
364 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684302"></a>

## Metasound::Frontend::FGraphController::FindVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 367 · function

```
FConstVariableHandle Metasound::Frontend::FGraphController::FindVariableContainingNode(const FGuid & InNodeID) const
```

AST · строки 367–375

```
369 Объявляет — FGuid VariableID = FindVariableIDOfVariableContainingNode(InNodeID);
370 Если (VariableID.IsValid())
372   Возвращает FindVariable(VariableID)
374 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684303"></a>

## Metasound::Frontend::FGraphController::RemoveVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 377 · function

```
bool Metasound::Frontend::FGraphController::RemoveVariable(const FGuid & InVariableID)
```

AST с фрагментами · строки 377–424

```
379 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
422 Возвращает false
423 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-684304"></a>

## Metasound::Frontend::FGraphController::RemoveVariable::__anon526048e80502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 414 · function

```
Metasound::Frontend::FGraphController::RemoveVariable::__anon526048e80502(const FMetasoundFrontendVariable& InVariable)
```

Лямбда AST · строки 414–416

```
413 Захват лямбды — [&]
415 Возвращает InVariable.ID == InVariableID
```

<a id="sym-684305"></a>

## Metasound::Frontend::FGraphController::GetVariables

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 426 · function

```
TArray<FVariableHandle> Metasound::Frontend::FGraphController::GetVariables()
```

AST · строки 426–440

```
428 Объявляет — TArray<FVariableHandle> VariableHandles;
430 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
432   Объявляет — const TArray<FMetasoundFrontendVariable>& Variables = FindConstBuildGraphChecked(*GraphClass).Variables;
433   Перебор — for (const FMetasoundFrontendVariable& Variable : Variables)
435     Вызывает VariableHandles.Add(FindVariable(Variable.ID))
439 Возвращает VariableHandles
```

<a id="sym-684306"></a>

## Metasound::Frontend::FGraphController::GetVariables

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 442 · function

```
TArray<FConstVariableHandle> Metasound::Frontend::FGraphController::GetVariables() const
```

AST · строки 442–456

```
444 Объявляет — TArray<FConstVariableHandle> VariableHandles;
446 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
448   Объявляет — const TArray<FMetasoundFrontendVariable>& Variables = FindConstBuildGraphChecked(*GraphClass).Variables;
449   Перебор — for (const FMetasoundFrontendVariable& Variable : Variables)
451     Вызывает VariableHandles.Add(FindVariable(Variable.ID))
455 Возвращает VariableHandles
```

<a id="sym-684307"></a>

## Metasound::Frontend::FGraphController::FindOrAddVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 458 · function

```
FNodeHandle Metasound::Frontend::FGraphController::FindOrAddVariableMutatorNode(const FGuid & InVariableID)
```

AST · строки 458–521

```
460 Объявляет — using namespace VariableNames;
462 Если (FMetasoundFrontendVariable* Variable = FindFrontendVariable(InVariableID))
464   Объявляет — FNodeHandle SetNode = GetNodeWithID(Variable->MutatorNodeID);
465   Если (!SetNode->IsValid())
467     Объявляет — FMetasoundFrontendClass SetNodeClass;
468     Если (IDataTypeRegistry::Get().GetFrontendVariableMutatorClass(Variable->TypeName, SetNodeClass))
470       Записывает в SetNode значение AddNode(SetNodeClass.Metadata, FGuid::NewGuid())
471       Если (SetNode->IsValid())
474         Объявляет — FInputHandle InputHandle = SetNode->GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputData));
475         Если (ensure(InputHandle->IsValid()))
477           Вызывает InputHandle->SetLiteral(Variable->Literal)
480         Записывает в Variable->MutatorNodeID значение SetNode->GetID()
481         Объявляет — FGuid SourceVariableNodeID = Variable->VariableNodeID;
484         Если (Variable->DeferredAccessorNodeIDs.Num() > 0)
486           Записывает в SourceVariableNodeID значение Variable->DeferredAccessorNodeIDs.Last()
488         Объявляет — FNodeHandle SourceVariableNode = GetNodeWithID(SourceVariableNodeID);
490         Если (ensure(SourceVariableNode->IsValid()))
492           Объявляет — FInputHandle SetNodeInput = SetNode->GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputVariable));
493           Объявляет — FOutputHandle SourceVariableNodeOutput = SourceVariableNode->GetOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputVariable));
495           Вызывает ensure(SetNodeInput->Connect(*SourceVariableNodeOutput))
499         Если (Variable->AccessorNodeIDs.Num() > 0)
501           Объявляет — FNodeHandle HeadGetNode = GetNodeWithID(Variable->AccessorNodeIDs[0]);
502           Если (HeadGetNode->IsValid())
504             Объявляет — FOutputHandle SetNodeOutput = SetNode->GetOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputVariable));
505             Объявляет — FInputHandle GetNodeInput = HeadGetNode->GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputVariable));
507             Вызывает ensure(SetNodeOutput->Connect(*GetNodeInput))
512     Иначе
514       Вызывает UE_LOGF(LogMetaSound, Warning, "Could not find registered \"set variable\" node class for data type \"%ls\"", *Variable->TypeName.ToString())
517   Возвращает SetNode
520 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684308"></a>

## Metasound::Frontend::FGraphController::AddVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 523 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddVariableAccessorNode(const FGuid & InVariableID)
```

AST · строки 523–570

```
525 Объявляет — using namespace VariableNames;
527 Если (FMetasoundFrontendVariable* Variable = FindFrontendVariable(InVariableID))
529   Объявляет — FMetasoundFrontendClass NodeClass;
530   Если (IDataTypeRegistry::Get().GetFrontendVariableAccessorClass(Variable->TypeName, NodeClass))
532     Объявляет — FNodeHandle NewNode = AddNode(NodeClass.Metadata, FGuid::NewGuid());
534     Если (NewNode->IsValid())
537       Объявляет — FInputHandle NewInput = NewNode->GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputVariable));
538       Объявляет — FNodeHandle TailNode = FindTailNodeInVariableStack(InVariableID);
540       Если (!TailNode->IsValid())
543         Записывает в TailNode значение GetNodeWithID(Variable->VariableNodeID)
546       Если (ensure(TailNode->IsValid()))
549         Объявляет — FOutputHandle TailNodeOutput = TailNode->GetOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputVariable));
550         Вызывает check(!TailNodeOutput->IsConnected())
551         Объявляет — const bool bSuccess = TailNodeOutput->Connect(*NewInput);
552         Вызывает check(bSuccess)
558       Вызывает Variable->AccessorNodeIDs.Add(NewNode->GetID())
561     Возвращает NewNode
563   Иначе
565     Вызывает UE_LOGF(LogMetaSound, Warning, "Could not find registered \"get variable\" node class for data type \"%ls\"", *Variable->TypeName.ToString())
569 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684309"></a>

## Metasound::Frontend::FGraphController::AddVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 572 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddVariableDeferredAccessorNode(const FGuid & InVariableID)
```

AST · строки 572–619

```
574 Объявляет — using namespace VariableNames;
576 Если (FMetasoundFrontendVariable* Variable = FindFrontendVariable(InVariableID))
578   Объявляет — FMetasoundFrontendClass NodeClass;
579   Если (IDataTypeRegistry::Get().GetFrontendVariableDeferredAccessorClass(Variable->TypeName, NodeClass))
581     Объявляет — FNodeHandle NewNode = AddNode(NodeClass.Metadata, FGuid::NewGuid());
583     Если (NewNode->IsValid())
586       Объявляет — FOutputHandle NewNodeOutput = NewNode->GetOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputVariable));
587       Объявляет — FNodeHandle HeadNode = FindHeadNodeInVariableStack(InVariableID);
588       Если (HeadNode->IsValid())
590         Объявляет — FInputHandle HeadNodeInput = HeadNode->GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputVariable));
591         Объявляет — const bool bSuccess = HeadNodeInput->Connect(*NewNodeOutput);
592         Вызывает check(bSuccess)
595       Объявляет — FInputHandle NewNodeInput = NewNode->GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputVariable));
596       Объявляет — FNodeHandle VariableNode = GetNodeWithID(Variable->VariableNodeID);
597       Если (ensure(VariableNode->IsValid()))
599         Объявляет — FOutputHandle VariableNodeOutput = VariableNode->GetOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputVariable));
600         Объявляет — const bool bSuccess = VariableNodeOutput->Connect(*NewNodeInput);
601         Вызывает check(bSuccess)
607       Вызывает Variable->DeferredAccessorNodeIDs.Add(NewNode->GetID())
610     Возвращает NewNode
612   Иначе
614     Вызывает UE_LOGF(LogMetaSound, Warning, "Could not find registered \"get variable\" node class for data type \"%ls\"", *Variable->TypeName.ToString())
618 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684310"></a>

## Metasound::Frontend::FGraphController::FindFrontendVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 621 · function

```
FMetasoundFrontendVariable * Metasound::Frontend::FGraphController::FindFrontendVariable(const FGuid & InVariableID)
```

AST · строки 621–632

```
623 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
625   Объявляет — auto IsVariableWithID = [&](const FMetasoundFrontendVariable& InVariable) { return InVariable.ID == InVariableID; };
629   Возвращает FindBuildGraphChecked(*GraphClass).Variables.FindByPredicate(IsVariableWithID)
631 Возвращает nullptr
```

<a id="sym-684311"></a>

## Metasound::Frontend::FGraphController::FindFrontendVariable::__anon526048e80602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 626 · function

```
Metasound::Frontend::FGraphController::FindFrontendVariable::__anon526048e80602(const FMetasoundFrontendVariable& InVariable)
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [&]
627 Возвращает InVariable.ID == InVariableID
```

<a id="sym-684312"></a>

## Metasound::Frontend::FGraphController::FindFrontendVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 634 · function

```
const FMetasoundFrontendVariable * Metasound::Frontend::FGraphController::FindFrontendVariable(const FGuid & InVariableID) const
```

AST · строки 634–646

```
636 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
638   Объявляет — auto IsVariableWithID = [&](const FMetasoundFrontendVariable& InVariable) { return InVariable.ID == InVariableID; };
642   Объявляет — const TArray<FMetasoundFrontendVariable>& Variables = FindConstBuildGraphChecked(*GraphClass).Variables;
643   Возвращает Variables.FindByPredicate(IsVariableWithID)
645 Возвращает nullptr
```

<a id="sym-684313"></a>

## Metasound::Frontend::FGraphController::FindFrontendVariable::__anon526048e80702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 639 · function

```
Metasound::Frontend::FGraphController::FindFrontendVariable::__anon526048e80702(const FMetasoundFrontendVariable& InVariable)
```

Лямбда AST · строки 639–641

```
638 Захват лямбды — [&]
640 Возвращает InVariable.ID == InVariableID
```

<a id="sym-684314"></a>

## Metasound::Frontend::FGraphController::FindVariableIDOfVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 648 · function

```
FGuid Metasound::Frontend::FGraphController::FindVariableIDOfVariableContainingNode(const FGuid & InNodeID) const
```

AST · строки 648–668

```
650 Если (InNodeID.IsValid())
652   Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
654     Объявляет — auto ContainsNodeWithID = [&InNodeID](const FMetasoundFrontendVariable& InVariable) { return (InNodeID == InVariable.VariableNodeID) || (InNodeID == InVariable.MutatorNodeID) || InVariable.AccessorNodeIDs.Contains(InNodeID) || InVariable.DeferredAccessorNodeIDs.Contains(InNodeID); };
659     Объявляет — const TArray<FMetasoundFrontendVariable>& Variables = FindConstBuildGraphChecked(*GraphClass).Variables;
660     Если (const FMetasoundFrontendVariable* Variable = Variables.FindByPredicate(ContainsNodeWithID))
662       Возвращает Variable->ID
667 Возвращает FGuid()
```

<a id="sym-684315"></a>

## Metasound::Frontend::FGraphController::FindVariableIDOfVariableContainingNode::__anon526048e80802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 655 · function

```
Metasound::Frontend::FGraphController::FindVariableIDOfVariableContainingNode::__anon526048e80802(const FMetasoundFrontendVariable& InVariable)
```

Лямбда AST · строки 655–658

```
654 Захват лямбды — [&InNodeID]
656 Возвращает (InNodeID == InVariable.VariableNodeID) || (InNodeID == InVariable.MutatorNodeID) || InVariable.AccessorNodeIDs.Contains(InNodeID) || InVariable.DeferredAccessorNodeIDs.Contains(InNodeID)
```

<a id="sym-684316"></a>

## Metasound::Frontend::FGraphController::FindHeadNodeInVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 670 · function

```
FNodeHandle Metasound::Frontend::FGraphController::FindHeadNodeInVariableStack(const FGuid & InVariableID)
```

AST · строки 670–692

```
673 Если (FMetasoundFrontendVariable* Variable = FindFrontendVariable(InVariableID))
675   Если (Variable->DeferredAccessorNodeIDs.Num() > 0)
677     Возвращает GetNodeWithID(Variable->DeferredAccessorNodeIDs[0])
680   Если (FrontendInvalidID != Variable->MutatorNodeID)
682     Возвращает GetNodeWithID(Variable->MutatorNodeID)
685   Если (Variable->AccessorNodeIDs.Num() > 0)
687     Возвращает GetNodeWithID(Variable->AccessorNodeIDs[0])
691 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684317"></a>

## Metasound::Frontend::FGraphController::FindTailNodeInVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 694 · function

```
FNodeHandle Metasound::Frontend::FGraphController::FindTailNodeInVariableStack(const FGuid & InVariableID)
```

AST · строки 694–716

```
697 Если (FMetasoundFrontendVariable* Variable = FindFrontendVariable(InVariableID))
699   Если (Variable->AccessorNodeIDs.Num() > 0)
701     Возвращает GetNodeWithID(Variable->AccessorNodeIDs.Last())
704   Если (FrontendInvalidID != Variable->MutatorNodeID)
706     Возвращает GetNodeWithID(Variable->MutatorNodeID)
709   Если (Variable->DeferredAccessorNodeIDs.Num() > 0)
711     Возвращает GetNodeWithID(Variable->DeferredAccessorNodeIDs.Last())
715 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684318"></a>

## Metasound::Frontend::FGraphController::RemoveNodeIDFromAssociatedVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 718 · function

```
void Metasound::Frontend::FGraphController::RemoveNodeIDFromAssociatedVariable(const INodeController & InNode)
```

AST · строки 718–748

```
720 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
722   Объявляет — const FGuid NodeID = InNode.GetID();
724   Перебор — for (FMetasoundFrontendVariable& Variable : FindBuildGraphChecked(*GraphClass).Variables)
726     Если (NodeID == Variable.VariableNodeID)
728       Записывает в Variable.VariableNodeID значение FGuid()
729       Выходит из ближайшего цикла или switch — break;
732     Если (NodeID == Variable.MutatorNodeID)
734       Записывает в Variable.MutatorNodeID значение FGuid()
737     Если (Variable.AccessorNodeIDs.Remove(NodeID) > 0)
739       Выходит из ближайшего цикла или switch — break;
742     Если (Variable.DeferredAccessorNodeIDs.Remove(NodeID) > 0)
744       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-684319"></a>

## Metasound::Frontend::FGraphController::SpliceVariableNodeFromVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 750 · function

```
void Metasound::Frontend::FGraphController::SpliceVariableNodeFromVariableStack(INodeController & InNode)
```

AST · строки 750–775

```
760 Вызывает check(InNode.IsValid())
762 Объявляет — using namespace VariableNames;
764 Объявляет — FInputHandle InputToSpliceOut = InNode.GetInputWithVertexName(METASOUND_GET_PARAM_NAME(InputVariable));
765 Объявляет — FOutputHandle OutputToReroute = InputToSpliceOut->GetConnectedOutput();
767 Если (OutputToReroute->IsValid())
769   Объявляет — FOutputHandle OutputToSpliceOut = InNode.GetOutputWithVertexName(METASOUND_GET_PARAM_NAME(OutputVariable));
770   Перебор — for (const FInputHandle& InputToReroute : OutputToSpliceOut->GetConnectedInputs())
772     Вызывает ensure(InputToReroute->Connect(*OutputToReroute))
```

<a id="sym-684320"></a>

## Metasound::Frontend::FGraphController::ClearGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 777 · function

```
void Metasound::Frontend::FGraphController::ClearGraph()
```

AST · строки 777–799

```
779 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
781   Объявляет — FMetasoundFrontendGraph& Graph = FindBuildGraphChecked(*GraphClass);
782   Вызывает Graph.Nodes.Reset()
783   Вызывает Graph.Edges.Reset()
784   Вызывает GraphClass->GetDefaultInterface().Inputs.Reset()
785   Вызывает GraphClass->GetDefaultInterface().Outputs.Reset()
787   Вызывает OwningDocument->ClearInterfaceVersions()
788   Вызывает OwningDocument->RemoveUnreferencedDependencies()
790   Ветка препроцессора — #if WITH_EDITORONLY_DATA
791     Объявляет — FDocumentAccessPtr DocumentPtr = OwningDocument->GetDocumentPtr();
792     Объявляет — FMetasoundFrontendDocument* Document = DocumentPtr.Get();
793     Вызывает check(Document)
794     Вызывает Document->Metadata.MemberMetadata.Reset()
796     Вызывает Graph.Style.EdgeStyles.Reset()
```

<a id="sym-684321"></a>

## Metasound::Frontend::FGraphController::IterateNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 801 · function

```
void Metasound::Frontend::FGraphController::IterateNodes(TFunctionRef<void (FNodeHandle)> InFunction,EMetasoundFrontendClassType InClassType)
```

AST · строки 801–824

```
803 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
805   Объявляет — const TArray<FMetasoundFrontendNode>& Nodes = FindConstBuildGraphChecked(*GraphClass).Nodes;
806   Перебор — for (const FMetasoundFrontendNode& Node : Nodes)
808     Объявляет — FConstClassAccessPtr NodeClassPtr = OwningDocument->FindClassWithID(Node.ClassID);
809     Если (const FMetasoundFrontendClass* NodeClass = NodeClassPtr.Get())
811       Если (InClassType == EMetasoundFrontendClassType::Invalid || NodeClass->Metadata.GetType() == InClassType)
813         Объявляет — FNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
814         Объявляет — FNodeHandle NodeHandle = GetNodeHandle(FGraphController::FNodeAndClass{ NodePtr, NodeClassPtr });
815         Вызывает InFunction(NodeHandle)
818     Иначе
820       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find class for node [NodeID:%ls, ClassID:%ls]", *Node.GetID().ToString(), *Node.ClassID.ToString())
```

<a id="sym-684322"></a>

## Metasound::Frontend::FGraphController::IterateConstNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 826 · function

```
void Metasound::Frontend::FGraphController::IterateConstNodes(TFunctionRef<void (FConstNodeHandle)> InFunction,EMetasoundFrontendClassType InClassType) const
```

AST · строки 826–849

```
828 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
830   Объявляет — const TArray<FMetasoundFrontendNode>& Nodes = FindConstBuildGraphChecked(*GraphClass).Nodes;
831   Перебор — for (const FMetasoundFrontendNode& Node : Nodes)
833     Объявляет — FConstClassAccessPtr NodeClassPtr = OwningDocument->FindClassWithID(Node.ClassID);
834     Если (const FMetasoundFrontendClass* NodeClass = NodeClassPtr.Get())
836       Если (InClassType == EMetasoundFrontendClassType::Invalid || NodeClass->Metadata.GetType() == InClassType)
838         Объявляет — FConstNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
839         Объявляет — FConstNodeHandle NodeHandle = GetNodeHandle(FGraphController::FConstNodeAndClass{ NodePtr, NodeClassPtr });
840         Вызывает InFunction(NodeHandle)
843     Иначе
845       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find class for node [NodeID:%ls, ClassID:%ls]", *Node.GetID().ToString(), *Node.ClassID.ToString())
```

<a id="sym-684323"></a>

## Metasound::Frontend::FGraphController::GetConstOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 851 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetConstOutputNodes() const
```

AST · строки 851–858

```
853 Объявляет — auto IsOutputNode = [](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output; };
857 Возвращает GetNodesByPredicate(IsOutputNode)
```

<a id="sym-684324"></a>

## Metasound::Frontend::FGraphController::GetConstOutputNodes::__anon526048e80902

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 854 · function

```
Metasound::Frontend::FGraphController::GetConstOutputNodes::__anon526048e80902(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 854–856

```
853 Захват лямбды — []
855 Возвращает NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output
```

<a id="sym-684325"></a>

## Metasound::Frontend::FGraphController::GetConstInputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 860 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetConstInputNodes() const
```

AST · строки 860–867

```
862 Объявляет — auto IsInputNode = [](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input; };
866 Возвращает GetNodesByPredicate(IsInputNode)
```

<a id="sym-684326"></a>

## Metasound::Frontend::FGraphController::GetConstInputNodes::__anon526048e80a02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 863 · function

```
Metasound::Frontend::FGraphController::GetConstInputNodes::__anon526048e80a02(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 863–865

```
862 Захват лямбды — []
864 Возвращает NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input
```

<a id="sym-684327"></a>

## Metasound::Frontend::FGraphController::ContainsOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 869 · function

```
bool Metasound::Frontend::FGraphController::ContainsOutputVertex(const FVertexName & InName,const FName & InTypeName) const
```

AST · строки 869–880

```
871 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
873   Объявляет — auto IsOutputVertexWithSameNameAndType = [&](const FMetasoundFrontendClassOutput& ClassOutput) { return ClassOutput.Name == InName && ClassOutput.TypeName == InTypeName; };
877   Возвращает GraphClass->GetDefaultInterface().Outputs.ContainsByPredicate(IsOutputVertexWithSameNameAndType)
879 Возвращает false
```

<a id="sym-684328"></a>

## Metasound::Frontend::FGraphController::ContainsOutputVertex::__anon526048e80b02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 874 · function

```
Metasound::Frontend::FGraphController::ContainsOutputVertex::__anon526048e80b02(const FMetasoundFrontendClassOutput& ClassOutput)
```

Лямбда AST · строки 874–876

```
873 Захват лямбды — [&]
875 Возвращает ClassOutput.Name == InName && ClassOutput.TypeName == InTypeName
```

<a id="sym-684329"></a>

## Metasound::Frontend::FGraphController::ContainsOutputVertexWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 882 · function

```
bool Metasound::Frontend::FGraphController::ContainsOutputVertexWithName(const FVertexName & InName) const
```

AST · строки 882–893

```
884 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
886   Объявляет — auto IsOutputVertexWithSameName = [&](const FMetasoundFrontendClassOutput& ClassOutput) { return ClassOutput.Name == InName; };
890   Возвращает GraphClass->GetDefaultInterface().Outputs.ContainsByPredicate(IsOutputVertexWithSameName)
892 Возвращает false
```

<a id="sym-684330"></a>

## Metasound::Frontend::FGraphController::ContainsOutputVertexWithName::__anon526048e80c02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 887 · function

```
Metasound::Frontend::FGraphController::ContainsOutputVertexWithName::__anon526048e80c02(const FMetasoundFrontendClassOutput& ClassOutput)
```

Лямбда AST · строки 887–889

```
886 Захват лямбды — [&]
888 Возвращает ClassOutput.Name == InName
```

<a id="sym-684331"></a>

## Metasound::Frontend::FGraphController::ContainsInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 895 · function

```
bool Metasound::Frontend::FGraphController::ContainsInputVertex(const FVertexName & InName,const FName & InTypeName) const
```

AST · строки 895–906

```
897 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
899   Объявляет — auto IsInputVertexWithSameNameAndType = [&](const FMetasoundFrontendClassInput& ClassInput) { return ClassInput.Name == InName && ClassInput.TypeName == InTypeName; };
903   Возвращает GraphClass->GetDefaultInterface().Inputs.ContainsByPredicate(IsInputVertexWithSameNameAndType)
905 Возвращает false
```

<a id="sym-684332"></a>

## Metasound::Frontend::FGraphController::ContainsInputVertex::__anon526048e80d02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 900 · function

```
Metasound::Frontend::FGraphController::ContainsInputVertex::__anon526048e80d02(const FMetasoundFrontendClassInput& ClassInput)
```

Лямбда AST · строки 900–902

```
899 Захват лямбды — [&]
901 Возвращает ClassInput.Name == InName && ClassInput.TypeName == InTypeName
```

<a id="sym-684333"></a>

## Metasound::Frontend::FGraphController::ContainsInputVertexWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 908 · function

```
bool Metasound::Frontend::FGraphController::ContainsInputVertexWithName(const FVertexName & InName) const
```

AST · строки 908–919

```
910 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
912   Объявляет — auto IsInputVertexWithSameName = [&](const FMetasoundFrontendClassInput& ClassInput) { return ClassInput.Name == InName; };
916   Возвращает GraphClass->GetDefaultInterface().Inputs.ContainsByPredicate(IsInputVertexWithSameName)
918 Возвращает false
```

<a id="sym-684334"></a>

## Metasound::Frontend::FGraphController::ContainsInputVertexWithName::__anon526048e80e02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 913 · function

```
Metasound::Frontend::FGraphController::ContainsInputVertexWithName::__anon526048e80e02(const FMetasoundFrontendClassInput& ClassInput)
```

Лямбда AST · строки 913–915

```
912 Захват лямбды — [&]
914 Возвращает ClassInput.Name == InName
```

<a id="sym-684335"></a>

## Metasound::Frontend::FGraphController::GetOutputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 921 · function

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetOutputNodeWithName(const FVertexName & InName) const
```

AST · строки 921–928

```
923 Объявляет — auto IsOutputNodeWithSameName = [&](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output) && (Node.Name == InName); };
927 Возвращает GetNodeByPredicate(IsOutputNodeWithSameName)
```

<a id="sym-684336"></a>

## Metasound::Frontend::FGraphController::GetOutputNodeWithName::__anon526048e80f02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 924 · function

```
Metasound::Frontend::FGraphController::GetOutputNodeWithName::__anon526048e80f02(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 924–926

```
923 Захват лямбды — [&]
925 Возвращает (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output) && (Node.Name == InName)
```

<a id="sym-684337"></a>

## Metasound::Frontend::FGraphController::GetInputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 930 · function

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetInputNodeWithName(const FVertexName & InName) const
```

AST · строки 930–937

```
932 Объявляет — auto IsInputNodeWithSameName = [&](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input) && (Node.Name == InName); };
936 Возвращает GetNodeByPredicate(IsInputNodeWithSameName)
```

<a id="sym-684338"></a>

## Metasound::Frontend::FGraphController::GetInputNodeWithName::__anon526048e81002

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 933 · function

```
Metasound::Frontend::FGraphController::GetInputNodeWithName::__anon526048e81002(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 933–935

```
932 Захват лямбды — [&]
934 Возвращает (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input) && (Node.Name == InName)
```

<a id="sym-684339"></a>

## Metasound::Frontend::FGraphController::GetOutputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 939 · function

```
FNodeHandle Metasound::Frontend::FGraphController::GetOutputNodeWithName(const FVertexName & InName)
```

AST · строки 939–946

```
941 Объявляет — auto IsOutputNodeWithSameName = [&](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output) && (Node.Name == InName); };
945 Возвращает GetNodeByPredicate(IsOutputNodeWithSameName)
```

<a id="sym-684340"></a>

## Metasound::Frontend::FGraphController::GetOutputNodeWithName::__anon526048e81102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 942 · function

```
Metasound::Frontend::FGraphController::GetOutputNodeWithName::__anon526048e81102(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 942–944

```
941 Захват лямбды — [&]
943 Возвращает (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Output) && (Node.Name == InName)
```

<a id="sym-684341"></a>

## Metasound::Frontend::FGraphController::GetInputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 948 · function

```
FNodeHandle Metasound::Frontend::FGraphController::GetInputNodeWithName(const FVertexName & InName)
```

AST · строки 948–955

```
950 Объявляет — auto IsInputNodeWithSameName = [&](const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node) { return (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input) && (Node.Name == InName); };
954 Возвращает GetNodeByPredicate(IsInputNodeWithSameName)
```

<a id="sym-684342"></a>

## Metasound::Frontend::FGraphController::GetInputNodeWithName::__anon526048e81202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 951 · function

```
Metasound::Frontend::FGraphController::GetInputNodeWithName::__anon526048e81202(const FMetasoundFrontendClass& NodeClass, const FMetasoundFrontendNode& Node)
```

Лямбда AST · строки 951–953

```
950 Захват лямбды — [&]
952 Возвращает (NodeClass.Metadata.GetType() == EMetasoundFrontendClassType::Input) && (Node.Name == InName)
```

<a id="sym-684343"></a>

## Metasound::Frontend::FGraphController::AddInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 957 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddInputVertex(const FMetasoundFrontendClassInput & InClassInput)
```

AST · строки 957–1046

```
959 Операция — using FRegistry = INodeClassRegistry;
961 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
963   Объявляет — auto IsInputWithSameName = [&](const FMetasoundFrontendClassInput& ExistingDesc) { return ExistingDesc.Name == InClassInput.Name; };
964   Если (Algo::NoneOf(GraphClass->GetDefaultInterface().Inputs, IsInputWithSameName))
966     Объявляет — FNodeRegistryKey Key;
967     Если (FRegistry::GetInputNodeRegistryKeyForDataType(InClassInput.TypeName, InClassInput.AccessType, Key))
969       Объявляет — FConstClassAccessPtr InputClassPtr = OwningDocument->FindOrAddClass(Key);
970       Если (const FMetasoundFrontendClass* InputClass = InputClassPtr.Get())
972         Объявляет — const FVertexName NewName = InClassInput.Name;
974         Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Configuration = FRegistry::Get()->CreateFrontendNodeConfiguration(Key);
976         Объявляет — FMetasoundFrontendNode& Node = FindBuildGraphChecked(*GraphClass).Nodes.Emplace_GetRef(*InputClass, MoveTemp(Configuration));
977         Записывает в Node.Name значение NewName
979         Объявляет — FGuid NodeID = InClassInput.NodeID;
980         Если (!NodeID.IsValid())
982           Объявляет — FDocumentAccessPtr DocumentPtr = OwningDocument->GetDocumentPtr();
983           Объявляет — const FMetasoundFrontendDocument* Document = DocumentPtr.Get();
984           Вызывает check(Document)
985           Записывает в NodeID значение FDocumentIDGenerator::Get().CreateNodeID(*Document)
987         Вызывает Node.UpdateID(NodeID)
990         Объявляет — auto IsVertexWithTypeName = [&](FMetasoundFrontendVertex& Vertex) { return Vertex.TypeName == InClassInput.TypeName; };
991         Если (FMetasoundFrontendVertex* InputVertex = Node.Interface.Inputs.FindByPredicate(IsVertexWithTypeName))
993           Записывает в InputVertex->Name значение NewName
995         Иначе
997           Вызывает UE_LOGF(LogMetaSound, Error, "Input node [TypeName:%ls] does not contain input vertex with type [TypeName:%ls]", *InClassInput.TypeName.ToString(), *InClassInput.TypeName.ToString())
1000         Если (FMetasoundFrontendVertex* OutputVertex = Node.Interface.Outputs.FindByPredicate(IsVertexWithTypeName))
1002           Записывает в OutputVertex->Name значение NewName
1004         Иначе
1006           Вызывает UE_LOGF(LogMetaSound, Error, "Input node [TypeName:%ls] does not contain output vertex with type [TypeName:%ls]", *InClassInput.TypeName.ToString(), *InClassInput.TypeName.ToString())
1010         Объявляет — FMetasoundFrontendClassInput& NewInput = GraphClass->GetDefaultInterface().Inputs.Add_GetRef(InClassInput);
1012         Записывает в NewInput.NodeID значение Node.GetID()
1013         Если (!NewInput.VertexID.IsValid())
1017           Объявляет — FDocumentAccessPtr DocumentPtr = OwningDocument->GetDocumentPtr();
1018           Объявляет — const FMetasoundFrontendDocument* Document = DocumentPtr.Get();
1019           Вызывает check(Document)
1020           Записывает в NewInput.VertexID значение FDocumentIDGenerator::Get().CreateVertexID(*Document)
1023         Ветка препроцессора — #if WITH_EDITOR
1024           Если (FMetasoundFrontendDocumentMetadata* DocMetadata = OwningDocument->GetMetadata())
1026             Вызывает DocMetadata->ModifyContext.AddMemberIDModified(NewInput.NodeID)
1029         Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
1031         Объявляет — FNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1032         Возвращает GetNodeHandle(FGraphController::FNodeAndClass { NodePtr, InputClassPtr })
1035     Иначе
1037       Вызывает UE_LOGF(LogMetaSound, Display, "Failed to add input. No input node registered for data type [TypeName:%ls]", *InClassInput.TypeName.ToString())
1040   Иначе
1042     Вызывает UE_LOGF(LogMetaSound, Display, "Failed to add input. Input with same name \"%ls\" exists in class [ClassID:%ls]", *InClassInput.Name.ToString(), *GraphClass->ID.ToString())
1045 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684344"></a>

## Metasound::Frontend::FGraphController::AddInputVertex::__anon526048e81302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 963 · function

```
Metasound::Frontend::FGraphController::AddInputVertex::__anon526048e81302(const FMetasoundFrontendClassInput& ExistingDesc)
```

Лямбда AST · строки 963–963

```
963 Захват лямбды — [&]
963 Возвращает ExistingDesc.Name == InClassInput.Name
```

<a id="sym-684345"></a>

## Metasound::Frontend::FGraphController::AddInputVertex::__anon526048e81402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 990 · function

```
Metasound::Frontend::FGraphController::AddInputVertex::__anon526048e81402(FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 990–990

```
990 Захват лямбды — [&]
990 Возвращает Vertex.TypeName == InClassInput.TypeName
```

<a id="sym-684346"></a>

## Metasound::Frontend::FGraphController::RemoveInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1048 · function

```
bool Metasound::Frontend::FGraphController::RemoveInputVertex(const FVertexName & InName)
```

AST · строки 1048–1065

```
1050 Объявляет — auto IsInputNodeWithSameName = [&](const FMetasoundFrontendClass& InClass, const FMetasoundFrontendNode& InNode) { return InClass.Metadata.GetType() == EMetasoundFrontendClassType::Input && InNode.Name == InName; };
1054 Объявляет — const TArray<FGraphController::FNodeAndClass> NodeAndClassPairs = GetNodesAndClassesByPredicate(IsInputNodeWithSameName);
1056 Перебор — for (const FNodeAndClass& NodeAndClass : NodeAndClassPairs)
1058   Если (const FMetasoundFrontendNode* Node = NodeAndClass.Node.Get())
1060     Возвращает RemoveInput(*Node)
1064 Возвращает false
```

<a id="sym-684347"></a>

## Metasound::Frontend::FGraphController::RemoveInputVertex::__anon526048e81502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1051 · function

```
Metasound::Frontend::FGraphController::RemoveInputVertex::__anon526048e81502(const FMetasoundFrontendClass& InClass, const FMetasoundFrontendNode& InNode)
```

Лямбда AST · строки 1051–1053

```
1050 Захват лямбды — [&]
1052 Возвращает InClass.Metadata.GetType() == EMetasoundFrontendClassType::Input && InNode.Name == InName
```

<a id="sym-684348"></a>

## Metasound::Frontend::FGraphController::AddOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1067 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddOutputVertex(const FVertexName & InName,const FName InTypeName)
```

AST · строки 1067–1078

```
1069 Объявляет — const FGuid VertexID = FGuid::NewGuid();
1071 Объявляет — FMetasoundFrontendClassOutput Description;
1073 Записывает в Description.Name значение InName
1074 Записывает в Description.TypeName значение InTypeName
1075 Записывает в Description.VertexID значение VertexID
1077 Возвращает AddOutputVertex(Description)
```

<a id="sym-684349"></a>

## Metasound::Frontend::FGraphController::AddOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1080 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddOutputVertex(const FMetasoundFrontendClassOutput & InClassOutput)
```

AST · строки 1080–1173

```
1082 Операция — using FRegistry = INodeClassRegistry;
1084 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1086   Объявляет — auto IsOutputWithSameName = [&](const FMetasoundFrontendClassOutput& ExistingDesc) { return ExistingDesc.Name == InClassOutput.Name; };
1087   Если (Algo::NoneOf(GraphClass->GetDefaultInterface().Outputs, IsOutputWithSameName))
1089     Объявляет — FNodeRegistryKey Key;
1090     Если (FRegistry::GetOutputNodeRegistryKeyForDataType(InClassOutput.TypeName, InClassOutput.AccessType, Key))
1092       Объявляет — FConstClassAccessPtr OutputClassPtr = OwningDocument->FindOrAddClass(Key);
1093       Если (const FMetasoundFrontendClass* OutputClass = OutputClassPtr.Get())
1095         Объявляет — const FVertexName NewName = InClassOutput.Name;
1097         Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Configuration = FRegistry::Get()->CreateFrontendNodeConfiguration(Key);
1099         Объявляет — FMetasoundFrontendNode& Node = FindBuildGraphChecked(*GraphClass).Nodes.Emplace_GetRef(*OutputClass, MoveTemp(Configuration));
1100         Записывает в Node.Name значение NewName
1102         Объявляет — FGuid NodeID = InClassOutput.NodeID;
1103         Если (!NodeID.IsValid())
1105           Объявляет — FDocumentAccessPtr DocumentPtr = OwningDocument->GetDocumentPtr();
1106           Объявляет — const FMetasoundFrontendDocument* Document = DocumentPtr.Get();
1107           Вызывает check(Document)
1108           Записывает в NodeID значение FDocumentIDGenerator::Get().CreateNodeID(*Document)
1110         Вызывает Node.UpdateID(NodeID)
1113         Объявляет — auto IsVertexWithTypeName = [&](FMetasoundFrontendVertex& Vertex) { return Vertex.TypeName == InClassOutput.TypeName; };
1114         Если (FMetasoundFrontendVertex* InputVertex = Node.Interface.Inputs.FindByPredicate(IsVertexWithTypeName))
1116           Записывает в InputVertex->Name значение NewName
1118         Иначе
1120           Вызывает UE_LOGF(LogMetaSound, Error, "Output node [TypeName:%ls] does not contain input vertex with type [TypeName:%ls]", *InClassOutput.TypeName.ToString(), *InClassOutput.TypeName.ToString())
1123         Если (FMetasoundFrontendVertex* OutputVertex = Node.Interface.Outputs.FindByPredicate(IsVertexWithTypeName))
1125           Записывает в OutputVertex->Name значение NewName
1127         Иначе
1129           Вызывает UE_LOGF(LogMetaSound, Error, "Output node [TypeName:%ls] does not contain output vertex with type [TypeName:%ls]", *InClassOutput.TypeName.ToString(), *InClassOutput.TypeName.ToString())
1133         Объявляет — FMetasoundFrontendClassOutput& NewOutput = GraphClass->GetDefaultInterface().Outputs.Add_GetRef(InClassOutput);
1136         Записывает в NewOutput.NodeID значение Node.GetID()
1137         Если (!NewOutput.VertexID.IsValid())
1141           Объявляет — FDocumentAccessPtr DocumentPtr = OwningDocument->GetDocumentPtr();
1142           Объявляет — const FMetasoundFrontendDocument* Document = DocumentPtr.Get();
1143           Вызывает check(Document)
1144           Записывает в NewOutput.VertexID значение FDocumentIDGenerator::Get().CreateVertexID(*Document)
1147         Ветка препроцессора — #if WITH_EDITOR
1148           Если (FMetasoundFrontendDocumentMetadata* DocMetadata = OwningDocument->GetMetadata())
1150             Вызывает DocMetadata->ModifyContext.AddMemberIDModified(NewOutput.NodeID)
1155         Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
1157         Объявляет — FNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1158         Возвращает GetNodeHandle(FGraphController::FNodeAndClass { NodePtr, OutputClassPtr })
1161     Иначе
1163       Вызывает UE_LOGF(LogMetaSound, Display, "Failed to add output. No output node registered for data type [TypeName:%ls]", *InClassOutput.TypeName.ToString())
1166   Иначе
1168     Вызывает UE_LOGF(LogMetaSound, Display, "Failed to add output. Output with same name \"%ls\" exists in class [ClassID:%ls]", *InClassOutput.Name.ToString(), *GraphClass->ID.ToString())
1172 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684350"></a>

## Metasound::Frontend::FGraphController::AddOutputVertex::__anon526048e81602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1086 · function

```
Metasound::Frontend::FGraphController::AddOutputVertex::__anon526048e81602(const FMetasoundFrontendClassOutput& ExistingDesc)
```

Лямбда AST · строки 1086–1086

```
1086 Захват лямбды — [&]
1086 Возвращает ExistingDesc.Name == InClassOutput.Name
```

<a id="sym-684351"></a>

## Metasound::Frontend::FGraphController::AddOutputVertex::__anon526048e81702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1113 · function

```
Metasound::Frontend::FGraphController::AddOutputVertex::__anon526048e81702(FMetasoundFrontendVertex& Vertex)
```

Лямбда AST · строки 1113–1113

```
1113 Захват лямбды — [&]
1113 Возвращает Vertex.TypeName == InClassOutput.TypeName
```

<a id="sym-684352"></a>

## Metasound::Frontend::FGraphController::RemoveOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1175 · function

```
bool Metasound::Frontend::FGraphController::RemoveOutputVertex(const FVertexName & InName)
```

AST · строки 1175–1193

```
1177 Объявляет — auto IsOutputNodeWithSameName = [&](const FMetasoundFrontendClass& InClass, const FMetasoundFrontendNode& InNode) { return InClass.Metadata.GetType() == EMetasoundFrontendClassType::Output && InNode.Name == InName; };
1182 Объявляет — const TArray<FGraphController::FNodeAndClass> NodeAndClassPairs = GetNodesAndClassesByPredicate(IsOutputNodeWithSameName);
1184 Перебор — for (const FNodeAndClass& NodeAndClass : NodeAndClassPairs)
1186   Если (const FMetasoundFrontendNode* Node = NodeAndClass.Node.Get())
1188     Возвращает RemoveOutput(*Node)
1192 Возвращает false
```

<a id="sym-684353"></a>

## Metasound::Frontend::FGraphController::RemoveOutputVertex::__anon526048e81802

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1178 · function

```
Metasound::Frontend::FGraphController::RemoveOutputVertex::__anon526048e81802(const FMetasoundFrontendClass& InClass, const FMetasoundFrontendNode& InNode)
```

Лямбда AST · строки 1178–1181

```
1177 Захват лямбды — [&]
1179 Возвращает InClass.Metadata.GetType() == EMetasoundFrontendClassType::Output && InNode.Name == InName
```

<a id="sym-684354"></a>

## Metasound::Frontend::FGraphController::GetPreferredLiteralTypeForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1197 · function

```
ELiteralType Metasound::Frontend::FGraphController::GetPreferredLiteralTypeForInputVertex(const FVertexName & InInputName) const
```

AST · строки 1197–1204

```
1199 Если (const FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithName(InInputName))
1201   Возвращает IDataTypeRegistry::Get().GetDesiredLiteralType(Desc->TypeName)
1203 Возвращает ELiteralType::Invalid
```

<a id="sym-684355"></a>

## Metasound::Frontend::FGraphController::GetSupportedClassForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1207 · function

```
UClass * Metasound::Frontend::FGraphController::GetSupportedClassForInputVertex(const FVertexName & InInputName)
```

AST · строки 1207–1214

```
1209 Если (const FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithName(InInputName))
1211   Возвращает IDataTypeRegistry::Get().GetUClassForDataType(Desc->TypeName)
1213 Возвращает nullptr
```

<a id="sym-684356"></a>

## Metasound::Frontend::FGraphController::GetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1216 · function

```
FMetasoundFrontendLiteral Metasound::Frontend::FGraphController::GetDefaultInput(const FGuid & InVertexID) const
```

AST с фрагментами · строки 1216–1226

```
1218 Объявляет — TArray<FGuid> PageOrder;
1219 Если (IDocumentBuilderRegistry* DocRegistry = IDocumentBuilderRegistry::Get())
1221   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PageOrder = DocRegistry->GetPageOrder();
1223   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1225 Возвращает GetDefaultInput(InVertexID, PageOrder)
```

<a id="sym-684357"></a>

## Metasound::Frontend::FGraphController::GetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1228 · function

```
FMetasoundFrontendLiteral Metasound::Frontend::FGraphController::GetDefaultInput(const FGuid & InVertexID,TArrayView<const FGuid> InPageOrder) const
```

AST · строки 1228–1238

```
1230 Если (const FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithVertexID(InVertexID))
1232   Если (const FMetasoundFrontendClassInputDefault* Default = FindPreferredPage(Desc->GetDefaults(), InPageOrder))
1234     Возвращает Default->Literal
1237 Возвращает FMetasoundFrontendLiteral{}
```

<a id="sym-684358"></a>

## Metasound::Frontend::FGraphController::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1240 · function

```
bool Metasound::Frontend::FGraphController::SetDefaultInput(const FGuid & InVertexID,const FMetasoundFrontendLiteral & InLiteral)
```

AST с фрагментами · строки 1240–1250

```
1242 Объявляет — TArray<FGuid> PageOrder;
1243 Если (IDocumentBuilderRegistry* DocRegistry = IDocumentBuilderRegistry::Get())
1245   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PageOrder = DocRegistry->GetPageOrder();
1247   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1249 Возвращает SetDefaultInput(InVertexID, InLiteral, PageOrder)
```

<a id="sym-684359"></a>

## Metasound::Frontend::FGraphController::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1252 · function

```
bool Metasound::Frontend::FGraphController::SetDefaultInput(const FGuid & InVertexID,const FMetasoundFrontendLiteral & InLiteral,TArrayView<const FGuid> InPageOrder)
```

AST · строки 1252–1271

```
1254 Если (FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithVertexID(InVertexID))
1256   Если (ensure(IDataTypeRegistry::Get().IsLiteralTypeSupported(Desc->TypeName, InLiteral.GetType())))
1258     Если (const FMetasoundFrontendClassInputDefault* Default = FindPreferredPage(Desc->GetDefaults(), InPageOrder))
1260       Записывает в Desc->FindDefaultChecked(Default->PageID) значение InLiteral
1261       Возвращает true
1264   Иначе
1266     Вызывает SetDefaultInputToDefaultLiteralOfType(InVertexID)
1270 Возвращает false
```

<a id="sym-684360"></a>

## Metasound::Frontend::FGraphController::SetDefaultInputToDefaultLiteralOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1273 · function

```
bool Metasound::Frontend::FGraphController::SetDefaultInputToDefaultLiteralOfType(const FGuid & InVertexID)
```

AST · строки 1273–1284

```
1275 Если (FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithVertexID(InVertexID))
1277   Объявляет — Metasound::FLiteral Literal = IDataTypeRegistry::Get().CreateDefaultLiteral(Desc->TypeName);
1278   Объявляет — FMetasoundFrontendLiteral& DefaultLiteral = Desc->FindDefaultChecked(Frontend::DefaultPageID);
1279   Вызывает DefaultLiteral.SetFromLiteral(Literal)
1280   Возвращает DefaultLiteral.IsValid()
1283 Возвращает false
```

<a id="sym-684361"></a>

## Metasound::Frontend::FGraphController::GetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1287 · function

```
const FText & Metasound::Frontend::FGraphController::GetInputDescription(const FVertexName & InName) const
```

Границы Ctags · строки 1287–1295

```
1289 Если (const FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithName(InName))
1291   Возвращает Desc->Metadata.GetDescription()
1294 Возвращает FText::GetEmpty()
```

<a id="sym-684362"></a>

## Metasound::Frontend::FGraphController::GetOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1297 · function

```
const FText & Metasound::Frontend::FGraphController::GetOutputDescription(const FVertexName & InName) const
```

Границы Ctags · строки 1297–1305

```
1299 Если (const FMetasoundFrontendClassOutput* Desc = FindOutputDescriptionWithName(InName))
1301   Возвращает Desc->Metadata.GetDescription()
1304 Возвращает FText::GetEmpty()
```

<a id="sym-684363"></a>

## Metasound::Frontend::FGraphController::GetSortOrderIndexForInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1309 · function

```
int32 Metasound::Frontend::FGraphController::GetSortOrderIndexForInput(const FVertexName & InName) const
```

AST · строки 1309–1317

```
1311 Если (const FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithName(InName))
1313   Возвращает Desc->Metadata.SortOrderIndex
1316 Возвращает 0
```

<a id="sym-684364"></a>

## Metasound::Frontend::FGraphController::GetSortOrderIndexForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1319 · function

```
int32 Metasound::Frontend::FGraphController::GetSortOrderIndexForOutput(const FVertexName & InName) const
```

AST · строки 1319–1327

```
1321 Если (const FMetasoundFrontendClassOutput* Desc = FindOutputDescriptionWithName(InName))
1323   Возвращает Desc->Metadata.SortOrderIndex
1326 Возвращает 0
```

<a id="sym-684365"></a>

## Metasound::Frontend::FGraphController::SetInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1332 · function

```
void Metasound::Frontend::FGraphController::SetInputDisplayName(const FVertexName & InName,const FText & InDisplayName)
```

AST · строки 1332–1356

```
1334 Если (FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithName(InName))
1336   Вызывает Desc->Metadata.SetDisplayName(InDisplayName)
1337   Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1339     Перебор — for (const FMetasoundFrontendClassInput& Input : GraphClass->GetDefaultInterface().Inputs)
1341       Если (Input.Name == InName)
1343         Если (const IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1345           Если (FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(GraphClass->Metadata.GetClassName(), { }))
1347             Объявляет — const int32 Index = Builder->GetConstDocumentChecked().RootGraph.GetDefaultInterface().Inputs.Find(Input);
1348             Объявляет — FDocumentModifyDelegates& DocumentDelegates = Builder->GetDocumentDelegates();
1349             Вызывает DocumentDelegates.InterfaceDelegates.OnInputDisplayNameChanged.Broadcast(Index)
```

<a id="sym-684366"></a>

## Metasound::Frontend::FGraphController::SetOutputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1358 · function

```
void Metasound::Frontend::FGraphController::SetOutputDisplayName(const FVertexName & InName,const FText & InDisplayName)
```

AST · строки 1358–1382

```
1360 Если (FMetasoundFrontendClassOutput* Desc = FindOutputDescriptionWithName(InName))
1362   Вызывает Desc->Metadata.SetDisplayName(InDisplayName)
1363   Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1365     Перебор — for (const FMetasoundFrontendClassOutput& Output : GraphClass->GetDefaultInterface().Outputs)
1367       Если (Output.Name == InName)
1369         Если (const IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1371           Если (FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(GraphClass->Metadata.GetClassName(), { }))
1373             Объявляет — const int32 Index = Builder->GetConstDocumentChecked().RootGraph.GetDefaultInterface().Outputs.Find(Output);
1374             Объявляет — FDocumentModifyDelegates& DocumentDelegates = Builder->GetDocumentDelegates();
1375             Вызывает DocumentDelegates.InterfaceDelegates.OnOutputDisplayNameChanged.Broadcast(Index)
```

<a id="sym-684367"></a>

## Metasound::Frontend::FGraphController::SetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1384 · function

```
void Metasound::Frontend::FGraphController::SetInputDescription(const FVertexName & InName,const FText & InDescription)
```

AST · строки 1384–1408

```
1386 Если (FMetasoundFrontendClassInput* Desc = FindInputDescriptionWithName(InName))
1388   Вызывает Desc->Metadata.SetDescription(InDescription)
1389   Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1391     Перебор — for (const FMetasoundFrontendClassInput& Input : GraphClass->GetDefaultInterface().Inputs)
1393       Если (Input.Name == InName)
1395         Если (const IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1397           Если (FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(GraphClass->Metadata.GetClassName(), { }))
1399             Объявляет — const int32 Index = Builder->GetConstDocumentChecked().RootGraph.GetDefaultInterface().Inputs.Find(Input);
1400             Объявляет — FDocumentModifyDelegates& DocumentDelegates = Builder->GetDocumentDelegates();
1401             Вызывает DocumentDelegates.InterfaceDelegates.OnInputDescriptionChanged.Broadcast(Index)
```

<a id="sym-684368"></a>

## Metasound::Frontend::FGraphController::SetOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1410 · function

```
void Metasound::Frontend::FGraphController::SetOutputDescription(const FVertexName & InName,const FText & InDescription)
```

AST · строки 1410–1434

```
1412 Если (FMetasoundFrontendClassOutput* Desc = FindOutputDescriptionWithName(InName))
1414   Вызывает Desc->Metadata.SetDescription(InDescription)
1415   Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1417     Перебор — for (const FMetasoundFrontendClassOutput& Output : GraphClass->GetDefaultInterface().Outputs)
1419       Если (Output.Name == InName)
1421         Если (const IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1423           Если (FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(GraphClass->Metadata.GetClassName(), { }))
1425             Объявляет — const int32 Index = Builder->GetConstDocumentChecked().RootGraph.GetDefaultInterface().Outputs.Find(Output);
1426             Объявляет — FDocumentModifyDelegates& DocumentDelegates = Builder->GetDocumentDelegates();
1427             Вызывает DocumentDelegates.InterfaceDelegates.OnOutputDescriptionChanged.Broadcast(Index)
```

<a id="sym-684369"></a>

## Metasound::Frontend::FGraphController::SetSortOrderIndexForInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1436 · function

```
void Metasound::Frontend::FGraphController::SetSortOrderIndexForInput(const FVertexName & InName,int32 InSortOrderIndex)
```

AST · строки 1436–1461

```
1438 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1440   Объявляет — FMetasoundFrontendInterfaceStyle Style = GraphClass->GetDefaultInterface().GetInputStyle();
1441   Вызывает Style.DefaultSortOrder.Reset()
1442   Перебор — for (FMetasoundFrontendClassInput& Input : GraphClass->GetDefaultInterface().Inputs)
1444     Если (Input.Name == InName)
1446       Записывает в Input.Metadata.SortOrderIndex значение InSortOrderIndex
1447       Если (const IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1449         Если (FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(GraphClass->Metadata.GetClassName(), { }))
1451           Объявляет — const int32 Index = Builder->GetConstDocumentChecked().RootGraph.GetDefaultInterface().Inputs.Find(Input);
1452           Объявляет — FDocumentModifyDelegates& DocumentDelegates = Builder->GetDocumentDelegates();
1453           Вызывает DocumentDelegates.InterfaceDelegates.OnInputSortOrderIndexChanged.Broadcast(Index)
1457     Вызывает Style.DefaultSortOrder.Add(Input.Metadata.SortOrderIndex)
1459   Вызывает GraphClass->GetDefaultInterface().SetInputStyle(Style)
```

<a id="sym-684370"></a>

## Metasound::Frontend::FGraphController::SetSortOrderIndexForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1463 · function

```
void Metasound::Frontend::FGraphController::SetSortOrderIndexForOutput(const FVertexName & InName,int32 InSortOrderIndex)
```

AST · строки 1463–1488

```
1465 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1467   Объявляет — FMetasoundFrontendInterfaceStyle Style = GraphClass->GetDefaultInterface().GetOutputStyle();
1468   Вызывает Style.DefaultSortOrder.Reset()
1469   Перебор — for (FMetasoundFrontendClassOutput& Output : GraphClass->GetDefaultInterface().Outputs)
1471     Если (Output.Name == InName)
1473       Записывает в Output.Metadata.SortOrderIndex значение InSortOrderIndex
1474       Если (const IDocumentBuilderRegistry* BuilderRegistry = IDocumentBuilderRegistry::Get())
1476         Если (FMetaSoundFrontendDocumentBuilder* Builder = BuilderRegistry->FindBuilder(GraphClass->Metadata.GetClassName(), { }))
1478           Объявляет — const int32 Index = Builder->GetConstDocumentChecked().RootGraph.GetDefaultInterface().Outputs.Find(Output);
1479           Объявляет — FDocumentModifyDelegates& DocumentDelegates = Builder->GetDocumentDelegates();
1480           Вызывает DocumentDelegates.InterfaceDelegates.OnOutputSortOrderIndexChanged.Broadcast(Index)
1484     Вызывает Style.DefaultSortOrder.Add(Output.Metadata.SortOrderIndex)
1486   Вызывает GraphClass->GetDefaultInterface().SetOutputStyle(MoveTemp(Style))
```

<a id="sym-684371"></a>

## Metasound::Frontend::FGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1491 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddNode(const FNodeRegistryKey & InKey,FGuid InNodeGuid)
```

AST · строки 1491–1503

```
1493 Объявляет — FConstClassAccessPtr Class = OwningDocument->FindOrAddClass(InKey);
1494 Объявляет — const bool bIsValidClass = (nullptr != Class.Get());
1496 Если (bIsValidClass)
1498   Возвращает AddNode(Class, InNodeGuid)
1501 Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find or add node class info with registry key [Key:%ls]", *InKey.ToString())
1502 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684372"></a>

## Metasound::Frontend::FGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1505 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddNode(const FMetasoundFrontendClassMetadata & InClassMetadata,FGuid InNodeGuid)
```

AST · строки 1505–1512

```
1507 Вызывает ensureAlwaysMsgf(InClassMetadata.GetType() != EMetasoundFrontendClassType::Template, TEXT("Cannot implement '%s' template node using 'AddNode'. Template nodes must always " "be added using AddTemplateNode function and supply the interface to be implemented"), *InClassMetadata.GetClassName().ToString())
1511 Возвращает AddNode(FNodeRegistryKey(InClassMetadata), InNodeGuid)
```

<a id="sym-684373"></a>

## Metasound::Frontend::FGraphController::AddTemplateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1514 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddTemplateNode(const INodeTemplate & InTemplate,FNodeTemplateGenerateInterfaceParams Params,FGuid InNodeGuid)
```

AST · строки 1514–1537

```
1516 Объявляет — const FNodeRegistryKey Key(InTemplate.GetFrontendClass().Metadata);
1517 Объявляет — FConstClassAccessPtr Class = OwningDocument->FindOrAddClass(Key);
1518 Объявляет — const bool bIsValidClass = (nullptr != Class.Get());
1520 Если (bIsValidClass)
1522   Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1524     Если (const FMetasoundFrontendClass* NodeClass = Class.Get())
1526       Объявляет — FMetasoundFrontendNode& Node = FindBuildGraphChecked(*GraphClass).Nodes.Emplace_GetRef(*NodeClass, InTemplate.CreateFrontendTemplateNodeConfiguration());
1527       Вызывает Node.UpdateID(InNodeGuid)
1528       Записывает в Node.Interface значение InTemplate.GenerateNodeInterface(MoveTemp(Params))
1529       Объявляет — FNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1530       Возвращает GetNodeHandle(FGraphController::FNodeAndClass{ NodePtr, Class })
1535 Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find or add node template class info with registry key [Key:%ls]", *Key.ToString())
1536 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684374"></a>

## Metasound::Frontend::FGraphController::AddDuplicateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1539 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddDuplicateNode(const INodeController & InNode)
```

AST · строки 1539–1565

```
1542 Объявляет — const FMetasoundFrontendClassMetadata& ClassMetadata = InNode.GetClassMetadata();
1544 Объявляет — FConstClassAccessPtr ClassPtr;
1546 Если (EMetasoundFrontendClassType::Graph == ClassMetadata.GetType())
1549   Записывает в ClassPtr значение OwningDocument->FindClass(ClassMetadata)
1550   Объявляет — const bool bIsClassMissing = (nullptr == ClassPtr.Get());
1552   Если (bIsClassMissing)
1555     Вызывает OwningDocument->AddDuplicateSubgraph(*(InNode.AsGraph()))
1556     Записывает в ClassPtr значение OwningDocument->FindClass(ClassMetadata)
1559 Иначе
1561   Записывает в ClassPtr значение OwningDocument->FindOrAddClass(ClassMetadata)
1564 Возвращает AddNode(ClassPtr, FGuid::NewGuid())
```

<a id="sym-684375"></a>

## Metasound::Frontend::FGraphController::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1569 · function

```
bool Metasound::Frontend::FGraphController::RemoveNode(INodeController & InNode)
```

AST · строки 1569–1633

```
1571 Объявляет — const EMetasoundFrontendClassType NodeClassType = InNode.GetClassMetadata().GetType();
1572 Объявляет — const bool bIsVariableNodeClassType = (NodeClassType == EMetasoundFrontendClassType::Variable) || (NodeClassType == EMetasoundFrontendClassType::VariableAccessor) || (NodeClassType == EMetasoundFrontendClassType::VariableDeferredAccessor) || (NodeClassType == EMetasoundFrontendClassType::VariableMutator);
1577 Если (bIsVariableNodeClassType)
1581   Вызывает RemoveNodeIDFromAssociatedVariable(InNode)
1586   Вызывает SpliceVariableNodeFromVariableStack(InNode)
1590 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1592   Объявляет — FGuid NodeID = InNode.GetID();
1593   Объявляет — auto IsNodeWithSameID = [&](const FMetasoundFrontendNode& InFrontendNode) { return InFrontendNode.GetID() == NodeID; };
1594   Объявляет — const TArray<FMetasoundFrontendNode>& Nodes = FindConstBuildGraphChecked(*GraphClass).Nodes;
1595   Если (const FMetasoundFrontendNode* FrontendNode = Nodes.FindByPredicate(IsNodeWithSameID))
1597     Выбор ветви — switch(NodeClassType)
1599       Ветка EMetasoundFrontendClassType::Input
1601         Возвращает RemoveInput(*FrontendNode)
1604       Ветка EMetasoundFrontendClassType::Output
1606         Возвращает RemoveOutput(*FrontendNode)
1609       Ветка EMetasoundFrontendClassType::Variable
1610       Ветка EMetasoundFrontendClassType::VariableAccessor
1611       Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
1612       Ветка EMetasoundFrontendClassType::VariableMutator
1614       Ветка EMetasoundFrontendClassType::Literal
1615       Ветка EMetasoundFrontendClassType::External
1616       Ветка EMetasoundFrontendClassType::Template
1617       Ветка EMetasoundFrontendClassType::Graph
1619         Возвращает RemoveNode(*FrontendNode)
1622       Ветка default
1623       Ветка EMetasoundFrontendClassType::Invalid
1625         Операция — static_assert(static_cast<int32>(EMetasoundFrontendClassType::Invalid) == 10, "Possible missing switch case coverage for EMetasoundFrontendClassType.");
1626         Вызывает checkNoEntry()
1632 Возвращает false
```

<a id="sym-684376"></a>

## Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81902

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1593 · function

```
Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81902(const FMetasoundFrontendNode& InFrontendNode)
```

Лямбда AST · строки 1593–1593

```
1593 Захват лямбды — [&]
1593 Возвращает InFrontendNode.GetID() == NodeID
```

<a id="sym-684377"></a>

## Metasound::Frontend::FGraphController::GetGraphMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1635 · function

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::FGraphController::GetGraphMetadata() const
```

Границы Ctags · строки 1635–1642

```
1637 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1639   Возвращает GraphClass->Metadata
1641 Возвращает Invalid::GetInvalidClassMetadata()
```

<a id="sym-684378"></a>

## Metasound::Frontend::FGraphController::SetGraphMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1644 · function

```
void Metasound::Frontend::FGraphController::SetGraphMetadata(const FMetasoundFrontendClassMetadata & InMetadata)
```

AST · строки 1644–1650

```
1646 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1648   Записывает в GraphClass->Metadata значение InMetadata
```

<a id="sym-684379"></a>

## Metasound::Frontend::FGraphController::CreateEmptySubgraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1652 · function

```
FNodeHandle Metasound::Frontend::FGraphController::CreateEmptySubgraph(const FMetasoundFrontendClassMetadata & InMetadata)
```

AST · строки 1652–1671

```
1654 Если (InMetadata.GetType() == EMetasoundFrontendClassType::Graph)
1656   Если (const FMetasoundFrontendClass* ExistingDependency = OwningDocument->FindClass(InMetadata).Get())
1658     Вызывает UE_LOGF(LogMetaSound, Error, "Cannot add new subgraph. Metasound class already exists with matching metadata Name: \"%ls\", Version %d.%d", *(ExistingDependency->Metadata.GetClassName().ToString()), ExistingDependency->Metadata.GetVersion().Major, ExistingDependency->Metadata.GetVersion().Minor)
1660   Иначе
1662     Возвращает AddNode(OwningDocument->FindOrAddClass(InMetadata), FGuid::NewGuid())
1665 Иначе
1667   Вызывает UE_LOGF(LogMetaSound, Warning, "Incompatible Metasound NodeType encountered when attempting to create an empty subgraph.  NodeType must equal EMetasoundFrontendClassType::Graph")
1670 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684380"></a>

## Metasound::Frontend::FGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1673 · function

```
FDocumentHandle Metasound::Frontend::FGraphController::GetOwningDocument()
```

AST · строки 1673–1676

```
1675 Возвращает OwningDocument
```

<a id="sym-684381"></a>

## Metasound::Frontend::FGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1678 · function

```
FConstDocumentHandle Metasound::Frontend::FGraphController::GetOwningDocument() const
```

AST · строки 1678–1681

```
1680 Возвращает OwningDocument
```

<a id="sym-684382"></a>

## Metasound::Frontend::FGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1683 · function

```
FNodeHandle Metasound::Frontend::FGraphController::AddNode(FConstClassAccessPtr InExistingDependency,FGuid InNodeGuid)
```

AST · строки 1683–1733

```
1685 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1687   Если (const FMetasoundFrontendClass* NodeClass = InExistingDependency.Get())
1689     Объявляет — TInstancedStruct<FMetaSoundFrontendNodeConfiguration> Configuration;
1690     Если (NodeClass->Metadata.GetType() == EMetasoundFrontendClassType::Template)
1692       Если (const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(FNodeClassRegistryKey(NodeClass->Metadata)))
1694         Записывает в Configuration значение Template->CreateFrontendTemplateNodeConfiguration()
1697     Иначе
1697       Если (NodeClass->Metadata.GetType() != EMetasoundFrontendClassType::Graph)
1699         Записывает в Configuration значение INodeClassRegistry::Get()->CreateFrontendNodeConfiguration(FNodeClassRegistryKey(NodeClass->Metadata))
1701     Объявляет — FMetasoundFrontendNode& Node = FindBuildGraphChecked(*GraphClass).Nodes.Emplace_GetRef(*NodeClass, MoveTemp(Configuration));
1707     Если (IMetaSoundAssetManager* AssetManager = IMetaSoundAssetManager::Get())
1709       Если (NodeClass->Metadata.GetType() == EMetasoundFrontendClassType::External)
1711         Объявляет — const FNodeRegistryKey RegistryKey = FNodeRegistryKey(NodeClass->Metadata);
1712         Объявляет — const FTopLevelAssetPath Path = AssetManager->FindAssetPath(RegistryKey);
1713         Если (Path.IsValid())
1715           Записывает в Node.Name значение Path.GetAssetName()
1720     Вызывает Node.UpdateID(InNodeGuid)
1721     Ветка препроцессора — #if WITH_EDITOR
1722       Если (FMetasoundFrontendDocumentMetadata* DocMetadata = OwningDocument->GetMetadata())
1724         Вызывает DocMetadata->ModifyContext.AddNodeIDModified(InNodeGuid)
1727     Объявляет — FNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1728     Возвращает GetNodeHandle(FGraphController::FNodeAndClass { NodePtr, InExistingDependency })
1732 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684383"></a>

## Metasound::Frontend::FGraphController::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1735 · function

```
bool Metasound::Frontend::FGraphController::RemoveNode(const FMetasoundFrontendNode & InDesc)
```

AST · строки 1735–1770

```
1737 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1740   Объявляет — FMetasoundFrontendGraph& Graph = FindBuildGraphChecked(*GraphClass);
1742   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1744     Объявляет — auto IsStyleForThisNode = [&](const FMetasoundFrontendEdgeStyle& EdgeStyle) { return (EdgeStyle.NodeID == InDesc.GetID()); };
1745     Вызывает Graph.Style.EdgeStyles.RemoveAllSwap(IsStyleForThisNode)
1749   Объявляет — auto IsEdgeForThisNode = [&](const FMetasoundFrontendEdge& ConDesc) { return (ConDesc.FromNodeID == InDesc.GetID()) || (ConDesc.ToNodeID == InDesc.GetID()); };
1750   Объявляет — int32 NumRemoved = Graph.Edges.RemoveAll(IsEdgeForThisNode);
1752   Объявляет — auto IsNodeWithID = [&](const FMetasoundFrontendNode& Desc) { return InDesc.GetID() == Desc.GetID(); };
1754   Обновляет NumRemoved операцией += с Graph.Nodes.RemoveAll(IsNodeWithID)
1755   Вызывает OwningDocument->RemoveUnreferencedDependencies()
1757   Ветка препроцессора — #if WITH_EDITOR
1758     Если (NumRemoved > 0)
1760       Если (FMetasoundFrontendDocumentMetadata* DocMetadata = OwningDocument->GetMetadata())
1762         Вызывает DocMetadata->ModifyContext.AddNodeIDModified(InDesc.GetID())
1767   Возвращает (NumRemoved > 0)
1769 Возвращает false
```

<a id="sym-684384"></a>

## Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81a02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1744 · function

```
Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81a02(const FMetasoundFrontendEdgeStyle& EdgeStyle)
```

Лямбда AST · строки 1744–1744

```
1744 Захват лямбды — [&]
1744 Возвращает (EdgeStyle.NodeID == InDesc.GetID())
```

<a id="sym-684385"></a>

## Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81b02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1749 · function

```
Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81b02(const FMetasoundFrontendEdge& ConDesc)
```

Лямбда AST · строки 1749–1749

```
1749 Захват лямбды — [&]
1749 Возвращает (ConDesc.FromNodeID == InDesc.GetID()) || (ConDesc.ToNodeID == InDesc.GetID())
```

<a id="sym-684386"></a>

## Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81c02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1752 · function

```
Metasound::Frontend::FGraphController::RemoveNode::__anon526048e81c02(const FMetasoundFrontendNode& Desc)
```

Лямбда AST · строки 1752–1752

```
1752 Захват лямбды — [&]
1752 Возвращает InDesc.GetID() == Desc.GetID()
```

<a id="sym-684387"></a>

## Metasound::Frontend::FGraphController::RemoveInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1772 · function

```
bool Metasound::Frontend::FGraphController::RemoveInput(const FMetasoundFrontendNode & InNode)
```

AST · строки 1772–1797

```
1774 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1776   Объявляет — auto IsInputWithSameNodeID = [&](const FMetasoundFrontendClassInput& ClassInput) { return ClassInput.NodeID == InNode.GetID(); };
1778   Объявляет — int32 NumInputsRemoved = GraphClass->GetDefaultInterface().Inputs.RemoveAll(IsInputWithSameNodeID);
1780   Если (NumInputsRemoved > 0)
1782     Ветка препроцессора — #if WITH_EDITOR
1783       Если (FMetasoundFrontendDocumentMetadata* DocMetadata = OwningDocument->GetMetadata())
1785         Вызывает DocMetadata->ModifyContext.AddMemberIDModified(InNode.GetID())
1788     Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
1791   Объявляет — bool bDidRemoveNode = RemoveNode(InNode);
1793   Возвращает NumInputsRemoved > 0 || bDidRemoveNode
1796 Возвращает false
```

<a id="sym-684388"></a>

## Metasound::Frontend::FGraphController::RemoveInput::__anon526048e81d02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1776 · function

```
Metasound::Frontend::FGraphController::RemoveInput::__anon526048e81d02(const FMetasoundFrontendClassInput& ClassInput)
```

Лямбда AST · строки 1776–1776

```
1776 Захват лямбды — [&]
1776 Возвращает ClassInput.NodeID == InNode.GetID()
```

<a id="sym-684389"></a>

## Metasound::Frontend::FGraphController::RemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1799 · function

```
bool Metasound::Frontend::FGraphController::RemoveOutput(const FMetasoundFrontendNode & InNode)
```

AST · строки 1799–1824

```
1801 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1803   Объявляет — auto IsOutputWithSameNodeID = [&](const FMetasoundFrontendClassOutput& ClassOutput) { return ClassOutput.NodeID == InNode.GetID(); };
1805   Объявляет — int32 NumOutputsRemoved = GraphClass->GetDefaultInterface().Outputs.RemoveAll(IsOutputWithSameNodeID);
1807   Если (NumOutputsRemoved)
1809     Ветка препроцессора — #if WITH_EDITOR
1810       Если (FMetasoundFrontendDocumentMetadata* DocMetadata = OwningDocument->GetMetadata())
1812         Вызывает DocMetadata->ModifyContext.AddMemberIDModified(InNode.GetID())
1815     Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
1818   Объявляет — bool bDidRemoveNode = RemoveNode(InNode);
1820   Возвращает (NumOutputsRemoved > 0) || bDidRemoveNode
1823 Возвращает false
```

<a id="sym-684390"></a>

## Metasound::Frontend::FGraphController::RemoveOutput::__anon526048e81e02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1803 · function

```
Metasound::Frontend::FGraphController::RemoveOutput::__anon526048e81e02(const FMetasoundFrontendClassOutput& ClassOutput)
```

Лямбда AST · строки 1803–1803

```
1803 Захват лямбды — [&]
1803 Возвращает ClassOutput.NodeID == InNode.GetID()
```

<a id="sym-684391"></a>

## Metasound::Frontend::FGraphController::UpdateInterfaceChangeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1826 · function

```
void Metasound::Frontend::FGraphController::UpdateInterfaceChangeID()
```

AST · строки 1826–1832

```
1828 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1830   Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
```

<a id="sym-684392"></a>

## Metasound::Frontend::FGraphController::ContainsNodesAndClassesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1834 · function

```
bool Metasound::Frontend::FGraphController::ContainsNodesAndClassesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate) const
```

AST · строки 1834–1856

```
1836 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1838   Перебор — for (FMetasoundFrontendNode& Node : FindBuildGraphChecked(*GraphClass).Nodes)
1840     Объявляет — const FMetasoundFrontendClass* NodeClass = OwningDocument->FindClassWithID(Node.ClassID).Get();
1841     Если (nullptr != NodeClass)
1843       Если (InPredicate(*NodeClass, Node))
1845         Возвращает true
1848     Иначе
1850       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find class for node [NodeID:%ls, ClassID:%ls]", *Node.GetID().ToString(), *Node.ClassID.ToString())
1855 Возвращает false
```

<a id="sym-684393"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1858 · function

```
TArray<FGraphController::FNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClasses()
```

AST · строки 1858–1884

```
1860 Объявляет — TArray<FNodeAndClass> NodesAndClasses;
1862 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1864   Перебор — for (FMetasoundFrontendNode& Node : FindBuildGraphChecked(*GraphClass).Nodes)
1866     Объявляет — FNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1867     Объявляет — FConstClassAccessPtr NodeClassPtr = OwningDocument->FindClassWithID(Node.ClassID);
1869     Объявляет — const bool bIsValidNodePtr = (nullptr != NodePtr.Get());
1870     Объявляет — const bool bIsValidNodeClassPtr = (nullptr != NodeClassPtr.Get());
1872     Если (bIsValidNodePtr && bIsValidNodeClassPtr)
1874       Вызывает NodesAndClasses.Add(FGraphController::FNodeAndClass{ NodePtr, NodeClassPtr })
1876     Иначе
1878       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find class for node [NodeID:%ls, ClassID:%ls]", *Node.GetID().ToString(), *Node.ClassID.ToString())
1883 Возвращает NodesAndClasses
```

<a id="sym-684394"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1886 · function

```
TArray<FGraphController::FConstNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClasses() const
```

AST · строки 1886–1913

```
1888 Объявляет — TArray<FConstNodeAndClass> NodesAndClasses;
1890 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1892   Объявляет — const TArray<FMetasoundFrontendNode>& Nodes = FindConstBuildGraphChecked(*GraphClass).Nodes;
1893   Перебор — for (const FMetasoundFrontendNode& Node : Nodes)
1895     Объявляет — FConstNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1896     Объявляет — FConstClassAccessPtr NodeClassPtr = OwningDocument->FindClassWithID(Node.ClassID);
1898     Объявляет — const bool bIsValidNodePtr = (nullptr != NodePtr.Get());
1899     Объявляет — const bool bIsValidNodeClassPtr = (nullptr != NodeClassPtr.Get());
1901     Если (bIsValidNodePtr && bIsValidNodeClassPtr)
1903       Вызывает NodesAndClasses.Add(FGraphController::FConstNodeAndClass{ NodePtr, NodeClassPtr })
1905     Иначе
1907       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find class for node [NodeID:%ls, ClassID:%ls]", *Node.GetID().ToString(), *Node.ClassID.ToString())
1912 Возвращает NodesAndClasses
```

<a id="sym-684395"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1915 · function

```
TArray<FGraphController::FNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate)
```

AST · строки 1915–1940

```
1917 Объявляет — TArray<FNodeAndClass> NodesAndClasses;
1919 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1921   Перебор — for (FMetasoundFrontendNode& Node : FindBuildGraphChecked(*GraphClass).Nodes)
1923     Объявляет — FConstClassAccessPtr NodeClassPtr = OwningDocument->FindClassWithID(Node.ClassID);
1924     Если (const FMetasoundFrontendClass* NodeClass = NodeClassPtr.Get())
1926       Если (InPredicate(*NodeClass, Node))
1928         Объявляет — FNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1929         Вызывает NodesAndClasses.Add(FGraphController::FNodeAndClass{ NodePtr, NodeClassPtr })
1932     Иначе
1934       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find class for node [NodeID:%ls, ClassID:%ls]", *Node.GetID().ToString(), *Node.ClassID.ToString())
1939 Возвращает NodesAndClasses
```

<a id="sym-684396"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1942 · function

```
TArray<FGraphController::FConstNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate) const
```

AST · строки 1942–1968

```
1944 Объявляет — TArray<FConstNodeAndClass> NodesAndClasses;
1946 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
1948   Объявляет — const TArray<FMetasoundFrontendNode>& Nodes = FindConstBuildGraphChecked(*GraphClass).Nodes;
1949   Перебор — for (const FMetasoundFrontendNode& Node : Nodes)
1951     Объявляет — FConstClassAccessPtr NodeClassPtr = OwningDocument->FindClassWithID(Node.ClassID);
1952     Если (const FMetasoundFrontendClass* NodeClass = NodeClassPtr.Get())
1954       Если (InPredicate(*NodeClass, Node))
1956         Объявляет — FConstNodeAccessPtr NodePtr = GraphClassPtr.GetNodeWithNodeID(Node.GetID());
1957         Вызывает NodesAndClasses.Add(FGraphController::FConstNodeAndClass{ NodePtr, NodeClassPtr })
1960     Иначе
1962       Вызывает UE_LOGF(LogMetaSound, Warning, "Failed to find class for node [NodeID:%ls, ClassID:%ls]", *Node.GetID().ToString(), *Node.ClassID.ToString())
1967 Возвращает NodesAndClasses
```

<a id="sym-684397"></a>

## Metasound::Frontend::FGraphController::GetNodeByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1970 · function

```
FNodeHandle Metasound::Frontend::FGraphController::GetNodeByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate)
```

AST · строки 1970–1979

```
1972 Объявляет — TArray<FNodeAndClass> NodeAndClass = GetNodesAndClassesByPredicate(InPredicate);
1973 Если (NodeAndClass.Num() > 0)
1975   Возвращает GetNodeHandle(NodeAndClass[0])
1978 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684398"></a>

## Metasound::Frontend::FGraphController::GetNodeByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1981 · function

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetNodeByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate) const
```

AST · строки 1981–1990

```
1983 Объявляет — TArray<FConstNodeAndClass> NodeAndClass = GetNodesAndClassesByPredicate(InPredicate);
1984 Если (NodeAndClass.Num() > 0)
1986   Возвращает GetNodeHandle(NodeAndClass[0])
1989 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684399"></a>

## Metasound::Frontend::FGraphController::GetNodesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1992 · function

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetNodesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InFilterFunc)
```

AST · строки 1992–1995

```
1994 Возвращает GetNodeHandles(GetNodesAndClassesByPredicate(InFilterFunc))
```

<a id="sym-684400"></a>

## Metasound::Frontend::FGraphController::GetNodesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 1997 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetNodesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InFilterFunc) const
```

AST · строки 1997–2000

```
1999 Возвращает GetNodeHandles(GetNodesAndClassesByPredicate(InFilterFunc))
```

<a id="sym-684401"></a>

## Metasound::Frontend::FGraphController::GetNodeHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2002 · function

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetNodeHandles(TArrayView<const FGraphController::FNodeAndClass> InNodesAndClasses)
```

AST · строки 2002–2016

```
2004 Объявляет — TArray<FNodeHandle> Nodes;
2006 Перебор — for (const FNodeAndClass& NodeAndClass: InNodesAndClasses)
2008   Объявляет — FNodeHandle NodeController = GetNodeHandle(NodeAndClass);
2009   Если (NodeController->IsValid())
2011     Вызывает Nodes.Add(NodeController)
2015 Возвращает Nodes
```

<a id="sym-684402"></a>

## Metasound::Frontend::FGraphController::GetNodeHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2018 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetNodeHandles(TArrayView<const FGraphController::FConstNodeAndClass> InNodesAndClasses) const
```

AST · строки 2018–2032

```
2020 Объявляет — TArray<FConstNodeHandle> Nodes;
2022 Перебор — for (const FConstNodeAndClass& NodeAndClass : InNodesAndClasses)
2024   Объявляет — FConstNodeHandle NodeController = GetNodeHandle(NodeAndClass);
2025   Если (NodeController->IsValid())
2027     Вызывает Nodes.Add(NodeController)
2031 Возвращает Nodes
```

<a id="sym-684403"></a>

## Metasound::Frontend::FGraphController::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2034 · function

```
FNodeHandle Metasound::Frontend::FGraphController::GetNodeHandle(const FGraphController::FNodeAndClass & InNodeAndClass)
```

AST · строки 2034–2153

```
2036 Объявляет — FMetasoundFrontendNode* Node = InNodeAndClass.Node.Get();
2037 Объявляет — const FMetasoundFrontendClass* NodeClass = InNodeAndClass.Class.Get();
2039 Если ((nullptr != Node) && (nullptr != NodeClass))
2041   Объявляет — FGraphHandle OwningGraph = this->AsShared();
2042   Объявляет — FGraphAccessPtr GraphPtr = GraphClassPtr.GetGraph();
2044   Выбор ветви — switch (NodeClass->Metadata.GetType())
2046     Ветка EMetasoundFrontendClassType::Input
2048       Объявляет — FClassInputAccessPtr OwningGraphClassInputPtr = FindInputDescriptionWithNodeID(Node->GetID());
2049       Если (nullptr != OwningGraphClassInputPtr.Get())
2051         Объявляет — FInputNodeController::FInitParams InitParams { InNodeAndClass.Node, InNodeAndClass.Class, OwningGraphClassInputPtr, GraphPtr, OwningGraph };
2059         Возвращает FInputNodeController::CreateInputNodeHandle(InitParams)
2061       Иначе
2065         Объявляет — FNodeController::FInitParams InitParams { InNodeAndClass.Node, InNodeAndClass.Class, GraphPtr, OwningGraph };
2072         Возвращает FNodeController::CreateNodeHandle(InitParams)
2076     Ветка EMetasoundFrontendClassType::Output
2078       Объявляет — FClassOutputAccessPtr OwningGraphClassOutputPtr = FindOutputDescriptionWithNodeID(Node->GetID());
2079       Если (nullptr != OwningGraphClassOutputPtr.Get())
2081         Объявляет — FOutputNodeController::FInitParams InitParams { InNodeAndClass.Node, InNodeAndClass.Class, OwningGraphClassOutputPtr, GraphPtr, OwningGraph };
2089         Возвращает FOutputNodeController::CreateOutputNodeHandle(InitParams)
2091       Иначе
2095         Объявляет — FNodeController::FInitParams InitParams { InNodeAndClass.Node, InNodeAndClass.Class, GraphPtr, OwningGraph };
2102         Возвращает FNodeController::CreateNodeHandle(InitParams)
2106     Ветка EMetasoundFrontendClassType::Variable
2107     Ветка EMetasoundFrontendClassType::VariableAccessor
2108     Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
2109     Ветка EMetasoundFrontendClassType::VariableMutator
2111       Объявляет — FVariableNodeController::FInitParams InitParams { InNodeAndClass.Node, InNodeAndClass.Class, GraphPtr, OwningGraph };
2118       Возвращает FVariableNodeController::CreateNodeHandle(InitParams)
2121     Ветка EMetasoundFrontendClassType::External
2122     Ветка EMetasoundFrontendClassType::Template
2124       Объявляет — FNodeController::FInitParams InitParams { InNodeAndClass.Node, InNodeAndClass.Class, GraphPtr, OwningGraph };
2131       Возвращает FNodeController::CreateNodeHandle(InitParams)
2134     Ветка EMetasoundFrontendClassType::Graph
2136       Объявляет — FSubgraphNodeController::FInitParams InitParams { InNodeAndClass.Node, InNodeAndClass.Class, GraphPtr, OwningGraph };
2143       Возвращает FSubgraphNodeController::CreateNodeHandle(InitParams)
2146     Ветка default
2147       Вызывает checkNoEntry()
2148     Операция — static_assert(static_cast<int32>(EMetasoundFrontendClassType::Invalid) == 10, "Possible missing switch case coverage for EMetasoundFrontendClassType.");
2152 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684404"></a>

## Metasound::Frontend::FGraphController::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2155 · function

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetNodeHandle(const FGraphController::FConstNodeAndClass & InNodeAndClass) const
```

AST · строки 2155–2250

```
2157 Объявляет — const FMetasoundFrontendNode* Node = InNodeAndClass.Node.Get();
2158 Объявляет — const FMetasoundFrontendClass* NodeClass = InNodeAndClass.Class.Get();
2160 Если ((nullptr != Node) && (nullptr != NodeClass))
2162   Объявляет — FConstGraphHandle OwningGraph = this->AsShared();
2163   Объявляет — FConstGraphAccessPtr GraphPtr = GraphClassPtr.GetGraph();
2165   Выбор ветви — switch (NodeClass->Metadata.GetType())
2167     Ветка EMetasoundFrontendClassType::Input
2169       Объявляет — FConstClassInputAccessPtr OwningGraphClassInputPtr = FindInputDescriptionWithNodeID(Node->GetID());
2170       Если (nullptr != OwningGraphClassInputPtr.Get())
2172         Объявляет — FInputNodeController::FInitParams InitParams { ConstCastAccessPtr<FNodeAccessPtr>(InNodeAndClass.Node), InNodeAndClass.Class, ConstCastAccessPtr<FClassInputAccessPtr>(OwningGraphClassInputPtr), ConstCastAccessPtr<FGraphAccessPtr>(GraphPtr), ConstCastSharedRef<IGraphController>(OwningGraph) };
2180         Возвращает FInputNodeController::CreateConstInputNodeHandle(InitParams)
2183       Выходит из ближайшего цикла или switch — break;
2185     Ветка EMetasoundFrontendClassType::Output
2187       Объявляет — FConstClassOutputAccessPtr OwningGraphClassOutputPtr = FindOutputDescriptionWithNodeID(Node->GetID());
2188       Если (nullptr != OwningGraphClassOutputPtr.Get())
2190         Объявляет — FOutputNodeController::FInitParams InitParams { ConstCastAccessPtr<FNodeAccessPtr>(InNodeAndClass.Node), InNodeAndClass.Class, ConstCastAccessPtr<FClassOutputAccessPtr>(OwningGraphClassOutputPtr), ConstCastAccessPtr<FGraphAccessPtr>(GraphPtr), ConstCastSharedRef<IGraphController>(OwningGraph) };
2198         Возвращает FOutputNodeController::CreateConstOutputNodeHandle(InitParams)
2201       Выходит из ближайшего цикла или switch — break;
2203     Ветка EMetasoundFrontendClassType::Variable
2204     Ветка EMetasoundFrontendClassType::VariableAccessor
2205     Ветка EMetasoundFrontendClassType::VariableDeferredAccessor
2206     Ветка EMetasoundFrontendClassType::VariableMutator
2208       Объявляет — FVariableNodeController::FInitParams InitParams { ConstCastAccessPtr<FNodeAccessPtr>(InNodeAndClass.Node), InNodeAndClass.Class, ConstCastAccessPtr<FGraphAccessPtr>(GraphPtr), ConstCastSharedRef<IGraphController>(OwningGraph) };
2215       Возвращает FVariableNodeController::CreateConstNodeHandle(InitParams)
2218     Ветка EMetasoundFrontendClassType::External
2219     Ветка EMetasoundFrontendClassType::Template
2221       Объявляет — FNodeController::FInitParams InitParams { ConstCastAccessPtr<FNodeAccessPtr>(InNodeAndClass.Node), InNodeAndClass.Class, ConstCastAccessPtr<FGraphAccessPtr>(GraphPtr), ConstCastSharedRef<IGraphController>(OwningGraph) };
2228       Возвращает FNodeController::CreateConstNodeHandle(InitParams)
2231     Ветка EMetasoundFrontendClassType::Graph
2233       Объявляет — FSubgraphNodeController::FInitParams InitParams { ConstCastAccessPtr<FNodeAccessPtr>(InNodeAndClass.Node), InNodeAndClass.Class, ConstCastAccessPtr<FGraphAccessPtr>(GraphPtr), ConstCastSharedRef<IGraphController>(OwningGraph) };
2240       Возвращает FSubgraphNodeController::CreateConstNodeHandle(InitParams)
2243     Ветка default
2244       Вызывает checkNoEntry()
2245     Операция — static_assert(static_cast<int32>(EMetasoundFrontendClassType::Invalid) == 10, "Possible missing switch case coverage for EMetasoundFrontendClassType.");
2249 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684405"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2252 · function

```
FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithName(const FVertexName & InName)
```

AST · строки 2252–2266

```
2254 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2256   Объявляет — FMetasoundFrontendClassInput* ClassInput = GraphClass->GetDefaultInterface().Inputs.FindByPredicate([&](const FMetasoundFrontendClassInput& Desc) { return Desc.Name == InName; });
2257   Если (ClassInput)
2261     Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
2262     Возвращает ClassInput
2265 Возвращает nullptr
```

<a id="sym-684406"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithName::__anon526048e81f02

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2256 · function

```
Metasound::Frontend::FGraphController::FindInputDescriptionWithName::__anon526048e81f02(const FMetasoundFrontendClassInput& Desc)
```

Лямбда AST · строки 2256–2256

```
2256 Захват лямбды — [&]
2256 Возвращает Desc.Name == InName
```

<a id="sym-684407"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2268 · function

```
const FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithName(const FVertexName & InName) const
```

AST · строки 2268–2275

```
2270 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2272   Возвращает GraphClass->GetDefaultInterface().Inputs.FindByPredicate([&](const FMetasoundFrontendClassInput& Desc) { return Desc.Name == InName; })
2274 Возвращает nullptr
```

<a id="sym-684408"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithName::__anon526048e82002

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2272 · function

```
Metasound::Frontend::FGraphController::FindInputDescriptionWithName::__anon526048e82002(const FMetasoundFrontendClassInput& Desc)
```

Лямбда AST · строки 2272–2272

```
2272 Захват лямбды — [&]
2272 Возвращает Desc.Name == InName
```

<a id="sym-684409"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2277 · function

```
FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithName(const FVertexName & InName)
```

AST · строки 2277–2291

```
2279 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2281   Объявляет — FMetasoundFrontendClassOutput* ClassOutput = GraphClass->GetDefaultInterface().Outputs.FindByPredicate([&](const FMetasoundFrontendClassOutput& Desc) { return Desc.Name == InName; });
2282   Если (ClassOutput)
2286     Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
2287     Возвращает ClassOutput
2290 Возвращает nullptr
```

<a id="sym-684410"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithName::__anon526048e82102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2281 · function

```
Metasound::Frontend::FGraphController::FindOutputDescriptionWithName::__anon526048e82102(const FMetasoundFrontendClassOutput& Desc)
```

Лямбда AST · строки 2281–2281

```
2281 Захват лямбды — [&]
2281 Возвращает Desc.Name == InName
```

<a id="sym-684411"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2293 · function

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithName(const FVertexName & InName) const
```

AST · строки 2293–2300

```
2295 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2297   Возвращает GraphClass->GetDefaultInterface().Outputs.FindByPredicate([&](const FMetasoundFrontendClassOutput& Desc) { return Desc.Name == InName; })
2299 Возвращает nullptr
```

<a id="sym-684412"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithName::__anon526048e82202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2297 · function

```
Metasound::Frontend::FGraphController::FindOutputDescriptionWithName::__anon526048e82202(const FMetasoundFrontendClassOutput& Desc)
```

Лямбда AST · строки 2297–2297

```
2297 Захват лямбды — [&]
2297 Возвращает Desc.Name == InName
```

<a id="sym-684413"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2302 · function

```
FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID(const FGuid & InVertexID)
```

AST · строки 2302–2316

```
2304 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2306   Объявляет — FMetasoundFrontendClassInput* ClassInput = GraphClass->GetDefaultInterface().Inputs.FindByPredicate([&](const FMetasoundFrontendClassInput& Desc) { return Desc.VertexID == InVertexID; });
2307   Если (ClassInput)
2311     Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
2312     Возвращает ClassInput
2315 Возвращает nullptr
```

<a id="sym-684414"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID::__anon526048e82302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2306 · function

```
Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID::__anon526048e82302(const FMetasoundFrontendClassInput& Desc)
```

Лямбда AST · строки 2306–2306

```
2306 Захват лямбды — [&]
2306 Возвращает Desc.VertexID == InVertexID
```

<a id="sym-684415"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2318 · function

```
const FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID(const FGuid & InVertexID) const
```

AST · строки 2318–2325

```
2320 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2322   Возвращает GraphClass->GetDefaultInterface().Inputs.FindByPredicate([&](const FMetasoundFrontendClassInput& Desc) { return Desc.VertexID == InVertexID; })
2324 Возвращает nullptr
```

<a id="sym-684416"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID::__anon526048e82402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2322 · function

```
Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID::__anon526048e82402(const FMetasoundFrontendClassInput& Desc)
```

Лямбда AST · строки 2322–2322

```
2322 Захват лямбды — [&]
2322 Возвращает Desc.VertexID == InVertexID
```

<a id="sym-684417"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2327 · function

```
FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID(const FGuid & InVertexID)
```

AST · строки 2327–2341

```
2329 Если (FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2331   Объявляет — FMetasoundFrontendClassOutput* ClassOutput = GraphClass->GetDefaultInterface().Outputs.FindByPredicate([&](const FMetasoundFrontendClassOutput& Desc) { return Desc.VertexID == InVertexID; });
2332   Если (ClassOutput)
2336     Вызывает GraphClass->GetDefaultInterface().UpdateChangeID()
2337     Возвращает ClassOutput
2340 Возвращает nullptr
```

<a id="sym-684418"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID::__anon526048e82502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2331 · function

```
Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID::__anon526048e82502(const FMetasoundFrontendClassOutput& Desc)
```

Лямбда AST · строки 2331–2331

```
2331 Захват лямбды — [&]
2331 Возвращает Desc.VertexID == InVertexID
```

<a id="sym-684419"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2343 · function

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID(const FGuid & InVertexID) const
```

AST · строки 2343–2350

```
2345 Если (const FMetasoundFrontendGraphClass* GraphClass = GraphClassPtr.Get())
2347   Возвращает GraphClass->GetDefaultInterface().Outputs.FindByPredicate([&](const FMetasoundFrontendClassOutput& Desc) { return Desc.VertexID == InVertexID; })
2349 Возвращает nullptr
```

<a id="sym-684420"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID::__anon526048e82602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2347 · function

```
Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID::__anon526048e82602(const FMetasoundFrontendClassOutput& Desc)
```

Лямбда AST · строки 2347–2347

```
2347 Захват лямбды — [&]
2347 Возвращает Desc.VertexID == InVertexID
```

<a id="sym-684421"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2352 · function

```
FClassInputAccessPtr Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID(FGuid InNodeID)
```

Возвращает результат GraphClassPtr.GetInputWithNodeID с аргументами InNodeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2352–2355

```
2354 Возвращает GraphClassPtr.GetInputWithNodeID(InNodeID)
```

<a id="sym-684422"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2357 · function

```
FConstClassInputAccessPtr Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID(FGuid InNodeID) const
```

Возвращает результат GraphClassPtr.GetInputWithNodeID с аргументами InNodeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2357–2360

```
2359 Возвращает GraphClassPtr.GetInputWithNodeID(InNodeID)
```

<a id="sym-684423"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2362 · function

```
FClassOutputAccessPtr Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID(FGuid InNodeID)
```

Возвращает результат GraphClassPtr.GetOutputWithNodeID с аргументами InNodeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2362–2365

```
2364 Возвращает GraphClassPtr.GetOutputWithNodeID(InNodeID)
```

<a id="sym-684424"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2367 · function

```
FConstClassOutputAccessPtr Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID(FGuid InNodeID) const
```

Возвращает результат GraphClassPtr.GetOutputWithNodeID с аргументами InNodeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2367–2370

```
2369 Возвращает GraphClassPtr.GetOutputWithNodeID(InNodeID)
```

<a id="sym-684425"></a>

## Metasound::Frontend::FGraphController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2372 · function

```
FDocumentAccess Metasound::Frontend::FGraphController::ShareAccess()
```

AST · строки 2372–2380

```
2374 Объявляет — FDocumentAccess Access;
2376 Записывает в Access.GraphClass значение GraphClassPtr
2377 Записывает в Access.ConstGraphClass значение GraphClassPtr
2379 Возвращает Access
```

<a id="sym-684426"></a>

## Metasound::Frontend::FGraphController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.cpp, строка 2382 · function

```
FConstDocumentAccess Metasound::Frontend::FGraphController::ShareAccess() const
```

AST · строки 2382–2389

```
2384 Объявляет — FConstDocumentAccess Access;
2386 Записывает в Access.ConstGraphClass значение GraphClassPtr
2388 Возвращает Access
```

<a id="sym-684427"></a>

## Metasound::Frontend::FindConstBuildGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 23 · prototype

```
const FMetasoundFrontendGraph & Metasound::Frontend::FindConstBuildGraphChecked(const FMetasoundFrontendGraphClass & InGraphClass)
```

[Разбор связанной реализации](symbols-0685.md#sym-684268)

Комментарий исходника

```
Convenience functions used for finding targeted graph to mutate as the transition away from controllers
is on-going, however documents can now contain multiple graph topologies (i.e. paged graphs) to select from.
```

<a id="sym-684428"></a>

## Metasound::Frontend::FindBuildGraphChecked

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 24 · prototype

```
FMetasoundFrontendGraph & Metasound::Frontend::FindBuildGraphChecked(FMetasoundFrontendGraphClass & InGraphClass)
```

[Разбор связанной реализации](symbols-0685.md#sym-684269)

<a id="sym-684429"></a>

## Metasound::Frontend::FGraphController::FGraphController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 45 · prototype

```
Metasound::Frontend::FGraphController::FGraphController(EPrivateToken InToken,const FInitParams & InParams)
```

Комментарий исходника

```
Constructor takes a private token so it can only be instantiated by
using the static creation functions. This protects against some
error conditions which would result in a zombie object. The creation
methods can detect the error conditions and return an invalid controller
on error
```

<a id="sym-684430"></a>

## Metasound::Frontend::FGraphController::CreateGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 51 · prototype

```
FGraphHandle Metasound::Frontend::FGraphController::CreateGraphHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a graph handle. 

@return A graph handle. On error, an invalid handle is returned.
```

<a id="sym-684431"></a>

## Metasound::Frontend::FGraphController::CreateConstGraphHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 57 · prototype

```
FConstGraphHandle Metasound::Frontend::FGraphController::CreateConstGraphHandle(const FInitParams & InParams)
```

Комментарий исходника

```
Create a graph handle. 

@return A graph handle. On error, an invalid handle is returned.
```

<a id="sym-684432"></a>

## Metasound::Frontend::FGraphController::~FGraphController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 59 · prototype

```
Metasound::Frontend::FGraphController::~FGraphController()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684433"></a>

## Metasound::Frontend::FGraphController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 61 · prototype

```
bool Metasound::Frontend::FGraphController::IsValid() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684273)

<a id="sym-684434"></a>

## Metasound::Frontend::FGraphController::GetClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 63 · prototype

```
FGuid Metasound::Frontend::FGraphController::GetClassID() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684274)

<a id="sym-684435"></a>

## Metasound::Frontend::FGraphController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 66 · prototype

```
FText Metasound::Frontend::FGraphController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684275)

<a id="sym-684436"></a>

## Metasound::Frontend::FGraphController::GetInputVertexNames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 69 · prototype

```
TArray<FVertexName> Metasound::Frontend::FGraphController::GetInputVertexNames() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684276)

<a id="sym-684437"></a>

## Metasound::Frontend::FGraphController::GetOutputVertexNames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 70 · prototype

```
TArray<FVertexName> Metasound::Frontend::FGraphController::GetOutputVertexNames() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684277)

<a id="sym-684438"></a>

## Metasound::Frontend::FGraphController::FindClassInputWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 71 · prototype

```
FConstClassInputAccessPtr Metasound::Frontend::FGraphController::FindClassInputWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684278)

<a id="sym-684439"></a>

## Metasound::Frontend::FGraphController::FindClassOutputWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 72 · prototype

```
FConstClassOutputAccessPtr Metasound::Frontend::FGraphController::FindClassOutputWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684279)

<a id="sym-684440"></a>

## Metasound::Frontend::FGraphController::GetVertexIDForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 73 · prototype

```
FGuid Metasound::Frontend::FGraphController::GetVertexIDForInputVertex(const FVertexName & InInputName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684280)

<a id="sym-684441"></a>

## Metasound::Frontend::FGraphController::GetVertexIDForOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 74 · prototype

```
FGuid Metasound::Frontend::FGraphController::GetVertexIDForOutputVertex(const FVertexName & InOutputName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684281)

<a id="sym-684442"></a>

## Metasound::Frontend::FGraphController::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 76 · prototype

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetNodes()
```

[Разбор связанной реализации](symbols-0685.md#sym-684282)

<a id="sym-684443"></a>

## Metasound::Frontend::FGraphController::GetConstNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 77 · prototype

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetConstNodes() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684283)

<a id="sym-684444"></a>

## Metasound::Frontend::FGraphController::GetNodeWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 79 · prototype

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetNodeWithID(FGuid InNodeID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684284)

<a id="sym-684445"></a>

## Metasound::Frontend::FGraphController::GetNodeWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 80 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::GetNodeWithID(FGuid InNodeID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684286)

<a id="sym-684446"></a>

## Metasound::Frontend::FGraphController::GetInputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 82 · prototype

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetInputNodes()
```

[Разбор связанной реализации](symbols-0685.md#sym-684296)

<a id="sym-684447"></a>

## Metasound::Frontend::FGraphController::GetConstInputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 83 · prototype

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetConstInputNodes() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684325)

<a id="sym-684448"></a>

## Metasound::Frontend::FGraphController::AddVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 85 · prototype

```
FVariableHandle Metasound::Frontend::FGraphController::AddVariable(const FName & InDataType)
```

[Разбор связанной реализации](symbols-0685.md#sym-684298)

<a id="sym-684449"></a>

## Metasound::Frontend::FGraphController::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 86 · prototype

```
FVariableHandle Metasound::Frontend::FGraphController::FindVariable(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684299)

<a id="sym-684450"></a>

## Metasound::Frontend::FGraphController::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 87 · prototype

```
FConstVariableHandle Metasound::Frontend::FGraphController::FindVariable(const FGuid & InVariableID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684300)

<a id="sym-684451"></a>

## Metasound::Frontend::FGraphController::FindVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 88 · prototype

```
FVariableHandle Metasound::Frontend::FGraphController::FindVariableContainingNode(const FGuid & InNodeID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684301)

<a id="sym-684452"></a>

## Metasound::Frontend::FGraphController::FindVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 89 · prototype

```
FConstVariableHandle Metasound::Frontend::FGraphController::FindVariableContainingNode(const FGuid & InNodeID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684302)

<a id="sym-684453"></a>

## Metasound::Frontend::FGraphController::RemoveVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 92 · prototype

```
bool Metasound::Frontend::FGraphController::RemoveVariable(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684303)

<a id="sym-684454"></a>

## Metasound::Frontend::FGraphController::GetVariables

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 94 · prototype

```
TArray<FVariableHandle> Metasound::Frontend::FGraphController::GetVariables()
```

[Разбор связанной реализации](symbols-0685.md#sym-684305)

<a id="sym-684455"></a>

## Metasound::Frontend::FGraphController::GetVariables

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 95 · prototype

```
TArray<FConstVariableHandle> Metasound::Frontend::FGraphController::GetVariables() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684306)

<a id="sym-684456"></a>

## Metasound::Frontend::FGraphController::FindOrAddVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 96 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::FindOrAddVariableMutatorNode(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684307)

<a id="sym-684457"></a>

## Metasound::Frontend::FGraphController::AddVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 97 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddVariableAccessorNode(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684308)

<a id="sym-684458"></a>

## Metasound::Frontend::FGraphController::AddVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 98 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddVariableDeferredAccessorNode(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684309)

<a id="sym-684459"></a>

## Metasound::Frontend::FGraphController::ClearGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 100 · prototype

```
void Metasound::Frontend::FGraphController::ClearGraph()
```

[Разбор связанной реализации](symbols-0685.md#sym-684320)

<a id="sym-684460"></a>

## Metasound::Frontend::FGraphController::IterateNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 102 · prototype

```
void Metasound::Frontend::FGraphController::IterateNodes(TFunctionRef<void (FNodeHandle)> InFunction,EMetasoundFrontendClassType InClassType)
```

[Разбор связанной реализации](symbols-0685.md#sym-684321)

<a id="sym-684461"></a>

## Metasound::Frontend::FGraphController::IterateConstNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 103 · prototype

```
void Metasound::Frontend::FGraphController::IterateConstNodes(TFunctionRef<void (FConstNodeHandle)> InFunction,EMetasoundFrontendClassType InClassType) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684322)

<a id="sym-684462"></a>

## Metasound::Frontend::FGraphController::GetOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 105 · prototype

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetOutputNodes()
```

[Разбор связанной реализации](symbols-0685.md#sym-684294)

<a id="sym-684463"></a>

## Metasound::Frontend::FGraphController::GetConstOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 106 · prototype

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetConstOutputNodes() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684323)

<a id="sym-684464"></a>

## Metasound::Frontend::FGraphController::GetGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 109 · prototype

```
const FMetasoundFrontendGraphStyle & Metasound::Frontend::FGraphController::GetGraphStyle() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684288)

<a id="sym-684465"></a>

## Metasound::Frontend::FGraphController::GetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 110 · prototype

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FGraphController::GetInputStyle() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684289)

<a id="sym-684466"></a>

## Metasound::Frontend::FGraphController::GetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 111 · prototype

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FGraphController::GetOutputStyle() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684290)

<a id="sym-684467"></a>

## Metasound::Frontend::FGraphController::SetGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 112 · prototype

```
void Metasound::Frontend::FGraphController::SetGraphStyle(FMetasoundFrontendGraphStyle Style)
```

[Разбор связанной реализации](symbols-0685.md#sym-684291)

<a id="sym-684468"></a>

## Metasound::Frontend::FGraphController::SetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 113 · prototype

```
void Metasound::Frontend::FGraphController::SetInputStyle(FMetasoundFrontendInterfaceStyle Style)
```

[Разбор связанной реализации](symbols-0685.md#sym-684292)

<a id="sym-684469"></a>

## Metasound::Frontend::FGraphController::SetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 114 · prototype

```
void Metasound::Frontend::FGraphController::SetOutputStyle(FMetasoundFrontendInterfaceStyle Style)
```

[Разбор связанной реализации](symbols-0685.md#sym-684293)

<a id="sym-684470"></a>

## Metasound::Frontend::FGraphController::ContainsInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 117 · prototype

```
bool Metasound::Frontend::FGraphController::ContainsInputVertex(const FVertexName & InName,const FName & InTypeName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684331)

<a id="sym-684471"></a>

## Metasound::Frontend::FGraphController::ContainsInputVertexWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 118 · prototype

```
bool Metasound::Frontend::FGraphController::ContainsInputVertexWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684333)

<a id="sym-684472"></a>

## Metasound::Frontend::FGraphController::ContainsOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 119 · prototype

```
bool Metasound::Frontend::FGraphController::ContainsOutputVertex(const FVertexName & InName,const FName & InTypeName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684327)

<a id="sym-684473"></a>

## Metasound::Frontend::FGraphController::ContainsOutputVertexWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 120 · prototype

```
bool Metasound::Frontend::FGraphController::ContainsOutputVertexWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684329)

<a id="sym-684474"></a>

## Metasound::Frontend::FGraphController::GetInputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 122 · prototype

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetInputNodeWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684337)

<a id="sym-684475"></a>

## Metasound::Frontend::FGraphController::GetOutputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 123 · prototype

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetOutputNodeWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684335)

<a id="sym-684476"></a>

## Metasound::Frontend::FGraphController::GetInputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 125 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::GetInputNodeWithName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684341)

<a id="sym-684477"></a>

## Metasound::Frontend::FGraphController::GetOutputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 126 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::GetOutputNodeWithName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684339)

<a id="sym-684478"></a>

## Metasound::Frontend::FGraphController::AddInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 128 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddInputVertex(const FMetasoundFrontendClassInput & InDescription)
```

[Разбор связанной реализации](symbols-0685.md#sym-684343)

<a id="sym-684479"></a>

## Metasound::Frontend::FGraphController::RemoveInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 129 · prototype

```
bool Metasound::Frontend::FGraphController::RemoveInputVertex(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684346)

<a id="sym-684480"></a>

## Metasound::Frontend::FGraphController::AddOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 131 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddOutputVertex(const FMetasoundFrontendClassOutput & InDescription)
```

[Разбор связанной реализации](symbols-0685.md#sym-684349)

<a id="sym-684481"></a>

## Metasound::Frontend::FGraphController::AddOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 132 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddOutputVertex(const FVertexName & InName,const FName InTypeName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684348)

<a id="sym-684482"></a>

## Metasound::Frontend::FGraphController::RemoveOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 133 · prototype

```
bool Metasound::Frontend::FGraphController::RemoveOutputVertex(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684352)

<a id="sym-684483"></a>

## Metasound::Frontend::FGraphController::UpdateInterfaceChangeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 135 · prototype

```
void Metasound::Frontend::FGraphController::UpdateInterfaceChangeID()
```

[Разбор связанной реализации](symbols-0685.md#sym-684391)

<a id="sym-684484"></a>

## Metasound::Frontend::FGraphController::GetPreferredLiteralTypeForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 139 · prototype

```
ELiteralType Metasound::Frontend::FGraphController::GetPreferredLiteralTypeForInputVertex(const FVertexName & InInputName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684354)

Комментарий исходника

```
This can be used to determine what kind of property editor we should use for the data type of a given input.
Will return Invalid if the input couldn't be found, or if the input doesn't support any kind of literals.
```

<a id="sym-684485"></a>

## Metasound::Frontend::FGraphController::GetSupportedClassForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 142 · prototype

```
UClass * Metasound::Frontend::FGraphController::GetSupportedClassForInputVertex(const FVertexName & InInputName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684355)

Комментарий исходника

```
For inputs whose preferred literal type is UObject or UObjectArray, this can be used to determine the UObject corresponding to that input's datatype.
```

<a id="sym-684486"></a>

## Metasound::Frontend::FGraphController::GetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 145 · prototype

```
FMetasoundFrontendLiteral Metasound::Frontend::FGraphController::GetDefaultInput(const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684356)

<a id="sym-684487"></a>

## Metasound::Frontend::FGraphController::GetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 147 · prototype

```
FMetasoundFrontendLiteral Metasound::Frontend::FGraphController::GetDefaultInput(const FGuid & InVertexID,TArrayView<const FGuid> InPageOrder) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684357)

<a id="sym-684488"></a>

## Metasound::Frontend::FGraphController::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 153 · prototype

```
bool Metasound::Frontend::FGraphController::SetDefaultInput(const FGuid & InVertexID,const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0685.md#sym-684358)

<a id="sym-684489"></a>

## Metasound::Frontend::FGraphController::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 155 · prototype

```
bool Metasound::Frontend::FGraphController::SetDefaultInput(const FGuid & InVertexID,const FMetasoundFrontendLiteral & InLiteral,TArrayView<const FGuid> InPageOrder)
```

[Разбор связанной реализации](symbols-0685.md#sym-684359)

<a id="sym-684490"></a>

## Metasound::Frontend::FGraphController::SetDefaultInputToDefaultLiteralOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 156 · prototype

```
bool Metasound::Frontend::FGraphController::SetDefaultInputToDefaultLiteralOfType(const FGuid & InVertexID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684360)

<a id="sym-684491"></a>

## Metasound::Frontend::FGraphController::GetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 160 · prototype

```
const FText & Metasound::Frontend::FGraphController::GetInputDescription(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684361)

Комментарий исходника

```
Get the description for the input with the given name.
```

<a id="sym-684492"></a>

## Metasound::Frontend::FGraphController::GetOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 163 · prototype

```
const FText & Metasound::Frontend::FGraphController::GetOutputDescription(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684362)

Комментарий исходника

```
Get the description for the output with the given name.
```

<a id="sym-684493"></a>

## Metasound::Frontend::FGraphController::SetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 166 · prototype

```
void Metasound::Frontend::FGraphController::SetInputDescription(const FVertexName & InName,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0685.md#sym-684367)

Комментарий исходника

```
Set the description for the input with the given name
```

<a id="sym-684494"></a>

## Metasound::Frontend::FGraphController::SetOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 169 · prototype

```
void Metasound::Frontend::FGraphController::SetOutputDescription(const FVertexName & InName,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0685.md#sym-684368)

Комментарий исходника

```
Set the description for the input with the given name
```

<a id="sym-684495"></a>

## Metasound::Frontend::FGraphController::SetInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 172 · prototype

```
void Metasound::Frontend::FGraphController::SetInputDisplayName(const FVertexName & InName,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684365)

Комментарий исходника

```
Set the display name for the input with the given name
```

<a id="sym-684496"></a>

## Metasound::Frontend::FGraphController::SetOutputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 175 · prototype

```
void Metasound::Frontend::FGraphController::SetOutputDisplayName(const FVertexName & InName,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684366)

Комментарий исходника

```
Set the display name for the output with the given name
```

<a id="sym-684497"></a>

## Metasound::Frontend::FGraphController::GetSortOrderIndexForInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 179 · prototype

```
int32 Metasound::Frontend::FGraphController::GetSortOrderIndexForInput(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684363)

<a id="sym-684498"></a>

## Metasound::Frontend::FGraphController::GetSortOrderIndexForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 180 · prototype

```
int32 Metasound::Frontend::FGraphController::GetSortOrderIndexForOutput(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684364)

<a id="sym-684499"></a>

## Metasound::Frontend::FGraphController::SetSortOrderIndexForInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 184 · prototype

```
void Metasound::Frontend::FGraphController::SetSortOrderIndexForInput(const FVertexName & InName,int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0685.md#sym-684369)

<a id="sym-684500"></a>

## Metasound::Frontend::FGraphController::SetSortOrderIndexForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 185 · prototype

```
void Metasound::Frontend::FGraphController::SetSortOrderIndexForOutput(const FVertexName & InName,int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0685.md#sym-684370)

<a id="sym-684501"></a>

## Metasound::Frontend::FGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 188 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddNode(const FNodeRegistryKey & InNodeClass,FGuid InNodeGuid)
```

[Разбор связанной реализации](symbols-0685.md#sym-684371)

<a id="sym-684502"></a>

## Metasound::Frontend::FGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 189 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddNode(const FMetasoundFrontendClassMetadata & InClassMetadata,FGuid InNodeGuid)
```

[Разбор связанной реализации](symbols-0685.md#sym-684372)

<a id="sym-684503"></a>

## Metasound::Frontend::FGraphController::AddDuplicateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 190 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddDuplicateNode(const INodeController & InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684374)

<a id="sym-684504"></a>

## Metasound::Frontend::FGraphController::AddTemplateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 191 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddTemplateNode(const INodeTemplate & InNodeTemplate,FNodeTemplateGenerateInterfaceParams Params,FGuid InNodeGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0685.md#sym-684373)

<a id="sym-684505"></a>

## Metasound::Frontend::FGraphController::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 197 · prototype

```
bool Metasound::Frontend::FGraphController::RemoveNode(INodeController & InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684375)

<a id="sym-684506"></a>

## Metasound::Frontend::FGraphController::GetGraphMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 199 · prototype

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::FGraphController::GetGraphMetadata() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684377)

<a id="sym-684507"></a>

## Metasound::Frontend::FGraphController::SetGraphMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 200 · prototype

```
void Metasound::Frontend::FGraphController::SetGraphMetadata(const FMetasoundFrontendClassMetadata & InClassMetadata)
```

[Разбор связанной реализации](symbols-0685.md#sym-684378)

<a id="sym-684508"></a>

## Metasound::Frontend::FGraphController::CreateEmptySubgraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 202 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::CreateEmptySubgraph(const FMetasoundFrontendClassMetadata & InInfo)
```

[Разбор связанной реализации](symbols-0685.md#sym-684379)

<a id="sym-684509"></a>

## Metasound::Frontend::FGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 204 · prototype

```
FDocumentHandle Metasound::Frontend::FGraphController::GetOwningDocument()
```

[Разбор связанной реализации](symbols-0685.md#sym-684380)

<a id="sym-684510"></a>

## Metasound::Frontend::FGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 205 · prototype

```
FConstDocumentHandle Metasound::Frontend::FGraphController::GetOwningDocument() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684381)

<a id="sym-684511"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 208 · prototype

```
const FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684407)

Комментарий исходника

```
Exposed to aid in transition of controller API to Document Builder API
```

<a id="sym-684512"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 209 · prototype

```
const FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID(const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684415)

<a id="sym-684513"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 210 · prototype

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithName(const FVertexName & InName) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684411)

<a id="sym-684514"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 211 · prototype

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID(const FGuid & InVertexID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684419)

<a id="sym-684515"></a>

## Metasound::Frontend::FGraphController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 215 · prototype

```
FDocumentAccess Metasound::Frontend::FGraphController::ShareAccess()
```

[Разбор связанной реализации](symbols-0685.md#sym-684425)

<a id="sym-684516"></a>

## Metasound::Frontend::FGraphController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 216 · prototype

```
FConstDocumentAccess Metasound::Frontend::FGraphController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684426)

<a id="sym-684517"></a>

## Metasound::Frontend::FGraphController::FindVariableIDOfVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 220 · prototype

```
FGuid Metasound::Frontend::FGraphController::FindVariableIDOfVariableContainingNode(const FGuid & InNodeID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684314)

<a id="sym-684518"></a>

## Metasound::Frontend::FGraphController::FindFrontendVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 221 · prototype

```
FMetasoundFrontendVariable * Metasound::Frontend::FGraphController::FindFrontendVariable(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684310)

<a id="sym-684519"></a>

## Metasound::Frontend::FGraphController::FindFrontendVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 222 · prototype

```
const FMetasoundFrontendVariable * Metasound::Frontend::FGraphController::FindFrontendVariable(const FGuid & InVariableID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684312)

<a id="sym-684520"></a>

## Metasound::Frontend::FGraphController::FindHeadNodeInVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 223 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::FindHeadNodeInVariableStack(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684316)

<a id="sym-684521"></a>

## Metasound::Frontend::FGraphController::FindTailNodeInVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 224 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::FindTailNodeInVariableStack(const FGuid & InVariableID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684317)

<a id="sym-684522"></a>

## Metasound::Frontend::FGraphController::RemoveNodeIDFromAssociatedVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 226 · prototype

```
void Metasound::Frontend::FGraphController::RemoveNodeIDFromAssociatedVariable(const INodeController & InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684318)

<a id="sym-684523"></a>

## Metasound::Frontend::FGraphController::SpliceVariableNodeFromVariableStack

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 228 · prototype

```
void Metasound::Frontend::FGraphController::SpliceVariableNodeFromVariableStack(INodeController & InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684319)

Комментарий исходника

```
Remove variable node from variable stack, and reconnect variable to remaining nodes.
```

<a id="sym-684524"></a>

## Metasound::Frontend::FGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 231 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::AddNode(FConstClassAccessPtr InExistingDependency,FGuid InNodeGuid)
```

[Разбор связанной реализации](symbols-0685.md#sym-684382)

<a id="sym-684525"></a>

## Metasound::Frontend::FGraphController::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 232 · prototype

```
bool Metasound::Frontend::FGraphController::RemoveNode(const FMetasoundFrontendNode & InDesc)
```

[Разбор связанной реализации](symbols-0685.md#sym-684383)

<a id="sym-684526"></a>

## Metasound::Frontend::FGraphController::RemoveInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 233 · prototype

```
bool Metasound::Frontend::FGraphController::RemoveInput(const FMetasoundFrontendNode & InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684387)

<a id="sym-684527"></a>

## Metasound::Frontend::FGraphController::RemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 234 · prototype

```
bool Metasound::Frontend::FGraphController::RemoveOutput(const FMetasoundFrontendNode & InNode)
```

[Разбор связанной реализации](symbols-0685.md#sym-684389)

<a id="sym-684528"></a>

## Metasound::Frontend::FGraphController::GetNodeByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 236 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::GetNodeByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate)
```

[Разбор связанной реализации](symbols-0685.md#sym-684397)

<a id="sym-684529"></a>

## Metasound::Frontend::FGraphController::GetNodeByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 237 · prototype

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetNodeByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684398)

<a id="sym-684530"></a>

## Metasound::Frontend::FGraphController::GetNodesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 239 · prototype

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetNodesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InFilterFunc)
```

[Разбор связанной реализации](symbols-0685.md#sym-684399)

<a id="sym-684531"></a>

## Metasound::Frontend::FGraphController::GetNodesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 240 · prototype

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetNodesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InFilterFunc) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684400)

<a id="sym-684532"></a>

## Metasound::Frontend::FGraphController::ContainsNodesAndClassesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 255 · prototype

```
bool Metasound::Frontend::FGraphController::ContainsNodesAndClassesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684392)

<a id="sym-684533"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 256 · prototype

```
TArray<FNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClasses()
```

Реализация для этой записи пока не установлена.

<a id="sym-684534"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClasses

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 257 · prototype

```
TArray<FConstNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClasses() const
```

Реализация для этой записи пока не установлена.

<a id="sym-684535"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 259 · prototype

```
TArray<FNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate)
```

Реализация для этой записи пока не установлена.

<a id="sym-684536"></a>

## Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 260 · prototype

```
TArray<FConstNodeAndClass> Metasound::Frontend::FGraphController::GetNodesAndClassesByPredicate(TFunctionRef<bool (const FMetasoundFrontendClass &,const FMetasoundFrontendNode &)> InPredicate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-684537"></a>

## Metasound::Frontend::FGraphController::GetNodeHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 263 · prototype

```
TArray<FNodeHandle> Metasound::Frontend::FGraphController::GetNodeHandles(TArrayView<const FNodeAndClass> InNodesAndClasses)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 189](symbols-0685.md#sym-684282) · [строка 194](symbols-0685.md#sym-684283) · [строка 1994](symbols-0685.md#sym-684399) · [строка 1999](symbols-0685.md#sym-684400)

<a id="sym-684538"></a>

## Metasound::Frontend::FGraphController::GetNodeHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 264 · prototype

```
TArray<FConstNodeHandle> Metasound::Frontend::FGraphController::GetNodeHandles(TArrayView<const FConstNodeAndClass> InNodesAndClasses) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 189](symbols-0685.md#sym-684282) · [строка 194](symbols-0685.md#sym-684283) · [строка 1994](symbols-0685.md#sym-684399) · [строка 1999](symbols-0685.md#sym-684400)

<a id="sym-684539"></a>

## Metasound::Frontend::FGraphController::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 266 · prototype

```
FNodeHandle Metasound::Frontend::FGraphController::GetNodeHandle(const FNodeAndClass & InNodeAndClass)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1032](symbols-0685.md#sym-684343) · [строка 1158](symbols-0685.md#sym-684349) · [строка 1530](symbols-0685.md#sym-684373) · [строка 1728](symbols-0685.md#sym-684382)

<a id="sym-684540"></a>

## Metasound::Frontend::FGraphController::GetNodeHandle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 267 · prototype

```
FConstNodeHandle Metasound::Frontend::FGraphController::GetNodeHandle(const FConstNodeAndClass & InNodeAndClass) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1032](symbols-0685.md#sym-684343) · [строка 1158](symbols-0685.md#sym-684349) · [строка 1530](symbols-0685.md#sym-684373) · [строка 1728](symbols-0685.md#sym-684382)

<a id="sym-684541"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 269 · prototype

```
FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684405)

<a id="sym-684542"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 271 · prototype

```
FMetasoundFrontendClassInput * Metasound::Frontend::FGraphController::FindInputDescriptionWithVertexID(const FGuid & InVertexID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684413)

<a id="sym-684543"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 273 · prototype

```
FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684409)

<a id="sym-684544"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 275 · prototype

```
FMetasoundFrontendClassOutput * Metasound::Frontend::FGraphController::FindOutputDescriptionWithVertexID(const FGuid & InVertexID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684417)

<a id="sym-684545"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 277 · prototype

```
FClassInputAccessPtr Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID(FGuid InNodeID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684421)

<a id="sym-684546"></a>

## Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 278 · prototype

```
FConstClassInputAccessPtr Metasound::Frontend::FGraphController::FindInputDescriptionWithNodeID(FGuid InNodeID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684422)

<a id="sym-684547"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 280 · prototype

```
FClassOutputAccessPtr Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID(FGuid InNodeID)
```

[Разбор связанной реализации](symbols-0685.md#sym-684423)

<a id="sym-684548"></a>

## Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphController.h, строка 281 · prototype

```
FConstClassOutputAccessPtr Metasound::Frontend::FGraphController::FindOutputDescriptionWithNodeID(FGuid InNodeID) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684424)

<a id="sym-684549"></a>

## Metasound::Frontend::FGraphLinter::DoesConnectionCauseLoop

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphLinter.cpp, строка 12 · function

```
bool Metasound::Frontend::FGraphLinter::DoesConnectionCauseLoop(const IInputController & InInputController,const IOutputController & InOutputController)
```

AST · строки 12–58

```
14 Объявляет — bool bCausesLoop = false;
16 Объявляет — FConstNodeHandle OutputNode = InOutputController.GetOwningNode();
17 Объявляет — FConstNodeHandle InputNode = InInputController.GetOwningNode();
19 Объявляет — const FGuid InputNodeID = InputNode->GetID();
20 Объявляет — const FGuid OutputNodeID = OutputNode->GetID();
21 Объявляет — const FGuid InputVertexID = InInputController.GetID();
24 Вызывает FGraphLinter::DepthFirstTraversal(*InputNode, [&](const INodeController& Node) -> TSet<FGuid> { TSet<FGuid> Children; if (OutputNodeID == Node.GetID()) { // If the input node can already reach the output node, then this // connection will cause a loop. bCausesLoop = true; } if (!bCausesLoop) { // Only produce children if no loop exists to avoid wasting unnecessary CPU if (Node.IsValid()) { TArray<FConstOutputHandle> NodeOutputs = Node.GetConstOutputs(); for (const FConstOutputHandle& Output : NodeOutputs) { TArray<FConstInputHandle> ConnectedInputs = Output->GetConstConnectedInputs(); for (const FConstInputHandle& Input : ConnectedInputs) { Children.Add(Input->GetOwningNode()->GetID()); } } } } return Children; } )
57 Возвращает bCausesLoop
```

<a id="sym-684550"></a>

## Metasound::Frontend::FGraphLinter::DoesConnectionCauseLoop::__anonc2c1c1120102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphLinter.cpp, строка 25 · function

```
TSet<FGuid> Metasound::Frontend::FGraphLinter::DoesConnectionCauseLoop::__anonc2c1c1120102(const INodeController& Node)
```

Лямбда AST · строки 25–54

```
24 Захват лямбды — [&]
26 Объявляет — TSet<FGuid> Children;
28 Если (OutputNodeID == Node.GetID())
32   Записывает в bCausesLoop значение true
35 Если (!bCausesLoop)
38   Если (Node.IsValid())
40     Объявляет — TArray<FConstOutputHandle> NodeOutputs = Node.GetConstOutputs();
41     Перебор — for (const FConstOutputHandle& Output : NodeOutputs)
43       Объявляет — TArray<FConstInputHandle> ConnectedInputs = Output->GetConstConnectedInputs();
44       Перебор — for (const FConstInputHandle& Input : ConnectedInputs)
46         Вызывает Children.Add(Input->GetOwningNode()->GetID())
53 Возвращает Children
```

<a id="sym-684551"></a>

## Metasound::Frontend::FGraphLinter::IsReachableDownstream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphLinter.cpp, строка 61 · function

```
bool Metasound::Frontend::FGraphLinter::IsReachableDownstream(const INodeController & InFromNode,const INodeController & InToNode)
```

AST · строки 61–98

```
63 Объявляет — bool bIsReachable = false;
64 Объявляет — const FGuid ToNodeID = InToNode.GetID();
67 Вызывает FGraphLinter::DepthFirstTraversal(InFromNode, [&](const INodeController& Node) -> TSet<FGuid> { TSet<FGuid> Children; if (ToNodeID == Node.GetID()) { bIsReachable = true; } if (!bIsReachable) { // Only produce children if bIsReachbable is not set to avoid wasting CPU. if (Node.IsValid()) { TArray<FConstOutputHandle> NodeOutputs = Node.GetConstOutputs(); for (const FConstOutputHandle& Output : NodeOutputs) { TArray<FConstInputHandle> ConnectedInputs = Output->GetConstConnectedInputs(); for (const FConstInputHandle& Input : ConnectedInputs) { Children.Add(Input->GetOwningNode()->GetID()); } } } } return Children; })
97 Возвращает bIsReachable
```

<a id="sym-684552"></a>

## Metasound::Frontend::FGraphLinter::IsReachableDownstream::__anonc2c1c1120202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphLinter.cpp, строка 68 · function

```
TSet<FGuid> Metasound::Frontend::FGraphLinter::IsReachableDownstream::__anonc2c1c1120202(const INodeController& Node)
```

Лямбда AST · строки 68–95

```
67 Захват лямбды — [&]
69 Объявляет — TSet<FGuid> Children;
71 Если (ToNodeID == Node.GetID())
73   Записывает в bIsReachable значение true
76 Если (!bIsReachable)
79   Если (Node.IsValid())
81     Объявляет — TArray<FConstOutputHandle> NodeOutputs = Node.GetConstOutputs();
82     Перебор — for (const FConstOutputHandle& Output : NodeOutputs)
84       Объявляет — TArray<FConstInputHandle> ConnectedInputs = Output->GetConstConnectedInputs();
85       Перебор — for (const FConstInputHandle& Input : ConnectedInputs)
87         Вызывает Children.Add(Input->GetOwningNode()->GetID())
94 Возвращает Children
```

<a id="sym-684553"></a>

## Metasound::Frontend::FGraphLinter::IsReachableUpstream

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphLinter.cpp, строка 100 · function

```
bool Metasound::Frontend::FGraphLinter::IsReachableUpstream(const INodeController & InFromNode,const INodeController & InToNode)
```

Возвращает результат IsReachableDownstream с аргументами InToNode, InFromNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–105

```
104 Возвращает IsReachableDownstream(InToNode, InFromNode)
```

<a id="sym-684554"></a>

## Metasound::Frontend::FGraphLinter::DepthFirstTraversal

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendGraphLinter.cpp, строка 107 · function

```
void Metasound::Frontend::FGraphLinter::DepthFirstTraversal(const INodeController & Node,FDepthFirstVisitFunction Visit)
```

AST · строки 107–130

```
110 Объявляет — TArray<FGuid> Stack({Node.GetID()});
111 Объявляет — TSet<FGuid> Visited;
112 Объявляет — FConstGraphHandle Graph = Node.GetOwningGraph();
114 Цикл с условием — while (Stack.Num() > 0)
116   Объявляет — FGuid CurrentNodeID = Stack.Pop();
117   Если (Visited.Contains(CurrentNodeID))
120     Переходит к следующей итерации — continue;
123   Объявляет — FConstNodeHandle CurrentNode = Graph->GetNodeWithID(CurrentNodeID);
125   Объявляет — TArray<FGuid> Children = Visit(*CurrentNode).Array();
126   Вызывает Stack.Append(Children)
128   Вызывает Visited.Add(CurrentNodeID)
```

<a id="sym-684555"></a>

## Metasound::Frontend::FBaseInputController::FBaseInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 22 · function

```
Metasound::Frontend::FBaseInputController::FBaseInputController(const FBaseInputController::FInitParams & InParams)
```

AST · строки 22–29

```
23 Инициализирует — : ID(InParams.ID) , NodeVertexPtr(InParams.NodeVertexPtr) , ClassInputPtr(InParams.ClassInputPtr) , GraphPtr(InParams.GraphPtr) , OwningNode(InParams.OwningNode)
28 Пустое тело функции.
```

<a id="sym-684556"></a>

## Metasound::Frontend::FBaseInputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 31 · function

```
bool Metasound::Frontend::FBaseInputController::IsValid() const
```

AST · строки 31–34

```
33 Возвращает OwningNode->IsValid() && (nullptr != NodeVertexPtr.Get()) && (nullptr != GraphPtr.Get())
```

<a id="sym-684557"></a>

## Metasound::Frontend::FBaseInputController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 36 · function

```
FGuid Metasound::Frontend::FBaseInputController::GetID() const
```

AST · строки 36–39

```
38 Возвращает ID
```

<a id="sym-684558"></a>

## Metasound::Frontend::FBaseInputController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 41 · function

```
const FName & Metasound::Frontend::FBaseInputController::GetDataType() const
```

Границы Ctags · строки 41–49

```
43 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
45   Возвращает Vertex->TypeName
48 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684559"></a>

## Metasound::Frontend::FBaseInputController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 51 · function

```
const FVertexName & Metasound::Frontend::FBaseInputController::GetName() const
```

Границы Ctags · строки 51–59

```
53 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
55   Возвращает Vertex->Name
58 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684560"></a>

## Metasound::Frontend::FBaseInputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 61 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FBaseInputController::GetVertexAccessType() const
```

AST с фрагментами · строки 61–100

```
63 Объявляет — EMetasoundFrontendVertexAccessType AccessType = EMetasoundFrontendVertexAccessType::Unset;
64 Объявляет — bool bIsRerouted = false;
66 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Frontend::IterateReroutedInputs(AsShared(), [this, &bIsRerouted, &AccessType](const FConstInputHandle& ReroutedInput) { bIsRerouted = true; if (AccessType != EMetasoundFrontendVertexAccessType::Value) { if (ReroutedInput->IsValid()) { // If ReroutedInput is top-level controller, iterator function is returning self, so just report if set to value. if (ReroutedInput->GetID() == GetID() && ReroutedInput->GetOwningNodeID() == GetOwningNodeID()) { if (const FMetasoundFrontendClassVertex* ClassInput = ClassInputPtr.Get()) { AccessType = ClassInput->AccessType; return; } // Likely template node with no set class input interface, so valid to return unset AccessType = EMetasoundFrontendVertexAccessType::Unset; return; } const EMetasoundFrontendVertexAccessType RerouteAccessType = ReroutedInput->GetVertexAccessType(); if (RerouteAccessType == EMetasoundFrontendVertexAccessType::Value) { AccessType = RerouteAccessType; } } } });
97 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bIsRerouted ? AccessType : EMetasoundFrontendVertexAccessType::Reference;
```

<a id="sym-684561"></a>

## Metasound::Frontend::FBaseInputController::GetVertexAccessType::__anon7ae3ad660102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 68 · function

```
Metasound::Frontend::FBaseInputController::GetVertexAccessType::__anon7ae3ad660102(const FConstInputHandle& ReroutedInput)
```

Лямбда AST · строки 68–96

```
67 Захват лямбды — [this, &bIsRerouted, &AccessType]
69 Записывает в bIsRerouted значение true
71 Если (AccessType != EMetasoundFrontendVertexAccessType::Value)
73   Если (ReroutedInput->IsValid())
76     Если (ReroutedInput->GetID() == GetID() && ReroutedInput->GetOwningNodeID() == GetOwningNodeID())
78       Если (const FMetasoundFrontendClassVertex* ClassInput = ClassInputPtr.Get())
80         Записывает в AccessType значение ClassInput->AccessType
81         Завершает вызов без значения
85       Записывает в AccessType значение EMetasoundFrontendVertexAccessType::Unset
86       Завершает вызов без значения
89     Объявляет — const EMetasoundFrontendVertexAccessType RerouteAccessType = ReroutedInput->GetVertexAccessType();
90     Если (RerouteAccessType == EMetasoundFrontendVertexAccessType::Value)
92       Записывает в AccessType значение RerouteAccessType
```

<a id="sym-684562"></a>

## Metasound::Frontend::FBaseInputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 103 · function

```
FText Metasound::Frontend::FBaseInputController::GetDisplayName() const
```

AST · строки 103–111

```
105 Если (const FMetasoundFrontendClassInput* ClassInput = ClassInputPtr.Get())
107   Возвращает ClassInput->Metadata.GetDisplayName()
110 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684563"></a>

## Metasound::Frontend::FBaseInputController::ClearLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 114 · function

```
bool Metasound::Frontend::FBaseInputController::ClearLiteral()
```

AST · строки 114–122

```
116 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
118   Вызывает OwningNode->ClearInputLiteral(Vertex->VertexID)
121 Возвращает false
```

<a id="sym-684564"></a>

## Metasound::Frontend::FBaseInputController::GetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 124 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FBaseInputController::GetLiteral() const
```

AST · строки 124–132

```
126 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
128   Возвращает OwningNode->GetInputLiteral(Vertex->VertexID)
131 Возвращает nullptr
```

<a id="sym-684565"></a>

## Metasound::Frontend::FBaseInputController::SetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 134 · function

```
void Metasound::Frontend::FBaseInputController::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 134–140

```
136 Если (const FMetasoundFrontendVertex* Vertex = NodeVertexPtr.Get())
138   Вызывает OwningNode->SetInputLiteral(FMetasoundFrontendVertexLiteral { Vertex->VertexID, InLiteral })
```

<a id="sym-684566"></a>

## Metasound::Frontend::FBaseInputController::GetClassDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 142 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FBaseInputController::GetClassDefaultLiteral() const
```

AST · строки 142–149

```
144 Если (const FMetasoundFrontendClassInput* ClassInput = ClassInputPtr.Get())
146   Возвращает ClassInput->FindConstDefault(Frontend::DefaultPageID)
148 Возвращает nullptr
```

<a id="sym-684567"></a>

## Metasound::Frontend::FBaseInputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 152 · function

```
const FText & Metasound::Frontend::FBaseInputController::GetTooltip() const
```

Границы Ctags · строки 152–160

```
154 Если (const FMetasoundFrontendClassInput* ClassInput = ClassInputPtr.Get())
156   Возвращает ClassInput->Metadata.GetDescription()
159 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684568"></a>

## Metasound::Frontend::FBaseInputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 162 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FBaseInputController::GetMetadata() const
```

Границы Ctags · строки 162–170

```
164 Если (const FMetasoundFrontendClassInput* ClassInput = ClassInputPtr.Get())
166   Возвращает ClassInput->Metadata
169 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-684569"></a>

## Metasound::Frontend::FBaseInputController::IsConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 173 · function

```
bool Metasound::Frontend::FBaseInputController::IsConnected() const
```

AST · строки 173–176

```
175 Возвращает (nullptr != FindEdge())
```

<a id="sym-684570"></a>

## Metasound::Frontend::FBaseInputController::GetOwningNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 178 · function

```
FGuid Metasound::Frontend::FBaseInputController::GetOwningNodeID() const
```

Возвращает результат OwningNode->GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает OwningNode->GetID()
```

<a id="sym-684571"></a>

## Metasound::Frontend::FBaseInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 183 · function

```
FNodeHandle Metasound::Frontend::FBaseInputController::GetOwningNode()
```

AST · строки 183–186

```
185 Возвращает OwningNode
```

<a id="sym-684572"></a>

## Metasound::Frontend::FBaseInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 188 · function

```
FConstNodeHandle Metasound::Frontend::FBaseInputController::GetOwningNode() const
```

AST · строки 188–191

```
190 Возвращает OwningNode
```

<a id="sym-684573"></a>

## Metasound::Frontend::FBaseInputController::GetConnectedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 193 · function

```
FOutputHandle Metasound::Frontend::FBaseInputController::GetConnectedOutput()
```

AST · строки 193–204

```
195 Если (const FMetasoundFrontendEdge* Edge = FindEdge())
198   Объявляет — FGraphHandle Graph = OwningNode->GetOwningGraph();
199   Объявляет — FNodeHandle OutputNode = Graph->GetNodeWithID(Edge->FromNodeID);
200   Возвращает OutputNode->GetOutputWithID(Edge->FromVertexID)
203 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684574"></a>

## Metasound::Frontend::FBaseInputController::GetConnectedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 206 · function

```
FConstOutputHandle Metasound::Frontend::FBaseInputController::GetConnectedOutput() const
```

AST · строки 206–217

```
208 Если (const FMetasoundFrontendEdge* Edge = FindEdge())
211   Объявляет — FConstGraphHandle Graph = OwningNode->GetOwningGraph();
212   Объявляет — FConstNodeHandle OutputNode = Graph->GetNodeWithID(Edge->FromNodeID);
213   Возвращает OutputNode->GetOutputWithID(Edge->FromVertexID)
216 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684575"></a>

## Metasound::Frontend::FBaseInputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 219 · function

```
bool Metasound::Frontend::FBaseInputController::IsConnectionUserModifiable() const
```

AST · строки 219–233

```
221 Объявляет — FConstNodeHandle Owner = GetOwningNode();
222 Если (Owner->GetClassMetadata().GetType() == EMetasoundFrontendClassType::Template)
224   Объявляет — const FNodeRegistryKey Key(GetOwningNode()->GetClassMetadata());
225   Объявляет — const INodeTemplate* Template = INodeTemplateRegistry::Get().FindTemplate(Key);
226   Если (ensure(Template))
228     Возвращает Template->IsInputConnectionUserModifiable()
232 Возвращает true
```

<a id="sym-684576"></a>

## Metasound::Frontend::FBaseInputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 235 · function

```
FConnectability Metasound::Frontend::FBaseInputController::CanConnectTo(const IOutputController & InController) const
```

AST · строки 235–283

```
237 Объявляет — FConnectability OutConnectability;
238 Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::No
239 Записывает в OutConnectability.Reason значение FConnectability::EReason::None
241 Объявляет — const FName& DataType = GetDataType();
242 Объявляет — const FName& OtherDataType = InController.GetDataType();
244 Если (DataType == Invalid::GetInvalidName())
246   Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::No
247   Записывает в OutConnectability.Reason значение FConnectability::EReason::IncompatibleDataTypes
249 Иначе
249   Если (!FMetasoundFrontendClassVertex::CanConnectVertexAccessTypes(InController.GetVertexAccessType(), GetVertexAccessType()))
251     Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::No
252     Записывает в OutConnectability.Reason значение FConnectability::EReason::IncompatibleAccessTypes
254   Иначе
254     Если (IsCastable(OtherDataType, DataType))
257       Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::Yes
258       Записывает в OutConnectability.Reason значение FConnectability::EReason::None
260     Иначе
264       Записывает в OutConnectability.PossibleConverterNodeClasses значение FRegistry::Get()->GetPossibleConverterNodes(OtherDataType, DataType)
266       Если (OutConnectability.PossibleConverterNodeClasses.Num() > 0)
268         Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::YesWithConverterNode
273 Если (FConnectability::EConnectable::No != OutConnectability.Connectable)
275   Если (FGraphLinter::DoesConnectionCauseLoop(*this, InController))
277     Записывает в OutConnectability.Connectable значение FConnectability::EConnectable::No
278     Записывает в OutConnectability.Reason значение FConnectability::EReason::CausesLoop
282 Возвращает OutConnectability
```

<a id="sym-684577"></a>

## Metasound::Frontend::FBaseInputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 285 · function

```
bool Metasound::Frontend::FBaseInputController::Connect(IOutputController & InController)
```

AST · строки 285–331

```
287 Объявляет — const FName& DataType = GetDataType();
288 Объявляет — const FName& OtherDataType = InController.GetDataType();
290 Если (DataType == Invalid::GetInvalidName())
292   Возвращает false
296 Если (FMetasoundFrontendGraph* Graph = GraphPtr.Get())
298   Если (IsCastable(OtherDataType, DataType))
300     Если (FMetasoundFrontendClassVertex::CanConnectVertexAccessTypes(InController.GetVertexAccessType(), GetVertexAccessType()))
303       Объявляет — FMetasoundFrontendEdge* Edge = FindEdge();
305       Если (!Edge)
307         Записывает в Edge значение &Graph->Edges.AddDefaulted_GetRef()
308         Записывает в Edge->ToNodeID значение GetOwningNodeID()
309         Записывает в Edge->ToVertexID значение GetID()
312       Записывает в Edge->FromNodeID значение InController.GetOwningNodeID()
313       Записывает в Edge->FromVertexID значение InController.GetID()
315       Вызывает ClearConnectedObjectLiterals()
317       Возвращает true
319     Иначе
321       Вызывает UE_LOGF(LogMetaSound, Error, "Cannot connect incompatible vertex access types (Input)%ls and (Output)%ls.", LexToString(GetVertexAccessType()), LexToString(InController.GetVertexAccessType()))
324   Иначе
326     Вызывает UE_LOGF(LogMetaSound, Error, "Cannot connect incompatible data types %ls and %ls.", *DataType.ToString(), *OtherDataType.ToString())
330 Возвращает false
```

<a id="sym-684578"></a>

## Metasound::Frontend::FBaseInputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 333 · function

```
bool Metasound::Frontend::FBaseInputController::ConnectWithConverterNode(IOutputController & InController,const FConverterNodeInfo & InConverterInfo)
```

AST · строки 333–362

```
335 Объявляет — FGraphHandle OwningGraph = OwningNode->GetOwningGraph();
338 Объявляет — FNodeHandle ConverterNode = OwningGraph->AddNode(InConverterInfo.NodeKey);
340 Объявляет — FInputHandle ConverterInput = ConverterNode->GetInputWithVertexName(InConverterInfo.PreferredConverterInputPin);
341 Объявляет — FOutputHandle ConverterOutput = ConverterNode->GetOutputWithVertexName(InConverterInfo.PreferredConverterOutputPin);
343 Если (!ConverterInput->IsValid())
345   Вызывает UE_LOGF(LogMetaSound, Warning, "Converter node [Name: %ls] does not support preferred input vertex [Vertex: %ls]", *ConverterNode->GetNodeName().ToString(), *InConverterInfo.PreferredConverterInputPin.ToString())
346   Возвращает false
349 Если (!ConverterOutput->IsValid())
351   Вызывает UE_LOGF(LogMetaSound, Warning, "Converter node [Name: %ls] does not support preferred output vertex [Vertex: %ls]", *ConverterNode->GetNodeName().ToString(), *InConverterInfo.PreferredConverterOutputPin.ToString())
352   Возвращает false
356 Если (ConverterInput->Connect(InController) && Connect(*ConverterOutput))
358   Возвращает true
361 Возвращает false
```

<a id="sym-684579"></a>

## Metasound::Frontend::FBaseInputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 364 · function

```
bool Metasound::Frontend::FBaseInputController::Disconnect(IOutputController & InController)
```

AST · строки 364–392

```
366 Если (FMetasoundFrontendGraph* Graph = GraphPtr.Get())
368   Объявляет — FGuid FromNodeID = InController.GetOwningNodeID();
369   Объявляет — FGuid FromVertexID = InController.GetID();
370   Объявляет — FGuid ToNodeID = GetOwningNodeID();
371   Объявляет — FGuid ToVertexID = GetID();
373   Объявляет — auto IsMatchingEdge = [&](const FMetasoundFrontendEdge& Edge) { return (Edge.FromNodeID == FromNodeID) && (Edge.FromVertexID == FromVertexID) && (Edge.ToNodeID == ToNodeID) && (Edge.ToVertexID == ToVertexID); };
378   Объявляет — const int32 NumRemoved = Graph->Edges.RemoveAllSwap(IsMatchingEdge);
380   Ветка препроцессора — #if WITH_EDITOR
381     Объявляет — auto IsMatchingStyle = [&](const FMetasoundFrontendEdgeStyle& EdgeStyle) { return EdgeStyle.NodeID == FromNodeID && InController.GetName() == EdgeStyle.OutputName; };
385     Вызывает Graph->Style.EdgeStyles.RemoveAllSwap(IsMatchingStyle)
388   Возвращает NumRemoved > 0
391 Возвращает false
```

<a id="sym-684580"></a>

## Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660202

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 374 · function

```
Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660202(const FMetasoundFrontendEdge& Edge)
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [&]
375 Возвращает (Edge.FromNodeID == FromNodeID) && (Edge.FromVertexID == FromVertexID) && (Edge.ToNodeID == ToNodeID) && (Edge.ToVertexID == ToVertexID)
```

<a id="sym-684581"></a>

## Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660302

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 382 · function

```
Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660302(const FMetasoundFrontendEdgeStyle& EdgeStyle)
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [&]
383 Возвращает EdgeStyle.NodeID == FromNodeID && InController.GetName() == EdgeStyle.OutputName
```

<a id="sym-684582"></a>

## Metasound::Frontend::FBaseInputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 394 · function

```
bool Metasound::Frontend::FBaseInputController::Disconnect()
```

AST · строки 394–419

```
396 Если (FMetasoundFrontendGraph* Graph = GraphPtr.Get())
398   Объявляет — const FGuid NodeID = GetOwningNodeID();
400   Ветка препроцессора — #if WITH_EDITORONLY_DATA
402     Объявляет — const FName OutputName = GetConnectedOutput()->GetName();
403     Объявляет — auto IsStyleForThisNode = [&](const FMetasoundFrontendEdgeStyle& EdgeStyle) { return EdgeStyle.NodeID == NodeID && OutputName == EdgeStyle.OutputName; };
404     Вызывает Graph->Style.EdgeStyles.RemoveAllSwap(IsStyleForThisNode)
408   Объявляет — FGuid VertexID = GetID();
410   Объявляет — auto EdgeHasMatchingDestination = [&](const FMetasoundFrontendEdge& Edge) { return (Edge.ToNodeID == NodeID) && (Edge.ToVertexID == VertexID); };
414   Объявляет — const int32 NumRemoved = Graph->Edges.RemoveAllSwap(EdgeHasMatchingDestination);
415   Возвращает NumRemoved > 0
418 Возвращает false
```

<a id="sym-684583"></a>

## Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660402

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 403 · function

```
Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660402(const FMetasoundFrontendEdgeStyle& EdgeStyle)
```

Лямбда AST · строки 403–403

```
403 Захват лямбды — [&]
403 Возвращает EdgeStyle.NodeID == NodeID && OutputName == EdgeStyle.OutputName
```

<a id="sym-684584"></a>

## Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660502

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 411 · function

```
Metasound::Frontend::FBaseInputController::Disconnect::__anon7ae3ad660502(const FMetasoundFrontendEdge& Edge)
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [&]
412 Возвращает (Edge.ToNodeID == NodeID) && (Edge.ToVertexID == VertexID)
```

<a id="sym-684585"></a>

## Metasound::Frontend::FBaseInputController::ClearConnectedObjectLiterals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 421 · function

```
void Metasound::Frontend::FBaseInputController::ClearConnectedObjectLiterals()
```

AST · строки 421–434

```
423 Объявляет — FDataTypeRegistryInfo DataTypeInfo;
424 Если (IsConnected())
426   Если (IDataTypeRegistry::Get().GetDataTypeInfo(GetDataType(), DataTypeInfo))
428     Если (DataTypeInfo.IsDataTypeProxyParsable())
430       Вызывает ClearLiteral()
```

<a id="sym-684586"></a>

## Metasound::Frontend::FBaseInputController::FindEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 436 · function

```
const FMetasoundFrontendEdge * Metasound::Frontend::FBaseInputController::FindEdge() const
```

AST · строки 436–452

```
438 Если (const FMetasoundFrontendGraph* Graph = GraphPtr.Get())
440   Объявляет — const FGuid NodeID = GetOwningNodeID();
441   Объявляет — FGuid VertexID = GetID();
443   Объявляет — auto EdgeHasMatchingDestination = [&](const FMetasoundFrontendEdge& Edge) { return (Edge.ToNodeID == NodeID) && (Edge.ToVertexID == VertexID); };
448   Возвращает Graph->Edges.FindByPredicate(EdgeHasMatchingDestination)
451 Возвращает nullptr
```

<a id="sym-684587"></a>

## Metasound::Frontend::FBaseInputController::FindEdge::__anon7ae3ad660602

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 444 · function

```
Metasound::Frontend::FBaseInputController::FindEdge::__anon7ae3ad660602(const FMetasoundFrontendEdge& Edge)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [&]
445 Возвращает (Edge.ToNodeID == NodeID) && (Edge.ToVertexID == VertexID)
```

<a id="sym-684588"></a>

## Metasound::Frontend::FBaseInputController::FindEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 454 · function

```
FMetasoundFrontendEdge * Metasound::Frontend::FBaseInputController::FindEdge()
```

AST · строки 454–470

```
456 Если (FMetasoundFrontendGraph* Graph = GraphPtr.Get())
458   Объявляет — const FGuid NodeID = GetOwningNodeID();
459   Объявляет — FGuid VertexID = GetID();
461   Объявляет — auto EdgeHasMatchingDestination = [&](const FMetasoundFrontendEdge& Edge) { return (Edge.ToNodeID == NodeID) && (Edge.ToVertexID == VertexID); };
466   Возвращает Graph->Edges.FindByPredicate(EdgeHasMatchingDestination)
469 Возвращает nullptr
```

<a id="sym-684589"></a>

## Metasound::Frontend::FBaseInputController::FindEdge::__anon7ae3ad660702

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 462 · function

```
Metasound::Frontend::FBaseInputController::FindEdge::__anon7ae3ad660702(const FMetasoundFrontendEdge& Edge)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [&]
463 Возвращает (Edge.ToNodeID == NodeID) && (Edge.ToVertexID == VertexID)
```

<a id="sym-684590"></a>

## Metasound::Frontend::FBaseInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 472 · function

```
FDocumentAccess Metasound::Frontend::FBaseInputController::ShareAccess()
```

AST · строки 472–482

```
474 Объявляет — FDocumentAccess Access;
476 Записывает в Access.ConstVertex значение NodeVertexPtr
477 Записывает в Access.ConstClassInput значение ClassInputPtr
478 Записывает в Access.Graph значение GraphPtr
479 Записывает в Access.ConstGraph значение GraphPtr
481 Возвращает Access
```

<a id="sym-684591"></a>

## Metasound::Frontend::FBaseInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 484 · function

```
FConstDocumentAccess Metasound::Frontend::FBaseInputController::ShareAccess() const
```

AST · строки 484–493

```
486 Объявляет — FConstDocumentAccess Access;
488 Записывает в Access.ConstVertex значение NodeVertexPtr
489 Записывает в Access.ConstClassInput значение ClassInputPtr
490 Записывает в Access.ConstGraph значение GraphPtr
492 Возвращает Access
```

<a id="sym-684592"></a>

## Metasound::Frontend::FOutputNodeInputController::FOutputNodeInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 498 · function

```
Metasound::Frontend::FOutputNodeInputController::FOutputNodeInputController(const FOutputNodeInputController::FInitParams & InParams)
```

AST · строки 498–502

```
499 Инициализирует — : FBaseInputController({InParams.ID, InParams.NodeVertexPtr, InParams.ClassInputPtr, InParams.GraphPtr, InParams.OwningNode}) , OwningGraphClassOutputPtr(InParams.OwningGraphClassOutputPtr)
501 Пустое тело функции.
```

<a id="sym-684593"></a>

## Metasound::Frontend::FOutputNodeInputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 504 · function

```
bool Metasound::Frontend::FOutputNodeInputController::IsValid() const
```

AST · строки 504–507

```
506 Возвращает FBaseInputController::IsValid() && (nullptr != OwningGraphClassOutputPtr.Get())
```

<a id="sym-684594"></a>

## Metasound::Frontend::FOutputNodeInputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 510 · function

```
FText Metasound::Frontend::FOutputNodeInputController::GetDisplayName() const
```

AST · строки 510–528

```
512 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
514   Если (const FMetasoundFrontendClassInput* ClassInput = ClassInputPtr.Get())
518     Записывает в CachedDisplayName значение FText::Format(LOCTEXT("OutputNodeInputControllerFormat", "{1} {0}"), OwningOutput->Metadata.GetDisplayName(), ClassInput->Metadata.GetDisplayName())
520   Иначе
523     Записывает в CachedDisplayName значение OwningOutput->Metadata.GetDisplayName()
527 Возвращает CachedDisplayName
```

<a id="sym-684595"></a>

## Metasound::Frontend::FOutputNodeInputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 530 · function

```
const FText & Metasound::Frontend::FOutputNodeInputController::GetTooltip() const
```

Границы Ctags · строки 530–538

```
532 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
534   Возвращает OwningOutput->Metadata.GetDescription()
537 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684596"></a>

## Metasound::Frontend::FOutputNodeInputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 540 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FOutputNodeInputController::GetMetadata() const
```

Границы Ctags · строки 540–548

```
542 Если (const FMetasoundFrontendClassOutput* OwningOutput = OwningGraphClassOutputPtr.Get())
544   Возвращает OwningOutput->Metadata
547 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-684597"></a>

## Metasound::Frontend::FOutputNodeInputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 551 · function

```
void Metasound::Frontend::FOutputNodeInputController::SetName(const FVertexName & InName)
```

AST · строки 551–557

```
553 Если (FMetasoundFrontendVertex* Vertex = ConstCastAccessPtr<FVertexAccessPtr>(NodeVertexPtr).Get())
555   Записывает в Vertex->Name значение InName
```

<a id="sym-684598"></a>

## Metasound::Frontend::FOutputNodeInputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 559 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FOutputNodeInputController::GetVertexAccessType() const
```

AST · строки 559–562

```
561 Возвращает OwningGraphClassOutputPtr.Get()->AccessType
```

<a id="sym-684599"></a>

## Metasound::Frontend::FOutputNodeInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 564 · function

```
FDocumentAccess Metasound::Frontend::FOutputNodeInputController::ShareAccess()
```

AST · строки 564–571

```
566 Объявляет — FDocumentAccess Access = FBaseInputController::ShareAccess();
568 Записывает в Access.ConstClassOutput значение OwningGraphClassOutputPtr
570 Возвращает Access
```

<a id="sym-684600"></a>

## Metasound::Frontend::FOutputNodeInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 573 · function

```
FConstDocumentAccess Metasound::Frontend::FOutputNodeInputController::ShareAccess() const
```

AST · строки 573–580

```
575 Объявляет — FConstDocumentAccess Access = FBaseInputController::ShareAccess();
577 Записывает в Access.ConstClassOutput значение OwningGraphClassOutputPtr
579 Возвращает Access
```

<a id="sym-684601"></a>

## Metasound::Frontend::FInputNodeInputController::FInputNodeInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 586 · function

```
Metasound::Frontend::FInputNodeInputController::FInputNodeInputController(const FInputNodeInputController::FInitParams & InParams)
```

AST · строки 586–590

```
587 Инициализирует — : FBaseInputController({InParams.ID, InParams.NodeVertexPtr, InParams.ClassInputPtr, InParams.GraphPtr, InParams.OwningNode}) , OwningGraphClassInputPtr(InParams.OwningGraphClassInputPtr)
589 Пустое тело функции.
```

<a id="sym-684602"></a>

## Metasound::Frontend::FInputNodeInputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 592 · function

```
bool Metasound::Frontend::FInputNodeInputController::IsValid() const
```

AST · строки 592–595

```
594 Возвращает FBaseInputController::IsValid() && (nullptr != OwningGraphClassInputPtr.Get())
```

<a id="sym-684603"></a>

## Metasound::Frontend::FInputNodeInputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 598 · function

```
FText Metasound::Frontend::FInputNodeInputController::GetDisplayName() const
```

AST · строки 598–606

```
600 Если (const FMetasoundFrontendClassInput* OwningInput = OwningGraphClassInputPtr.Get())
602   Возвращает OwningInput->Metadata.GetDisplayName()
605 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684604"></a>

## Metasound::Frontend::FInputNodeInputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 608 · function

```
const FText & Metasound::Frontend::FInputNodeInputController::GetTooltip() const
```

Границы Ctags · строки 608–616

```
610 Если (const FMetasoundFrontendClassInput* OwningInput = OwningGraphClassInputPtr.Get())
612   Возвращает OwningInput->Metadata.GetDescription()
615 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684605"></a>

## Metasound::Frontend::FInputNodeInputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 618 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FInputNodeInputController::GetMetadata() const
```

Границы Ctags · строки 618–626

```
620 Если (const FMetasoundFrontendClassInput* OwningInput = OwningGraphClassInputPtr.Get())
622   Возвращает OwningInput->Metadata
625 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-684606"></a>

## Metasound::Frontend::FInputNodeInputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 629 · function

```
void Metasound::Frontend::FInputNodeInputController::SetName(const FVertexName & InName)
```

AST · строки 629–635

```
631 Если (FMetasoundFrontendVertex* Vertex = ConstCastAccessPtr<FVertexAccessPtr>(NodeVertexPtr).Get())
633   Записывает в Vertex->Name значение InName
```

<a id="sym-684607"></a>

## Metasound::Frontend::FInputNodeInputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 637 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeInputController::GetVertexAccessType() const
```

AST · строки 637–640

```
639 Возвращает OwningGraphClassInputPtr.Get()->AccessType
```

<a id="sym-684608"></a>

## Metasound::Frontend::FInputNodeInputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 642 · function

```
bool Metasound::Frontend::FInputNodeInputController::IsConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 642–647

```
646 Возвращает false
```

<a id="sym-684609"></a>

## Metasound::Frontend::FInputNodeInputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 649 · function

```
FConnectability Metasound::Frontend::FInputNodeInputController::CanConnectTo(const IOutputController & InController) const
```

AST · строки 649–653

```
651 Объявляет — static const FConnectability Connectability = {FConnectability::EConnectable::No};
652 Возвращает Connectability
```

<a id="sym-684610"></a>

## Metasound::Frontend::FInputNodeInputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 655 · function

```
bool Metasound::Frontend::FInputNodeInputController::Connect(IOutputController & InController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 655–658

```
657 Возвращает false
```

<a id="sym-684611"></a>

## Metasound::Frontend::FInputNodeInputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 660 · function

```
bool Metasound::Frontend::FInputNodeInputController::ConnectWithConverterNode(IOutputController & InController,const FConverterNodeInfo & InNodeClassName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 660–663

```
662 Возвращает false
```

<a id="sym-684612"></a>

## Metasound::Frontend::FVariableInputController::FVariableInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 666 · function

```
Metasound::Frontend::FVariableInputController::FVariableInputController(const FInitParams & InParams)
```

AST · строки 666–669

```
667 Инициализирует — : FBaseInputController(InParams)
668 Пустое тело функции.
```

<a id="sym-684613"></a>

## Metasound::Frontend::FVariableInputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.cpp, строка 671 · function

```
bool Metasound::Frontend::FVariableInputController::IsConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 671–676

```
675 Возвращает false
```

<a id="sym-684614"></a>

## Metasound::Frontend::FBaseInputController::FBaseInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 33 · prototype

```
Metasound::Frontend::FBaseInputController::FBaseInputController(const FInitParams & InParams)
```

Комментарий исходника

```
Construct the input controller base.
```

<a id="sym-684615"></a>

## Metasound::Frontend::FBaseInputController::~FBaseInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 35 · prototype

```
Metasound::Frontend::FBaseInputController::~FBaseInputController()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684616"></a>

## Metasound::Frontend::FBaseInputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 37 · prototype

```
bool Metasound::Frontend::FBaseInputController::IsValid() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684556)

<a id="sym-684617"></a>

## Metasound::Frontend::FBaseInputController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 39 · prototype

```
FGuid Metasound::Frontend::FBaseInputController::GetID() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684557)

<a id="sym-684618"></a>

## Metasound::Frontend::FBaseInputController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 40 · prototype

```
const FName & Metasound::Frontend::FBaseInputController::GetDataType() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684558)

<a id="sym-684619"></a>

## Metasound::Frontend::FBaseInputController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 41 · prototype

```
const FVertexName & Metasound::Frontend::FBaseInputController::GetName() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684559)

<a id="sym-684620"></a>

## Metasound::Frontend::FBaseInputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 42 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FBaseInputController::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684560)

<a id="sym-684621"></a>

## Metasound::Frontend::FBaseInputController::ClearLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 43 · prototype

```
bool Metasound::Frontend::FBaseInputController::ClearLiteral()
```

[Разбор связанной реализации](symbols-0685.md#sym-684563)

<a id="sym-684622"></a>

## Metasound::Frontend::FBaseInputController::GetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 44 · prototype

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FBaseInputController::GetLiteral() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684564)

<a id="sym-684623"></a>

## Metasound::Frontend::FBaseInputController::SetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 45 · prototype

```
void Metasound::Frontend::FBaseInputController::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0685.md#sym-684565)

<a id="sym-684624"></a>

## Metasound::Frontend::FBaseInputController::GetClassDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 47 · prototype

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FBaseInputController::GetClassDefaultLiteral() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684566)

<a id="sym-684625"></a>

## Metasound::Frontend::FBaseInputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 51 · function

```
void Metasound::Frontend::FBaseInputController::SetName(const FVertexName & InName)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает checkNoEntry()
```

<a id="sym-684626"></a>

## Metasound::Frontend::FBaseInputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 54 · prototype

```
FText Metasound::Frontend::FBaseInputController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684562)

<a id="sym-684627"></a>

## Metasound::Frontend::FBaseInputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 55 · prototype

```
const FText & Metasound::Frontend::FBaseInputController::GetTooltip() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684567)

<a id="sym-684628"></a>

## Metasound::Frontend::FBaseInputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 58 · prototype

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FBaseInputController::GetMetadata() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684568)

Комментарий исходника

```
Input metadata
```

<a id="sym-684629"></a>

## Metasound::Frontend::FBaseInputController::GetOwningNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 62 · prototype

```
FGuid Metasound::Frontend::FBaseInputController::GetOwningNodeID() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684570)

Комментарий исходника

```
Owning node info
```

<a id="sym-684630"></a>

## Metasound::Frontend::FBaseInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 63 · prototype

```
FNodeHandle Metasound::Frontend::FBaseInputController::GetOwningNode()
```

[Разбор связанной реализации](symbols-0685.md#sym-684571)

<a id="sym-684631"></a>

## Metasound::Frontend::FBaseInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 64 · prototype

```
FConstNodeHandle Metasound::Frontend::FBaseInputController::GetOwningNode() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684572)

<a id="sym-684632"></a>

## Metasound::Frontend::FBaseInputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 67 · prototype

```
bool Metasound::Frontend::FBaseInputController::IsConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684575)

Комментарий исходника

```
Connection info
```

<a id="sym-684633"></a>

## Metasound::Frontend::FBaseInputController::IsConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 68 · prototype

```
bool Metasound::Frontend::FBaseInputController::IsConnected() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684569)

<a id="sym-684634"></a>

## Metasound::Frontend::FBaseInputController::GetConnectedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 69 · prototype

```
FOutputHandle Metasound::Frontend::FBaseInputController::GetConnectedOutput()
```

[Разбор связанной реализации](symbols-0685.md#sym-684573)

<a id="sym-684635"></a>

## Metasound::Frontend::FBaseInputController::GetConnectedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 70 · prototype

```
FConstOutputHandle Metasound::Frontend::FBaseInputController::GetConnectedOutput() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684574)

<a id="sym-684636"></a>

## Metasound::Frontend::FBaseInputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 72 · prototype

```
FConnectability Metasound::Frontend::FBaseInputController::CanConnectTo(const IOutputController & InController) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684576)

<a id="sym-684637"></a>

## Metasound::Frontend::FBaseInputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 73 · prototype

```
bool Metasound::Frontend::FBaseInputController::Connect(IOutputController & InController)
```

[Разбор связанной реализации](symbols-0685.md#sym-684577)

<a id="sym-684638"></a>

## Metasound::Frontend::FBaseInputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 76 · prototype

```
bool Metasound::Frontend::FBaseInputController::ConnectWithConverterNode(IOutputController & InController,const FConverterNodeInfo & InNodeClassName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684578)

Комментарий исходника

```
Connection controls.
```

<a id="sym-684639"></a>

## Metasound::Frontend::FBaseInputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 78 · prototype

```
bool Metasound::Frontend::FBaseInputController::Disconnect(IOutputController & InController)
```

[Разбор связанной реализации](symbols-0685.md#sym-684579)

<a id="sym-684640"></a>

## Metasound::Frontend::FBaseInputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 79 · prototype

```
bool Metasound::Frontend::FBaseInputController::Disconnect()
```

[Разбор связанной реализации](symbols-0685.md#sym-684582)

<a id="sym-684641"></a>

## Metasound::Frontend::FBaseInputController::ClearConnectedObjectLiterals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 81 · prototype

```
void Metasound::Frontend::FBaseInputController::ClearConnectedObjectLiterals()
```

[Разбор связанной реализации](symbols-0685.md#sym-684585)

<a id="sym-684642"></a>

## Metasound::Frontend::FBaseInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 86 · prototype

```
FDocumentAccess Metasound::Frontend::FBaseInputController::ShareAccess()
```

[Разбор связанной реализации](symbols-0685.md#sym-684590)

<a id="sym-684643"></a>

## Metasound::Frontend::FBaseInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 87 · prototype

```
FConstDocumentAccess Metasound::Frontend::FBaseInputController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684591)

<a id="sym-684644"></a>

## Metasound::Frontend::FBaseInputController::FindEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 89 · prototype

```
const FMetasoundFrontendEdge * Metasound::Frontend::FBaseInputController::FindEdge() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684586)

<a id="sym-684645"></a>

## Metasound::Frontend::FBaseInputController::FindEdge

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 90 · prototype

```
FMetasoundFrontendEdge * Metasound::Frontend::FBaseInputController::FindEdge()
```

[Разбор связанной реализации](symbols-0685.md#sym-684588)

<a id="sym-684646"></a>

## Metasound::Frontend::FOutputNodeInputController::FOutputNodeInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 120 · prototype

```
Metasound::Frontend::FOutputNodeInputController::FOutputNodeInputController(const FInitParams & InParams)
```

Комментарий исходника

```
Constructs the input controller.
```

<a id="sym-684647"></a>

## Metasound::Frontend::FOutputNodeInputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 122 · prototype

```
bool Metasound::Frontend::FOutputNodeInputController::IsValid() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684593)

<a id="sym-684648"></a>

## Metasound::Frontend::FOutputNodeInputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 125 · prototype

```
FText Metasound::Frontend::FOutputNodeInputController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684594)

<a id="sym-684649"></a>

## Metasound::Frontend::FOutputNodeInputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 126 · prototype

```
const FText & Metasound::Frontend::FOutputNodeInputController::GetTooltip() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684595)

<a id="sym-684650"></a>

## Metasound::Frontend::FOutputNodeInputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 129 · prototype

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FOutputNodeInputController::GetMetadata() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684596)

Комментарий исходника

```
Input metadata
```

<a id="sym-684651"></a>

## Metasound::Frontend::FOutputNodeInputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 132 · prototype

```
void Metasound::Frontend::FOutputNodeInputController::SetName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684597)

<a id="sym-684652"></a>

## Metasound::Frontend::FOutputNodeInputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 133 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FOutputNodeInputController::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684598)

<a id="sym-684653"></a>

## Metasound::Frontend::FOutputNodeInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 137 · prototype

```
FDocumentAccess Metasound::Frontend::FOutputNodeInputController::ShareAccess()
```

[Разбор связанной реализации](symbols-0685.md#sym-684599)

<a id="sym-684654"></a>

## Metasound::Frontend::FOutputNodeInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 138 · prototype

```
FConstDocumentAccess Metasound::Frontend::FOutputNodeInputController::ShareAccess() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684600)

<a id="sym-684655"></a>

## Metasound::Frontend::FInputNodeInputController::FInputNodeInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 168 · prototype

```
Metasound::Frontend::FInputNodeInputController::FInputNodeInputController(const FInitParams & InParams)
```

Комментарий исходника

```
Constructs the input controller.
```

<a id="sym-684656"></a>

## Metasound::Frontend::FInputNodeInputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 170 · prototype

```
bool Metasound::Frontend::FInputNodeInputController::IsValid() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684602)

<a id="sym-684657"></a>

## Metasound::Frontend::FInputNodeInputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 173 · prototype

```
FText Metasound::Frontend::FInputNodeInputController::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684603)

<a id="sym-684658"></a>

## Metasound::Frontend::FInputNodeInputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 174 · prototype

```
const FText & Metasound::Frontend::FInputNodeInputController::GetTooltip() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684604)

<a id="sym-684659"></a>

## Metasound::Frontend::FInputNodeInputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 177 · prototype

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FInputNodeInputController::GetMetadata() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684605)

Комментарий исходника

```
Input metadata
```

<a id="sym-684660"></a>

## Metasound::Frontend::FInputNodeInputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 180 · prototype

```
void Metasound::Frontend::FInputNodeInputController::SetName(const FVertexName & InName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684606)

<a id="sym-684661"></a>

## Metasound::Frontend::FInputNodeInputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 181 · prototype

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInputNodeInputController::GetVertexAccessType() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684607)

<a id="sym-684662"></a>

## Metasound::Frontend::FInputNodeInputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 183 · prototype

```
bool Metasound::Frontend::FInputNodeInputController::IsConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684608)

<a id="sym-684663"></a>

## Metasound::Frontend::FInputNodeInputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 184 · prototype

```
FConnectability Metasound::Frontend::FInputNodeInputController::CanConnectTo(const IOutputController & InController) const
```

[Разбор связанной реализации](symbols-0685.md#sym-684609)

<a id="sym-684664"></a>

## Metasound::Frontend::FInputNodeInputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 185 · prototype

```
bool Metasound::Frontend::FInputNodeInputController::Connect(IOutputController & InController)
```

[Разбор связанной реализации](symbols-0685.md#sym-684610)

<a id="sym-684665"></a>

## Metasound::Frontend::FInputNodeInputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 188 · prototype

```
bool Metasound::Frontend::FInputNodeInputController::ConnectWithConverterNode(IOutputController & InController,const FConverterNodeInfo & InNodeClassName)
```

[Разбор связанной реализации](symbols-0685.md#sym-684611)

Комментарий исходника

```
Connection controls.
```

<a id="sym-684666"></a>

## Metasound::Frontend::FVariableInputController::FVariableInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 200 · prototype

```
Metasound::Frontend::FVariableInputController::FVariableInputController(const FInitParams & InParams)
```

[Разбор связанной реализации](symbols-0685.md#sym-684612)

<a id="sym-684667"></a>

## Metasound::Frontend::FVariableInputController::~FVariableInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 201 · prototype

```
Metasound::Frontend::FVariableInputController::~FVariableInputController()
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684668"></a>

## Metasound::Frontend::FVariableInputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInputController.h, строка 204 · prototype

```
bool Metasound::Frontend::FVariableInputController::IsConnectionUserModifiable() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684613)

Комментарий исходника

```
Variable data type connections are not modifiable by users
```

<a id="sym-684669"></a>

## Metasound::Frontend::Invalid::GetInvalidText

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 11 · function

```
const FText & Metasound::Frontend::Invalid::GetInvalidText()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 11–14

```
13 Возвращает FText::GetEmpty()
```

<a id="sym-684670"></a>

## Metasound::Frontend::Invalid::GetInvalidName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 16 · function

```
const FName & Metasound::Frontend::Invalid::GetInvalidName()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static const FName Invalid;
19 Возвращает Invalid
```

<a id="sym-684671"></a>

## Metasound::Frontend::Invalid::GetInvalidString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 22 · function

```
const FString & Metasound::Frontend::Invalid::GetInvalidString()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static const FString Invalid;
25 Возвращает Invalid
```

<a id="sym-684672"></a>

## Metasound::Frontend::Invalid::GetInvalidLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 28 · function

```
const FMetasoundFrontendLiteral & Metasound::Frontend::Invalid::GetInvalidLiteral()
```

Границы Ctags · строки 28–39

```
30 Объявляет — auto CreateInvalidLiteral = []() ->FMetasoundFrontendLiteral { FMetasoundFrontendLiteral Literal; Literal.SetType(EMetasoundFrontendLiteralType::Invalid); return Literal; };
37 Объявляет — static const FMetasoundFrontendLiteral Literal = CreateInvalidLiteral();
38 Возвращает Literal
```

<a id="sym-684673"></a>

## Metasound::Frontend::Invalid::GetInvalidLiteral::__anon7823593d0102

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 31 · function

```
FMetasoundFrontendLiteral Metasound::Frontend::Invalid::GetInvalidLiteral::__anon7823593d0102()
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — []
32 Объявляет — FMetasoundFrontendLiteral Literal;
33 Вызывает Literal.SetType(EMetasoundFrontendLiteralType::Invalid)
34 Возвращает Literal
```

<a id="sym-684674"></a>

## Metasound::Frontend::Invalid::GetInvalidClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 41 · function

```
const FMetasoundFrontendClassInterface & Metasound::Frontend::Invalid::GetInvalidClassInterface()
```

Границы Ctags · строки 41–45

```
43 Объявляет — static const FMetasoundFrontendClassInterface Invalid;
44 Возвращает Invalid
```

<a id="sym-684675"></a>

## Metasound::Frontend::Invalid::GetInvalidClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 47 · function

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::Invalid::GetInvalidClassMetadata()
```

Границы Ctags · строки 47–51

```
49 Объявляет — static const FMetasoundFrontendClassMetadata Invalid;
50 Возвращает Invalid
```

<a id="sym-684676"></a>

## Metasound::Frontend::Invalid::GetInvalidNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 53 · function

```
const FMetasoundFrontendNodeInterface & Metasound::Frontend::Invalid::GetInvalidNodeInterface()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static const FMetasoundFrontendNodeInterface Invalid;
56 Возвращает Invalid
```

<a id="sym-684677"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphClassPresetOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 59 · function

```
const FMetasoundFrontendGraphClassPresetOptions & Metasound::Frontend::Invalid::GetInvalidGraphClassPresetOptions()
```

Границы Ctags с фрагментами · строки 59–65

```
61 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS static const FMetasoundFrontendGraphClassPresetOptions Invalid;
63 Возвращает Invalid
64 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-684678"></a>

## Metasound::Frontend::Invalid::GetInvalidVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 68 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::Invalid::GetInvalidVertexMetadata()
```

Границы Ctags · строки 68–72

```
70 Объявляет — static const FMetasoundFrontendVertexMetadata Invalid;
71 Возвращает Invalid
```

<a id="sym-684679"></a>

## Metasound::Frontend::Invalid::GetInvalidInterfaceStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 74 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::Invalid::GetInvalidInterfaceStyle()
```

Границы Ctags · строки 74–78

```
76 Объявляет — static const FMetasoundFrontendInterfaceStyle Invalid;
77 Возвращает Invalid
```

<a id="sym-684680"></a>

## Metasound::Frontend::Invalid::GetInvalidClassStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 80 · function

```
const FMetasoundFrontendClassStyle & Metasound::Frontend::Invalid::GetInvalidClassStyle()
```

Границы Ctags · строки 80–84

```
82 Объявляет — static const FMetasoundFrontendClassStyle Invalid;
83 Возвращает Invalid
```

<a id="sym-684681"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 86 · function

```
const FMetasoundFrontendGraphStyle & Metasound::Frontend::Invalid::GetInvalidGraphStyle()
```

Границы Ctags · строки 86–90

```
88 Объявляет — static const FMetasoundFrontendGraphStyle Invalid;
89 Возвращает Invalid
```

<a id="sym-684682"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 93 · function

```
const FMetasoundFrontendGraphClass & Metasound::Frontend::Invalid::GetInvalidGraphClass()
```

Границы Ctags · строки 93–97

```
95 Объявляет — static const FMetasoundFrontendGraphClass Invalid;
96 Возвращает Invalid
```

<a id="sym-684683"></a>

## Metasound::Frontend::Invalid::GetInvalidClassArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 99 · function

```
const TArray<FMetasoundFrontendClass> & Metasound::Frontend::Invalid::GetInvalidClassArray()
```

Границы Ctags · строки 99–103

```
101 Объявляет — static const TArray<FMetasoundFrontendClass> Invalid;
102 Возвращает Invalid
```

<a id="sym-684684"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphClassArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 105 · function

```
const TArray<FMetasoundFrontendGraphClass> & Metasound::Frontend::Invalid::GetInvalidGraphClassArray()
```

Границы Ctags · строки 105–109

```
107 Объявляет — static const TArray<FMetasoundFrontendGraphClass> Invalid;
108 Возвращает Invalid
```

<a id="sym-684685"></a>

## Metasound::Frontend::Invalid::GetInvalidNameSet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 111 · function

```
const TSet<FName> & Metasound::Frontend::Invalid::GetInvalidNameSet()
```

Границы Ctags · строки 111–115

```
113 Объявляет — static TSet<FName> Invalid;
114 Возвращает Invalid
```

<a id="sym-684686"></a>

## Metasound::Frontend::Invalid::GetInvalidDocumentMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 117 · function

```
const FMetasoundFrontendDocumentMetadata & Metasound::Frontend::Invalid::GetInvalidDocumentMetadata()
```

Границы Ctags · строки 117–121

```
119 Объявляет — static const FMetasoundFrontendDocumentMetadata Invalid;
120 Возвращает Invalid
```

<a id="sym-684687"></a>

## Metasound::Frontend::FInvalidOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 124 · function

```
TSharedRef<INodeController> Metasound::Frontend::FInvalidOutputController::GetOwningNode()
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684688"></a>

## Metasound::Frontend::FInvalidOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 129 · function

```
TSharedRef<const INodeController> Metasound::Frontend::FInvalidOutputController::GetOwningNode() const
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684689"></a>

## Metasound::Frontend::FInvalidInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 134 · function

```
TSharedRef<INodeController> Metasound::Frontend::FInvalidInputController::GetOwningNode()
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684690"></a>

## Metasound::Frontend::FInvalidInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 139 · function

```
TSharedRef<const INodeController> Metasound::Frontend::FInvalidInputController::GetOwningNode() const
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684691"></a>

## Metasound::Frontend::FInvalidNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 144 · function

```
TSharedRef<IGraphController> Metasound::Frontend::FInvalidNodeController::AsGraph()
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684692"></a>

## Metasound::Frontend::FInvalidNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 149 · function

```
TSharedRef<const IGraphController> Metasound::Frontend::FInvalidNodeController::AsGraph() const
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684693"></a>

## Metasound::Frontend::FInvalidNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 154 · function

```
TSharedRef<IGraphController> Metasound::Frontend::FInvalidNodeController::GetOwningGraph()
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684694"></a>

## Metasound::Frontend::FInvalidNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 159 · function

```
TSharedRef<const IGraphController> Metasound::Frontend::FInvalidNodeController::GetOwningGraph() const
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684695"></a>

## Metasound::Frontend::FInvalidGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 164 · function

```
TSharedRef<IDocumentController> Metasound::Frontend::FInvalidGraphController::GetOwningDocument()
```

Возвращает результат IDocumentController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает IDocumentController::GetInvalidHandle()
```

<a id="sym-684696"></a>

## Metasound::Frontend::FInvalidGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 169 · function

```
TSharedRef<const IDocumentController> Metasound::Frontend::FInvalidGraphController::GetOwningDocument() const
```

Возвращает результат IDocumentController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает IDocumentController::GetInvalidHandle()
```

<a id="sym-684697"></a>

## Metasound::Frontend::FInvalidDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 174 · function

```
TSharedRef<IGraphController> Metasound::Frontend::FInvalidDocumentController::GetRootGraph()
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684698"></a>

## Metasound::Frontend::FInvalidDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 179 · function

```
TSharedRef<const IGraphController> Metasound::Frontend::FInvalidDocumentController::GetRootGraph() const
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684699"></a>

## Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 184 · function

```
FDocumentAccessPtr Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr()
```

AST · строки 184–188

```
186 Объявляет — static FDocumentAccessPtr Invalid;
187 Возвращает Invalid
```

<a id="sym-684700"></a>

## Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.cpp, строка 190 · function

```
const FDocumentAccessPtr Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr() const
```

AST · строки 190–194

```
192 Объявляет — static const FDocumentAccessPtr Invalid;
193 Возвращает Invalid
```

<a id="sym-684701"></a>

## Metasound::Frontend::Invalid::GetInvalidText

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 26 · prototype

```
const FText & Metasound::Frontend::Invalid::GetInvalidText()
```

[Разбор связанной реализации](symbols-0685.md#sym-684669)

<a id="sym-684702"></a>

## Metasound::Frontend::Invalid::GetInvalidName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 27 · prototype

```
const FName & Metasound::Frontend::Invalid::GetInvalidName()
```

[Разбор связанной реализации](symbols-0685.md#sym-684670)

<a id="sym-684703"></a>

## Metasound::Frontend::Invalid::GetInvalidString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 28 · prototype

```
const FString & Metasound::Frontend::Invalid::GetInvalidString()
```

[Разбор связанной реализации](symbols-0685.md#sym-684671)

<a id="sym-684704"></a>

## Metasound::Frontend::Invalid::GetInvalidVertexMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 31 · prototype

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::Invalid::GetInvalidVertexMetadata()
```

[Разбор связанной реализации](symbols-0685.md#sym-684678)

<a id="sym-684705"></a>

## Metasound::Frontend::Invalid::GetInvalidInterfaceStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 32 · prototype

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::Invalid::GetInvalidInterfaceStyle()
```

[Разбор связанной реализации](symbols-0685.md#sym-684679)

<a id="sym-684706"></a>

## Metasound::Frontend::Invalid::GetInvalidClassStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 33 · prototype

```
const FMetasoundFrontendClassStyle & Metasound::Frontend::Invalid::GetInvalidClassStyle()
```

[Разбор связанной реализации](symbols-0685.md#sym-684680)

<a id="sym-684707"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 34 · prototype

```
const FMetasoundFrontendGraphStyle & Metasound::Frontend::Invalid::GetInvalidGraphStyle()
```

[Разбор связанной реализации](symbols-0685.md#sym-684681)

<a id="sym-684708"></a>

## Metasound::Frontend::Invalid::GetInvalidLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 37 · prototype

```
const FMetasoundFrontendLiteral & Metasound::Frontend::Invalid::GetInvalidLiteral()
```

[Разбор связанной реализации](symbols-0685.md#sym-684672)

<a id="sym-684709"></a>

## Metasound::Frontend::Invalid::GetInvalidClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 38 · prototype

```
const FMetasoundFrontendClassInterface & Metasound::Frontend::Invalid::GetInvalidClassInterface()
```

[Разбор связанной реализации](symbols-0685.md#sym-684674)

<a id="sym-684710"></a>

## Metasound::Frontend::Invalid::GetInvalidNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 39 · prototype

```
const FMetasoundFrontendNodeInterface & Metasound::Frontend::Invalid::GetInvalidNodeInterface()
```

[Разбор связанной реализации](symbols-0685.md#sym-684676)

<a id="sym-684711"></a>

## Metasound::Frontend::Invalid::GetInvalidClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 40 · prototype

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::Invalid::GetInvalidClassMetadata()
```

[Разбор связанной реализации](symbols-0685.md#sym-684675)

<a id="sym-684712"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphClassPresetOptions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 43 · prototype

```
const FMetasoundFrontendGraphClassPresetOptions & Metasound::Frontend::Invalid::GetInvalidGraphClassPresetOptions()
```

[Разбор связанной реализации](symbols-0685.md#sym-684677)

<a id="sym-684713"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 45 · prototype

```
const FMetasoundFrontendGraphClass & Metasound::Frontend::Invalid::GetInvalidGraphClass()
```

[Разбор связанной реализации](symbols-0685.md#sym-684682)

<a id="sym-684714"></a>

## Metasound::Frontend::Invalid::GetInvalidClassArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 46 · prototype

```
const TArray<FMetasoundFrontendClass> & Metasound::Frontend::Invalid::GetInvalidClassArray()
```

[Разбор связанной реализации](symbols-0685.md#sym-684683)

<a id="sym-684715"></a>

## Metasound::Frontend::Invalid::GetInvalidGraphClassArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 47 · prototype

```
const TArray<FMetasoundFrontendGraphClass> & Metasound::Frontend::Invalid::GetInvalidGraphClassArray()
```

[Разбор связанной реализации](symbols-0685.md#sym-684684)

<a id="sym-684716"></a>

## Metasound::Frontend::Invalid::GetInvalidNameSet

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 48 · prototype

```
const TSet<FName> & Metasound::Frontend::Invalid::GetInvalidNameSet()
```

[Разбор связанной реализации](symbols-0685.md#sym-684685)

<a id="sym-684717"></a>

## Metasound::Frontend::Invalid::GetInvalidDocumentMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 49 · prototype

```
const FMetasoundFrontendDocumentMetadata & Metasound::Frontend::Invalid::GetInvalidDocumentMetadata()
```

[Разбор связанной реализации](symbols-0685.md#sym-684686)

<a id="sym-684718"></a>

## Metasound::Frontend::FInvalidOutputController::FInvalidOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 59 · prototype

```
Metasound::Frontend::FInvalidOutputController::FInvalidOutputController()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684719"></a>

## Metasound::Frontend::FInvalidOutputController::~FInvalidOutputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 61 · prototype

```
Metasound::Frontend::FInvalidOutputController::~FInvalidOutputController()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684720"></a>

## Metasound::Frontend::FInvalidOutputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 64 · function

```
bool Metasound::Frontend::FInvalidOutputController::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-684721"></a>

## Metasound::Frontend::FInvalidOutputController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 65 · function

```
FGuid Metasound::Frontend::FInvalidOutputController::GetID() const
```

AST · строки 65–65

```
65 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684722"></a>

## Metasound::Frontend::FInvalidOutputController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 66 · function

```
const FName & Metasound::Frontend::FInvalidOutputController::GetDataType() const
```

Возвращает результат Invalid::GetInvalidName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–66

```
66 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684723"></a>

## Metasound::Frontend::FInvalidOutputController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 67 · function

```
const FVertexName & Metasound::Frontend::FInvalidOutputController::GetName() const
```

Возвращает результат Invalid::GetInvalidName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–67

```
67 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684724"></a>

## Metasound::Frontend::FInvalidOutputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 68 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInvalidOutputController::GetVertexAccessType() const
```

AST · строки 68–68

```
68 Возвращает EMetasoundFrontendVertexAccessType::Unset
```

<a id="sym-684725"></a>

## Metasound::Frontend::FInvalidOutputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 71 · function

```
FText Metasound::Frontend::FInvalidOutputController::GetDisplayName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FText::GetEmpty()
```

<a id="sym-684726"></a>

## Metasound::Frontend::FInvalidOutputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 72 · function

```
const FText & Metasound::Frontend::FInvalidOutputController::GetTooltip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–72

```
72 Возвращает FText::GetEmpty()
```

<a id="sym-684727"></a>

## Metasound::Frontend::FInvalidOutputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 73 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FInvalidOutputController::GetMetadata() const
```

Возвращает результат Invalid::GetInvalidVertexMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–73

```
73 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-684728"></a>

## Metasound::Frontend::FInvalidOutputController::GetOwningNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 76 · function

```
FGuid Metasound::Frontend::FInvalidOutputController::GetOwningNodeID() const
```

AST · строки 76–76

```
76 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684729"></a>

## Metasound::Frontend::FInvalidOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 77 · prototype

```
UE_API FNodeHandle Metasound::Frontend::FInvalidOutputController::GetOwningNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-684730"></a>

## Metasound::Frontend::FInvalidOutputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 78 · prototype

```
UE_API FConstNodeHandle Metasound::Frontend::FInvalidOutputController::GetOwningNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-684731"></a>

## Metasound::Frontend::FInvalidOutputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 79 · function

```
void Metasound::Frontend::FInvalidOutputController::SetName(const FVertexName & InName)
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-684732"></a>

## Metasound::Frontend::FInvalidOutputController::IsConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 80 · function

```
bool Metasound::Frontend::FInvalidOutputController::IsConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-684733"></a>

## Metasound::Frontend::FInvalidOutputController::GetConnectedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 81 · function

```
TArray<FInputHandle> Metasound::Frontend::FInvalidOutputController::GetConnectedInputs()
```

AST · строки 81–81

```
81 Возвращает TArray<FInputHandle>()
```

<a id="sym-684734"></a>

## Metasound::Frontend::FInvalidOutputController::GetConstConnectedInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 82 · function

```
TArray<FConstInputHandle> Metasound::Frontend::FInvalidOutputController::GetConstConnectedInputs() const
```

AST · строки 82–82

```
82 Возвращает TArray<FConstInputHandle>()
```

<a id="sym-684735"></a>

## Metasound::Frontend::FInvalidOutputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 83 · function

```
bool Metasound::Frontend::FInvalidOutputController::Disconnect()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-684736"></a>

## Metasound::Frontend::FInvalidOutputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 85 · function

```
bool Metasound::Frontend::FInvalidOutputController::IsConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-684737"></a>

## Metasound::Frontend::FInvalidOutputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 86 · function

```
FConnectability Metasound::Frontend::FInvalidOutputController::CanConnectTo(const IInputController & InController) const
```

Возвращает результат FConnectability без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает FConnectability()
```

<a id="sym-684738"></a>

## Metasound::Frontend::FInvalidOutputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 87 · function

```
bool Metasound::Frontend::FInvalidOutputController::Connect(IInputController & InController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-684739"></a>

## Metasound::Frontend::FInvalidOutputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 88 · function

```
bool Metasound::Frontend::FInvalidOutputController::ConnectWithConverterNode(IInputController & InController,const FConverterNodeInfo & InNodeClassName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-684740"></a>

## Metasound::Frontend::FInvalidOutputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 89 · function

```
bool Metasound::Frontend::FInvalidOutputController::Disconnect(IInputController & InController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-684741"></a>

## Metasound::Frontend::FInvalidOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 92 · function

```
FDocumentAccess Metasound::Frontend::FInvalidOutputController::ShareAccess()
```

Возвращает результат FDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает FDocumentAccess()
```

<a id="sym-684742"></a>

## Metasound::Frontend::FInvalidOutputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 93 · function

```
FConstDocumentAccess Metasound::Frontend::FInvalidOutputController::ShareAccess() const
```

Возвращает результат FConstDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает FConstDocumentAccess()
```

<a id="sym-684743"></a>

## Metasound::Frontend::FInvalidInputController::FInvalidInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 104 · prototype

```
Metasound::Frontend::FInvalidInputController::FInvalidInputController()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684744"></a>

## Metasound::Frontend::FInvalidInputController::~FInvalidInputController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 105 · prototype

```
Metasound::Frontend::FInvalidInputController::~FInvalidInputController()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684745"></a>

## Metasound::Frontend::FInvalidInputController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 107 · function

```
bool Metasound::Frontend::FInvalidInputController::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-684746"></a>

## Metasound::Frontend::FInvalidInputController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 108 · function

```
FGuid Metasound::Frontend::FInvalidInputController::GetID() const
```

AST · строки 108–108

```
108 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684747"></a>

## Metasound::Frontend::FInvalidInputController::IsConnected

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 109 · function

```
bool Metasound::Frontend::FInvalidInputController::IsConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-684748"></a>

## Metasound::Frontend::FInvalidInputController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 110 · function

```
const FName & Metasound::Frontend::FInvalidInputController::GetDataType() const
```

Возвращает результат Invalid::GetInvalidName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–110

```
110 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684749"></a>

## Metasound::Frontend::FInvalidInputController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 111 · function

```
const FVertexName & Metasound::Frontend::FInvalidInputController::GetName() const
```

Возвращает результат Invalid::GetInvalidName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–111

```
111 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684750"></a>

## Metasound::Frontend::FInvalidInputController::GetVertexAccessType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 112 · function

```
EMetasoundFrontendVertexAccessType Metasound::Frontend::FInvalidInputController::GetVertexAccessType() const
```

AST · строки 112–112

```
112 Возвращает EMetasoundFrontendVertexAccessType::Reference
```

<a id="sym-684751"></a>

## Metasound::Frontend::FInvalidInputController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 115 · function

```
FText Metasound::Frontend::FInvalidInputController::GetDisplayName() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684752"></a>

## Metasound::Frontend::FInvalidInputController::GetTooltip

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 116 · function

```
const FText & Metasound::Frontend::FInvalidInputController::GetTooltip() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 116–116

```
116 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684753"></a>

## Metasound::Frontend::FInvalidInputController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 117 · function

```
const FMetasoundFrontendVertexMetadata & Metasound::Frontend::FInvalidInputController::GetMetadata() const
```

Возвращает результат Invalid::GetInvalidVertexMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 117–117

```
117 Возвращает Invalid::GetInvalidVertexMetadata()
```

<a id="sym-684754"></a>

## Metasound::Frontend::FInvalidInputController::ClearLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 120 · function

```
bool Metasound::Frontend::FInvalidInputController::ClearLiteral()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–120

```
120 Возвращает false
```

<a id="sym-684755"></a>

## Metasound::Frontend::FInvalidInputController::GetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 121 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FInvalidInputController::GetLiteral() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–121

```
121 Возвращает nullptr
```

<a id="sym-684756"></a>

## Metasound::Frontend::FInvalidInputController::SetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 122 · function

```
void Metasound::Frontend::FInvalidInputController::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

Границы Ctags · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-684757"></a>

## Metasound::Frontend::FInvalidInputController::GetClassDefaultLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 123 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FInvalidInputController::GetClassDefaultLiteral() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 123–123

```
123 Возвращает nullptr
```

<a id="sym-684758"></a>

## Metasound::Frontend::FInvalidInputController::GetOwningNodeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 124 · function

```
FGuid Metasound::Frontend::FInvalidInputController::GetOwningNodeID() const
```

AST · строки 124–124

```
124 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684759"></a>

## Metasound::Frontend::FInvalidInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 125 · prototype

```
UE_API FNodeHandle Metasound::Frontend::FInvalidInputController::GetOwningNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-684760"></a>

## Metasound::Frontend::FInvalidInputController::GetOwningNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 126 · prototype

```
UE_API FConstNodeHandle Metasound::Frontend::FInvalidInputController::GetOwningNode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-684761"></a>

## Metasound::Frontend::FInvalidInputController::IsConnectionUserModifiable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 128 · function

```
bool Metasound::Frontend::FInvalidInputController::IsConnectionUserModifiable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-684762"></a>

## Metasound::Frontend::FInvalidInputController::GetConnectedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 129 · function

```
FOutputHandle Metasound::Frontend::FInvalidInputController::GetConnectedOutput()
```

Возвращает результат IOutputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684763"></a>

## Metasound::Frontend::FInvalidInputController::GetConnectedOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 130 · function

```
FConstOutputHandle Metasound::Frontend::FInvalidInputController::GetConnectedOutput() const
```

Возвращает результат IOutputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684764"></a>

## Metasound::Frontend::FInvalidInputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 131 · function

```
bool Metasound::Frontend::FInvalidInputController::Disconnect()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-684765"></a>

## Metasound::Frontend::FInvalidInputController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 133 · function

```
void Metasound::Frontend::FInvalidInputController::SetName(const FVertexName & InName)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-684766"></a>

## Metasound::Frontend::FInvalidInputController::CanConnectTo

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 135 · function

```
FConnectability Metasound::Frontend::FInvalidInputController::CanConnectTo(const IOutputController & InController) const
```

Возвращает результат FConnectability без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает FConnectability()
```

<a id="sym-684767"></a>

## Metasound::Frontend::FInvalidInputController::Connect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 136 · function

```
bool Metasound::Frontend::FInvalidInputController::Connect(IOutputController & InController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-684768"></a>

## Metasound::Frontend::FInvalidInputController::ConnectWithConverterNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 137 · function

```
bool Metasound::Frontend::FInvalidInputController::ConnectWithConverterNode(IOutputController & InController,const FConverterNodeInfo & InNodeClassName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–137

```
137 Возвращает false
```

<a id="sym-684769"></a>

## Metasound::Frontend::FInvalidInputController::Disconnect

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 138 · function

```
bool Metasound::Frontend::FInvalidInputController::Disconnect(IOutputController & InController)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-684770"></a>

## Metasound::Frontend::FInvalidInputController::ClearConnectedObjectLiterals

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 140 · function

```
void Metasound::Frontend::FInvalidInputController::ClearConnectedObjectLiterals()
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-684771"></a>

## Metasound::Frontend::FInvalidInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 142 · function

```
FDocumentAccess Metasound::Frontend::FInvalidInputController::ShareAccess()
```

Возвращает результат FDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает FDocumentAccess()
```

<a id="sym-684772"></a>

## Metasound::Frontend::FInvalidInputController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 143 · function

```
FConstDocumentAccess Metasound::Frontend::FInvalidInputController::ShareAccess() const
```

Возвращает результат FConstDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает FConstDocumentAccess()
```

<a id="sym-684773"></a>

## Metasound::Frontend::FInvalidVariableController::FInvalidVariableController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 149 · prototype

```
Metasound::Frontend::FInvalidVariableController::FInvalidVariableController()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684774"></a>

## Metasound::Frontend::FInvalidVariableController::~FInvalidVariableController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 150 · prototype

```
Metasound::Frontend::FInvalidVariableController::~FInvalidVariableController()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684775"></a>

## Metasound::Frontend::FInvalidVariableController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 153 · function

```
bool Metasound::Frontend::FInvalidVariableController::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–153

```
153 Возвращает false
```

<a id="sym-684776"></a>

## Metasound::Frontend::FInvalidVariableController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 155 · function

```
FGuid Metasound::Frontend::FInvalidVariableController::GetID() const
```

AST · строки 155–155

```
155 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684777"></a>

## Metasound::Frontend::FInvalidVariableController::GetDataType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 158 · function

```
const FName & Metasound::Frontend::FInvalidVariableController::GetDataType() const
```

Возвращает результат Invalid::GetInvalidName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 158–158

```
158 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684778"></a>

## Metasound::Frontend::FInvalidVariableController::GetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 161 · function

```
const FName & Metasound::Frontend::FInvalidVariableController::GetName() const
```

Возвращает результат Invalid::GetInvalidName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–161

```
161 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684779"></a>

## Metasound::Frontend::FInvalidVariableController::SetName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 162 · function

```
void Metasound::Frontend::FInvalidVariableController::SetName(const FName &)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-684780"></a>

## Metasound::Frontend::FInvalidVariableController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 166 · function

```
FText Metasound::Frontend::FInvalidVariableController::GetDisplayName() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684781"></a>

## Metasound::Frontend::FInvalidVariableController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 167 · function

```
void Metasound::Frontend::FInvalidVariableController::SetDisplayName(const FText &)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-684782"></a>

## Metasound::Frontend::FInvalidVariableController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 168 · function

```
FText Metasound::Frontend::FInvalidVariableController::GetDescription() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684783"></a>

## Metasound::Frontend::FInvalidVariableController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 169 · function

```
void Metasound::Frontend::FInvalidVariableController::SetDescription(const FText &)
```

AST · строки 169–169

```
169 Пустое тело функции.
```

<a id="sym-684784"></a>

## Metasound::Frontend::FInvalidVariableController::FindMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 172 · function

```
FNodeHandle Metasound::Frontend::FInvalidVariableController::FindMutatorNode()
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684785"></a>

## Metasound::Frontend::FInvalidVariableController::FindMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 173 · function

```
FConstNodeHandle Metasound::Frontend::FInvalidVariableController::FindMutatorNode() const
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684786"></a>

## Metasound::Frontend::FInvalidVariableController::FindAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 174 · function

```
TArray<FNodeHandle> Metasound::Frontend::FInvalidVariableController::FindAccessorNodes()
```

AST · строки 174–174

```
174 Возвращает TArray<FNodeHandle>()
```

<a id="sym-684787"></a>

## Metasound::Frontend::FInvalidVariableController::FindAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 175 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FInvalidVariableController::FindAccessorNodes() const
```

AST · строки 175–175

```
175 Возвращает TArray<FConstNodeHandle>()
```

<a id="sym-684788"></a>

## Metasound::Frontend::FInvalidVariableController::FindDeferredAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 176 · function

```
TArray<FNodeHandle> Metasound::Frontend::FInvalidVariableController::FindDeferredAccessorNodes()
```

AST · строки 176–176

```
176 Возвращает TArray<FNodeHandle>()
```

<a id="sym-684789"></a>

## Metasound::Frontend::FInvalidVariableController::FindDeferredAccessorNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 177 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FInvalidVariableController::FindDeferredAccessorNodes() const
```

AST · строки 177–177

```
177 Возвращает TArray<FConstNodeHandle>()
```

<a id="sym-684790"></a>

## Metasound::Frontend::FInvalidVariableController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 180 · function

```
FGraphHandle Metasound::Frontend::FInvalidVariableController::GetOwningGraph()
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684791"></a>

## Metasound::Frontend::FInvalidVariableController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 183 · function

```
FConstGraphHandle Metasound::Frontend::FInvalidVariableController::GetOwningGraph() const
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684792"></a>

## Metasound::Frontend::FInvalidVariableController::GetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 186 · function

```
const FMetasoundFrontendLiteral & Metasound::Frontend::FInvalidVariableController::GetLiteral() const
```

Возвращает результат Invalid::GetInvalidLiteral без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–186

```
186 Возвращает Invalid::GetInvalidLiteral()
```

<a id="sym-684793"></a>

## Metasound::Frontend::FInvalidVariableController::SetLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 189 · function

```
bool Metasound::Frontend::FInvalidVariableController::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–189

```
189 Возвращает false
```

<a id="sym-684794"></a>

## Metasound::Frontend::FInvalidVariableController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 191 · function

```
FDocumentAccess Metasound::Frontend::FInvalidVariableController::ShareAccess()
```

Возвращает результат FDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает FDocumentAccess()
```

<a id="sym-684795"></a>

## Metasound::Frontend::FInvalidVariableController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 192 · function

```
FConstDocumentAccess Metasound::Frontend::FInvalidVariableController::ShareAccess() const
```

Возвращает результат FConstDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает FConstDocumentAccess()
```

<a id="sym-684796"></a>

## Metasound::Frontend::FInvalidNodeController::FInvalidNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 204 · prototype

```
Metasound::Frontend::FInvalidNodeController::FInvalidNodeController()
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684797"></a>

## Metasound::Frontend::FInvalidNodeController::~FInvalidNodeController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 205 · prototype

```
Metasound::Frontend::FInvalidNodeController::~FInvalidNodeController()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684798"></a>

## Metasound::Frontend::FInvalidNodeController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 207 · function

```
bool Metasound::Frontend::FInvalidNodeController::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–207

```
207 Возвращает false
```

<a id="sym-684799"></a>

## Metasound::Frontend::FInvalidNodeController::GetInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 209 · function

```
TArray<FInputHandle> Metasound::Frontend::FInvalidNodeController::GetInputs()
```

AST · строки 209–209

```
209 Возвращает TArray<FInputHandle>()
```

<a id="sym-684800"></a>

## Metasound::Frontend::FInvalidNodeController::GetOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 210 · function

```
TArray<FOutputHandle> Metasound::Frontend::FInvalidNodeController::GetOutputs()
```

AST · строки 210–210

```
210 Возвращает TArray<FOutputHandle>()
```

<a id="sym-684801"></a>

## Metasound::Frontend::FInvalidNodeController::GetConstInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 211 · function

```
TArray<FConstInputHandle> Metasound::Frontend::FInvalidNodeController::GetConstInputs() const
```

AST · строки 211–211

```
211 Возвращает TArray<FConstInputHandle>()
```

<a id="sym-684802"></a>

## Metasound::Frontend::FInvalidNodeController::GetConstOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 212 · function

```
TArray<FConstOutputHandle> Metasound::Frontend::FInvalidNodeController::GetConstOutputs() const
```

AST · строки 212–212

```
212 Возвращает TArray<FConstOutputHandle>()
```

<a id="sym-684803"></a>

## Metasound::Frontend::FInvalidNodeController::GetInputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 214 · function

```
FInputHandle Metasound::Frontend::FInvalidNodeController::GetInputWithVertexName(const FVertexName & InName)
```

Возвращает результат IInputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-684804"></a>

## Metasound::Frontend::FInvalidNodeController::GetConstInputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 215 · function

```
FConstInputHandle Metasound::Frontend::FInvalidNodeController::GetConstInputWithVertexName(const FVertexName & InName) const
```

Возвращает результат IInputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-684805"></a>

## Metasound::Frontend::FInvalidNodeController::GetOutputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 216 · function

```
FOutputHandle Metasound::Frontend::FInvalidNodeController::GetOutputWithVertexName(const FVertexName & InName)
```

Возвращает результат IOutputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684806"></a>

## Metasound::Frontend::FInvalidNodeController::GetConstOutputWithVertexName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 217 · function

```
FConstOutputHandle Metasound::Frontend::FInvalidNodeController::GetConstOutputWithVertexName(const FVertexName & InName) const
```

Возвращает результат IOutputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684807"></a>

## Metasound::Frontend::FInvalidNodeController::GetInputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 218 · function

```
FInputHandle Metasound::Frontend::FInvalidNodeController::GetInputWithID(FGuid InVertexID)
```

Возвращает результат IInputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-684808"></a>

## Metasound::Frontend::FInvalidNodeController::GetOutputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 219 · function

```
FOutputHandle Metasound::Frontend::FInvalidNodeController::GetOutputWithID(FGuid InVertexID)
```

Возвращает результат IOutputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684809"></a>

## Metasound::Frontend::FInvalidNodeController::GetInputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 220 · function

```
FConstInputHandle Metasound::Frontend::FInvalidNodeController::GetInputWithID(FGuid InVertexID) const
```

Возвращает результат IInputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-684810"></a>

## Metasound::Frontend::FInvalidNodeController::GetOutputWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 221 · function

```
FConstOutputHandle Metasound::Frontend::FInvalidNodeController::GetOutputWithID(FGuid InVertexID) const
```

Возвращает результат IOutputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает IOutputController::GetInvalidHandle()
```

<a id="sym-684811"></a>

## Metasound::Frontend::FInvalidNodeController::GetNodeStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 224 · function

```
const FMetasoundFrontendNodeStyle & Metasound::Frontend::FInvalidNodeController::GetNodeStyle() const
```

Границы Ctags · строки 224–224

```
224 Объявляет — static const FMetasoundFrontendNodeStyle Invalid;
224 Возвращает Invalid
```

<a id="sym-684812"></a>

## Metasound::Frontend::FInvalidNodeController::SetNodeStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 225 · function

```
void Metasound::Frontend::FInvalidNodeController::SetNodeStyle(const FMetasoundFrontendNodeStyle & InNodeStyle)
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-684813"></a>

## Metasound::Frontend::FInvalidNodeController::SetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 228 · function

```
void Metasound::Frontend::FInvalidNodeController::SetNodeName(const FVertexName & InName)
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-684814"></a>

## Metasound::Frontend::FInvalidNodeController::ReplaceWithVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 230 · function

```
FNodeHandle Metasound::Frontend::FInvalidNodeController::ReplaceWithVersion(const FMetasoundFrontendVersionNumber & InNewVersion,TArray<FVertexNameAndType> * OutDisconnectedInputs,TArray<FVertexNameAndType> * OutDisconnectedOutputs)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684815"></a>

## Metasound::Frontend::FInvalidNodeController::CanAddInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 233 · function

```
bool Metasound::Frontend::FInvalidNodeController::CanAddInput(const FVertexName & InVertexName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 233–233

```
233 Возвращает false
```

<a id="sym-684816"></a>

## Metasound::Frontend::FInvalidNodeController::AddInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 234 · function

```
FInputHandle Metasound::Frontend::FInvalidNodeController::AddInput(const FVertexName & InVertexName,const FMetasoundFrontendLiteral * InDefault)
```

Возвращает результат IInputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-684817"></a>

## Metasound::Frontend::FInvalidNodeController::RemoveInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 235 · function

```
bool Metasound::Frontend::FInvalidNodeController::RemoveInput(FGuid InVertexID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–235

```
235 Возвращает false
```

<a id="sym-684818"></a>

## Metasound::Frontend::FInvalidNodeController::CanAddOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 237 · function

```
bool Metasound::Frontend::FInvalidNodeController::CanAddOutput(const FVertexName & InVertexName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–237

```
237 Возвращает false
```

<a id="sym-684819"></a>

## Metasound::Frontend::FInvalidNodeController::AddOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 238 · function

```
FInputHandle Metasound::Frontend::FInvalidNodeController::AddOutput(const FVertexName & InVertexName,const FMetasoundFrontendLiteral * InDefault)
```

Возвращает результат IInputController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает IInputController::GetInvalidHandle()
```

<a id="sym-684820"></a>

## Metasound::Frontend::FInvalidNodeController::RemoveOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 239 · function

```
bool Metasound::Frontend::FInvalidNodeController::RemoveOutput(FGuid InVertexID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–239

```
239 Возвращает false
```

<a id="sym-684821"></a>

## Metasound::Frontend::FInvalidNodeController::ClearInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 241 · function

```
bool Metasound::Frontend::FInvalidNodeController::ClearInputLiteral(FGuid InVertexID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 241–241

```
241 Возвращает false
```

<a id="sym-684822"></a>

## Metasound::Frontend::FInvalidNodeController::GetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 242 · function

```
const FMetasoundFrontendLiteral * Metasound::Frontend::FInvalidNodeController::GetInputLiteral(const FGuid & InVertexID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 242–242

```
242 Возвращает nullptr
```

<a id="sym-684823"></a>

## Metasound::Frontend::FInvalidNodeController::SetInputLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 243 · function

```
void Metasound::Frontend::FInvalidNodeController::SetInputLiteral(const FMetasoundFrontendVertexLiteral & InVertexLiteral)
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-684824"></a>

## Metasound::Frontend::FInvalidNodeController::GetClassInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 245 · function

```
const FMetasoundFrontendClassInterface & Metasound::Frontend::FInvalidNodeController::GetClassInterface() const
```

Возвращает результат Invalid::GetInvalidClassInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 245–245

```
245 Возвращает Invalid::GetInvalidClassInterface()
```

<a id="sym-684825"></a>

## Metasound::Frontend::FInvalidNodeController::GetClassMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 246 · function

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::FInvalidNodeController::GetClassMetadata() const
```

Возвращает результат Invalid::GetInvalidClassMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 246–246

```
246 Возвращает Invalid::GetInvalidClassMetadata()
```

<a id="sym-684826"></a>

## Metasound::Frontend::FInvalidNodeController::GetNodeInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 248 · function

```
const FMetasoundFrontendNodeInterface & Metasound::Frontend::FInvalidNodeController::GetNodeInterface() const
```

Возвращает результат Invalid::GetInvalidNodeInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 248–248

```
248 Возвращает Invalid::GetInvalidNodeInterface()
```

<a id="sym-684827"></a>

## Metasound::Frontend::FInvalidNodeController::GetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 251 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FInvalidNodeController::GetInputStyle() const
```

Возвращает результат Invalid::GetInvalidInterfaceStyle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 251–251

```
251 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-684828"></a>

## Metasound::Frontend::FInvalidNodeController::GetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 252 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FInvalidNodeController::GetOutputStyle() const
```

Возвращает результат Invalid::GetInvalidInterfaceStyle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 252–252

```
252 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-684829"></a>

## Metasound::Frontend::FInvalidNodeController::GetClassStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 253 · function

```
const FMetasoundFrontendClassStyle & Metasound::Frontend::FInvalidNodeController::GetClassStyle() const
```

Возвращает результат Invalid::GetInvalidClassStyle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 253–253

```
253 Возвращает Invalid::GetInvalidClassStyle()
```

<a id="sym-684830"></a>

## Metasound::Frontend::FInvalidNodeController::GetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 255 · function

```
const FText & Metasound::Frontend::FInvalidNodeController::GetDescription() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684831"></a>

## Metasound::Frontend::FInvalidNodeController::GetInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 259 · function

```
const FMetasoundFrontendVersion & Metasound::Frontend::FInvalidNodeController::GetInterfaceVersion() const
```

Возвращает результат FMetasoundFrontendVersion::GetInvalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–259

```
259 Возвращает FMetasoundFrontendVersion::GetInvalid()
```

<a id="sym-684832"></a>

## Metasound::Frontend::FInvalidNodeController::IsInterfaceMember

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 262 · function

```
bool Metasound::Frontend::FInvalidNodeController::IsInterfaceMember() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 262–262

```
262 Возвращает false
```

<a id="sym-684833"></a>

## Metasound::Frontend::FInvalidNodeController::DiffAgainstRegistryInterface

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 265 · function

```
bool Metasound::Frontend::FInvalidNodeController::DiffAgainstRegistryInterface(FClassInterfaceUpdates & OutInterfaceUpdates,bool bInUseHighestMinorVersion,bool bInForceRegeneratedClassInterfaceOverride) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 265–265

```
265 Возвращает false
```

<a id="sym-684834"></a>

## Metasound::Frontend::FInvalidNodeController::CanAutoUpdate

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 266 · function

```
bool Metasound::Frontend::FInvalidNodeController::CanAutoUpdate(FClassInterfaceUpdates & OutInterfaceUpdates) const
```

AST · строки 266–266

```
266 Записывает в OutInterfaceUpdates значение { }
266 Возвращает false
```

<a id="sym-684835"></a>

## Metasound::Frontend::FInvalidNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 269 · prototype

```
UE_API TSharedRef<IGraphController> Metasound::Frontend::FInvalidNodeController::AsGraph()
```

[Разбор связанной реализации](symbols-0685.md#sym-684691)

<a id="sym-684836"></a>

## Metasound::Frontend::FInvalidNodeController::AsGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 270 · prototype

```
UE_API TSharedRef<const IGraphController> Metasound::Frontend::FInvalidNodeController::AsGraph() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684692)

<a id="sym-684837"></a>

## Metasound::Frontend::FInvalidNodeController::GetID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 272 · function

```
FGuid Metasound::Frontend::FInvalidNodeController::GetID() const
```

AST · строки 272–272

```
272 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684838"></a>

## Metasound::Frontend::FInvalidNodeController::GetClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 273 · function

```
FGuid Metasound::Frontend::FInvalidNodeController::GetClassID() const
```

AST · строки 273–273

```
273 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684839"></a>

## Metasound::Frontend::FInvalidNodeController::GetOwningGraphClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 275 · function

```
FGuid Metasound::Frontend::FInvalidNodeController::GetOwningGraphClassID() const
```

AST · строки 275–275

```
275 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684840"></a>

## Metasound::Frontend::FInvalidNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 276 · prototype

```
UE_API TSharedRef<IGraphController> Metasound::Frontend::FInvalidNodeController::GetOwningGraph()
```

[Разбор связанной реализации](symbols-0685.md#sym-684693)

<a id="sym-684841"></a>

## Metasound::Frontend::FInvalidNodeController::GetOwningGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 277 · prototype

```
UE_API TSharedRef<const IGraphController> Metasound::Frontend::FInvalidNodeController::GetOwningGraph() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684694)

<a id="sym-684842"></a>

## Metasound::Frontend::FInvalidNodeController::IterateInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 279 · function

```
void Metasound::Frontend::FInvalidNodeController::IterateInputs(TUniqueFunction<void (FInputHandle)> InFunction)
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-684843"></a>

## Metasound::Frontend::FInvalidNodeController::IterateConstInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 280 · function

```
void Metasound::Frontend::FInvalidNodeController::IterateConstInputs(TUniqueFunction<void (FConstInputHandle)> InFunction) const
```

AST · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-684844"></a>

## Metasound::Frontend::FInvalidNodeController::IterateOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 282 · function

```
void Metasound::Frontend::FInvalidNodeController::IterateOutputs(TUniqueFunction<void (FOutputHandle)> InFunction)
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-684845"></a>

## Metasound::Frontend::FInvalidNodeController::IterateConstOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 283 · function

```
void Metasound::Frontend::FInvalidNodeController::IterateConstOutputs(TUniqueFunction<void (FConstOutputHandle)> InFunction) const
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-684846"></a>

## Metasound::Frontend::FInvalidNodeController::GetNumInputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 285 · function

```
int32 Metasound::Frontend::FInvalidNodeController::GetNumInputs() const
```

AST · строки 285–285

```
285 Возвращает 0
```

<a id="sym-684847"></a>

## Metasound::Frontend::FInvalidNodeController::GetNumOutputs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 286 · function

```
int32 Metasound::Frontend::FInvalidNodeController::GetNumOutputs() const
```

AST · строки 286–286

```
286 Возвращает 0
```

<a id="sym-684848"></a>

## Metasound::Frontend::FInvalidNodeController::GetNodeName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 288 · function

```
const FVertexName & Metasound::Frontend::FInvalidNodeController::GetNodeName() const
```

Возвращает результат Invalid::GetInvalidName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 288–288

```
288 Возвращает Invalid::GetInvalidName()
```

<a id="sym-684849"></a>

## Metasound::Frontend::FInvalidNodeController::SetNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 290 · function

```
void Metasound::Frontend::FInvalidNodeController::SetNodeConfiguration(TInstancedStruct<FMetaSoundFrontendNodeConfiguration> InConfig)
```

AST · строки 290–290

```
290 Пустое тело функции.
```

<a id="sym-684850"></a>

## Metasound::Frontend::FInvalidNodeController::GetNodeConfiguration

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 291 · function

```
TConstStructView<FMetaSoundFrontendNodeConfiguration> Metasound::Frontend::FInvalidNodeController::GetNodeConfiguration() const
```

AST · строки 291–291

```
291 Возвращает TConstStructView<FMetaSoundFrontendNodeConfiguration>{}
```

<a id="sym-684851"></a>

## Metasound::Frontend::FInvalidNodeController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 294 · function

```
FText Metasound::Frontend::FInvalidNodeController::GetDisplayName() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684852"></a>

## Metasound::Frontend::FInvalidNodeController::GetDisplayTitle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 295 · function

```
const FText & Metasound::Frontend::FInvalidNodeController::GetDisplayTitle() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 295–295

```
295 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684853"></a>

## Metasound::Frontend::FInvalidNodeController::SetDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 296 · function

```
void Metasound::Frontend::FInvalidNodeController::SetDescription(const FText & InDescription)
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-684854"></a>

## Metasound::Frontend::FInvalidNodeController::SetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 297 · function

```
void Metasound::Frontend::FInvalidNodeController::SetDisplayName(const FText & InText)
```

AST · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-684855"></a>

## Metasound::Frontend::FInvalidNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 301 · function

```
FDocumentAccess Metasound::Frontend::FInvalidNodeController::ShareAccess()
```

Возвращает результат FDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает FDocumentAccess()
```

<a id="sym-684856"></a>

## Metasound::Frontend::FInvalidNodeController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 302 · function

```
FConstDocumentAccess Metasound::Frontend::FInvalidNodeController::ShareAccess() const
```

Возвращает результат FConstDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает FConstDocumentAccess()
```

<a id="sym-684857"></a>

## Metasound::Frontend::FInvalidGraphController::FInvalidGraphController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 312 · prototype

```
Metasound::Frontend::FInvalidGraphController::FInvalidGraphController()
```

Явное объявление · строки 312–312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684858"></a>

## Metasound::Frontend::FInvalidGraphController::~FInvalidGraphController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 313 · prototype

```
Metasound::Frontend::FInvalidGraphController::~FInvalidGraphController()
```

Явное объявление · строки 313–313

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684859"></a>

## Metasound::Frontend::FInvalidGraphController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 315 · function

```
bool Metasound::Frontend::FInvalidGraphController::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–315

```
315 Возвращает false
```

<a id="sym-684860"></a>

## Metasound::Frontend::FInvalidGraphController::GetClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 316 · function

```
FGuid Metasound::Frontend::FInvalidGraphController::GetClassID() const
```

AST · строки 316–316

```
316 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684861"></a>

## Metasound::Frontend::FInvalidGraphController::GetDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 319 · function

```
FText Metasound::Frontend::FInvalidGraphController::GetDisplayName() const
```

Возвращает результат Invalid::GetInvalidText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает Invalid::GetInvalidText()
```

<a id="sym-684862"></a>

## Metasound::Frontend::FInvalidGraphController::GetInputVertexNames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 322 · function

```
TArray<FVertexName> Metasound::Frontend::FInvalidGraphController::GetInputVertexNames() const
```

AST · строки 322–322

```
322 Возвращает TArray<FVertexName>()
```

<a id="sym-684863"></a>

## Metasound::Frontend::FInvalidGraphController::GetOutputVertexNames

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 323 · function

```
TArray<FVertexName> Metasound::Frontend::FInvalidGraphController::GetOutputVertexNames() const
```

AST · строки 323–323

```
323 Возвращает TArray<FVertexName>()
```

<a id="sym-684864"></a>

## Metasound::Frontend::FInvalidGraphController::GetNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 325 · function

```
TArray<FNodeHandle> Metasound::Frontend::FInvalidGraphController::GetNodes()
```

AST · строки 325–325

```
325 Возвращает TArray<FNodeHandle>()
```

<a id="sym-684865"></a>

## Metasound::Frontend::FInvalidGraphController::GetConstNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 326 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FInvalidGraphController::GetConstNodes() const
```

AST · строки 326–326

```
326 Возвращает TArray<FConstNodeHandle>()
```

<a id="sym-684866"></a>

## Metasound::Frontend::FInvalidGraphController::GetNodeWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 328 · function

```
FConstNodeHandle Metasound::Frontend::FInvalidGraphController::GetNodeWithID(FGuid InNodeID) const
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684867"></a>

## Metasound::Frontend::FInvalidGraphController::GetNodeWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 329 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::GetNodeWithID(FGuid InNodeID)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684868"></a>

## Metasound::Frontend::FInvalidGraphController::GetOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 331 · function

```
TArray<FNodeHandle> Metasound::Frontend::FInvalidGraphController::GetOutputNodes()
```

AST · строки 331–331

```
331 Возвращает TArray<FNodeHandle>()
```

<a id="sym-684869"></a>

## Metasound::Frontend::FInvalidGraphController::GetInputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 332 · function

```
TArray<FNodeHandle> Metasound::Frontend::FInvalidGraphController::GetInputNodes()
```

AST · строки 332–332

```
332 Возвращает TArray<FNodeHandle>()
```

<a id="sym-684870"></a>

## Metasound::Frontend::FInvalidGraphController::GetConstOutputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 333 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FInvalidGraphController::GetConstOutputNodes() const
```

AST · строки 333–333

```
333 Возвращает TArray<FConstNodeHandle>()
```

<a id="sym-684871"></a>

## Metasound::Frontend::FInvalidGraphController::GetConstInputNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 334 · function

```
TArray<FConstNodeHandle> Metasound::Frontend::FInvalidGraphController::GetConstInputNodes() const
```

AST · строки 334–334

```
334 Возвращает TArray<FConstNodeHandle>()
```

<a id="sym-684872"></a>

## Metasound::Frontend::FInvalidGraphController::AddVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 336 · function

```
FVariableHandle Metasound::Frontend::FInvalidGraphController::AddVariable(const FName & InDataTypeName)
```

Возвращает результат IVariableController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684873"></a>

## Metasound::Frontend::FInvalidGraphController::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 337 · function

```
FVariableHandle Metasound::Frontend::FInvalidGraphController::FindVariable(const FGuid & InVariableID)
```

Возвращает результат IVariableController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684874"></a>

## Metasound::Frontend::FInvalidGraphController::FindVariable

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 338 · function

```
FConstVariableHandle Metasound::Frontend::FInvalidGraphController::FindVariable(const FGuid & InVariableID) const
```

Возвращает результат IVariableController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–338

```
338 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684875"></a>

## Metasound::Frontend::FInvalidGraphController::FindVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 339 · function

```
FVariableHandle Metasound::Frontend::FInvalidGraphController::FindVariableContainingNode(const FGuid & InNodeID)
```

Возвращает результат IVariableController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684876"></a>

## Metasound::Frontend::FInvalidGraphController::FindVariableContainingNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 340 · function

```
FConstVariableHandle Metasound::Frontend::FInvalidGraphController::FindVariableContainingNode(const FGuid & InNodeID) const
```

Возвращает результат IVariableController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–340

```
340 Возвращает IVariableController::GetInvalidHandle()
```

<a id="sym-684877"></a>

## Metasound::Frontend::FInvalidGraphController::GetVariables

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 341 · function

```
TArray<FVariableHandle> Metasound::Frontend::FInvalidGraphController::GetVariables()
```

AST · строки 341–341

```
341 Возвращает TArray<FVariableHandle>()
```

<a id="sym-684878"></a>

## Metasound::Frontend::FInvalidGraphController::GetVariables

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 342 · function

```
TArray<FConstVariableHandle> Metasound::Frontend::FInvalidGraphController::GetVariables() const
```

AST · строки 342–342

```
342 Возвращает TArray<FConstVariableHandle>()
```

<a id="sym-684879"></a>

## Metasound::Frontend::FInvalidGraphController::FindOrAddVariableMutatorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 343 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::FindOrAddVariableMutatorNode(const FGuid & InVariableID)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684880"></a>

## Metasound::Frontend::FInvalidGraphController::AddVariableAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 344 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddVariableAccessorNode(const FGuid & InVariableID)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684881"></a>

## Metasound::Frontend::FInvalidGraphController::AddVariableDeferredAccessorNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 345 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddVariableDeferredAccessorNode(const FGuid & InVariableID)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684882"></a>

## Metasound::Frontend::FInvalidGraphController::GetGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 348 · function

```
const FMetasoundFrontendGraphStyle & Metasound::Frontend::FInvalidGraphController::GetGraphStyle() const
```

Возвращает результат Invalid::GetInvalidGraphStyle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 348–348

```
348 Возвращает Invalid::GetInvalidGraphStyle()
```

<a id="sym-684883"></a>

## Metasound::Frontend::FInvalidGraphController::SetGraphStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 349 · function

```
void Metasound::Frontend::FInvalidGraphController::SetGraphStyle(FMetasoundFrontendGraphStyle InStyle)
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-684884"></a>

## Metasound::Frontend::FInvalidGraphController::GetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 350 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FInvalidGraphController::GetInputStyle() const
```

Возвращает результат Invalid::GetInvalidInterfaceStyle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 350–350

```
350 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-684885"></a>

## Metasound::Frontend::FInvalidGraphController::GetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 351 · function

```
const FMetasoundFrontendInterfaceStyle & Metasound::Frontend::FInvalidGraphController::GetOutputStyle() const
```

Возвращает результат Invalid::GetInvalidInterfaceStyle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–351

```
351 Возвращает Invalid::GetInvalidInterfaceStyle()
```

<a id="sym-684886"></a>

## Metasound::Frontend::FInvalidGraphController::SetInputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 352 · function

```
void Metasound::Frontend::FInvalidGraphController::SetInputStyle(FMetasoundFrontendInterfaceStyle InStyle)
```

AST · строки 352–352

```
352 Пустое тело функции.
```

<a id="sym-684887"></a>

## Metasound::Frontend::FInvalidGraphController::SetOutputStyle

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 353 · function

```
void Metasound::Frontend::FInvalidGraphController::SetOutputStyle(FMetasoundFrontendInterfaceStyle InStyle)
```

AST · строки 353–353

```
353 Пустое тело функции.
```

<a id="sym-684888"></a>

## Metasound::Frontend::FInvalidGraphController::ClearGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 356 · function

```
void Metasound::Frontend::FInvalidGraphController::ClearGraph()
```

Границы Ctags · строки 356–356

```
356 Пустое тело функции.
```

<a id="sym-684889"></a>

## Metasound::Frontend::FInvalidGraphController::IterateConstNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 358 · function

```
void Metasound::Frontend::FInvalidGraphController::IterateConstNodes(TFunctionRef<void (FConstNodeHandle)> InFunction,EMetasoundFrontendClassType InClassType) const
```

AST · строки 358–358

```
358 Пустое тело функции.
```

<a id="sym-684890"></a>

## Metasound::Frontend::FInvalidGraphController::IterateNodes

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 359 · function

```
void Metasound::Frontend::FInvalidGraphController::IterateNodes(TFunctionRef<void (FNodeHandle)> InFunction,EMetasoundFrontendClassType InClassType)
```

AST · строки 359–359

```
359 Пустое тело функции.
```

<a id="sym-684891"></a>

## Metasound::Frontend::FInvalidGraphController::ContainsOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 361 · function

```
bool Metasound::Frontend::FInvalidGraphController::ContainsOutputVertex(const FVertexName & InName,const FName & InTypeName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 361–361

```
361 Возвращает false
```

<a id="sym-684892"></a>

## Metasound::Frontend::FInvalidGraphController::ContainsOutputVertexWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 362 · function

```
bool Metasound::Frontend::FInvalidGraphController::ContainsOutputVertexWithName(const FVertexName & InName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 362–362

```
362 Возвращает false
```

<a id="sym-684893"></a>

## Metasound::Frontend::FInvalidGraphController::ContainsInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 363 · function

```
bool Metasound::Frontend::FInvalidGraphController::ContainsInputVertex(const FVertexName & InName,const FName & InTypeName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 363–363

```
363 Возвращает false
```

<a id="sym-684894"></a>

## Metasound::Frontend::FInvalidGraphController::ContainsInputVertexWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 364 · function

```
bool Metasound::Frontend::FInvalidGraphController::ContainsInputVertexWithName(const FVertexName & InName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 364–364

```
364 Возвращает false
```

<a id="sym-684895"></a>

## Metasound::Frontend::FInvalidGraphController::GetOutputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 366 · function

```
FConstNodeHandle Metasound::Frontend::FInvalidGraphController::GetOutputNodeWithName(const FVertexName & InName) const
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684896"></a>

## Metasound::Frontend::FInvalidGraphController::GetInputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 367 · function

```
FConstNodeHandle Metasound::Frontend::FInvalidGraphController::GetInputNodeWithName(const FVertexName & InName) const
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–367

```
367 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684897"></a>

## Metasound::Frontend::FInvalidGraphController::GetOutputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 368 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::GetOutputNodeWithName(const FVertexName & InName)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684898"></a>

## Metasound::Frontend::FInvalidGraphController::GetInputNodeWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 369 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::GetInputNodeWithName(const FVertexName & InName)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–369

```
369 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684899"></a>

## Metasound::Frontend::FInvalidGraphController::FindClassInputWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 371 · function

```
FConstClassInputAccessPtr Metasound::Frontend::FInvalidGraphController::FindClassInputWithName(const FVertexName & InName) const
```

Возвращает результат FConstClassInputAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает FConstClassInputAccessPtr()
```

<a id="sym-684900"></a>

## Metasound::Frontend::FInvalidGraphController::FindClassOutputWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 372 · function

```
FConstClassOutputAccessPtr Metasound::Frontend::FInvalidGraphController::FindClassOutputWithName(const FVertexName & InName) const
```

Возвращает результат FConstClassOutputAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–372

```
372 Возвращает FConstClassOutputAccessPtr()
```

<a id="sym-684901"></a>

## Metasound::Frontend::FInvalidGraphController::AddInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 374 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddInputVertex(const FMetasoundFrontendClassInput & InDescription)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–374

```
374 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684902"></a>

## Metasound::Frontend::FInvalidGraphController::RemoveInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 375 · function

```
bool Metasound::Frontend::FInvalidGraphController::RemoveInputVertex(const FVertexName & InputName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 375–375

```
375 Возвращает false
```

<a id="sym-684903"></a>

## Metasound::Frontend::FInvalidGraphController::AddOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 377 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddOutputVertex(const FMetasoundFrontendClassOutput & InDescription)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684904"></a>

## Metasound::Frontend::FInvalidGraphController::AddOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 378 · function

```
TSharedRef<INodeController> Metasound::Frontend::FInvalidGraphController::AddOutputVertex(const FVertexName & InName,const FName InTypeName)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–378

```
378 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684905"></a>

## Metasound::Frontend::FInvalidGraphController::RemoveOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 379 · function

```
bool Metasound::Frontend::FInvalidGraphController::RemoveOutputVertex(const FVertexName & OutputName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 379–379

```
379 Возвращает false
```

<a id="sym-684906"></a>

## Metasound::Frontend::FInvalidGraphController::GetPreferredLiteralTypeForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 383 · function

```
ELiteralType Metasound::Frontend::FInvalidGraphController::GetPreferredLiteralTypeForInputVertex(const FVertexName & InInputName) const
```

AST · строки 383–383

```
383 Возвращает ELiteralType::Invalid
```

<a id="sym-684907"></a>

## Metasound::Frontend::FInvalidGraphController::GetSupportedClassForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 386 · function

```
UClass * Metasound::Frontend::FInvalidGraphController::GetSupportedClassForInputVertex(const FVertexName & InInputName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 386–386

```
386 Возвращает nullptr
```

<a id="sym-684908"></a>

## Metasound::Frontend::FInvalidGraphController::GetVertexIDForInputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 388 · function

```
FGuid Metasound::Frontend::FInvalidGraphController::GetVertexIDForInputVertex(const FVertexName & InInputName) const
```

AST · строки 388–388

```
388 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684909"></a>

## Metasound::Frontend::FInvalidGraphController::GetVertexIDForOutputVertex

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 389 · function

```
FGuid Metasound::Frontend::FInvalidGraphController::GetVertexIDForOutputVertex(const FVertexName & InOutputName) const
```

AST · строки 389–389

```
389 Возвращает Metasound::FrontendInvalidID
```

<a id="sym-684910"></a>

## Metasound::Frontend::FInvalidGraphController::GetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 391 · function

```
FMetasoundFrontendLiteral Metasound::Frontend::FInvalidGraphController::GetDefaultInput(const FGuid & InVertexID) const
```

AST · строки 391–391

```
391 Возвращает FMetasoundFrontendLiteral{}
```

<a id="sym-684911"></a>

## Metasound::Frontend::FInvalidGraphController::GetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 393 · function

```
FMetasoundFrontendLiteral Metasound::Frontend::FInvalidGraphController::GetDefaultInput(const FGuid & InVertexID,TArrayView<const FGuid> InPageOrder) const
```

AST · строки 393–393

```
393 Возвращает FMetasoundFrontendLiteral{}
```

<a id="sym-684912"></a>

## Metasound::Frontend::FInvalidGraphController::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 399 · function

```
bool Metasound::Frontend::FInvalidGraphController::SetDefaultInput(const FGuid & InVertexID,const FMetasoundFrontendLiteral & InLiteral)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 399–399

```
399 Возвращает false
```

<a id="sym-684913"></a>

## Metasound::Frontend::FInvalidGraphController::SetDefaultInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 401 · function

```
bool Metasound::Frontend::FInvalidGraphController::SetDefaultInput(const FGuid & InVertexID,const FMetasoundFrontendLiteral & InLiteral,TArrayView<const FGuid> InPageOrder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–401

```
401 Возвращает false
```

<a id="sym-684914"></a>

## Metasound::Frontend::FInvalidGraphController::SetDefaultInputToDefaultLiteralOfType

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 403 · function

```
bool Metasound::Frontend::FInvalidGraphController::SetDefaultInputToDefaultLiteralOfType(const FGuid & InVertexID)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 403–403

```
403 Возвращает false
```

<a id="sym-684915"></a>

## Metasound::Frontend::FInvalidGraphController::GetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 406 · function

```
const FText & Metasound::Frontend::FInvalidGraphController::GetInputDescription(const FVertexName & InName) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–406

```
406 Возвращает FText::GetEmpty()
```

<a id="sym-684916"></a>

## Metasound::Frontend::FInvalidGraphController::GetOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 407 · function

```
const FText & Metasound::Frontend::FInvalidGraphController::GetOutputDescription(const FVertexName & InName) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 407–407

```
407 Возвращает FText::GetEmpty()
```

<a id="sym-684917"></a>

## Metasound::Frontend::FInvalidGraphController::SetInputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 409 · function

```
void Metasound::Frontend::FInvalidGraphController::SetInputDescription(const FVertexName & InName,const FText & InDescription)
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-684918"></a>

## Metasound::Frontend::FInvalidGraphController::SetOutputDescription

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 410 · function

```
void Metasound::Frontend::FInvalidGraphController::SetOutputDescription(const FVertexName & InName,const FText & InDescription)
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-684919"></a>

## Metasound::Frontend::FInvalidGraphController::SetInputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 411 · function

```
void Metasound::Frontend::FInvalidGraphController::SetInputDisplayName(const FVertexName & InName,const FText & InDisplayName)
```

AST · строки 411–411

```
411 Пустое тело функции.
```

<a id="sym-684920"></a>

## Metasound::Frontend::FInvalidGraphController::SetOutputDisplayName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 412 · function

```
void Metasound::Frontend::FInvalidGraphController::SetOutputDisplayName(const FVertexName & InName,const FText & InDisplayName)
```

AST · строки 412–412

```
412 Пустое тело функции.
```

<a id="sym-684921"></a>

## Metasound::Frontend::FInvalidGraphController::GetSortOrderIndexForInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 415 · function

```
int32 Metasound::Frontend::FInvalidGraphController::GetSortOrderIndexForInput(const FVertexName & InName) const
```

AST · строки 415–415

```
415 Возвращает 0
```

<a id="sym-684922"></a>

## Metasound::Frontend::FInvalidGraphController::GetSortOrderIndexForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 416 · function

```
int32 Metasound::Frontend::FInvalidGraphController::GetSortOrderIndexForOutput(const FVertexName & InName) const
```

AST · строки 416–416

```
416 Возвращает 0
```

<a id="sym-684923"></a>

## Metasound::Frontend::FInvalidGraphController::SetSortOrderIndexForInput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 419 · function

```
void Metasound::Frontend::FInvalidGraphController::SetSortOrderIndexForInput(const FVertexName & InName,int32 InSortOrderIndex)
```

AST · строки 419–419

```
419 Пустое тело функции.
```

<a id="sym-684924"></a>

## Metasound::Frontend::FInvalidGraphController::SetSortOrderIndexForOutput

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 420 · function

```
void Metasound::Frontend::FInvalidGraphController::SetSortOrderIndexForOutput(const FVertexName & InName,int32 InSortOrderIndex)
```

AST · строки 420–420

```
420 Пустое тело функции.
```

<a id="sym-684925"></a>

## Metasound::Frontend::FInvalidGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 423 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddNode(const FNodeRegistryKey & InNodeClass,FGuid InNodeGuid)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–423

```
423 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684926"></a>

## Metasound::Frontend::FInvalidGraphController::AddNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 424 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddNode(const FMetasoundFrontendClassMetadata & InNodeClass,FGuid InNodeGuid)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684927"></a>

## Metasound::Frontend::FInvalidGraphController::AddDuplicateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 425 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddDuplicateNode(const INodeController & InNode)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684928"></a>

## Metasound::Frontend::FInvalidGraphController::AddTemplateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 426 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddTemplateNode(const FNodeRegistryKey & InNodeClass,FMetasoundFrontendNodeInterface && InNodeInterface,FGuid InNodeGuid)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–426

```
426 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684929"></a>

## Metasound::Frontend::FInvalidGraphController::AddTemplateNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 427 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::AddTemplateNode(const INodeTemplate & InNodeTemplate,FNodeTemplateGenerateInterfaceParams Params,FGuid InNodeGuid=FGuid::NewGuid ())
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–427

```
427 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684930"></a>

## Metasound::Frontend::FInvalidGraphController::RemoveNode

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 430 · function

```
bool Metasound::Frontend::FInvalidGraphController::RemoveNode(INodeController & InNode)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 430–430

```
430 Возвращает false
```

<a id="sym-684931"></a>

## Metasound::Frontend::FInvalidGraphController::GetGraphMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 433 · function

```
const FMetasoundFrontendClassMetadata & Metasound::Frontend::FInvalidGraphController::GetGraphMetadata() const
```

Возвращает результат Invalid::GetInvalidClassMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 433–433

```
433 Возвращает Invalid::GetInvalidClassMetadata()
```

<a id="sym-684932"></a>

## Metasound::Frontend::FInvalidGraphController::SetGraphMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 435 · function

```
void Metasound::Frontend::FInvalidGraphController::SetGraphMetadata(const FMetasoundFrontendClassMetadata & InMetadata)
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-684933"></a>

## Metasound::Frontend::FInvalidGraphController::CreateEmptySubgraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 437 · function

```
FNodeHandle Metasound::Frontend::FInvalidGraphController::CreateEmptySubgraph(const FMetasoundFrontendClassMetadata & InInfo)
```

Возвращает результат INodeController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает INodeController::GetInvalidHandle()
```

<a id="sym-684934"></a>

## Metasound::Frontend::FInvalidGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 439 · prototype

```
UE_API FDocumentHandle Metasound::Frontend::FInvalidGraphController::GetOwningDocument()
```

Реализация для этой записи пока не установлена.

<a id="sym-684935"></a>

## Metasound::Frontend::FInvalidGraphController::GetOwningDocument

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 440 · prototype

```
UE_API FConstDocumentHandle Metasound::Frontend::FInvalidGraphController::GetOwningDocument() const
```

Реализация для этой записи пока не установлена.

<a id="sym-684936"></a>

## Metasound::Frontend::FInvalidGraphController::UpdateInterfaceChangeID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 442 · function

```
void Metasound::Frontend::FInvalidGraphController::UpdateInterfaceChangeID()
```

AST · строки 442–442

```
442 Пустое тело функции.
```

<a id="sym-684937"></a>

## Metasound::Frontend::FInvalidGraphController::FindInputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 444 · function

```
const FMetasoundFrontendClassInput * Metasound::Frontend::FInvalidGraphController::FindInputDescriptionWithName(const FVertexName & InName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 444–444

```
444 Возвращает nullptr
```

<a id="sym-684938"></a>

## Metasound::Frontend::FInvalidGraphController::FindInputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 445 · function

```
const FMetasoundFrontendClassInput * Metasound::Frontend::FInvalidGraphController::FindInputDescriptionWithVertexID(const FGuid & InVertexID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 445–445

```
445 Возвращает nullptr
```

<a id="sym-684939"></a>

## Metasound::Frontend::FInvalidGraphController::FindOutputDescriptionWithName

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 446 · function

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::FInvalidGraphController::FindOutputDescriptionWithName(const FVertexName & InName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 446–446

```
446 Возвращает nullptr
```

<a id="sym-684940"></a>

## Metasound::Frontend::FInvalidGraphController::FindOutputDescriptionWithVertexID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 447 · function

```
const FMetasoundFrontendClassOutput * Metasound::Frontend::FInvalidGraphController::FindOutputDescriptionWithVertexID(const FGuid & InVertexID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 447–447

```
447 Возвращает nullptr
```

<a id="sym-684941"></a>

## Metasound::Frontend::FInvalidGraphController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 450 · function

```
FDocumentAccess Metasound::Frontend::FInvalidGraphController::ShareAccess()
```

Возвращает результат FDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–450

```
450 Возвращает FDocumentAccess()
```

<a id="sym-684942"></a>

## Metasound::Frontend::FInvalidGraphController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 451 · function

```
FConstDocumentAccess Metasound::Frontend::FInvalidGraphController::ShareAccess() const
```

Возвращает результат FConstDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 451–451

```
451 Возвращает FConstDocumentAccess()
```

<a id="sym-684943"></a>

## Metasound::Frontend::FInvalidDocumentController::FInvalidDocumentController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 461 · prototype

```
Metasound::Frontend::FInvalidDocumentController::FInvalidDocumentController()
```

Явное объявление · строки 461–461

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684944"></a>

## Metasound::Frontend::FInvalidDocumentController::~FInvalidDocumentController

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 462 · prototype

```
Metasound::Frontend::FInvalidDocumentController::~FInvalidDocumentController()
```

Явное объявление · строки 462–462

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-684945"></a>

## Metasound::Frontend::FInvalidDocumentController::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 464 · function

```
bool Metasound::Frontend::FInvalidDocumentController::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 464–464

```
464 Возвращает false
```

<a id="sym-684946"></a>

## Metasound::Frontend::FInvalidDocumentController::GetDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 466 · function

```
const TArray<FMetasoundFrontendClass> & Metasound::Frontend::FInvalidDocumentController::GetDependencies() const
```

Возвращает результат Invalid::GetInvalidClassArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 466–466

```
466 Возвращает Invalid::GetInvalidClassArray()
```

<a id="sym-684947"></a>

## Metasound::Frontend::FInvalidDocumentController::IterateDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 467 · function

```
void Metasound::Frontend::FInvalidDocumentController::IterateDependencies(TFunctionRef<void (FMetasoundFrontendClass &)> InFunction)
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-684948"></a>

## Metasound::Frontend::FInvalidDocumentController::IterateDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 468 · function

```
void Metasound::Frontend::FInvalidDocumentController::IterateDependencies(TFunctionRef<void (const FMetasoundFrontendClass &)> InFunction) const
```

AST · строки 468–468

```
468 Пустое тело функции.
```

<a id="sym-684949"></a>

## Metasound::Frontend::FInvalidDocumentController::GetSubgraphs

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 469 · function

```
const TArray<FMetasoundFrontendGraphClass> & Metasound::Frontend::FInvalidDocumentController::GetSubgraphs() const
```

Возвращает результат Invalid::GetInvalidGraphClassArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 469–469

```
469 Возвращает Invalid::GetInvalidGraphClassArray()
```

<a id="sym-684950"></a>

## Metasound::Frontend::FInvalidDocumentController::GetRootGraphClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 470 · function

```
const FMetasoundFrontendGraphClass & Metasound::Frontend::FInvalidDocumentController::GetRootGraphClass() const
```

Возвращает результат Invalid::GetInvalidGraphClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 470–470

```
470 Возвращает Invalid::GetInvalidGraphClass()
```

<a id="sym-684951"></a>

## Metasound::Frontend::FInvalidDocumentController::SetRootGraphClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 471 · function

```
void Metasound::Frontend::FInvalidDocumentController::SetRootGraphClass(FMetasoundFrontendGraphClass && InClass)
```

AST · строки 471–471

```
471 Пустое тело функции.
```

<a id="sym-684952"></a>

## Metasound::Frontend::FInvalidDocumentController::FindDependencyWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 473 · function

```
FConstClassAccessPtr Metasound::Frontend::FInvalidDocumentController::FindDependencyWithID(FGuid InClassID) const
```

Возвращает результат FConstClassAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает FConstClassAccessPtr()
```

<a id="sym-684953"></a>

## Metasound::Frontend::FInvalidDocumentController::FindSubgraphWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 474 · function

```
FConstGraphClassAccessPtr Metasound::Frontend::FInvalidDocumentController::FindSubgraphWithID(FGuid InClassID) const
```

Возвращает результат FConstGraphClassAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–474

```
474 Возвращает FConstGraphClassAccessPtr()
```

<a id="sym-684954"></a>

## Metasound::Frontend::FInvalidDocumentController::FindClassWithID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 475 · function

```
FConstClassAccessPtr Metasound::Frontend::FInvalidDocumentController::FindClassWithID(FGuid InClassID) const
```

Возвращает результат FConstClassAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–475

```
475 Возвращает FConstClassAccessPtr()
```

<a id="sym-684955"></a>

## Metasound::Frontend::FInvalidDocumentController::FindClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 477 · function

```
FConstClassAccessPtr Metasound::Frontend::FInvalidDocumentController::FindClass(const FNodeRegistryKey & InKey) const
```

Возвращает результат FConstClassAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает FConstClassAccessPtr()
```

<a id="sym-684956"></a>

## Metasound::Frontend::FInvalidDocumentController::FindOrAddClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 478 · function

```
FConstClassAccessPtr Metasound::Frontend::FInvalidDocumentController::FindOrAddClass(const FNodeRegistryKey & InKey,bool bInRefreshFromRegistry)
```

Возвращает результат FConstClassAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–478

```
478 Возвращает FConstClassAccessPtr()
```

<a id="sym-684957"></a>

## Metasound::Frontend::FInvalidDocumentController::FindClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 479 · function

```
FConstClassAccessPtr Metasound::Frontend::FInvalidDocumentController::FindClass(const FMetasoundFrontendClassMetadata & InMetadata) const
```

Возвращает результат FConstClassAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает FConstClassAccessPtr()
```

<a id="sym-684958"></a>

## Metasound::Frontend::FInvalidDocumentController::FindOrAddClass

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 480 · function

```
FConstClassAccessPtr Metasound::Frontend::FInvalidDocumentController::FindOrAddClass(const FMetasoundFrontendClassMetadata & InMetadata)
```

Возвращает результат FConstClassAccessPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает FConstClassAccessPtr()
```

<a id="sym-684959"></a>

## Metasound::Frontend::FInvalidDocumentController::AddDuplicateSubgraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 481 · function

```
FGraphHandle Metasound::Frontend::FInvalidDocumentController::AddDuplicateSubgraph(const IGraphController & InGraph)
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–481

```
481 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684960"></a>

## Metasound::Frontend::FInvalidDocumentController::GetInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 483 · function

```
const TSet<FMetasoundFrontendVersion> & Metasound::Frontend::FInvalidDocumentController::GetInterfaceVersions() const
```

Границы Ctags · строки 483–483

```
483 Объявляет — static const TSet<FMetasoundFrontendVersion> EmptyArray;
483 Возвращает EmptyArray
```

<a id="sym-684961"></a>

## Metasound::Frontend::FInvalidDocumentController::AddInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 484 · function

```
void Metasound::Frontend::FInvalidDocumentController::AddInterfaceVersion(const FMetasoundFrontendVersion & InVersion)
```

AST · строки 484–484

```
484 Пустое тело функции.
```

<a id="sym-684962"></a>

## Metasound::Frontend::FInvalidDocumentController::RemoveInterfaceVersion

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 485 · function

```
void Metasound::Frontend::FInvalidDocumentController::RemoveInterfaceVersion(const FMetasoundFrontendVersion & InVersion)
```

AST · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-684963"></a>

## Metasound::Frontend::FInvalidDocumentController::ClearInterfaceVersions

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 486 · function

```
void Metasound::Frontend::FInvalidDocumentController::ClearInterfaceVersions()
```

AST · строки 486–486

```
486 Пустое тело функции.
```

<a id="sym-684964"></a>

## Metasound::Frontend::FInvalidDocumentController::SetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 488 · function

```
void Metasound::Frontend::FInvalidDocumentController::SetMetadata(const FMetasoundFrontendDocumentMetadata & InMetadata)
```

AST · строки 488–488

```
488 Пустое тело функции.
```

<a id="sym-684965"></a>

## Metasound::Frontend::FInvalidDocumentController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 489 · function

```
const FMetasoundFrontendDocumentMetadata & Metasound::Frontend::FInvalidDocumentController::GetMetadata() const
```

Возвращает результат Invalid::GetInvalidDocumentMetadata без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 489–489

```
489 Возвращает Invalid::GetInvalidDocumentMetadata()
```

<a id="sym-684966"></a>

## Metasound::Frontend::FInvalidDocumentController::GetMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 490 · function

```
FMetasoundFrontendDocumentMetadata * Metasound::Frontend::FInvalidDocumentController::GetMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 490–490

```
490 Возвращает nullptr
```

<a id="sym-684967"></a>

## Metasound::Frontend::FInvalidDocumentController::RemoveUnreferencedDependencies

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 492 · function

```
void Metasound::Frontend::FInvalidDocumentController::RemoveUnreferencedDependencies()
```

AST · строки 492–492

```
492 Пустое тело функции.
```

<a id="sym-684968"></a>

## Metasound::Frontend::FInvalidDocumentController::SynchronizeDependencyMetadata

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 493 · function

```
TArray<FConstClassAccessPtr> Metasound::Frontend::FInvalidDocumentController::SynchronizeDependencyMetadata()
```

AST · строки 493–493

```
493 Возвращает { }
```

<a id="sym-684969"></a>

## Metasound::Frontend::FInvalidDocumentController::GetSubgraphHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 495 · function

```
TArray<FGraphHandle> Metasound::Frontend::FInvalidDocumentController::GetSubgraphHandles()
```

AST · строки 495–495

```
495 Возвращает TArray<FGraphHandle>()
```

<a id="sym-684970"></a>

## Metasound::Frontend::FInvalidDocumentController::GetSubgraphHandles

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 497 · function

```
TArray<FConstGraphHandle> Metasound::Frontend::FInvalidDocumentController::GetSubgraphHandles() const
```

AST · строки 497–497

```
497 Возвращает TArray<FConstGraphHandle>()
```

<a id="sym-684971"></a>

## Metasound::Frontend::FInvalidDocumentController::GetSubgraphWithClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 499 · function

```
FGraphHandle Metasound::Frontend::FInvalidDocumentController::GetSubgraphWithClassID(FGuid InClassID)
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–499

```
499 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684972"></a>

## Metasound::Frontend::FInvalidDocumentController::GetSubgraphWithClassID

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 501 · function

```
FConstGraphHandle Metasound::Frontend::FInvalidDocumentController::GetSubgraphWithClassID(FGuid InClassID) const
```

Возвращает результат IGraphController::GetInvalidHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–501

```
501 Возвращает IGraphController::GetInvalidHandle()
```

<a id="sym-684973"></a>

## Metasound::Frontend::FInvalidDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 503 · prototype

```
UE_API TSharedRef<IGraphController> Metasound::Frontend::FInvalidDocumentController::GetRootGraph()
```

[Разбор связанной реализации](symbols-0685.md#sym-684697)

<a id="sym-684974"></a>

## Metasound::Frontend::FInvalidDocumentController::GetRootGraph

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 504 · prototype

```
UE_API TSharedRef<const IGraphController> Metasound::Frontend::FInvalidDocumentController::GetRootGraph() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684698)

<a id="sym-684975"></a>

## Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 505 · prototype

```
UE_API FDocumentAccessPtr Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr()
```

[Разбор связанной реализации](symbols-0685.md#sym-684699)

<a id="sym-684976"></a>

## Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 506 · prototype

```
UE_API const FDocumentAccessPtr Metasound::Frontend::FInvalidDocumentController::GetDocumentPtr() const
```

[Разбор связанной реализации](symbols-0685.md#sym-684700)

<a id="sym-684977"></a>

## Metasound::Frontend::FInvalidDocumentController::ExportToJSONAsset

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 508 · function

```
bool Metasound::Frontend::FInvalidDocumentController::ExportToJSONAsset(const FString & InAbsolutePath) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 508–508

```
508 Возвращает false
```

<a id="sym-684978"></a>

## Metasound::Frontend::FInvalidDocumentController::ExportToJSON

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 509 · function

```
FString Metasound::Frontend::FInvalidDocumentController::ExportToJSON() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–509

```
509 Возвращает FString()
```

<a id="sym-684979"></a>

## Metasound::Frontend::FInvalidDocumentController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 513 · function

```
FDocumentAccess Metasound::Frontend::FInvalidDocumentController::ShareAccess()
```

Возвращает результат FDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–513

```
513 Возвращает FDocumentAccess()
```

<a id="sym-684980"></a>

## Metasound::Frontend::FInvalidDocumentController::ShareAccess

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendInvalidController.h, строка 514 · function

```
FConstDocumentAccess Metasound::Frontend::FInvalidDocumentController::ShareAccess() const
```

Возвращает результат FConstDocumentAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–514

```
514 Возвращает FConstDocumentAccess()
```

<a id="sym-684981"></a>

## LexToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 13 · function

```
FString LexToString(Metasound::FLiteral::FNone InValue)
```

AST · строки 13–16

```
15 Возвращает FString(TEXT(""))
```

<a id="sym-684982"></a>

## MetasoundFrontendLiteralPrivate::TLiteralValueToStringHelper::Convert

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 27 · function

```
FString MetasoundFrontendLiteralPrivate::TLiteralValueToStringHelper::Convert(const Type & InType)
```

Возвращает результат LexToString с аргументами InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LexToString(InType)
```

<a id="sym-684983"></a>

## MetasoundFrontendLiteralPrivate::TLiteralValueToStringHelper::Convert

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 37 · function

```
FString MetasoundFrontendLiteralPrivate::TLiteralValueToStringHelper::Convert(const TObjectPtr<UObject> InObject)
```

AST · строки 37–47

```
42 Если (!InObject)
44   Возвращает FString()
46 Возвращает InObject->GetPathName()
```

<a id="sym-684984"></a>

## MetasoundFrontendLiteralPrivate::TLiteralValueToStringHelper::Convert

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 56 · function

```
FString MetasoundFrontendLiteralPrivate::TLiteralValueToStringHelper::Convert(const FArrayType & InArray)
```

AST · строки 56–73

```
58 Объявляет — TStringBuilder<ArrayStringAllocatedBytes> Builder;
59 Операция — Builder << TEXT("[")
61 Цикл — for (int32 i = 0; i < InArray.Num(); i++)
63   Если (i> 0)
65     Операция — Builder << TEXT(", ")
67   Операция — Builder << TLiteralValueToStringHelper<ElementType>::Convert(InArray[i])
70 Операция — Builder << TEXT("]")
72 Возвращает FString(Builder)
```

<a id="sym-684985"></a>

## MetasoundFrontendLiteralPrivate::TLiteralValueToString

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 77 · function

```
FString MetasoundFrontendLiteralPrivate::TLiteralValueToString(const Type & InType)
```

AST · строки 77–82

```
81 Возвращает TLiteralValueToStringHelper<Type>::Convert(InType)
```

<a id="sym-684986"></a>

## FMetasoundFrontendLiteral::FMetasoundFrontendLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 85 · function

```
FMetasoundFrontendLiteral::FMetasoundFrontendLiteral(const Metasound::FLiteral & InLiteral)
```

Передаёт управление this->SetFromLiteral с аргументами InLiteral. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает this->SetFromLiteral(InLiteral)
```

<a id="sym-684987"></a>

## FMetasoundFrontendLiteral::FMetasoundFrontendLiteral

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 90 · function

```
FMetasoundFrontendLiteral::FMetasoundFrontendLiteral(const FAudioParameter & InParameter)
```

AST · строки 90–173

```
92 Выбор ветви — switch (InParameter.ParamType)
94   Ветка EAudioParameterType::Trigger
95   Ветка EAudioParameterType::Boolean
97     Вызывает Set(InParameter.BoolParam)
99     Выходит из ближайшего цикла или switch — break;
101   Ветка EAudioParameterType::BooleanArray
103     Вызывает Set(InParameter.ArrayBoolParam)
105     Выходит из ближайшего цикла или switch — break;
107   Ветка EAudioParameterType::Float
109     Вызывает Set(InParameter.FloatParam)
111     Выходит из ближайшего цикла или switch — break;
113   Ветка EAudioParameterType::FloatArray
115     Вызывает Set(InParameter.ArrayFloatParam)
117     Выходит из ближайшего цикла или switch — break;
119   Ветка EAudioParameterType::Integer
121     Вызывает Set(InParameter.IntParam)
123     Выходит из ближайшего цикла или switch — break;
125   Ветка EAudioParameterType::IntegerArray
127     Вызывает Set(InParameter.ArrayIntParam)
129     Выходит из ближайшего цикла или switch — break;
131   Ветка EAudioParameterType::None
133     Вызывает Set(FMetasoundFrontendLiteral::FDefault())
135     Выходит из ближайшего цикла или switch — break;
137   Ветка EAudioParameterType::NoneArray
139     Вызывает Set(FMetasoundFrontendLiteral::FDefaultArray{ InParameter.IntParam })
141     Выходит из ближайшего цикла или switch — break;
143   Ветка EAudioParameterType::Object
145     Вызывает Set(InParameter.ObjectParam)
147     Выходит из ближайшего цикла или switch — break;
149   Ветка EAudioParameterType::ObjectArray
151     Вызывает Set(InParameter.ArrayObjectParam)
153     Выходит из ближайшего цикла или switch — break;
155   Ветка EAudioParameterType::String
157     Вызывает Set(InParameter.StringParam)
159     Выходит из ближайшего цикла или switch — break;
161   Ветка EAudioParameterType::StringArray
163     Вызывает Set(InParameter.ArrayStringParam)
165     Выходит из ближайшего цикла или switch — break;
167   Ветка default
169     Операция — static_assert(static_cast<int32>(EAudioParameterType::COUNT) == 13, "Possible missing switch case coverage");
170     Вызывает checkNoEntry()
```

<a id="sym-684988"></a>

## FMetasoundFrontendLiteral::IsArray

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 176 · function

```
bool FMetasoundFrontendLiteral::IsArray() const
```

AST · строки 176–204

```
178 Выбор ветви — switch (Type)
180   Ветка EMetasoundFrontendLiteralType::NoneArray
181   Ветка EMetasoundFrontendLiteralType::BooleanArray
182   Ветка EMetasoundFrontendLiteralType::IntegerArray
183   Ветка EMetasoundFrontendLiteralType::FloatArray
184   Ветка EMetasoundFrontendLiteralType::StringArray
185   Ветка EMetasoundFrontendLiteralType::UObjectArray
186     Возвращает true
188   Ветка EMetasoundFrontendLiteralType::None
189   Ветка EMetasoundFrontendLiteralType::Boolean
190   Ветка EMetasoundFrontendLiteralType::Integer
191   Ветка EMetasoundFrontendLiteralType::Float
192   Ветка EMetasoundFrontendLiteralType::String
193   Ветка EMetasoundFrontendLiteralType::UObject
194   Ветка EMetasoundFrontendLiteralType::Invalid
195     Возвращает false
197   Ветка default
198   Операция — static_assert(static_cast<int32>(EMetasoundFrontendLiteralType::Invalid) == 12, "Possible missing EMetasoundFrontendLiteralType case coverage");
200   Вызывает checkNoEntry()
201   Возвращает false
```

<a id="sym-684989"></a>

## FMetasoundFrontendLiteral::IsEqual

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 206 · function

```
bool FMetasoundFrontendLiteral::IsEqual(const FMetasoundFrontendLiteral & InOther) const
```

AST · строки 206–243

```
208 Если (InOther.GetType() != GetType())
210   Возвращает false
213 Выбор ветви — switch (Type)
215   Ветка EMetasoundFrontendLiteralType::Boolean
216   Ветка EMetasoundFrontendLiteralType::BooleanArray
217     Возвращает AsBoolean == InOther.AsBoolean
219   Ветка EMetasoundFrontendLiteralType::Float
220   Ветка EMetasoundFrontendLiteralType::FloatArray
221     Возвращает AsFloat == InOther.AsFloat
223   Ветка EMetasoundFrontendLiteralType::Integer
224   Ветка EMetasoundFrontendLiteralType::IntegerArray
225     Возвращает AsInteger == InOther.AsInteger
227   Ветка EMetasoundFrontendLiteralType::None
228   Ветка EMetasoundFrontendLiteralType::NoneArray
229     Возвращает AsNumDefault == InOther.AsNumDefault
231   Ветка EMetasoundFrontendLiteralType::String
232   Ветка EMetasoundFrontendLiteralType::StringArray
233     Возвращает AsString == InOther.AsString
235   Ветка EMetasoundFrontendLiteralType::UObject
236   Ветка EMetasoundFrontendLiteralType::UObjectArray
237     Возвращает AsUObject == InOther.AsUObject
239   Ветка EMetasoundFrontendLiteralType::Invalid
240   Ветка default
241     Возвращает true
```

<a id="sym-684990"></a>

## FMetasoundFrontendLiteral::IsValid

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 245 · function

```
bool FMetasoundFrontendLiteral::IsValid() const
```

AST · строки 245–248

```
247 Возвращает (Type != EMetasoundFrontendLiteralType::Invalid)
```

<a id="sym-684991"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 250 · function

```
void FMetasoundFrontendLiteral::Set(FDefault InValue)
```

AST · строки 250–257

```
252 Вызывает Empty()
254 Записывает в Type значение EMetasoundFrontendLiteralType::None
256 Записывает в AsNumDefault значение 1
```

<a id="sym-684992"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 259 · function

```
void FMetasoundFrontendLiteral::Set(FDefaultArray InValue)
```

AST · строки 259–269

```
261 Вызывает AsBoolean.Empty()
262 Вызывает AsInteger.Empty()
263 Вызывает AsFloat.Empty()
264 Вызывает AsString.Empty()
265 Вызывает AsUObject.Empty()
267 Записывает в Type значение EMetasoundFrontendLiteralType::NoneArray
268 Записывает в AsNumDefault значение FMath::Max(0, InValue.Num)
```

<a id="sym-684993"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 271 · function

```
void FMetasoundFrontendLiteral::Set(bool InValue)
```

AST · строки 271–278

```
273 Вызывает Empty()
275 Записывает в Type значение EMetasoundFrontendLiteralType::Boolean
277 Вызывает AsBoolean.Add(InValue)
```

<a id="sym-684994"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 280 · function

```
void FMetasoundFrontendLiteral::Set(TArray<bool> InValue)
```

AST · строки 280–290

```
282 Записывает в AsNumDefault значение 0
283 Вызывает AsInteger.Empty()
284 Вызывает AsFloat.Empty()
285 Вызывает AsString.Empty()
286 Вызывает AsUObject.Empty()
288 Записывает в Type значение EMetasoundFrontendLiteralType::BooleanArray
289 Записывает в AsBoolean значение MoveTemp(InValue)
```

<a id="sym-684995"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 292 · function

```
void FMetasoundFrontendLiteral::Set(int32 InValue)
```

AST · строки 292–299

```
294 Вызывает Empty()
296 Записывает в Type значение EMetasoundFrontendLiteralType::Integer
298 Вызывает AsInteger.Add(InValue)
```

<a id="sym-684996"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 301 · function

```
void FMetasoundFrontendLiteral::Set(TArray<int32> InValue)
```

AST · строки 301–311

```
303 Записывает в AsNumDefault значение 0
304 Вызывает AsBoolean.Empty()
305 Вызывает AsFloat.Empty()
306 Вызывает AsString.Empty()
307 Вызывает AsUObject.Empty()
309 Записывает в Type значение EMetasoundFrontendLiteralType::IntegerArray
310 Записывает в AsInteger значение MoveTemp(InValue)
```

<a id="sym-684997"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 313 · function

```
void FMetasoundFrontendLiteral::Set(float InValue)
```

AST · строки 313–320

```
315 Вызывает Empty()
317 Записывает в Type значение EMetasoundFrontendLiteralType::Float
319 Вызывает AsFloat.Add(InValue)
```

<a id="sym-684998"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 322 · function

```
void FMetasoundFrontendLiteral::Set(TArray<float> InValue)
```

AST · строки 322–332

```
324 Записывает в AsNumDefault значение 0
325 Вызывает AsBoolean.Empty()
326 Вызывает AsInteger.Empty()
327 Вызывает AsString.Empty()
328 Вызывает AsUObject.Empty()
330 Записывает в Type значение EMetasoundFrontendLiteralType::FloatArray
331 Записывает в AsFloat значение MoveTemp(InValue)
```

<a id="sym-684999"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 334 · function

```
void FMetasoundFrontendLiteral::Set(FString InValue)
```

AST · строки 334–344

```
336 Записывает в AsNumDefault значение 0
337 Вызывает AsBoolean.Empty()
338 Вызывает AsInteger.Empty()
339 Вызывает AsFloat.Empty()
340 Вызывает AsUObject.Empty()
342 Записывает в Type значение EMetasoundFrontendLiteralType::String
343 Записывает в AsString значение { MoveTemp(InValue) }
```

<a id="sym-685000"></a>

## FMetasoundFrontendLiteral::Set

Plugins/Runtime/Metasound/Source/MetasoundFrontend/Private/MetasoundFrontendLiteral.cpp, строка 346 · function

```
void FMetasoundFrontendLiteral::Set(TArray<FString> InValue)
```

AST · строки 346–356

```
348 Записывает в AsNumDefault значение 0
349 Вызывает AsBoolean.Empty()
350 Вызывает AsInteger.Empty()
351 Вызывает AsFloat.Empty()
352 Вызывает AsUObject.Empty()
354 Записывает в Type значение EMetasoundFrontendLiteralType::StringArray
355 Записывает в AsString значение MoveTemp(InValue)
```

