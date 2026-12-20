# Записи 565001–566000

[По модулям](README.md) · [Предыдущий том](symbols-0565.md) · [Следующий том](symbols-0567.md)

<a id="sym-565001"></a>

## PCGDataTypeHierarchy::FTree::AddEntry::__anon39ff70230102

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 150 · function

```
FPCGDataTypeRegistry::ESearchCommand PCGDataTypeHierarchy::FTree::AddEntry::__anon39ff70230102(FNode* Curr, int32 Depth)
```

Лямбда AST · строки 150–158

```
149 Захват лямбды — [&Parent, EntryStruct]
151 Если (EntryStruct->IsChildOf(Curr->BaseID.GetStruct()))
153   Записывает в Parent значение Curr
157 Возвращает FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue
```

<a id="sym-565002"></a>

## PCGDataTypeHierarchy::FTree::RemoveEntry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 180 · function

```
void PCGDataTypeHierarchy::FTree::RemoveEntry(const FPCGDataTypeBaseId & BaseID)
```

AST · строки 180–206

```
182 Вызывает DepthSearch([&BaseID](FNode* Curr, int32 Depth) -> FPCGDataTypeRegistry::ESearchCommand { if (Curr->BaseID == BaseID) { for (FNode* Child : Curr->Children) { Child->Parent = Curr->Parent; } Curr->Parent->Children.Remove(Curr); // Transfer ownership Curr->Parent->Children.Append(Curr->Children); // Make sure to empty to avoid the delete to destroy the children. Curr->Children.Empty(); delete Curr; return FPCGDataTypeRegistry::ESearchCommand::Stop; } else { return FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue; } })
```

<a id="sym-565003"></a>

## PCGDataTypeHierarchy::FTree::RemoveEntry::__anon39ff70230202

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 183 · function

```
FPCGDataTypeRegistry::ESearchCommand PCGDataTypeHierarchy::FTree::RemoveEntry::__anon39ff70230202(FNode* Curr, int32 Depth)
```

Лямбда AST · строки 183–205

```
182 Захват лямбды — [&BaseID]
184 Если (Curr->BaseID == BaseID)
186   Перебор — for (FNode* Child : Curr->Children)
188     Записывает в Child->Parent значение Curr->Parent
191   Вызывает Curr->Parent->Children.Remove(Curr)
193   Вызывает Curr->Parent->Children.Append(Curr->Children)
195   Вызывает Curr->Children.Empty()
197   Операция — delete Curr
199   Возвращает FPCGDataTypeRegistry::ESearchCommand::Stop
201 Иначе
203   Возвращает FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue
```

<a id="sym-565004"></a>

## PCGDataTypeHierarchy::FTree::QueryHierarchy

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 208 · function

```
bool PCGDataTypeHierarchy::FTree::QueryHierarchy(const FPCGDataTypeIdentifier & TypeA,const FPCGDataTypeIdentifier & TypeB,FPCGDataTypeIdentifier & OutCommonAncestor) const
```

AST · строки 208–317

```
211 Если (!TypeA.IsValid() || !TypeB.IsValid())
213   Возвращает false
216 Если (TypeA.IsSameType(TypeB))
218   Записывает в OutCommonAncestor значение TypeA
219   Возвращает true
222 Объявляет — const bool TypeAIsComposition = TypeA.IsComposition();
223 Объявляет — const bool TypeBIsComposition = TypeB.IsComposition();
226 Если (TypeAIsComposition && !TypeBIsComposition && TypeA.SupportsType(TypeB))
228   Записывает в OutCommonAncestor значение TypeA
229   Возвращает true
232 Если (TypeBIsComposition && !TypeAIsComposition && TypeB.SupportsType(TypeA))
234   Записывает в OutCommonAncestor значение TypeB
235   Возвращает true
239 Объявляет — const FNode* FirstFound = nullptr;
240 Объявляет — const FNode* SecondFound = nullptr;
241 Вызывает BreadthSearch([&FirstFound, &SecondFound, &TypeA, &TypeB](const FNode* Curr, int32 Depth) -> FPCGDataTypeRegistry::ESearchCommand { bool bFound = false; const FPCGDataTypeIdentifier CurrID{Curr->BaseID}; if (TypeA.SupportsType(CurrID)) { if (!FirstFound) { FirstFound = Curr; return FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue; } bFound = true; } if (TypeB.SupportsType(CurrID)) { if (!FirstFound) { FirstFound = Curr; return FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue; } bFound = true; } if (!bFound) { return FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue; } else { SecondFound = Curr; return FPCGDataTypeRegistry::ESearchCommand::Stop; } })
279 Если (!FirstFound || !SecondFound)
281   Возвращает false
284 Операция — using FHierarchyArray = TArray<const FNode*, TInlineAllocator<16>>;
286 Объявляет — auto BuildHierarchy = [](const FNode* Start)-> FHierarchyArray { FHierarchyArray Hierarchy; const FNode* UpstreamCurr = Start; while (UpstreamCurr) { Hierarchy.Add(UpstreamCurr); UpstreamCurr = UpstreamCurr->Parent; } return Hierarchy; };
300 Объявляет — const FHierarchyArray FirstHierarchy = BuildHierarchy(FirstFound);
301 Объявляет — const FHierarchyArray SecondHierarchy = BuildHierarchy(SecondFound);
303 Объявляет — int32 i = FirstHierarchy.Num() - 1;
304 Объявляет — int32 j = SecondHierarchy.Num() - 1;
306 Цикл с условием — while (i >= 0 && j >= 0 && FirstHierarchy[i] == SecondHierarchy[j])
308   Операция — --i
309   Операция — --j
314 Записывает в OutCommonAncestor значение FPCGDataTypeIdentifier{FirstHierarchy[i+1]->BaseID}
316 Возвращает OutCommonAncestor.IsValid()
```

<a id="sym-565005"></a>

## PCGDataTypeHierarchy::FTree::QueryHierarchy::__anon39ff70230302

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 242 · function

```
FPCGDataTypeRegistry::ESearchCommand PCGDataTypeHierarchy::FTree::QueryHierarchy::__anon39ff70230302(const FNode* Curr, int32 Depth)
```

Лямбда AST · строки 242–277

```
241 Захват лямбды — [&FirstFound, &SecondFound, &TypeA, &TypeB]
243 Объявляет — bool bFound = false;
244 Объявляет — const FPCGDataTypeIdentifier CurrID{Curr->BaseID};
246 Если (TypeA.SupportsType(CurrID))
248   Если (!FirstFound)
250     Записывает в FirstFound значение Curr
251     Возвращает FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue
254   Записывает в bFound значение true
257 Если (TypeB.SupportsType(CurrID))
259   Если (!FirstFound)
261     Записывает в FirstFound значение Curr
262     Возвращает FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue
265   Записывает в bFound значение true
268 Если (!bFound)
270   Возвращает FPCGDataTypeRegistry::ESearchCommand::ExpandAndContinue
272 Иначе
274   Записывает в SecondFound значение Curr
275   Возвращает FPCGDataTypeRegistry::ESearchCommand::Stop
```

<a id="sym-565006"></a>

## PCGDataTypeHierarchy::FTree::QueryHierarchy::__anon39ff70230402

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 287 · function

```
FHierarchyArray PCGDataTypeHierarchy::FTree::QueryHierarchy::__anon39ff70230402(const FNode* Start)
```

Лямбда AST · строки 287–298

```
286 Захват лямбды — []
288 Объявляет — FHierarchyArray Hierarchy;
289 Объявляет — const FNode* UpstreamCurr = Start;
291 Цикл с условием — while (UpstreamCurr)
293   Вызывает Hierarchy.Add(UpstreamCurr)
294   Записывает в UpstreamCurr значение UpstreamCurr->Parent
297 Возвращает Hierarchy
```

<a id="sym-565007"></a>

## FPCGDataTypeRegistry::FPCGDataTypeRegistry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 320 · function

```
FPCGDataTypeRegistry::FPCGDataTypeRegistry()
```

AST · строки 320–326

```
322 Записывает в HierarchyTree значение MakeUnique<PCGDataTypeHierarchy::FTree>()
325 Вызывает Mapping.Emplace(FPCGDataTypeInfo::StaticStruct(), FPCGDataTypeInfo::StaticStruct())
```

<a id="sym-565008"></a>

## FPCGDataTypeRegistry::RegisterEntry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 328 · function

```
void FPCGDataTypeRegistry::RegisterEntry(const FPCGDataTypeBaseId & BaseID)
```

AST · строки 328–339

```
330 Вызывает check(IsInGameThread())
332 Если (!ensureMsgf(!Mapping.Contains(BaseID), TEXT("Tried to register a PCG data type that has the same identifier as another already registered.")))
334   Завершает вызов без значения
337 Вызывает Mapping.Emplace(BaseID, BaseID.GetStruct())
338 Вызывает HierarchyTree->AddEntry(BaseID)
```

<a id="sym-565009"></a>

## FPCGDataTypeRegistry::Shutdown

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 341 · function

```
void FPCGDataTypeRegistry::Shutdown()
```

AST · строки 341–352

```
343 Вызывает Mapping.Empty()
344 Вызывает HierarchyTree.Reset()
346 Ветка препроцессора — #if WITH_EDITOR
347   Вызывает CombinationPinColors.Empty()
348   Вызывает SingleTypePinColors.Empty()
349   Вызывает CombinationPinIcons.Empty()
350   Вызывает SingleTypePinIcons.Empty()
```

<a id="sym-565010"></a>

## FPCGDataTypeRegistry::~FPCGDataTypeRegistry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 354 · prototype

```
FPCGDataTypeRegistry::~FPCGDataTypeRegistry()
```

Явное объявление · строки 354–354

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-565011"></a>

## FPCGDataTypeRegistry::IsCompatible

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 356 · function

```
EPCGDataTypeCompatibilityResult FPCGDataTypeRegistry::IsCompatible(const FPCGDataTypeIdentifier & InType,const FPCGDataTypeIdentifier & OutType,FText * OptionalOutCompatibilityMessage) const
```

AST · строки 356–435

```
358 Если (!InType.IsValid() || !OutType.IsValid())
360   Возвращает EPCGDataTypeCompatibilityResult::UnknownType
363 Объявляет — auto IsCompatibleForSubtype = [this, &InType, &OutType, &OptionalOutCompatibilityMessage]() { if (!InType.IsComposition()) { const TInstancedStruct<FPCGDataTypeInfo>* InDefIt = Mapping.Find(InType.GetId()); return InDefIt ? InDefIt->Get().IsCompatibleForSubtype(InType, OutType, OptionalOutCompatibilityMessage) : EPCGDataTypeCompatibilityResult::UnknownType; } else { return EPCGDataTypeCompatibilityResult::Compatible; } };
376 Если (InType.IsSameType(OutType))
378   Возвращает IsCompatibleForSubtype()
382 Объявляет — const FPCGDataTypeIdentifier Intersection = InType & OutType;
385 Если (Intersection.IsSameType(InType))
387   Возвращает IsCompatibleForSubtype()
392 Если (Intersection.IsSameType(OutType) || Intersection.IsValid())
394   Если (!InType.IsComposition() && !OutType.IsComposition())
396     Объявляет — const TInstancedStruct<FPCGDataTypeInfo>* InDefIt = Mapping.Find(InType.GetId());
397     Объявляет — const TInstancedStruct<FPCGDataTypeInfo>* OutDefIt = Mapping.Find(OutType.GetId());
399     Если (!InDefIt || !OutDefIt)
401       Возвращает EPCGDataTypeCompatibilityResult::UnknownType
404     Объявляет — const bool SupportConversion = InDefIt->Get().SupportsConversionTo(InType, OutType, /*OptionalOutConversionSettings=*/nullptr, OptionalOutCompatibilityMessage) || OutDefIt->Get().SupportsConversionFrom(InType, OutType, /*OptionalOutConversionSettings=*/nullptr, OptionalOutCompatibilityMessage);
407     Возвращает SupportConversion ? EPCGDataTypeCompatibilityResult::RequireConversion : EPCGDataTypeCompatibilityResult::RequireFilter
409   Иначе
411     Возвращает EPCGDataTypeCompatibilityResult::RequireFilter
417 Если (InType.IsComposition() || OutType.IsComposition())
419   Возвращает EPCGDataTypeCompatibilityResult::NotCompatible
423 Объявляет — const TInstancedStruct<FPCGDataTypeInfo>* InDefIt = Mapping.Find(InType.GetId());
424 Объявляет — const TInstancedStruct<FPCGDataTypeInfo>* OutDefIt = Mapping.Find(OutType.GetId());
426 Если (!InDefIt || !OutDefIt)
428   Возвращает EPCGDataTypeCompatibilityResult::UnknownType
431 Объявляет — const bool SupportConversion = InDefIt->Get().SupportsConversionTo(InType, OutType, /*OptionalOutConversionSettings=*/nullptr, OptionalOutCompatibilityMessage) || OutDefIt->Get().SupportsConversionFrom(InType, OutType, /*OptionalOutConversionSettings=*/nullptr, OptionalOutCompatibilityMessage);
434 Возвращает SupportConversion ? EPCGDataTypeCompatibilityResult::RequireConversion : EPCGDataTypeCompatibilityResult::NotCompatible
```

<a id="sym-565012"></a>

## FPCGDataTypeRegistry::IsCompatible::__anon39ff70230502

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 364 · function

```
FPCGDataTypeRegistry::IsCompatible::__anon39ff70230502()
```

Лямбда AST · строки 364–374

```
363 Захват лямбды — [this, &InType, &OutType, &OptionalOutCompatibilityMessage]
365 Если (!InType.IsComposition())
367   Объявляет — const TInstancedStruct<FPCGDataTypeInfo>* InDefIt = Mapping.Find(InType.GetId());
368   Возвращает InDefIt ? InDefIt->Get().IsCompatibleForSubtype(InType, OutType, OptionalOutCompatibilityMessage) : EPCGDataTypeCompatibilityResult::UnknownType
370 Иначе
372   Возвращает EPCGDataTypeCompatibilityResult::Compatible
```

<a id="sym-565013"></a>

## FPCGDataTypeRegistry::GetTypeInfo

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 437 · function

```
const FPCGDataTypeInfo * FPCGDataTypeRegistry::GetTypeInfo(const FPCGDataTypeBaseId & ID) const
```

AST · строки 437–441

```
439 Объявляет — const TInstancedStruct<FPCGDataTypeInfo>* TypeInfo = Mapping.Find(ID);
440 Возвращает TypeInfo ? TypeInfo->GetPtr() : nullptr
```

<a id="sym-565014"></a>

## FPCGDataTypeRegistry::GetIdentifiersUnion

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 450 · function

```
FPCGDataTypeIdentifier FPCGDataTypeRegistry::GetIdentifiersUnion(TConstArrayView<FPCGDataTypeIdentifier> Identifiers) const
```

AST · строки 450–507

```
452 Если (Identifiers.IsEmpty())
454   Возвращает FPCGDataTypeIdentifier{}
457 Объявляет — static const FPCGDataTypeBaseId AnyType = FPCGDataTypeBaseId::Construct<FPCGDataTypeInfo>();
460 Объявляет — TArray<FPCGDataTypeBaseId, TInlineAllocator<32>> UniqueIDs;
462 Перебор — for (const FPCGDataTypeIdentifier& Identifier : Identifiers)
464   Перебор — for (const FPCGDataTypeBaseId& ID : Identifier.GetIds())
467     Если (ID == AnyType)
469       Возвращает FPCGDataTypeIdentifier{AnyType}
472     Вызывает UniqueIDs.AddUnique(ID)
476 Если (UniqueIDs.IsEmpty())
478   Возвращает FPCGDataTypeIdentifier{}
481 Объявляет — FPCGDataTypeIdentifier Result{UniqueIDs[0]};
483 Цикл — for (int32 i = 1; i < UniqueIDs.Num(); ++i)
485   Объявляет — const FPCGDataTypeBaseId& ID = UniqueIDs[i];
487   Если (Result.IsSameType(ID))
489     Переходит к следующей итерации — continue;
492   Объявляет — FPCGDataTypeIdentifier CommonAncestor{};
493   Если (!HierarchyTree->QueryHierarchy(Result, ID, CommonAncestor))
495     Возвращает FPCGDataTypeIdentifier{}
498   Если (CommonAncestor.IsSameType(AnyType))
500     Возвращает FPCGDataTypeIdentifier{AnyType}
503   Записывает в Result значение CommonAncestor
506 Возвращает Result
```

<a id="sym-565015"></a>

## FPCGDataTypeRegistry::GetIdentifiersComposition

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 524 · function

```
FPCGDataTypeIdentifier FPCGDataTypeRegistry::GetIdentifiersComposition(TConstArrayView<FPCGDataTypeIdentifier> Identifiers) const
```

AST · строки 524–624

```
526 Если (Identifiers.IsEmpty())
528   Возвращает FPCGDataTypeIdentifier{}
531 Объявляет — static const FPCGDataTypeBaseId AnyType = FPCGDataTypeBaseId::Construct<FPCGDataTypeInfo>();
534 Объявляет — TArray<FPCGDataTypeBaseId, TInlineAllocator<32>> UniqueIDs;
536 Перебор — for (const FPCGDataTypeIdentifier& Identifier : Identifiers)
538   Перебор — for (const FPCGDataTypeBaseId& ID : Identifier.GetIds())
541     Если (ID == AnyType)
543       Возвращает FPCGDataTypeIdentifier{AnyType}
546     Вызывает UniqueIDs.AddUnique(ID)
551 Если (UniqueIDs.Num() == 1)
553   Возвращает FPCGDataTypeIdentifier{UniqueIDs[0]}
557 Объявляет — TArray<TTuple<const PCGDataTypeHierarchy::FNode*, int32>, TInlineAllocator<32>> Nodes;
558 Вызывает Nodes.Reserve(UniqueIDs.Num())
560 Вызывает HierarchyTree->DepthSearch([&UniqueIDs, &Nodes](const PCGDataTypeHierarchy::FNode* Node, int32 Depth) { if (UniqueIDs.Contains(Node->BaseID)) { Nodes.Emplace(Node, Depth); // We found one, no need to check the children, as they won't contribute to the composition. return ESearchCommand::Continue; } // Continue until we find them all. return ESearchCommand::ExpandAndContinue; })
574 Вызывает Nodes.Sort([](const auto& LH, const auto& RH) { return LH.template Get<1>() > RH.template Get<1>(); })
578 Объявляет — int32 i = 0;
579 Объявляет — TArray<int32, TInlineAllocator<32>> Indices;
581 Цикл с условием — while (i < Nodes.Num() - 1)
583   Объявляет — int32 SameParentNum = 1;
584   Вызывает Indices.SetNum(0, EAllowShrinking::No)
586   Цикл — for (int32 j = i + 1; j < Nodes.Num(); ++j)
588     Если (Nodes[i].Get<1>() == Nodes[j].Get<1>() && Nodes[i].Get<0>()->Parent == Nodes[j].Get<0>()->Parent)
590       Операция — SameParentNum++
591       Вызывает Indices.Add(j)
595   Если (SameParentNum > 1 && SameParentNum == Nodes[i].Get<0>()->Parent->Children.Num())
599     Записывает в Nodes[i].Get<0>() значение Nodes[i].Get<0>()->Parent
600     Операция — Nodes[i].Get<1>()--
601     Цикл — for (int32 j = Indices.Num() - 1; j >= 0; --j)
603       Вызывает Nodes.RemoveAt(Indices[j])
608   Иначе
611     Операция — ++i
616 Объявляет — FPCGDataTypeIdentifier Result{};
617 Вызывает Result.Ids.Reserve(Nodes.Num())
618 Перебор — for (const auto& Node : Nodes)
620   Вызывает Result.Ids.Emplace(Node.Get<0>()->BaseID)
623 Возвращает Result
```

<a id="sym-565016"></a>

## FPCGDataTypeRegistry::GetIdentifiersComposition::__anon39ff70230602

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 561 · function

```
FPCGDataTypeRegistry::GetIdentifiersComposition::__anon39ff70230602(const PCGDataTypeHierarchy::FNode* Node, int32 Depth)
```

Лямбда AST · строки 561–571

```
560 Захват лямбды — [&UniqueIDs, &Nodes]
562 Если (UniqueIDs.Contains(Node->BaseID))
564   Вызывает Nodes.Emplace(Node, Depth)
566   Возвращает ESearchCommand::Continue
570 Возвращает ESearchCommand::ExpandAndContinue
```

<a id="sym-565017"></a>

## FPCGDataTypeRegistry::GetIdentifiersComposition::__anon39ff70230702

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 574 · function

```
FPCGDataTypeRegistry::GetIdentifiersComposition::__anon39ff70230702(const auto& LH, const auto& RH)
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — []
574 Возвращает LH.template Get<1>() > RH.template Get<1>()
```

<a id="sym-565018"></a>

## FPCGDataTypeRegistry::GetIdentifiersDifference

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 633 · function

```
FPCGDataTypeIdentifier FPCGDataTypeRegistry::GetIdentifiersDifference(const FGetIdentifiersDifferenceParams & Params) const
```

AST · строки 633–711

```
635 Если (Params.DifferenceIdentifiers.IsEmpty() || !Params.SourceIdentifier || !Params.SourceIdentifier->IsValid())
637   Возвращает Params.SourceIdentifier ? *Params.SourceIdentifier : FPCGDataTypeIdentifier{}
640 Объявляет — const FPCGDataTypeIdentifier& SourceIdentifier = *Params.SourceIdentifier;
643 Объявляет — TArray<FPCGDataTypeBaseId, TInlineAllocator<32>> SourceLeaves;
644 Объявляет — int32 CurrentFoundDepth = -1;
645 Объявляет — int32 Found = 0;
647 Вызывает HierarchyTree->DepthSearch([&CurrentFoundDepth, &SourceIdentifier, &Params, &Found, &SourceLeaves](PCGDataTypeHierarchy::FNode* Curr, int32 Depth) -> ESearchCommand { if (CurrentFoundDepth == Depth) { CurrentFoundDepth = -1; } if (CurrentFoundDepth == -1 && SourceIdentifier.GetIds().Contains(Curr->BaseID)) { CurrentFoundDepth = Depth; Found++; } if (CurrentFoundDepth != -1 && CurrentFoundDepth <= Depth && Curr->Children.IsEmpty()) { const bool bShouldInclude = (Params.Filter == FGetIdentifiersDifferenceParams::IncludeFilteredTypes) == (Params.FilteredTypes.Contains(Curr->BaseID)); if (bShouldInclude) { SourceLeaves.Add(Curr->BaseID); } } return CurrentFoundDepth == -1 && Found == SourceIdentifier.GetIds().Num() ? ESearchCommand::Stop : ESearchCommand::ExpandAndContinue; })
673 Объявляет — bool bHasRemoved = false;
674 Перебор — for (const FPCGDataTypeIdentifier& Difference : Params.DifferenceIdentifiers)
676   Перебор — for (const FPCGDataTypeBaseId& DifferenceId : Difference.GetIds())
678     Цикл с условием — while (!SourceLeaves.IsEmpty())
680       Объявляет — int32 Index = SourceLeaves.IndexOfByPredicate([&DifferenceId](const FPCGDataTypeBaseId& SourceId) { return SourceId.IsChildOf(DifferenceId);});
681       Если (Index == INDEX_NONE)
683         Выходит из ближайшего цикла или switch — break;
686       Записывает в bHasRemoved значение true
687       Вызывает SourceLeaves.RemoveAtSwap(Index)
690     Если (SourceLeaves.IsEmpty())
692       Выходит из ближайшего цикла или switch — break;
696   Если (SourceLeaves.IsEmpty())
698     Выходит из ближайшего цикла или switch — break;
702 Если (!bHasRemoved)
704   Возвращает SourceIdentifier
707 Объявляет — TArray<FPCGDataTypeIdentifier, TInlineAllocator<32>> FinalIdentifiers;
708 Вызывает FinalIdentifiers.Reserve(SourceLeaves.Num())
709 Вызывает Algo::Transform(SourceLeaves, FinalIdentifiers, [](const FPCGDataTypeBaseId& Id) { return Id; })
710 Возвращает GetIdentifiersComposition(FinalIdentifiers)
```

<a id="sym-565019"></a>

## FPCGDataTypeRegistry::GetIdentifiersDifference::__anon39ff70230802

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 648 · function

```
ESearchCommand FPCGDataTypeRegistry::GetIdentifiersDifference::__anon39ff70230802(PCGDataTypeHierarchy::FNode* Curr, int32 Depth)
```

Лямбда AST · строки 648–671

```
647 Захват лямбды — [&CurrentFoundDepth, &SourceIdentifier, &Params, &Found, &SourceLeaves]
649 Если (CurrentFoundDepth == Depth)
651   Записывает в CurrentFoundDepth значение -1
654 Если (CurrentFoundDepth == -1 && SourceIdentifier.GetIds().Contains(Curr->BaseID))
656   Записывает в CurrentFoundDepth значение Depth
657   Операция — Found++
660 Если (CurrentFoundDepth != -1 && CurrentFoundDepth <= Depth && Curr->Children.IsEmpty())
662   Объявляет — const bool bShouldInclude = (Params.Filter == FGetIdentifiersDifferenceParams::IncludeFilteredTypes) == (Params.FilteredTypes.Contains(Curr->BaseID));
664   Если (bShouldInclude)
666     Вызывает SourceLeaves.Add(Curr->BaseID)
670 Возвращает CurrentFoundDepth == -1 && Found == SourceIdentifier.GetIds().Num() ? ESearchCommand::Stop : ESearchCommand::ExpandAndContinue
```

<a id="sym-565020"></a>

## FPCGDataTypeRegistry::GetIdentifiersDifference::__anon39ff70230902

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 680 · function

```
FPCGDataTypeRegistry::GetIdentifiersDifference::__anon39ff70230902(const FPCGDataTypeBaseId& SourceId)
```

Лямбда AST · строки 680–680

```
680 Захват лямбды — [&DifferenceId]
680 Возвращает SourceId.IsChildOf(DifferenceId)
```

<a id="sym-565021"></a>

## FPCGDataTypeRegistry::GetIdentifiersDifference::__anon39ff70230a02

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 709 · function

```
FPCGDataTypeRegistry::GetIdentifiersDifference::__anon39ff70230a02(const FPCGDataTypeBaseId& Id)
```

Лямбда AST · строки 709–709

```
709 Захват лямбды — []
709 Возвращает Id
```

<a id="sym-565022"></a>

## FPCGDataTypeRegistry::HierarchyDepthSearch

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 713 · function

```
void FPCGDataTypeRegistry::HierarchyDepthSearch(TFunctionRef<ESearchCommand (const FPCGDataTypeBaseId & Id,int32 Depth)> Callback) const
```

AST · строки 713–720

```
715 Вызывает HierarchyTree->DepthSearch([&Callback](const PCGDataTypeHierarchy::FNode* Node, int32 Depth) { check(Node); return Callback(Node->BaseID, Depth); })
```

<a id="sym-565023"></a>

## FPCGDataTypeRegistry::HierarchyDepthSearch::__anon39ff70230b02

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 716 · function

```
FPCGDataTypeRegistry::HierarchyDepthSearch::__anon39ff70230b02(const PCGDataTypeHierarchy::FNode* Node, int32 Depth)
```

Лямбда AST · строки 716–719

```
715 Захват лямбды — [&Callback]
717 Вызывает check(Node)
718 Возвращает Callback(Node->BaseID, Depth)
```

<a id="sym-565024"></a>

## PCGDataTypeRegistry::AddUniqueOrdered

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 726 · function

```
void PCGDataTypeRegistry::AddUniqueOrdered(const FPCGDataTypeIdentifier & InId,TArray<TTuple<FPCGDataTypeIdentifier,Function>> & InContainer,Function && InFunction)
```

AST · строки 726–751

```
728 Объявляет — bool bInserted = false;
729 Цикл — for (int32 i = 0; i < InContainer.Num(); ++i)
731   Объявляет — const FPCGDataTypeIdentifier& CurrId = InContainer[i].template Get<0>();
732   Если (!ensure(!InId.IsSameType(CurrId)))
734     Вызывает UE_LOGF(LogPCG, Error, "Try to register a type '%ls' that is already registered", *InId.ToString())
735     Завершает вызов без значения
739   Если (InId.IsChildOf(CurrId))
741     Вызывает InContainer.EmplaceAt(i, InId, std::forward<Function>(InFunction))
742     Записывает в bInserted значение true
743     Выходит из ближайшего цикла или switch — break;
747 Если (!bInserted)
749   Вызывает InContainer.Emplace(InId, std::forward<Function>(InFunction))
```

<a id="sym-565025"></a>

## PCGDataTypeRegistry::RemoveFromContainer

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 754 · function

```
void PCGDataTypeRegistry::RemoveFromContainer(const FPCGDataTypeIdentifier & InId,TArray<TTuple<FPCGDataTypeIdentifier,Function>> & InContainer)
```

AST · строки 754–760

```
756 Если (const int32 Index = InContainer.IndexOfByPredicate([&InId](const auto& It) { return It.template Get<0>() == InId; }) ; Index != INDEX_NONE)
758   Вызывает InContainer.RemoveAt(Index)
```

<a id="sym-565026"></a>

## PCGDataTypeRegistry::RemoveFromContainer::__anon39ff70230c02

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 756 · function

```
PCGDataTypeRegistry::RemoveFromContainer::__anon39ff70230c02(const auto& It)
```

Лямбда AST · строки 756–756

```
756 Захват лямбды — [&InId]
756 Возвращает It.template Get<0>() == InId
```

<a id="sym-565027"></a>

## PCGDataTypeRegistry::CallFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 763 · function

```
decltype(auto) PCGDataTypeRegistry::CallFunction(const FPCGDataTypeIdentifier & InId,const TArray<TTuple<FPCGDataTypeIdentifier,Function>> & InContainer,bool & bSuccess,Args &&...InArgs)
```

AST · строки 763–776

```
765 Если (const auto* It = InContainer.FindByPredicate([&InId](const auto& It) { return InId.IsChildOf(It.template Get<0>()); }))
767   Записывает в bSuccess значение true
768   Возвращает It->template Get<1>()(InId, InArgs...)
770 Иначе
772   Записывает в bSuccess значение false
773   Операция — using ReturnType = std::invoke_result_t<Function, const FPCGDataTypeIdentifier&, Args...>;
774   Возвращает ReturnType{}
```

<a id="sym-565028"></a>

## PCGDataTypeRegistry::CallFunction::__anon39ff70230d02

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 765 · function

```
PCGDataTypeRegistry::CallFunction::__anon39ff70230d02(const auto& It)
```

Лямбда AST · строки 765–765

```
765 Захват лямбды — [&InId]
765 Возвращает InId.IsChildOf(It.template Get<0>())
```

<a id="sym-565029"></a>

## PCGDataTypeRegistry::CallFunctionWithComposition

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 779 · function

```
decltype(auto) PCGDataTypeRegistry::CallFunctionWithComposition(const FPCGDataTypeRegistry & InRegistry,const FPCGDataTypeIdentifier & InId,const TArray<TTuple<FPCGDataTypeIdentifier,Function>> & InContainerComposition,const TArray<TTuple<FPCGDataTypeIdentifier,Function>> & InContainerSingleType,Args &&...InArgs)
```

AST · строки 779–812

```
786 Операция — using ReturnType = std::invoke_result_t<Function, const FPCGDataTypeIdentifier&, Args...>;
787 Объявляет — bool bSuccess = false;
789 Если (InId.IsComposition())
791   Объявляет — ReturnType Result = PCGDataTypeRegistry::CallFunction(InId, InContainerComposition, bSuccess, InArgs...);
792   Если (!bSuccess)
795     Объявляет — FPCGDataTypeIdentifier TypeUnion = InRegistry.GetIdentifiersUnion({InId});
796     Если (!TypeUnion.IsValid() || !ensure(!TypeUnion.IsComposition()))
798       Записывает в TypeUnion значение FPCGDataTypeBaseId::Construct<FPCGDataTypeInfo>()
801     Возвращает PCGDataTypeRegistry::CallFunction(TypeUnion, InContainerSingleType, bSuccess, InArgs...)
803   Иначе
805     Возвращает Result
808 Иначе
810   Возвращает PCGDataTypeRegistry::CallFunction(InId, InContainerSingleType, bSuccess, InArgs...)
```

<a id="sym-565030"></a>

## FPCGDataTypeRegistry::RegisterPinColorFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 815 · function

```
void FPCGDataTypeRegistry::RegisterPinColorFunction(const FPCGDataTypeIdentifier & InId,FPCGPinColorQueryFunction InFunction)
```

AST · строки 815–818

```
817 Вызывает PCGDataTypeRegistry::AddUniqueOrdered(InId, InId.IsComposition() ? CombinationPinColors : SingleTypePinColors, MoveTemp(InFunction))
```

<a id="sym-565031"></a>

## FPCGDataTypeRegistry::UnregisterPinColorFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 820 · function

```
void FPCGDataTypeRegistry::UnregisterPinColorFunction(const FPCGDataTypeIdentifier & InId)
```

AST · строки 820–823

```
822 Вызывает PCGDataTypeRegistry::RemoveFromContainer(InId, InId.IsComposition() ? CombinationPinColors : SingleTypePinColors)
```

<a id="sym-565032"></a>

## FPCGDataTypeRegistry::GetPinColor

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 825 · function

```
FLinearColor FPCGDataTypeRegistry::GetPinColor(const FPCGDataTypeIdentifier & InId) const
```

Возвращает результат PCGDataTypeRegistry::CallFunctionWithComposition с аргументами *this, InId, CombinationPinColors, SingleTypePinColors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает PCGDataTypeRegistry::CallFunctionWithComposition(*this, InId, CombinationPinColors, SingleTypePinColors)
```

<a id="sym-565033"></a>

## FPCGDataTypeRegistry::RegisterPinIconsFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 830 · function

```
void FPCGDataTypeRegistry::RegisterPinIconsFunction(const FPCGDataTypeIdentifier & InId,FPCGPinIconsQueryFunction InFunction)
```

AST · строки 830–833

```
832 Вызывает PCGDataTypeRegistry::AddUniqueOrdered(InId, InId.IsComposition() ? CombinationPinIcons : SingleTypePinIcons, MoveTemp(InFunction))
```

<a id="sym-565034"></a>

## FPCGDataTypeRegistry::UnregisterPinIconsFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 835 · function

```
void FPCGDataTypeRegistry::UnregisterPinIconsFunction(const FPCGDataTypeIdentifier & InId)
```

AST · строки 835–838

```
837 Вызывает PCGDataTypeRegistry::RemoveFromContainer(InId, InId.IsComposition() ? CombinationPinIcons : SingleTypePinIcons)
```

<a id="sym-565035"></a>

## FPCGDataTypeRegistry::GetPinIcons

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 840 · function

```
TTuple<const FSlateBrush *,const FSlateBrush * > FPCGDataTypeRegistry::GetPinIcons(const FPCGDataTypeIdentifier & InId,const FPCGPinProperties & InProperties,bool bIsInput) const
```

Возвращает результат PCGDataTypeRegistry::CallFunctionWithComposition с аргументами *this, InId, CombinationPinIcons, SingleTypePinIcons, InProperties, bIsInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–843

```
842 Возвращает PCGDataTypeRegistry::CallFunctionWithComposition(*this, InId, CombinationPinIcons, SingleTypePinIcons, InProperties, bIsInput)
```

<a id="sym-565036"></a>

## FPCGDataTypeRegistry::RegisterKnownTypes

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 846 · function

```
void FPCGDataTypeRegistry::RegisterKnownTypes()
```

AST · строки 846–858

```
848 Объявляет — const UScriptStruct* BaseStruct = FPCGDataTypeInfo::StaticStruct();
850 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
853   Если (*It != BaseStruct && It->IsChildOf(BaseStruct))
855     Вызывает RegisterEntry(FPCGDataTypeBaseId{*It})
```

<a id="sym-565037"></a>

## FPCGHierarchyTest::RunTest

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataTypeRegistry.cpp, строка 865 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FPCGHierarchyTest,FPCGTestBaseClass,"Plugins.PCG.DataTypeRegistry.Hierarchy",PCGTestsCommon::TestFlags)bool FPCGHierarchyTest::RunTest(const FString & Parameters)
```

AST · строки 865–920

```
867 Объявляет — TTuple<FPCGDataTypeIdentifier, FPCGDataTypeIdentifier, FPCGDataTypeIdentifier> TestValues[] = { {EPCGDataType::Any, EPCGDataType::Spatial, EPCGDataType::Any}, {EPCGDataType::Any, EPCGDataType::Point, EPCGDataType::Any}, {EPCGDataType::Point, EPCGDataType::Point, EPCGDataType::Point}, {EPCGDataType::Spatial, EPCGDataType::Point, EPCGDataType::Spatial}, {EPCGDataType::Spatial, EPCGDataType::Volume, EPCGDataType::Spatial}, {EPCGDataType::Spatial, EPCGDataType::Surface, EPCGDataType::Spatial}, {EPCGDataType::Spatial, EPCGDataType::Spline, EPCGDataType::Spatial}, {EPCGDataType::Spline, EPCGDataType::Point, EPCGDataType::Concrete}, {EPCGDataType::Volume, EPCGDataType::Point, EPCGDataType::Concrete}, {EPCGDataType::Spline, EPCGDataType::LandscapeSpline, EPCGDataType::PolyLine}, {EPCGDataType::Landscape, EPCGDataType::Texture, EPCGDataType::Surface}, {EPCGDataType::RenderTarget, EPCGDataType::Texture, EPCGDataType::BaseTexture}, {EPCGDataType::VirtualTexture, EPCGDataType::Texture, EPCGDataType::Surface}, {EPCGDataType::Point, EPCGDataType::Param, EPCGDataType::Any}, {EPCGDataType::PointOrParam, EPCGDataType::Param, EPCGDataType::PointOrParam}, {EPCGDataType::PointOrParam, EPCGDataType::Point, EPCGDataType::PointOrParam}, {EPCGDataType::PointOrParam, EPCGDataType::Volume, EPCGDataType::Any}, };
888 Объявляет — const FPCGDataTypeRegistry& Registry = FPCGModule::GetConstDataTypeRegistry();
890 Объявляет — const UEnum* Enum = StaticEnum<EPCGDataType>();
891 Вызывает check(Enum)
893 Перебор — for (const auto& [TypeAIdentifier, TypeBIdentifier, ExpectedCommonAncestorIdentifier] : TestValues)
895   Объявляет — FPCGDataTypeIdentifier CommonAncestorAToB{};
896   Объявляет — FPCGDataTypeIdentifier CommonAncestorBToA{};
898   Вызывает UTEST_TRUE( FString::Printf(TEXT("QueryHierarchy between %s and %s is valid"), *TypeAIdentifier.ToString(), *TypeBIdentifier.ToString()), Registry.HierarchyTree->QueryHierarchy(TypeAIdentifier, TypeBIdentifier, CommonAncestorAToB) )
903   Вызывает UTEST_TRUE( FString::Printf(TEXT("QueryHierarchy between %s and %s is valid"), *TypeBIdentifier.ToString(), *TypeAIdentifier.ToString()), Registry.HierarchyTree->QueryHierarchy(TypeBIdentifier, TypeAIdentifier, CommonAncestorBToA) )
908   Вызывает UTEST_TRUE( FString::Printf(TEXT("Expected ancestor between %s and %s is %s"), *TypeAIdentifier.ToString(), *TypeBIdentifier.ToString(), *ExpectedCommonAncestorIdentifier.ToString()), ExpectedCommonAncestorIdentifier.IsSameType(CommonAncestorAToB) )
913   Вызывает UTEST_TRUE( FString::Printf(TEXT("Expected ancestor between %s and %s is %s"), *TypeBIdentifier.ToString(), *TypeAIdentifier.ToString(), *ExpectedCommonAncestorIdentifier.ToString()), ExpectedCommonAncestorIdentifier.IsSameType(CommonAncestorBToA) )
919 Возвращает true
```

<a id="sym-565038"></a>

## FPCGDataViewRegistry::FPCGDataViewRegistry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 8 · prototype

```
FPCGDataViewRegistry::FPCGDataViewRegistry()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-565039"></a>

## FPCGDataViewRegistry::FPCGDataViewRegistry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 9 · prototype

```
FPCGDataViewRegistry::FPCGDataViewRegistry(FPCGDataViewRegistry &&)
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-565040"></a>

## FPCGDataViewRegistry::operator =

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 10 · prototype

```
FPCGDataViewRegistry & FPCGDataViewRegistry::operator =(FPCGDataViewRegistry &&)
```

Явное объявление · строки 10–10

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-565041"></a>

## FPCGDataViewRegistry::~FPCGDataViewRegistry

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 11 · prototype

```
FPCGDataViewRegistry::~FPCGDataViewRegistry()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-565042"></a>

## FPCGDataViewRegistry::RegisterPropertySelector

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 13 · function

```
void FPCGDataViewRegistry::RegisterPropertySelector(const TSubclassOf<UPCGData> InDataClass,TUniquePtr<const IPCGDataViewPropertySelector> PropertySelector)
```

AST · строки 13–19

```
15 Если (ensureMsgf(!PropertySelectorRegistry.Find(InDataClass), TEXT("Cannot register multiple property selectors of the same type.")))
17   Вызывает PropertySelectorRegistry.Add(InDataClass, MoveTemp(PropertySelector))
```

<a id="sym-565043"></a>

## FPCGDataViewRegistry::UnregisterPropertySelector

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 21 · function

```
void FPCGDataViewRegistry::UnregisterPropertySelector(const TSubclassOf<UPCGData> InDataClass)
```

AST · строки 21–27

```
23 Если (ensureMsgf(PropertySelectorRegistry.Find(InDataClass), TEXT("Attempted to unregister a data class that was not registered.")))
25   Вызывает PropertySelectorRegistry.Remove(InDataClass)
```

<a id="sym-565044"></a>

## FPCGDataViewRegistry::RegisterConverter

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 29 · function

```
void FPCGDataViewRegistry::RegisterConverter(const TSubclassOf<UPCGData> InDataClass,const TSubclassOf<UPCGDataViewConverterBase> InConverterClass)
```

AST · строки 29–43

```
31 Если (TArray<TSubclassOf<UPCGDataViewConverterBase>>* ClassRegistry = ConverterRegistry.Find(InDataClass))
33   Объявляет — const int32 ConverterIndex = ClassRegistry->Find(InConverterClass);
34   Если (ensureMsgf(ConverterIndex == INDEX_NONE, TEXT("Cannot register multiple data view converters of the same type.")))
36     Вызывает ConverterRegistry[InDataClass].Emplace(InConverterClass)
39 Иначе
41   Вызывает ConverterRegistry.Add(InDataClass, {InConverterClass})
```

<a id="sym-565045"></a>

## FPCGDataViewRegistry::UnregisterConverter

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 45 · function

```
void FPCGDataViewRegistry::UnregisterConverter(const TSubclassOf<UPCGData> InDataClass,const TSubclassOf<UPCGDataViewConverterBase> InConverterClass)
```

AST · строки 45–58

```
47 Если (ensureMsgf(ConverterRegistry.Find(InDataClass), TEXT("Attempted to unregister a data class that was not registered.")))
49   Если (ensureMsgf(INDEX_NONE != ConverterRegistry[InDataClass].Find(InConverterClass), TEXT("Attempted to unregister a converter that was not registered.")))
51     Вызывает ConverterRegistry[InDataClass].Remove(InConverterClass)
52     Если (ConverterRegistry[InDataClass].IsEmpty())
54       Вызывает ConverterRegistry.Remove(InDataClass)
```

<a id="sym-565046"></a>

## FPCGDataViewRegistry::GetPropertySelector

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 60 · function

```
const IPCGDataViewPropertySelector * FPCGDataViewRegistry::GetPropertySelector(const FPCGDataView & InDataView) const
```

AST · строки 60–80

```
62 Если (InDataView.IsValid())
65   Объявляет — UClass* DataClass = InDataView.ViewedData->GetClass();
66   Цикл с условием — while (DataClass)
68     Если (const TUniquePtr<const IPCGDataViewPropertySelector>* PropertySelectorPtr = PropertySelectorRegistry.Find(DataClass); PropertySelectorPtr && PropertySelectorPtr->IsValid())
70       Возвращает PropertySelectorPtr->Get()
72     Иначе
74       Записывает в DataClass значение DataClass->GetSuperClass()
79 Возвращает nullptr
```

<a id="sym-565047"></a>

## FPCGDataViewRegistry::GetConverter

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGDataViewRegistry.cpp, строка 82 · function

```
const UPCGDataViewConverterBase * FPCGDataViewRegistry::GetConverter(const FPCGDataView & InDataView,TSubclassOf<UPCGDataViewConverterBase> InConverterClass) const
```

AST · строки 82–106

```
84 Если (InDataView.IsValid())
87   Объявляет — UClass* DataClass = InDataView.ViewedData->GetClass();
88   Цикл с условием — while (DataClass && DataClass != UPCGData::StaticClass()) // @todo_pcg: The base converter should work for UPCGData
90     Если (const TArray<TSubclassOf<UPCGDataViewConverterBase>>* ConverterClassArray = ConverterRegistry.Find(DataClass))
92       Перебор — for (TSubclassOf<UPCGDataViewConverterBase> ConverterClass : *ConverterClassArray)
94         Если (ConverterClass == InConverterClass)
96           Возвращает GetDefault<UPCGDataViewConverterBase>(ConverterClass)
101     Записывает в DataClass значение DataClass->GetSuperClass()
105 Возвращает nullptr
```

<a id="sym-565048"></a>

## FPCGGetDataFunctionRegistry::RegisterDataFromActorFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 46 · function

```
FPCGGetDataFunctionRegistry::FFunctionHandle FPCGGetDataFunctionRegistry::RegisterDataFromActorFunction(const FPCGGetDataFunctionRegistry::FDataFromActorFunction & InFunction)
```

AST · строки 46–51

```
48 Вызывает check(IsInGameThread())
49 Вызывает ActorParsingFunctions.Emplace(InFunction, NextFunctionHandle)
50 Возвращает NextFunctionHandle++
```

<a id="sym-565049"></a>

## FPCGGetDataFunctionRegistry::UnregisterDataFromActorFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 53 · function

```
void FPCGGetDataFunctionRegistry::UnregisterDataFromActorFunction(FPCGGetDataFunctionRegistry::FFunctionHandle InFunctionHandle)
```

AST · строки 53–61

```
55 Вызывает check(IsInGameThread())
56 Объявляет — int FunctionIndex = ActorParsingFunctions.IndexOfByPredicate([InFunctionHandle](const TPair<FDataFromActorFunction, FFunctionHandle>& InPair) { return InPair.Value == InFunctionHandle; });
57 Если (FunctionIndex != INDEX_NONE)
59   Вызывает ActorParsingFunctions.RemoveAt(FunctionIndex)
```

<a id="sym-565050"></a>

## FPCGGetDataFunctionRegistry::UnregisterDataFromActorFunction::__anon06f4b0c70102

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 56 · function

```
FPCGGetDataFunctionRegistry::UnregisterDataFromActorFunction::__anon06f4b0c70102(const TPair<FDataFromActorFunction, FFunctionHandle>& InPair)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [InFunctionHandle]
56 Возвращает InPair.Value == InFunctionHandle
```

<a id="sym-565051"></a>

## FPCGGetDataFunctionRegistry::RegisterDataFromComponentFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 63 · function

```
FPCGGetDataFunctionRegistry::FFunctionHandle FPCGGetDataFunctionRegistry::RegisterDataFromComponentFunction(const FPCGGetDataFunctionRegistry::FDataFromComponentFunction & InFunction)
```

AST · строки 63–68

```
65 Вызывает check(IsInGameThread())
66 Вызывает ComponentParsingFunctions.Emplace(InFunction, NextFunctionHandle)
67 Возвращает NextFunctionHandle++
```

<a id="sym-565052"></a>

## FPCGGetDataFunctionRegistry::UnregisterDataFromComponentFunction

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 70 · function

```
void FPCGGetDataFunctionRegistry::UnregisterDataFromComponentFunction(FPCGGetDataFunctionRegistry::FFunctionHandle InFunctionHandle)
```

AST · строки 70–78

```
72 Вызывает check(IsInGameThread())
73 Объявляет — int FunctionIndex = ComponentParsingFunctions.IndexOfByPredicate([InFunctionHandle](const TPair<FDataFromComponentFunction, FFunctionHandle>& InPair) { return InPair.Value == InFunctionHandle; });
74 Если (FunctionIndex != INDEX_NONE)
76   Вызывает ComponentParsingFunctions.RemoveAt(FunctionIndex)
```

<a id="sym-565053"></a>

## FPCGGetDataFunctionRegistry::UnregisterDataFromComponentFunction::__anon06f4b0c70202

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 73 · function

```
FPCGGetDataFunctionRegistry::UnregisterDataFromComponentFunction::__anon06f4b0c70202(const TPair<FDataFromComponentFunction, FFunctionHandle>& InPair)
```

Лямбда AST · строки 73–73

```
73 Захват лямбды — [InFunctionHandle]
73 Возвращает InPair.Value == InFunctionHandle
```

<a id="sym-565054"></a>

## FPCGGetDataFunctionRegistry::GetDataFromActor

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 80 · function

```
int FPCGGetDataFunctionRegistry::GetDataFromActor(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,AActor * InActor,FPCGGetDataFunctionRegistryOutput & Output) const
```

AST · строки 80–100

```
82 Объявляет — int DataCountBefore = Output.Collection.TaggedData.Num();
85 Перебор — for (const TPair<FDataFromActorFunction, FFunctionHandle>& ActorParsingPair : ActorParsingFunctions)
87   Если (ActorParsingPair.Key(InContext, InParams, InActor, Output))
89     Выходит из ближайшего цикла или switch — break;
93 Если (Output.Collection.TaggedData.Num() != DataCountBefore)
95   Возвращает Output.Collection.TaggedData.Num() - DataCountBefore
99 Возвращает DefaultDataFromActor(InContext, InParams, InActor, Output)
```

<a id="sym-565055"></a>

## FPCGGetDataFunctionRegistry::DefaultDataFromActor

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 102 · function

```
int FPCGGetDataFunctionRegistry::DefaultDataFromActor(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,AActor * Actor,FPCGGetDataFunctionRegistryOutput & Output) const
```

AST · строки 102–256

```
104 Вызывает check(Actor)
107 Если (InParams.ComponentSelector && !InParams.ComponentSelector->FilterActor(Actor))
109   Возвращает 0
112 Объявляет — const EPCGDataType InDataFilter = InParams.DataTypeFilter;
113 Объявляет — const bool bParseActor = InParams.bParseActor;
114 Объявляет — const IPCGGraphExecutionSource* Source = InParams.Source;
116 Объявляет — auto NameTagsToStringTags = [](const FName& InName) { return InName.ToString(); };
117 Объявляет — TSet<FString> ActorTags;
118 Вызывает Algo::Transform(Actor->Tags, ActorTags, NameTagsToStringTags)
123 Объявляет — APCGPartitionActor* PartitionActor = (!!(InDataFilter & EPCGDataType::Spatial) || !!(InDataFilter & EPCGDataType::Volume)) ? Cast<APCGPartitionActor>(Actor) : nullptr;
124 Объявляет — ALandscapeProxy* LandscapeActor = !!(InDataFilter & EPCGDataType::Landscape) ? Cast<ALandscapeProxy>(Actor) : nullptr;
125 Объявляет — AVolume* VolumeActor = !!(InDataFilter & EPCGDataType::Volume) ? Cast<AVolume>(Actor) : nullptr;
126 Если (!bParseActor && !!(InDataFilter & EPCGDataType::Point))
128   Объявляет — UPCGBasePointData* Data = FPCGContext::NewPointData_AnyThread(InContext);
129   Вызывает Data->InitializeFromActor(Actor, &Output.bSanitizedTagAttributeNames)
131   Объявляет — FPCGTaggedData& TaggedData = Output.Collection.TaggedData.Emplace_GetRef();
132   Записывает в TaggedData.Data значение Data
133   Записывает в TaggedData.Tags значение ActorTags
135 Иначе
135   Если (InDataFilter == EPCGDataType::Point)
139     Объявляет — UPCGBasePointData* PointData = FPCGContext::NewPointData_AnyThread(InContext);
140     Объявляет — UPCGMetadata* PointMetadata = PointData->MutableMetadata();
141     Вызывает PointData->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::MetadataEntry | EPCGPointNativeProperties::BoundsMin | EPCGPointNativeProperties::BoundsMax | EPCGPointNativeProperties::Seed)
143     Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* MeshAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(PCGLevelToAssetConstants::MeshAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
144     Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* SkeletalMeshAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(PCGLevelToAssetConstants::SkeletalMeshAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
145     Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* MaterialAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(PCGLevelToAssetConstants::MaterialAttributeName, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
146     Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* ActorReferenceAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(PCGAttributeNameConstants::ActorReferenceAttribute, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
147     Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* ComponentReferenceAttribute = PointMetadata->CreateAttribute<FSoftObjectPath>(PCGAttributeNameConstants::ComponentReferenceAttribute, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/true);
149     Объявляет — TMap<FName, FPCGMetadataAttributeBase*> TagToAttributeMap;
150     Объявляет — TSet<FName> SanitizedAttributeNames;
152     Объявляет — FPCGActorMeshParsingContext Context;
153     Записывает в Context.PointData значение PointData
154     Записывает в Context.PointMetadata значение PointMetadata
155     Записывает в Context.MeshAttribute значение MeshAttribute
156     Записывает в Context.SkeletalMeshAttribute значение SkeletalMeshAttribute
157     Записывает в Context.MaterialAttribute значение MaterialAttribute
158     Записывает в Context.ActorReferenceAttribute значение ActorReferenceAttribute
159     Записывает в Context.ComponentReferenceAttribute значение ComponentReferenceAttribute
160     Записывает в Context.TagToAttributeMap значение &TagToAttributeMap
161     Записывает в Context.SanitizedAttributeNames значение &SanitizedAttributeNames
162     Записывает в Context.bOnlyMeshComponents значение false
163     Записывает в Context.bIgnorePCGCreatedComponents значение InParams.bIgnorePCGGeneratedComponents
165     Если (Context.ParseActorComponents(Actor) == 0)
168       Вызывает PointData->AddSinglePointFromActor(Actor, &Output.bSanitizedTagAttributeNames)
171     Объявляет — FPCGTaggedData& TaggedData = Output.Collection.TaggedData.Emplace_GetRef();
172     Записывает в TaggedData.Data значение PointData
173     Записывает в TaggedData.Tags значение ActorTags
175   Иначе
175     Если (PartitionActor)
178       Объявляет — const UPCGComponent* Component = Cast<UPCGComponent>(Source);
181       Если (!Component || Component->GetOwner() != Actor)
183         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidComponent", "Could not get data from actor {0}, execution source is invalid."), FText::FromString(PartitionActor->GetActorNameOrLabel())), InContext)
184         Возвращает 0
187       Объявляет — UPCGVolumeData* VolumeData = FPCGContext::NewObject_AnyThread<UPCGVolumeData>(InContext);
188       Объявляет — UPCGSpatialData* Result = VolumeData;
189       Если (InDataFilter == EPCGDataType::Volume)
191         Вызывает VolumeData->Initialize(PCGHelpers::GetGridBounds(Actor, Component))
193       Иначе
195         Вызывает VolumeData->Initialize(PartitionActor->GetFixedBounds())
197         Если (Component && PartitionActor->GetOriginalComponent(Component))
199           Вызывает PCG_EXECUTION_CACHE_VALIDATION_CREATE_ORIGINAL_SCOPE(const_cast<UPCGComponent*>(Component))
201           Объявляет — const UPCGSpatialData* OriginalComponentSpatialData = Cast<const UPCGSpatialData>(Component->GetOriginalActorPCGData());
203           Если (OriginalComponentSpatialData)
205             Записывает в Result значение Result->IntersectWith(nullptr, OriginalComponentSpatialData)
210       Объявляет — FPCGTaggedData& TaggedData = Output.Collection.TaggedData.Emplace_GetRef();
211       Записывает в TaggedData.Data значение Result
214     Иначе
214       Если (LandscapeActor)
216         Объявляет — UPCGLandscapeData* Data = FPCGContext::NewObject_AnyThread<UPCGLandscapeData>(InContext);
217         Объявляет — const UPCGGraph* PCGGraph = Source ? Source->GetExecutionState().GetGraph() : nullptr;
219         Объявляет — FPCGLandscapeDataProps LandscapeDataProps;
220         Записывает в LandscapeDataProps.bGetHeightOnly значение false
221         Записывает в LandscapeDataProps.bGetLayerWeights значение (!PCGGraph || PCGGraph->bLandscapeUsesMetadata)
222         Записывает в LandscapeDataProps.bSampleVirtualTextures значение false
224         Вызывает Data->Initialize({ LandscapeActor }, PCGHelpers::GetGridBounds(Actor, Source), LandscapeDataProps)
226         Объявляет — FPCGTaggedData& TaggedData = Output.Collection.TaggedData.Emplace_GetRef();
227         Записывает в TaggedData.Data значение Data
228         Записывает в TaggedData.Tags значение ActorTags
230       Иначе
230         Если (VolumeActor)
232           Объявляет — UPCGVolumeData* Data = FPCGContext::NewObject_AnyThread<UPCGVolumeData>(InContext);
233           Вызывает Data->Initialize(VolumeActor)
235           Объявляет — FPCGTaggedData& TaggedData = Output.Collection.TaggedData.Emplace_GetRef();
236           Записывает в TaggedData.Data значение Data
237           Записывает в TaggedData.Tags значение ActorTags
239         Иначе
242           Объявляет — int AddedData = 0;
243           Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
244           Вызывает Actor->GetComponents(ActorComponents)
246           Перебор — for (UActorComponent* ActorComponent : ActorComponents)
248             Обновляет AddedData операцией += с GetDataFromComponent(InContext, InParams, ActorComponent, Output)
252           Возвращает AddedData
255 Возвращает 1
```

<a id="sym-565056"></a>

## FPCGGetDataFunctionRegistry::DefaultDataFromActor::__anon06f4b0c70302

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 116 · function

```
FPCGGetDataFunctionRegistry::DefaultDataFromActor::__anon06f4b0c70302(const FName& InName)
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает InName.ToString()
```

<a id="sym-565057"></a>

## FPCGGetDataFunctionRegistry::GetDataFromComponent

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 258 · function

```
int FPCGGetDataFunctionRegistry::GetDataFromComponent(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,UActorComponent * InComponent,FPCGGetDataFunctionRegistryOutput & Output) const
```

AST · строки 258–284

```
260 Вызывает check(InComponent)
262 Если (InParams.ComponentSelector && !InParams.ComponentSelector->FilterComponent(InComponent))
264   Возвращает 0
267 Объявляет — int DataCountBefore = Output.Collection.TaggedData.Num();
269 Перебор — for (const TPair<FDataFromComponentFunction, FFunctionHandle>& ComponentParsingPair : ComponentParsingFunctions)
271   Если (ComponentParsingPair.Key(InContext, InParams, InComponent, Output))
273     Выходит из ближайшего цикла или switch — break;
277 Если (Output.Collection.TaggedData.Num() != DataCountBefore)
279   Возвращает Output.Collection.TaggedData.Num() - DataCountBefore
283 Возвращает DefaultDataFromComponent(InContext, InParams, InComponent, Output)
```

<a id="sym-565058"></a>

## FPCGGetDataFunctionRegistry::DefaultDataFromComponent

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 286 · function

```
int FPCGGetDataFunctionRegistry::DefaultDataFromComponent(FPCGContext * InContext,const FPCGGetDataFunctionRegistryParams & InParams,UActorComponent * InComponent,FPCGGetDataFunctionRegistryOutput & Output) const
```

AST · строки 286–384

```
288 Вызывает check(InComponent)
290 Если (InParams.bIgnorePCGGeneratedComponents && InComponent->ComponentTags.Contains(PCGHelpers::DefaultPCGTag))
292   Возвращает 0
295 Объявляет — auto NameTagsToStringTags = [](const FName& InName) { return InName.ToString(); };
296 Объявляет — const EPCGDataType InDataFilter = InParams.DataTypeFilter;
303 Объявляет — FPCGTaggedData TaggedData;
305 Если (!TaggedData.Data && !!(InDataFilter & EPCGDataType::Spline))
307   Если (ULandscapeSplinesComponent* LandscapeSplineComponent = Cast<ULandscapeSplinesComponent>(InComponent))
309     Объявляет — UPCGLandscapeSplineData* SplineData = FPCGContext::NewObject_AnyThread<UPCGLandscapeSplineData>(InContext);
310     Вызывает SplineData->Initialize(LandscapeSplineComponent)
311     Записывает в TaggedData.Data значение SplineData
313   Иначе
313     Если (USplineComponent* SplineComponent = Cast<USplineComponent>(InComponent); SplineComponent && SplineComponent->GetNumberOfSplinePoints() > 0)
315       Объявляет — UPCGSplineData* SplineData = FPCGContext::NewObject_AnyThread<UPCGSplineData>(InContext);
316       Вызывает SplineData->Initialize(SplineComponent)
317       Записывает в TaggedData.Data значение SplineData
321 Если (!TaggedData.Data && !!(InDataFilter & EPCGDataType::Primitive))
323   Если (UShapeComponent* ShapeComponent = Cast<UShapeComponent>(InComponent); ShapeComponent && UPCGCollisionShapeData::IsSupported(ShapeComponent))
325     Объявляет — UPCGCollisionShapeData* ShapeData = FPCGContext::NewObject_AnyThread<UPCGCollisionShapeData>(InContext);
326     Вызывает ShapeData->Initialize(ShapeComponent)
327     Записывает в TaggedData.Data значение ShapeData
329   Иначе
329     Если (UBillboardComponent* BillboardComponent = Cast<UBillboardComponent>(InComponent))
333     Иначе
333       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(InComponent))
335         Объявляет — UPCGPrimitiveData* PrimitiveData = FPCGContext::NewObject_AnyThread<UPCGPrimitiveData>(InContext);
336         Вызывает PrimitiveData->Initialize(PrimitiveComponent)
337         Записывает в TaggedData.Data значение PrimitiveData
341 Если (!TaggedData.Data && !!(InDataFilter & EPCGDataType::VirtualTexture))
343   Если (URuntimeVirtualTextureComponent* VirtualTextureComponent = Cast<URuntimeVirtualTextureComponent>(InComponent))
345     Объявляет — UPCGVirtualTextureData* VirtualTextureData = FPCGContext::NewObject_AnyThread<UPCGVirtualTextureData>(InContext);
346     Вызывает VirtualTextureData->Initialize(VirtualTextureComponent)
347     Записывает в TaggedData.Data значение VirtualTextureData
349     Если (const URuntimeVirtualTexture* VirtualTexture = VirtualTextureData->GetRuntimeVirtualTexture())
351       Объявляет — FString VirtualTextureName;
352       Вызывает VirtualTexture->GetName(VirtualTextureName)
354       Объявляет — const UEnum* MaterialTypeEnum = StaticEnum<ERuntimeVirtualTextureMaterialType>();
355       Вызывает check(MaterialTypeEnum)
357       Объявляет — const FString MaterialTypeString = MaterialTypeEnum->GetNameStringByValue(static_cast<int64>(VirtualTexture->GetMaterialType()));
359       Вызывает TaggedData.Tags.Add(PCGComputeHelpers::GetPrefixedDataLabel(VirtualTextureName))
360       Вызывает TaggedData.Tags.Add(PCGComputeHelpers::GetPrefixedDataLabel(MaterialTypeString))
366 Если (TaggedData.Data)
368   Вызывает Algo::Transform(InComponent->ComponentTags, TaggedData.Tags, NameTagsToStringTags)
370   Если (InParams.bAddActorTags && InComponent->GetOwner())
372     Объявляет — TSet<FString> ActorTags;
373     Вызывает Algo::Transform(InComponent->GetOwner()->Tags, ActorTags, NameTagsToStringTags)
374     Вызывает TaggedData.Tags.Append(ActorTags)
377   Вызывает Output.Collection.TaggedData.Add(MoveTemp(TaggedData))
378   Возвращает 1
380 Иначе
382   Возвращает 0
```

<a id="sym-565059"></a>

## FPCGGetDataFunctionRegistry::DefaultDataFromComponent::__anon06f4b0c70402

Plugins/PCG/Source/PCG/Private/Data/Registry/PCGGetDataFunctionRegistry.cpp, строка 295 · function

```
FPCGGetDataFunctionRegistry::DefaultDataFromComponent::__anon06f4b0c70402(const FName& InName)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает InName.ToString()
```

<a id="sym-565060"></a>

## FPCGInteractiveToolWorkingData_Actors::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolActorsData.cpp, строка 16 · function

```
void FPCGInteractiveToolWorkingData_Actors::InitializeRuntimeElementData(FPCGContext * InContext) const
```

AST · строки 16–32

```
18 Вызывает FPCGInteractiveToolWorkingData::InitializeRuntimeElementData(InContext)
20 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
22 Объявляет — FPCGTaggedData& Output = Outputs.Emplace_GetRef();
24 Ветка препроцессора — #if WITH_EDITOR
26   Вызывает check(IsInGameThread())
27   Записывает в Output.Data значение Cast<UPCGData>(StaticDuplicateObject(SelectedActorsData, GetTransientPackage()))
28   Ветка препроцессора — #else
29     Записывает в Output.Data значение SelectedActorsData
```

<a id="sym-565061"></a>

## FPCGInteractiveToolWorkingData_Actors::IsValid

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolActorsData.cpp, строка 34 · function

```
bool FPCGInteractiveToolWorkingData_Actors::IsValid() const
```

AST · строки 34–47

```
36 Если (!SelectedActorsData)
38   Возвращает false
41 Объявляет — const UPCGMetadata* Metadata = SelectedActorsData->ConstMetadata();
42 Вызывает check(Metadata)
43 Объявляет — const FPCGMetadataAttribute<FSoftObjectPath>* ActorReference = Metadata->GetConstTypedAttribute<FSoftObjectPath>(PCGPointDataConstants::ActorReferenceAttribute);
46 Возвращает ActorReference && ActorReference->GetNumberOfEntries() > 0
```

<a id="sym-565062"></a>

## FPCGInteractiveToolWorkingData_Actors::GetParamData

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolActorsData.cpp, строка 49 · function

```
UPCGParamData * FPCGInteractiveToolWorkingData_Actors::GetParamData() const
```

AST · строки 49–52

```
51 Возвращает SelectedActorsData
```

<a id="sym-565063"></a>

## FPCGInteractiveToolWorkingData_Actors::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolActorsData.cpp, строка 55 · function

```
void FPCGInteractiveToolWorkingData_Actors::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 55–58

```
57 Записывает в SelectedActorsData значение NewObject<UPCGParamData>()
```

<a id="sym-565064"></a>

## FPCGInteractiveToolWorkingData::IsInitialized

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 15 · function

```
bool FPCGInteractiveToolWorkingData::IsInitialized() const
```

AST · строки 15–18

```
17 Возвращает WorkingDataIdentifier.IsValid() && !WorkingDataIdentifier.IsNone()
```

<a id="sym-565065"></a>

## FPCGInteractiveToolWorkingData::IsValid

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 20 · function

```
bool FPCGInteractiveToolWorkingData::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-565066"></a>

## FPCGInteractiveToolWorkingData::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 25 · function

```
void FPCGInteractiveToolWorkingData::InitializeRuntimeElementData(FPCGContext * InContext) const
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-565067"></a>

## FPCGInteractiveToolWorkingData::Initialize

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 30 · function

```
void FPCGInteractiveToolWorkingData::Initialize(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 30–37

```
32 Вызывает ensureMsgf(Context.OwningPCGComponent.IsValid() && Context.OwningActor.IsValid(), TEXT("Owning PCG Component or Owning Actor invalid! This should never happen so an assumption was hurt."))
33 Вызывает ensureMsgf(Context.WorkingDataIdentifier.IsNone() == false && Context.WorkingDataIdentifier.IsValid(), TEXT("WorkingDataIdentifier needs to be set when initializing tool data."))
34 Записывает в WorkingDataIdentifier значение Context.WorkingDataIdentifier
36 Вызывает InitializeInternal(Context)
```

<a id="sym-565068"></a>

## FPCGInteractiveToolWorkingData::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 39 · function

```
void FPCGInteractiveToolWorkingData::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-565069"></a>

## FPCGInteractiveToolWorkingData::OnToolStart

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 43 · function

```
void FPCGInteractiveToolWorkingData::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-565070"></a>

## FPCGInteractiveToolWorkingData::OnToolApply

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 47 · function

```
void FPCGInteractiveToolWorkingData::OnToolApply(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 47–51

```
49 Вызывает GeneratedResources.Finalize()
50 Вызывает OnToolShutdown(Context)
```

<a id="sym-565071"></a>

## FPCGInteractiveToolWorkingData::OnToolCancel

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 53 · function

```
void FPCGInteractiveToolWorkingData::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 53–57

```
55 Вызывает GeneratedResources.Cleanup()
56 Вызывает OnToolShutdown(Context)
```

<a id="sym-565072"></a>

## FPCGInteractiveToolWorkingDataGeneratedResources::Finalize

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 59 · function

```
void FPCGInteractiveToolWorkingDataGeneratedResources::Finalize()
```

AST · строки 59–70

```
61 Перебор — for (TWeakObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
63   Если (GeneratedComponent.IsValid())
65     Вызывает GeneratedComponent->ClearFlags(RF_Transient)
69 Вызывает GeneratedComponents.Empty()
```

<a id="sym-565073"></a>

## FPCGInteractiveToolWorkingDataGeneratedResources::Cleanup

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolBaseData.cpp, строка 72 · function

```
void FPCGInteractiveToolWorkingDataGeneratedResources::Cleanup()
```

AST · строки 72–88

```
74 Перебор — for (TWeakObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
76   Если (GeneratedComponent.IsValid())
78     Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(GeneratedComponent))
80       Вызывает PCGComponent->Cleanup(true)
83     Вызывает GeneratedComponent->DestroyComponent()
87 Вызывает GeneratedComponents.Empty()
```

<a id="sym-565074"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 16 · function

```
void FPCGInteractiveToolWorkingData_PointArrayData::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 16–64

```
18 Записывает в GeneratedPointData значение NewObject<UPCGPointArrayData>(Context.OwningPCGComponent.Get())
20 Если (Context.OwningActor.IsValid() && !PCGHelpers::GetActorBounds(Context.OwningActor.Get()).IsValid)
23   Записывает в BoxComponent значение NewObject<UBoxComponent>(Context.OwningActor.Get())
26   Вызывает BoxComponent->SetFlags(RF_Transient | RF_Transactional)
28   Если (!Context.DataInstanceIdentifier.IsNone())
30     Вызывает BoxComponent->ComponentTags.Add(Context.DataInstanceIdentifier)
33   Вызывает BoxComponent->SetCollisionObjectType(ECC_WorldStatic)
34   Вызывает BoxComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
35   Вызывает BoxComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
36   Вызывает BoxComponent->SetGenerateOverlapEvents(false)
37   Вызывает BoxComponent->SetBoxExtent(FVector::OneVector)
38   Вызывает BoxComponent->SetSimulatePhysics(false)
41   Если (!Context.OwningActor->GetRootComponent() || Context.OwningActor->GetRootComponent()->GetFName() == USceneComponent::GetDefaultSceneRootVariableName())
43     Объявляет — USceneComponent* DefaultSceneRootComponent = Context.OwningActor->GetRootComponent();
45     Вызывает BoxComponent->SetMobility(EComponentMobility::Static)
46     Вызывает Context.OwningActor->SetRootComponent(BoxComponent.Get())
48     Если (DefaultSceneRootComponent)
50       Вызывает DefaultSceneRootComponent->DestroyComponent()
53   Иначе
55     Вызывает BoxComponent->SetMobility(Context.OwningActor->GetRootComponent()->GetMobility())
56     Вызывает BoxComponent->AttachToComponent(Context.OwningActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, false))
59   Вызывает BoxComponent->RegisterComponent()
60   Вызывает Context.OwningActor->AddInstanceComponent(BoxComponent.Get())
62   Вызывает GeneratedResources.GeneratedComponents.Add(BoxComponent.Get())
```

<a id="sym-565075"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolStart

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 66 · function

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 66–74

```
68 Если (!OnToolStartPointArray)
70   Записывает в OnToolStartPointArray значение Cast<UPCGPointArrayData>(StaticDuplicateObject(GeneratedPointData, GetTransientPackage()))
73 Вызывает Super::OnToolStart(Context)
```

<a id="sym-565076"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolApply

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 76 · function

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolApply(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 76–92

```
79 Если (BoxComponent.IsValid() && GeneratedPointData)
81   Объявляет — FBox PointBounds = GeneratedPointData->GetBounds();
82   Если (PointBounds.IsValid)
84     Вызывает BoxComponent->SetRelativeLocation(PointBounds.GetCenter())
86     Объявляет — FVector NewExtent = PointBounds.GetExtent().ComponentMax(FVector::OneVector);
87     Вызывает BoxComponent->SetBoxExtent(NewExtent)
91 Вызывает Super::OnToolApply(Context)
```

<a id="sym-565077"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolCancel

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 94 · function

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 94–106

```
96 Если (OnToolStartPointArray != nullptr)
99   Записывает в GeneratedPointData значение Cast<UPCGPointArrayData>(StaticDuplicateObject(OnToolStartPointArray, Context.OwningPCGComponent.Get()))
101   Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
102   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(GeneratedPointData, EmptyPropertyChangedEvent)
105 Вызывает Super::OnToolCancel(Context)
```

<a id="sym-565078"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnToolShutdown

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 108 · function

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnToolShutdown(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 108–117

```
110 Если (OnToolStartPointArray)
112   Вызывает OnToolStartPointArray->MarkAsGarbage()
113   Записывает в OnToolStartPointArray значение nullptr
116 Вызывает Super::OnToolShutdown(Context)
```

<a id="sym-565079"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::OnResetToolDataRequested

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 119 · function

```
void FPCGInteractiveToolWorkingData_PointArrayData::OnResetToolDataRequested(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 119–128

```
121 Если (GeneratedPointData)
123   Вызывает GeneratedPointData->SetNumPoints(0)
125   Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
126   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(GeneratedPointData, EmptyPropertyChangedEvent)
```

<a id="sym-565080"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 131 · function

```
void FPCGInteractiveToolWorkingData_PointArrayData::InitializeRuntimeElementData(FPCGContext * Context) const
```

AST · строки 131–154

```
133 Вызывает Super::InitializeRuntimeElementData(Context)
135 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
137 Объявляет — FPCGTaggedData& Output = Outputs.Emplace_GetRef();
139 Если (GeneratedPointData)
141   Ветка препроцессора — #if WITH_EDITOR
143     Вызывает check(IsInGameThread())
144     Записывает в Output.Data значение Cast<UPCGData>(StaticDuplicateObject(GeneratedPointData, GetTransientPackage()))
145     Ветка препроцессора — #else
146       Записывает в Output.Data значение GeneratedPointData->DuplicateData(Context)
149   Ветка препроцессора — #if WITH_EDITOR
150     Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromObjectPtr(GeneratedPointData);
151     Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(Context, MoveTemp(Key), false)
```

<a id="sym-565081"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::IsValid

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 156 · function

```
bool FPCGInteractiveToolWorkingData_PointArrayData::IsValid() const
```

Результат определяет оператор != для левого операнда GeneratedPointData и правого операнда nullptr.

AST · строки 156–159

```
158 Возвращает GeneratedPointData != nullptr
```

<a id="sym-565082"></a>

## FPCGInteractiveToolWorkingData_PointArrayData::GetPointArrayData

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolPointData.cpp, строка 161 · function

```
UPCGPointArrayData * FPCGInteractiveToolWorkingData_PointArrayData::GetPointArrayData() const
```

AST · строки 161–164

```
163 Возвращает GeneratedPointData
```

<a id="sym-565083"></a>

## FPCGInteractiveToolWorkingData_Spline::GetSplineComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 15 · function

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::GetSplineComponent() const
```

Возвращает результат SplineComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает SplineComponent.Get()
```

<a id="sym-565084"></a>

## FPCGInteractiveToolWorkingData_Spline::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 21 · function

```
void FPCGInteractiveToolWorkingData_Spline::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 21–24

```
23 Записывает в SplineComponent значение FindOrGenerateSplineComponent(Context)
```

<a id="sym-565085"></a>

## FPCGInteractiveToolWorkingData_Spline::OnToolStart

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 26 · function

```
void FPCGInteractiveToolWorkingData_Spline::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 26–35

```
28 Вызывает Super::OnToolStart(Context)
30 Если (SplineComponent.IsValid() && !OnToolStartSplineComponent)
32   Записывает в OnToolStartSplineComponent значение Cast<USplineComponent>(StaticDuplicateObject(SplineComponent.Get(), GetTransientPackage()))
33   Записывает в OnToolStartSplineTransform значение SplineComponent->GetComponentTransform()
```

<a id="sym-565086"></a>

## FPCGInteractiveToolWorkingData_Spline::OnToolCancel

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 37 · function

```
void FPCGInteractiveToolWorkingData_Spline::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 37–103

```
40 Если (SplineComponent.IsValid() && GeneratedResources.GeneratedComponents.Contains(SplineComponent.Get()) == false)
42   Если (OnToolStartSplineComponent)
44     Объявляет — USplineComponent* SplineComponentRaw = SplineComponent.Get();
45     Вызывает SplineComponent.Reset()
48     Объявляет — AActor* Owner = SplineComponentRaw->GetOwner();
49     Объявляет — USceneComponent* RootComponent = SplineComponentRaw->GetAttachmentRoot();
50     Объявляет — const bool bIsRoot = SplineComponentRaw == RootComponent;
52     Объявляет — const FString ComponentName = SplineComponentRaw->GetName();
56     Вызывает SplineComponentRaw->Rename(nullptr, GetTransientPackage())
57     Вызывает OnToolStartSplineComponent->Rename(*ComponentName, Owner)
59     Если (ensure(Owner) && bIsRoot)
61       Вызывает Owner->SetRootComponent(OnToolStartSplineComponent)
63     Иначе
63       Если (ensure(RootComponent) && !bIsRoot)
65         Вызывает OnToolStartSplineComponent->SetupAttachment(RootComponent)
67       Иначе
70         Вызывает SplineComponentRaw->DestroyComponent()
71         Записывает в OnToolStartSplineComponent значение nullptr
72         Завершает вызов без значения
75     Вызывает OnToolStartSplineComponent->RegisterComponent()
80     Объявляет — const FInterpCurveVector& Positions = OnToolStartSplineComponent->GetSplinePointsPosition();
81     Объявляет — const FInterpCurveQuat& Rotations = OnToolStartSplineComponent->GetSplinePointsRotation();
82     Объявляет — const FInterpCurveVector& Scales = OnToolStartSplineComponent->GetSplinePointsScale();
83     Если (!ensure(Positions.Points.Num() == Rotations.Points.Num() && Positions.Points.Num() == Scales.Points.Num()))
85       Вызывает OnToolStartSplineComponent->ResetToDefault()
88     Вызывает OnToolStartSplineComponent->UpdateSpline()
90     Вызывает OnToolStartSplineComponent->SetWorldTransform(OnToolStartSplineTransform)
92     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
93     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(OnToolStartSplineComponent.Get(), EmptyPropertyChangedEvent)
96     Записывает в OnToolStartSplineComponent значение nullptr
97     Вызывает SplineComponentRaw->DestroyComponent()
102 Вызывает Super::OnToolCancel(Context)
```

<a id="sym-565087"></a>

## FPCGInteractiveToolWorkingData_Spline::OnToolShutdown

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 105 · function

```
void FPCGInteractiveToolWorkingData_Spline::OnToolShutdown(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 105–114

```
107 Если (OnToolStartSplineComponent)
109   Вызывает OnToolStartSplineComponent->MarkAsGarbage()
110   Записывает в OnToolStartSplineComponent значение nullptr
113 Вызывает Super::OnToolShutdown(Context)
```

<a id="sym-565088"></a>

## FPCGInteractiveToolWorkingData_Spline::OnResetToolDataRequested

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 116 · function

```
void FPCGInteractiveToolWorkingData_Spline::OnResetToolDataRequested(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 116–125

```
118 Если (SplineComponent.IsValid())
120   Вызывает SplineComponent->ClearSplinePoints(/*bUpdateSpline=*/true)
122   Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
123   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(SplineComponent.Get(), EmptyPropertyChangedEvent)
```

<a id="sym-565089"></a>

## FPCGInteractiveToolWorkingData_Spline::FindOrGenerateSplineComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 127 · function

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::FindOrGenerateSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 127–140

```
129 Объявляет — USplineComponent* MatchingSplineComponent = FindMatchingSplineComponent(Context);
132 Если (MatchingSplineComponent == nullptr)
134   Записывает в MatchingSplineComponent значение GenerateMatchingSplineComponent(Context)
135   Вызывает GeneratedResources.GeneratedComponents.Add(MatchingSplineComponent)
138 Вызывает ensureMsgf(MatchingSplineComponent != nullptr, TEXT("Matching Spline Component should always be found after initialization as it was either found or created."))
139 Возвращает MatchingSplineComponent
```

<a id="sym-565090"></a>

## FPCGInteractiveToolWorkingData_Spline::FindMatchingSplineComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 142 · function

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::FindMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 142–164

```
144 Объявляет — TArray<USplineComponent*> AllSplineComponents;
145 Вызывает Context.OwningActor->GetComponents<USplineComponent>(AllSplineComponents, false)
147 Если (!Context.DataInstanceIdentifier.IsNone())
150   Вызывает AllSplineComponents.RemoveAll([DataInstanceIdentifier = Context.DataInstanceIdentifier](USplineComponent* Candidate) { return Candidate->ComponentHasTag(DataInstanceIdentifier) == false; })
156 Объявляет — USplineComponent* MatchingSplineComponent = AllSplineComponents.IsEmpty() ? nullptr : AllSplineComponents[0];
158 Если (AllSplineComponents.Num() > 1 && MatchingSplineComponent != nullptr)
160   Вызывает UE_LOGFMT(LogPCG, Warning, "More than one spline component found. Choosing the first available: {0}", MatchingSplineComponent->GetName())
163 Возвращает MatchingSplineComponent
```

<a id="sym-565091"></a>

## FPCGInteractiveToolWorkingData_Spline::FindMatchingSplineComponent::__anone747acd60102

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 151 · function

```
FPCGInteractiveToolWorkingData_Spline::FindMatchingSplineComponent::__anone747acd60102(USplineComponent* Candidate)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [DataInstanceIdentifier = Context.DataInstanceIdentifier]
152 Возвращает Candidate->ComponentHasTag(DataInstanceIdentifier) == false
```

<a id="sym-565092"></a>

## FPCGInteractiveToolWorkingData_Spline::GenerateMatchingSplineComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 166 · function

```
USplineComponent * FPCGInteractiveToolWorkingData_Spline::GenerateMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 166–197

```
169 Если (!Context.OwningActor.IsValid() || !Context.OwningActor->GetRootComponent())
171   Возвращает nullptr
174 Объявляет — USplineComponent* MatchingSplineComponent = NewObject<USplineComponent>(Context.OwningActor.Get());
175 Вызывает MatchingSplineComponent->SetMobility(Context.OwningActor->GetRootComponent()->GetMobility())
177 Вызывает MatchingSplineComponent->AttachToComponent(Context.OwningActor->GetRootComponent(), FAttachmentTransformRules(EAttachmentRule::KeepRelative, EAttachmentRule::KeepWorld, EAttachmentRule::KeepWorld, false))
180 Вызывает MatchingSplineComponent->SetFlags(RF_Transient | RF_Transactional)
182 Если (Context.DataInstanceIdentifier.IsNone() == false)
184   Вызывает MatchingSplineComponent->ComponentTags.Add(Context.DataInstanceIdentifier)
187 Вызывает MatchingSplineComponent->ClearSplinePoints()
188 Записывает в MatchingSplineComponent->bSplineHasBeenEdited значение true
191 Вызывает MatchingSplineComponent->SetClosedLoop(false)
193 Вызывает MatchingSplineComponent->RegisterComponent()
194 Вызывает Context.OwningActor->AddInstanceComponent(MatchingSplineComponent)
196 Возвращает MatchingSplineComponent
```

<a id="sym-565093"></a>

## FPCGInteractiveToolWorkingData_Spline::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 200 · function

```
void FPCGInteractiveToolWorkingData_Spline::InitializeRuntimeElementData(FPCGContext * Context) const
```

AST · строки 200–222

```
202 Вызывает Super::InitializeRuntimeElementData(Context)
204 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
206 Если (SplineComponent.IsValid())
208   Объявляет — FPCGTaggedData& Output = Outputs.Emplace_GetRef();
214   Объявляет — UPCGSplineData* SplineData = FPCGContext::NewObject_AnyThread<UPCGSplineData>(Context);
215   Вызывает SplineData->Initialize(SplineComponent.Get())
216   Записывает в Output.Data значение SplineData
217   Ветка препроцессора — #if WITH_EDITOR
218     Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(SplineComponent.ToSoftObjectPath());
219     Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(Context, MoveTemp(Key), false)
```

<a id="sym-565094"></a>

## FPCGInteractiveToolWorkingData_Spline::IsValid

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 224 · function

```
bool FPCGInteractiveToolWorkingData_Spline::IsValid() const
```

Возвращает результат SplineComponent.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает SplineComponent.IsValid()
```

<a id="sym-565095"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 230 · function

```
USplineComponent * FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 230–270

```
232 Объявляет — TArray<USplineComponent*> AllClosedSplineComponents;
233 Вызывает Context.OwningActor->GetComponents<USplineComponent>(AllClosedSplineComponents, false)
236 Вызывает AllClosedSplineComponents.RemoveAll([](USplineComponent* Candidate) { return Candidate->IsClosedLoop() == false; })
241 Объявляет — USplineComponent* MatchingSplineComponent = nullptr;
242 Если (Context.DataInstanceIdentifier.IsNone())
244   Если (AllClosedSplineComponents.Num() > 0)
246     Записывает в MatchingSplineComponent значение AllClosedSplineComponents[0]
249 Иначе
252   Вызывает AllClosedSplineComponents.RemoveAll([DataInstanceIdentifier = Context.DataInstanceIdentifier](USplineComponent* Candidate) { return Candidate->ComponentHasTag(DataInstanceIdentifier) == false; })
258   Если (AllClosedSplineComponents.Num() > 0)
260     Записывает в MatchingSplineComponent значение Cast<USplineComponent>(AllClosedSplineComponents[0])
264 Если (AllClosedSplineComponents.Num() > 1 && MatchingSplineComponent != nullptr)
266   Вызывает UE_LOGFMT(LogPCG, Warning, "More than one spline component found. Choosing the first available: {0}", MatchingSplineComponent->GetName())
269 Возвращает MatchingSplineComponent
```

<a id="sym-565096"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent::__anone747acd60202

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 237 · function

```
FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent::__anone747acd60202(USplineComponent* Candidate)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — []
238 Возвращает Candidate->IsClosedLoop() == false
```

<a id="sym-565097"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent::__anone747acd60302

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 253 · function

```
FPCGInteractiveToolWorkingData_SplineSurface::FindMatchingSplineComponent::__anone747acd60302(USplineComponent* Candidate)
```

Лямбда AST · строки 253–255

```
252 Захват лямбды — [DataInstanceIdentifier = Context.DataInstanceIdentifier]
254 Возвращает Candidate->ComponentHasTag(DataInstanceIdentifier) == false
```

<a id="sym-565098"></a>

## FPCGInteractiveToolWorkingData_SplineSurface::GenerateMatchingSplineComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolSplineData.cpp, строка 272 · function

```
USplineComponent * FPCGInteractiveToolWorkingData_SplineSurface::GenerateMatchingSplineComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 272–293

```
274 Объявляет — USplineComponent* MatchingSplineComponent = NewObject<USplineComponent>(Context.OwningActor.Get());
275 Вызывает MatchingSplineComponent->SetMobility(Context.OwningActor->GetRootComponent()->GetMobility())
276 Вызывает MatchingSplineComponent->SetupAttachment(Context.OwningActor->GetRootComponent())
278 Вызывает MatchingSplineComponent->SetFlags(RF_Transient | RF_Transactional)
280 Если (Context.DataInstanceIdentifier.IsNone() == false)
282   Вызывает MatchingSplineComponent->ComponentTags.Add(Context.DataInstanceIdentifier)
285 Вызывает MatchingSplineComponent->ClearSplinePoints()
286 Записывает в MatchingSplineComponent->bSplineHasBeenEdited значение true
287 Вызывает MatchingSplineComponent->SetClosedLoop(true)
289 Вызывает MatchingSplineComponent->RegisterComponent()
290 Вызывает Context.OwningActor->AddInstanceComponent(MatchingSplineComponent)
292 Возвращает MatchingSplineComponent
```

<a id="sym-565099"></a>

## FPCGInteractiveToolWorkingData_Volume::IsValid

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 22 · function

```
bool FPCGInteractiveToolWorkingData_Volume::IsValid() const
```

AST · строки 22–25

```
24 Возвращает BrushComponent.IsValid() || BoxComponent.IsValid()
```

<a id="sym-565100"></a>

## FPCGInteractiveToolWorkingData_Volume::InitializeRuntimeElementData

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 27 · function

```
void FPCGInteractiveToolWorkingData_Volume::InitializeRuntimeElementData(FPCGContext * Context) const
```

AST · строки 27–62

```
29 Вызывает Super::InitializeRuntimeElementData(Context)
31 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
33 Если (!Volume && !BoxComponent.IsValid())
35   Завершает вызов без значения
38 Объявляет — FPCGTaggedData& Output = Outputs.Emplace_GetRef();
40 Если (Volume)
42   Объявляет — UPCGVolumeData* VolumeData = FPCGContext::NewObject_AnyThread<UPCGVolumeData>(Context);
43   Вызывает VolumeData->Initialize(Volume)
44   Записывает в Output.Data значение VolumeData
46   Ветка препроцессора — #if WITH_EDITOR
47     Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromObjectPtr(Volume);
48     Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(Context, MoveTemp(Key), false)
51 Иначе
51   Если (BoxComponent.IsValid())
53     Объявляет — UPCGCollisionShapeData* BoxData = FPCGContext::NewObject_AnyThread<UPCGCollisionShapeData>(Context);
54     Вызывает BoxData->Initialize(BoxComponent.Get())
55     Записывает в Output.Data значение BoxData
57     Ветка препроцессора — #if WITH_EDITOR
58       Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(BoxComponent.ToSoftObjectPath());
59       Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(Context, MoveTemp(Key), false)
```

<a id="sym-565101"></a>

## FPCGInteractiveToolWorkingData_Volume::InitializeInternal

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 65 · function

```
void FPCGInteractiveToolWorkingData_Volume::InitializeInternal(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 65–76

```
67 Если (AVolume* ActorAsVolume = Cast<AVolume>(Context.OwningActor.Get()))
69   Записывает в Volume значение ActorAsVolume
70   Записывает в BrushComponent значение FindOrCreateBrushComponent(Context)
72 Иначе
74   Записывает в BoxComponent значение FindBoxComponent(Context)
```

<a id="sym-565102"></a>

## FPCGInteractiveToolWorkingData_Volume::OnToolStart

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 78 · function

```
void FPCGInteractiveToolWorkingData_Volume::OnToolStart(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 78–114

```
80 Вызывает Super::OnToolStart(Context)
82 Объявляет — bool bUpdateTransform = false;
84 Если (BoxComponent.IsValid() && !OnToolStartBoxComponent)
86   Записывает в OnToolStartBoxComponent значение Cast<UBoxComponent>(StaticDuplicateObject(BoxComponent.Get(), GetTransientPackage()))
87   Записывает в bUpdateTransform значение true
90 Если (BrushComponent.IsValid() && !OnToolStartBrushComponent)
92   Записывает в OnToolStartBrushComponent значение Cast<UBrushComponent>(StaticDuplicateObject(BrushComponent.Get(), GetTransientPackage()))
93   Записывает в bUpdateTransform значение true
96 Если (Volume && Volume->BrushBuilder && !OnToolStartBrushBuilder)
98   Записывает в OnToolStartBrushBuilder значение DuplicateObject<UBrushBuilder>(Volume->BrushBuilder, GetTransientPackage())
99   Записывает в bUpdateTransform значение true
102 Если (bUpdateTransform)
104   Если (Volume)
106     Записывает в OnToolStartActorTransform значение Volume->GetActorTransform()
108   Иначе
108     Если (BoxComponent.IsValid())
110       Записывает в OnToolStartActorTransform значение BoxComponent->GetOwner() ? BoxComponent->GetOwner()->GetActorTransform() : FTransform::Identity
111       Записывает в OnToolStartBoxTransform значение BoxComponent->GetComponentTransform()
```

<a id="sym-565103"></a>

## FPCGInteractiveToolWorkingData_Volume::OnToolCancel

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 116 · function

```
void FPCGInteractiveToolWorkingData_Volume::OnToolCancel(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 116–152

```
118 Если (Volume && BrushComponent.IsValid() && !GeneratedResources.GeneratedComponents.Contains(BrushComponent.Get()) && OnToolStartBrushComponent)
121   Вызывает UEngine::CopyPropertiesForUnrelatedObjects(OnToolStartBrushComponent, BrushComponent.Get())
123   Вызывает Volume->SetActorTransform(OnToolStartActorTransform)
125   Если (OnToolStartBrushBuilder && Volume->GetBrushComponent())
128     Вызывает UActorFactory::CreateBrushForVolumeActor(Volume.Get(), OnToolStartBrushBuilder)
131   Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
132   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(BrushComponent.Get(), EmptyPropertyChangedEvent)
134 Иначе
134   Если (BoxComponent.IsValid() && !GeneratedResources.GeneratedComponents.Contains(BoxComponent.Get()) && OnToolStartBoxComponent)
137     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(OnToolStartBoxComponent, BoxComponent.Get())
139     Вызывает BoxComponent->SetWorldTransform(OnToolStartBoxTransform)
141     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
142     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(BoxComponent.Get(), EmptyPropertyChangedEvent)
145     Если (AActor* Owner = BoxComponent->GetOwner())
147       Вызывает Owner->PostEditChange()
151 Вызывает Super::OnToolCancel(Context)
```

<a id="sym-565104"></a>

## FPCGInteractiveToolWorkingData_Volume::OnToolShutdown

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 154 · function

```
void FPCGInteractiveToolWorkingData_Volume::OnToolShutdown(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 154–178

```
156 Если (OnToolStartBrushBuilder)
158   Вызывает OnToolStartBrushBuilder->MarkAsGarbage()
159   Записывает в OnToolStartBrushBuilder значение nullptr
162 Если (OnToolStartBrushComponent)
164   Вызывает OnToolStartBrushComponent->MarkAsGarbage()
165   Записывает в OnToolStartBrushComponent значение nullptr
168 Если (OnToolStartBoxComponent)
170   Вызывает OnToolStartBoxComponent->MarkAsGarbage()
171   Записывает в OnToolStartBoxComponent значение nullptr
174 Записывает в OnToolStartActorTransform значение FTransform::Identity
175 Записывает в OnToolStartBoxTransform значение FTransform::Identity
177 Вызывает Super::OnToolShutdown(Context)
```

<a id="sym-565105"></a>

## FPCGInteractiveToolWorkingData_Volume::FindOrCreateBrushComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 180 · function

```
UBrushComponent * FPCGInteractiveToolWorkingData_Volume::FindOrCreateBrushComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 180–192

```
182 Объявляет — UBrushComponent* MatchingComponent = FindMatchingBrushComponent(Context);
184 Если (!MatchingComponent)
186   Записывает в MatchingComponent значение GenerateMatchingBrushComponent(Context)
187   Вызывает GeneratedResources.GeneratedComponents.Add(MatchingComponent)
190 Вызывает ensureMsgf(MatchingComponent != nullptr, TEXT("Matching Brush Component should always be found after initialization as it was either found or created."))
191 Возвращает MatchingComponent
```

<a id="sym-565106"></a>

## FPCGInteractiveToolWorkingData_Volume::FindMatchingBrushComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 194 · function

```
UBrushComponent * FPCGInteractiveToolWorkingData_Volume::FindMatchingBrushComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 194–220

```
196 Объявляет — TArray<UBrushComponent*> AllBrushComponents;
197 Если (Context.OwningActor.IsValid())
199   Вызывает Context.OwningActor->GetComponents<UBrushComponent>(AllBrushComponents, false)
202 Объявляет — UBrushComponent* MatchingComponent = nullptr;
204 Если (!Context.DataInstanceIdentifier.IsNone())
206   Вызывает AllBrushComponents.RemoveAll([DataInstanceIdentifier = Context.DataInstanceIdentifier](UBrushComponent* Candidate) { return !Candidate || !Candidate->ComponentHasTag(DataInstanceIdentifier); })
212 Записывает в MatchingComponent значение AllBrushComponents.IsEmpty() ? nullptr : AllBrushComponents[0]
214 Если (AllBrushComponents.Num() > 1 && MatchingComponent != nullptr)
216   Вызывает UE_LOGFMT(LogPCG, Warning, "More than one brush component found. Choosing the first available: {0}", MatchingComponent->GetName())
219 Возвращает MatchingComponent
```

<a id="sym-565107"></a>

## FPCGInteractiveToolWorkingData_Volume::FindMatchingBrushComponent::__anon85f73e230102

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 207 · function

```
FPCGInteractiveToolWorkingData_Volume::FindMatchingBrushComponent::__anon85f73e230102(UBrushComponent* Candidate)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [DataInstanceIdentifier = Context.DataInstanceIdentifier]
208 Возвращает !Candidate || !Candidate->ComponentHasTag(DataInstanceIdentifier)
```

<a id="sym-565108"></a>

## FPCGInteractiveToolWorkingData_Volume::GenerateMatchingBrushComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 222 · function

```
UBrushComponent * FPCGInteractiveToolWorkingData_Volume::GenerateMatchingBrushComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 222–253

```
225 Если (!Context.OwningActor.IsValid() || !Context.OwningActor->GetRootComponent())
227   Возвращает nullptr
230 Объявляет — UBrushComponent* MatchingBrushComponent = NewObject<UBrushComponent>(Context.OwningActor.Get());
232 Записывает в MatchingBrushComponent->Mobility значение EComponentMobility::Static
233 Вызывает MatchingBrushComponent->SetCanEverAffectNavigation(false)
235 Записывает в MatchingBrushComponent->AlwaysLoadOnClient значение true
236 Записывает в MatchingBrushComponent->AlwaysLoadOnServer значение true
238 Вызывает MatchingBrushComponent->SetCollisionObjectType(ECC_WorldStatic)
239 Вызывает MatchingBrushComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
240 Вызывает MatchingBrushComponent->SetGenerateOverlapEvents(false)
242 Вызывает MatchingBrushComponent->SetFlags(RF_Transient | RF_Transactional)
244 Если (!Context.DataInstanceIdentifier.IsNone())
246   Вызывает MatchingBrushComponent->ComponentTags.Add(Context.DataInstanceIdentifier)
249 Вызывает MatchingBrushComponent->RegisterComponent()
250 Вызывает Context.OwningActor->AddInstanceComponent(MatchingBrushComponent)
252 Возвращает MatchingBrushComponent
```

<a id="sym-565109"></a>

## FPCGInteractiveToolWorkingData_Volume::FindBoxComponent

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 255 · function

```
UBoxComponent * FPCGInteractiveToolWorkingData_Volume::FindBoxComponent(const FPCGInteractiveToolWorkingDataContext & Context)
```

AST · строки 255–281

```
257 Объявляет — TArray<UBoxComponent*> AllBoxComponents;
258 Если (Context.OwningActor.IsValid())
260   Вызывает Context.OwningActor->GetComponents<UBoxComponent>(AllBoxComponents, false)
263 Объявляет — UBoxComponent* MatchingComponent = nullptr;
265 Если (!Context.DataInstanceIdentifier.IsNone())
267   Вызывает AllBoxComponents.RemoveAll([DataInstanceIdentifier = Context.DataInstanceIdentifier](UBoxComponent* Candidate) { return !Candidate || !Candidate->ComponentHasTag(DataInstanceIdentifier); })
273 Записывает в MatchingComponent значение AllBoxComponents.IsEmpty() ? nullptr : AllBoxComponents[0]
275 Если (AllBoxComponents.Num() > 1 && MatchingComponent != nullptr)
277   Вызывает UE_LOGFMT(LogPCG, Warning, "More than one box component found. Choosing the first available: {0}", MatchingComponent->GetName())
280 Возвращает MatchingComponent
```

<a id="sym-565110"></a>

## FPCGInteractiveToolWorkingData_Volume::FindBoxComponent::__anon85f73e230202

Plugins/PCG/Source/PCG/Private/Data/Tool/PCGToolVolumeData.cpp, строка 268 · function

```
FPCGInteractiveToolWorkingData_Volume::FindBoxComponent::__anon85f73e230202(UBoxComponent* Candidate)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [DataInstanceIdentifier = Context.DataInstanceIdentifier]
269 Возвращает !Candidate || !Candidate->ComponentHasTag(DataInstanceIdentifier)
```

<a id="sym-565111"></a>

## IPCGEditorModule::Get

Plugins/PCG/Source/PCG/Private/Editor/IPCGEditorModule.cpp, строка 7 · function

```
IPCGEditorModule * IPCGEditorModule::Get()
```

AST · строки 7–10

```
9 Возвращает PCGEditorModulePtr
```

<a id="sym-565112"></a>

## IPCGEditorModule::SetEditorModule

Plugins/PCG/Source/PCG/Private/Editor/IPCGEditorModule.cpp, строка 12 · function

```
void IPCGEditorModule::SetEditorModule(IPCGEditorModule * InModule)
```

AST · строки 12–16

```
14 Вызывает check(PCGEditorModulePtr == nullptr || InModule == nullptr)
15 Записывает в PCGEditorModulePtr значение InModule
```

<a id="sym-565113"></a>

## IPCGEditorModule::ShouldTreatViewportAsGenerationSource

Plugins/PCG/Source/PCG/Private/Editor/IPCGEditorModule.cpp, строка 19 · function

```
bool IPCGEditorModule::ShouldTreatViewportAsGenerationSource(const APCGWorldActor * InPCGWorldActor)
```

AST · строки 19–27

```
21 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
23   Возвращает PCGEditorModule->ShouldTreatViewportAsGenerationSourceInternal(InPCGWorldActor)
26 Возвращает false
```

<a id="sym-565114"></a>

## FPCGGraphCommentNodeData::InitializeFromCommentNode

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphComment.cpp, строка 8 · function

```
void FPCGGraphCommentNodeData::InitializeFromCommentNode(const UEdGraphNode_Comment & CommentNode)
```

AST · строки 8–25

```
10 Записывает в NodePosX значение CommentNode.NodePosX
11 Записывает в NodePosY значение CommentNode.NodePosY
12 Записывает в NodeWidth значение CommentNode.NodeWidth
13 Записывает в NodeHeight значение CommentNode.NodeHeight
14 Записывает в NodeComment значение CommentNode.NodeComment
15 Записывает в CommentColor значение CommentNode.CommentColor
16 Записывает в FontSize значение CommentNode.FontSize
17 Записывает в bCommentBubbleVisible_InDetailsPanel значение CommentNode.bCommentBubbleVisible_InDetailsPanel
18 Записывает в bColorCommentBubble значение CommentNode.bColorCommentBubble
19 Записывает в MoveMode значение static_cast<uint8>(CommentNode.MoveMode)
20 Записывает в NodeDetails значение CommentNode.NodeDetails
21 Записывает в CommentDepth значение CommentNode.CommentDepth
22 Записывает в GUID значение CommentNode.NodeGuid
23 Записывает в bCommentBubblePinned значение CommentNode.bCommentBubblePinned
24 Записывает в bCommentBubbleVisible значение CommentNode.bCommentBubbleVisible
```

<a id="sym-565115"></a>

## FPCGGraphEditorCustomization::GetParent

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphCustomization.cpp, строка 8 · function

```
const FPCGGraphEditorCustomization * FPCGGraphEditorCustomization::GetParent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 8–11

```
10 Возвращает nullptr
```

<a id="sym-565116"></a>

## FPCGGraphEditorCustomization::Accepts

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphCustomization.cpp, строка 13 · function

```
bool FPCGGraphEditorCustomization::Accepts(const FText & InCategory) const
```

AST · строки 13–37

```
15 Если (bFilterNodesByCategory)
17   Объявляет — FString Category = InCategory.ToString();
19   Перебор — for (const FString& Filter : FilteredCategories)
21     Если (Category.StartsWith(Filter))
23       Возвращает NodeFilterType == EPCGGraphEditorFiltering::Allow
29 Если (const FPCGGraphEditorCustomization* Parent = GetParent())
31   Возвращает Parent->Accepts(InCategory)
33 Иначе
35   Возвращает !bFilterNodesByCategory || NodeFilterType != EPCGGraphEditorFiltering::Allow
```

<a id="sym-565117"></a>

## FPCGGraphEditorCustomization::FiltersSubgraphs

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphCustomization.cpp, строка 39 · function

```
bool FPCGGraphEditorCustomization::FiltersSubgraphs() const
```

AST · строки 39–53

```
41 Если (bFilterSubgraphs)
43   Возвращает true
45 Иначе
45   Если (const FPCGGraphEditorCustomization* Parent = GetParent())
47     Возвращает Parent->FiltersSubgraphs()
49   Иначе
51     Возвращает false
```

<a id="sym-565118"></a>

## FPCGGraphEditorCustomization::FilterSubgraph

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphCustomization.cpp, строка 55 · function

```
bool FPCGGraphEditorCustomization::FilterSubgraph(const FSoftObjectPath & InSubgraphPath) const
```

AST · строки 55–76

```
57 Если (bFilterSubgraphs)
59   Объявляет — const TSoftObjectPtr<UPCGGraph> SubgraphSoftPtr = TSoftObjectPtr<UPCGGraph>(InSubgraphPath);
61   Если (FilteredSubgraphTypes.Contains(SubgraphSoftPtr))
63     Возвращает SubgraphFilterType != EPCGGraphEditorFiltering::Allow
68 Если (const FPCGGraphEditorCustomization* Parent = GetParent())
70   Возвращает Parent->FilterSubgraph(InSubgraphPath)
72 Иначе
74   Возвращает bFilterSubgraphs && SubgraphFilterType == EPCGGraphEditorFiltering::Allow
```

<a id="sym-565119"></a>

## FPCGGraphEditorCustomization::FiltersSettings

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphCustomization.cpp, строка 78 · function

```
bool FPCGGraphEditorCustomization::FiltersSettings() const
```

AST · строки 78–92

```
80 Если (bFilterSettings)
82   Возвращает true
84 Иначе
84   Если (const FPCGGraphEditorCustomization* Parent = GetParent())
86     Возвращает Parent->FiltersSettings()
88   Иначе
90     Возвращает false
```

<a id="sym-565120"></a>

## FPCGGraphEditorCustomization::FilterSettings

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphCustomization.cpp, строка 94 · function

```
bool FPCGGraphEditorCustomization::FilterSettings(const TSubclassOf<UPCGSettings> & InSettingsClass) const
```

AST · строки 94–113

```
96 Если (bFilterSettings)
98   Если (FilteredSettingsTypes.ContainsByPredicate([InSettingsClass](const TSubclassOf<UPCGSettings>& Other) { return InSettingsClass->IsChildOf(Other);}))
100     Возвращает SubgraphFilterType != EPCGGraphEditorFiltering::Allow
105 Если (const FPCGGraphEditorCustomization* Parent = GetParent())
107   Возвращает Parent->FilterSettings(InSettingsClass)
109 Иначе
111   Возвращает bFilterSettings && SubgraphFilterType == EPCGGraphEditorFiltering::Allow
```

<a id="sym-565121"></a>

## FPCGGraphEditorCustomization::FilterSettings::__anonc5d00c7e0102

Plugins/PCG/Source/PCG/Private/Editor/PCGGraphCustomization.cpp, строка 98 · function

```
FPCGGraphEditorCustomization::FilterSettings::__anonc5d00c7e0102(const TSubclassOf<UPCGSettings>& Other)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [InSettingsClass]
98 Возвращает InSettingsClass->IsChildOf(Other)
```

<a id="sym-565122"></a>

## PCGBlueprintHelper::GetDataDependencies

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 26 · function

```
TSet<TWeakObjectPtr<UObject>> PCGBlueprintHelper::GetDataDependencies(UPCGBlueprintBaseElement * InElement,int32 MaxDepth)
```

AST · строки 26–38

```
28 Вызывает check(InElement && InElement->GetClass())
29 Объявляет — UClass* BPClass = InElement->GetClass();
31 Объявляет — TSet<TObjectPtr<UObject>> Dependencies;
32 Вызывает PCGHelpers::GatherDependencies(InElement, Dependencies, MaxDepth)
33 Объявляет — TSet<TWeakObjectPtr<UObject>> WeakDependencies;
35 Вызывает Algo::Transform(Dependencies, WeakDependencies, [](const TObjectPtr<UObject>& InObjectPtr) { return TWeakObjectPtr<UObject>(InObjectPtr); })
37 Возвращает WeakDependencies
```

<a id="sym-565123"></a>

## PCGBlueprintHelper::GetDataDependencies::__anon69a12b470102

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 35 · function

```
PCGBlueprintHelper::GetDataDependencies::__anon69a12b470102(const TObjectPtr<UObject>& InObjectPtr)
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Возвращает TWeakObjectPtr<UObject>(InObjectPtr)
```

<a id="sym-565124"></a>

## UPCGBlueprintBaseElement::GetWorld

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 42 · function

```
UWorld * UPCGBlueprintBaseElement::GetWorld() const
```

AST · строки 42–49

```
44 Ветка препроцессора — #if WITH_EDITOR
45   Возвращает GWorld
46   Ветка препроцессора — #else
47     Возвращает InstanceWorld ? InstanceWorld : Super::GetWorld()
```

<a id="sym-565125"></a>

## UPCGBlueprintBaseElement::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 51 · function

```
void UPCGBlueprintBaseElement::PostLoad()
```

AST · строки 51–55

```
53 Вызывает Super::PostLoad()
54 Вызывает Initialize()
```

<a id="sym-565126"></a>

## UPCGBlueprintBaseElement::BeginDestroy

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 57 · function

```
void UPCGBlueprintBaseElement::BeginDestroy()
```

AST · строки 57–68

```
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (!DataDependencies.IsEmpty())
62     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
63     Вызывает DataDependencies.Empty()
67 Вызывает Super::BeginDestroy()
```

<a id="sym-565127"></a>

## UPCGBlueprintBaseElement::BuildCachedPins

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 71 · function

```
FPCGAssetCachedPins UPCGBlueprintBaseElement::BuildCachedPins() const
```

AST · строки 71–79

```
73 Объявляет — FPCGAssetCachedPins Pins;
74 Записывает в Pins.bHasCachedPins значение true
75 Записывает в Pins.InputPins значение GetInputPins()
76 Записывает в Pins.OutputPins значение GetOutputPins()
78 Возвращает Pins
```

<a id="sym-565128"></a>

## UPCGBlueprintBaseElement::PreSave

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 81 · function

```
void UPCGBlueprintBaseElement::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 81–87

```
83 Вызывает Super::PreSave(ObjectSaveContext)
86 Записывает в CachedPins значение BuildCachedPins()
```

<a id="sym-565129"></a>

## UPCGBlueprintBaseElement::Execute_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 90 · function

```
void UPCGBlueprintBaseElement::Execute_Implementation(const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-565130"></a>

## UPCGBlueprintBaseElement::Initialize

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 94 · function

```
void UPCGBlueprintBaseElement::Initialize()
```

AST · строки 94–99

```
96 Ветка препроцессора — #if WITH_EDITOR
97   Вызывает UpdateDependencies()
```

<a id="sym-565131"></a>

## UPCGBlueprintBaseElement::GetContextHandle

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 101 · function

```
FPCGBlueprintContextHandle UPCGBlueprintBaseElement::GetContextHandle() const
```

AST · строки 101–106

```
103 Объявляет — FPCGBlueprintContextHandle BlueprintHandle;
104 Записывает в BlueprintHandle.Handle значение CurrentContext ? CurrentContext->GetOrCreateHandle() : nullptr
105 Возвращает BlueprintHandle
```

<a id="sym-565132"></a>

## UPCGBlueprintBaseElement::GetSeedWithContext

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 108 · function

```
int32 UPCGBlueprintBaseElement::GetSeedWithContext(const FPCGBlueprintContextHandle & InContextHandle) const
```

AST · строки 108–119

```
110 Если (TSharedPtr<FPCGContextHandle> NativeContextHandle = InContextHandle.Handle.Pin())
112   Если (const FPCGContext* Context = NativeContextHandle->GetContext())
114     Возвращает Context->GetSeed()
118 Возвращает 42
```

<a id="sym-565133"></a>

## UPCGBlueprintBaseElement::GetRandomStreamWithContext

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 121 · function

```
FRandomStream UPCGBlueprintBaseElement::GetRandomStreamWithContext(const FPCGBlueprintContextHandle & InContextHandle) const
```

AST · строки 121–124

```
123 Возвращает FRandomStream(GetSeedWithContext(InContextHandle))
```

<a id="sym-565134"></a>

## UPCGBlueprintBaseElement::SetCurrentContext

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 126 · function

```
void UPCGBlueprintBaseElement::SetCurrentContext(FPCGContext * InCurrentContext)
```

AST · строки 126–136

```
128 Вызывает ensure(CurrentContext == nullptr || InCurrentContext == nullptr || CurrentContext == InCurrentContext)
129 Записывает в CurrentContext значение InCurrentContext
132 Если (CurrentContext)
134   Вызывает CurrentContext->GetOrCreateHandle()
```

<a id="sym-565135"></a>

## UPCGBlueprintBaseElement::ResolveContext

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 138 · function

```
FPCGContext * UPCGBlueprintBaseElement::ResolveContext()
```

AST · строки 138–149

```
140 Если (FFrame::GetThreadLocalTopStackFrame() && FFrame::GetThreadLocalTopStackFrame()->Object)
142   Если (UPCGBlueprintBaseElement* Caller = Cast<UPCGBlueprintBaseElement>(FFrame::GetThreadLocalTopStackFrame()->Object))
144     Возвращает Caller->CurrentContext
148 Возвращает nullptr
```

<a id="sym-565136"></a>

## UPCGBlueprintBaseElement::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 152 · function

```
void UPCGBlueprintBaseElement::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 152–159

```
154 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
156 Вызывает UpdateDependencies()
158 Вызывает OnBlueprintElementChangedDelegate.Broadcast(this)
```

<a id="sym-565137"></a>

## UPCGBlueprintBaseElement::UpdateDependencies

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 161 · function

```
void UPCGBlueprintBaseElement::UpdateDependencies()
```

AST · строки 161–187

```
164 Если (!GetOuter()->IsA<UPCGBlueprintSettings>())
166   Завершает вызов без значения
170 Объявляет — const bool bHadDependencies = DataDependencies.Num() > 0;
173 Записывает в DataDependencies значение PCGBlueprintHelper::GetDataDependencies(this, DependencyParsingDepth)
176 Если (!DataDependencies.IsEmpty())
178   Если (!bHadDependencies)
180     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UPCGBlueprintBaseElement::OnDependencyChanged)
183 Иначе
183   Если (bHadDependencies)
185     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-565138"></a>

## UPCGBlueprintBaseElement::OnDependencyChanged

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 189 · function

```
void UPCGBlueprintBaseElement::OnDependencyChanged(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 189–208

```
191 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
193   Завершает вызов без значения
197 Если (PropertyChangedEvent.Property == nullptr && PropertyChangedEvent.ChangeType == EPropertyChangeType::Unspecified)
199   Завершает вызов без значения
202 Если (!DataDependencies.Contains(Object))
204   Завершает вызов без значения
207 Вызывает OnBlueprintElementChangedDelegate.Broadcast(this)
```

<a id="sym-565139"></a>

## UPCGBlueprintBaseElement::GetParentClassName

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 210 · function

```
FString UPCGBlueprintBaseElement::GetParentClassName()
```

AST · строки 210–213

```
212 Возвращает FObjectPropertyBase::GetExportPath(UPCGBlueprintBaseElement::StaticClass())
```

<a id="sym-565140"></a>

## UPCGBlueprintBaseElement::NodeTitleOverride_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 216 · function

```
FName UPCGBlueprintBaseElement::NodeTitleOverride_Implementation() const
```

AST · строки 216–219

```
218 Возвращает NAME_None
```

<a id="sym-565141"></a>

## UPCGBlueprintBaseElement::NodeColorOverride_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 221 · function

```
FLinearColor UPCGBlueprintBaseElement::NodeColorOverride_Implementation() const
```

AST · строки 221–224

```
223 Возвращает FLinearColor::White
```

<a id="sym-565142"></a>

## UPCGBlueprintBaseElement::NodeTypeOverride_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 226 · function

```
EPCGSettingsType UPCGBlueprintBaseElement::NodeTypeOverride_Implementation() const
```

AST · строки 226–229

```
228 Возвращает EPCGSettingsType::Blueprint
```

<a id="sym-565143"></a>

## UPCGBlueprintBaseElement::IsCacheableOverride_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 231 · function

```
bool UPCGBlueprintBaseElement::IsCacheableOverride_Implementation() const
```

AST · строки 231–234

```
233 Возвращает bIsCacheable
```

<a id="sym-565144"></a>

## UPCGBlueprintBaseElement::DynamicPinTypesOverride_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 236 · function

```
int32 UPCGBlueprintBaseElement::DynamicPinTypesOverride_Implementation(const UPCGSettings * InSettings,const UPCGPin * InPin) const
```

AST с фрагментами · строки 236–241

```
238 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return static_cast<int32>(InSettings->UPCGSettings::GetCurrentPinTypesID(InPin));
240 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-565145"></a>

## UPCGBlueprintBaseElement::CustomInputLabels

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 243 · function

```
TSet<FName> UPCGBlueprintBaseElement::CustomInputLabels() const
```

AST · строки 243–252

```
245 Объявляет — TSet<FName> Labels;
246 Перебор — for (const FPCGPinProperties& PinProperty : CustomInputPins)
248   Вызывает Labels.Emplace(PinProperty.Label)
251 Возвращает Labels
```

<a id="sym-565146"></a>

## UPCGBlueprintBaseElement::CustomOutputLabels

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 254 · function

```
TSet<FName> UPCGBlueprintBaseElement::CustomOutputLabels() const
```

AST · строки 254–263

```
256 Объявляет — TSet<FName> Labels;
257 Перебор — for (const FPCGPinProperties& PinProperty : CustomOutputPins)
259   Вызывает Labels.Emplace(PinProperty.Label)
262 Возвращает Labels
```

<a id="sym-565147"></a>

## UPCGBlueprintBaseElement::GetInputPins

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 265 · function

```
TArray<FPCGPinProperties> UPCGBlueprintBaseElement::GetInputPins() const
```

AST · строки 265–281

```
267 Если (CurrentContext)
269   Если (const UPCGBlueprintSettings* Settings = CurrentContext->GetInputSettings<UPCGBlueprintSettings>())
271     Возвращает Settings->InputPinProperties()
274 Иначе
274   Если (const UPCGBlueprintSettings* OriginalSettings = Cast<UPCGBlueprintSettings>(GetOuter()))
276     Возвращает OriginalSettings->InputPinProperties()
280 Возвращает CustomInputPins
```

<a id="sym-565148"></a>

## UPCGBlueprintBaseElement::GetOutputPins

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 283 · function

```
TArray<FPCGPinProperties> UPCGBlueprintBaseElement::GetOutputPins() const
```

AST · строки 283–299

```
285 Если (CurrentContext)
287   Если (const UPCGBlueprintSettings* Settings = CurrentContext->GetInputSettings<UPCGBlueprintSettings>())
289     Возвращает Settings->OutputPinProperties()
292 Иначе
292   Если (const UPCGBlueprintSettings* OriginalSettings = Cast<UPCGBlueprintSettings>(GetOuter()))
294     Возвращает OriginalSettings->OutputPinProperties()
298 Возвращает CustomOutputPins
```

<a id="sym-565149"></a>

## UPCGBlueprintBaseElement::GetInputPinByLabel

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 301 · function

```
bool UPCGBlueprintBaseElement::GetInputPinByLabel(FName InPinLabel,FPCGPinProperties & OutFoundPin) const
```

AST · строки 301–315

```
303 Объявляет — TArray<FPCGPinProperties> InputPinProperties = GetInputPins();
304 Перебор — for (const FPCGPinProperties& InputPin : InputPinProperties)
306   Если (InputPin.Label == InPinLabel)
308     Записывает в OutFoundPin значение InputPin
309     Возвращает true
313 Записывает в OutFoundPin значение FPCGPinProperties()
314 Возвращает false
314 Операция — ;
```

<a id="sym-565150"></a>

## UPCGBlueprintBaseElement::GetOutputPinByLabel

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 317 · function

```
bool UPCGBlueprintBaseElement::GetOutputPinByLabel(FName InPinLabel,FPCGPinProperties & OutFoundPin) const
```

AST · строки 317–331

```
319 Объявляет — TArray<FPCGPinProperties> OutputPinProperties = GetOutputPins();
320 Перебор — for (const FPCGPinProperties& OutputPin : OutputPinProperties)
322   Если (OutputPin.Label == InPinLabel)
324     Записывает в OutFoundPin значение OutputPin
325     Возвращает true
329 Записывает в OutFoundPin значение FPCGPinProperties()
330 Возвращает false
```

<a id="sym-565151"></a>

## UPCGBlueprintBaseElement::ThrowRequiresGameThreadException

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintBaseElement.cpp, строка 333 · function

```
void UPCGBlueprintBaseElement::ThrowRequiresGameThreadException(FPCGContext * InContext,const FString & InFunctionName) const
```

AST · строки 333–338

```
335 Объявляет — const FText FormatText = FText::Format(LOCTEXT("FunctionRequiresGameThread", "Function '{0}' requires game thread and is being called outside of game thread. Make sure to enable 'bRequiresGameThread' on your Blueprint."), FText::FromString(InFunctionName));
336 Вызывает PCGE_LOG_C(Error, GraphAndLog, InContext, FormatText)
337 Вызывает UPCGBlueprintHelpers::ThrowBlueprintException(FormatText)
```

<a id="sym-565152"></a>

## UPCGBlueprintPointProcessorElement::PointLoopInitialize_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 8 · function

```
void UPCGBlueprintPointProcessorElement::PointLoopInitialize_Implementation(const UPCGBasePointData * InputPointData,UPCGBasePointData * OutputPointData)
```

AST · строки 8–14

```
10 Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(InputPointData);
11 Записывает в InitializeFromDataParams.bInheritMetadata значение true
12 Записывает в InitializeFromDataParams.bInheritSpatialData значение true
13 Вызывает OutputPointData->InitializeFromDataWithParams(InitializeFromDataParams)
```

<a id="sym-565153"></a>

## UPCGBlueprintPointProcessorElement::PointLoop

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 16 · function

```
void UPCGBlueprintPointProcessorElement::PointLoop(const UPCGBasePointData * InputPointData,UPCGBasePointData * & OutputPointData,bool bGameThread)
```

AST · строки 16–64

```
18 Если (bGameThread && !IsInGameThread())
20   Вызывает ThrowRequiresGameThreadException(CurrentContext, TEXT("PointLoop"))
21   Завершает вызов без значения
24 Если (!InputPointData)
26   Завершает вызов без значения
29 Записывает в OutputPointData значение FPCGContext::NewPointData_AnyThread(CurrentContext)
30 Вызывает PointLoopInitialize(InputPointData, OutputPointData)
32 Объявляет — auto ProcessFunc = [this, InputPointData, OutputPointData](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { FPCGPointInputRange InputRange{ InputPointData, StartReadIndex, Count }; FPCGPointOutputRange OutputRange{ OutputPointData, StartWriteIndex, Count }; return PointLoopBody(InputRange, OutputRange); };
40 Объявляет — auto MoveDataRangeFunc = [OutputPointData](int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements) { OutputPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements); };
45 Объявляет — auto FinishedFunc = [OutputPointData](int32 NumWritten) { OutputPointData->SetNumPoints(NumWritten); };
51 Объявляет — TGuardValue<bool> IsCallingBlueprint(CurrentContext->AsyncState.bIsCallingBlueprint, true);
52 Объявляет — TGuardValue<int32> NumTaskOverride(CurrentContext->AsyncState.NumAvailableTasks, bGameThread ? 1 : CurrentContext->AsyncState.NumAvailableTasks);
54 Вызывает FPCGAsync::AsyncProcessingRangeEx( &CurrentContext->AsyncState, InputPointData->GetNumPoints(), /*InitializeFunc=*/[]() {}, ProcessFunc, MoveDataRangeFunc, FinishedFunc, /*bEnableTimeSlicing=*/false )
```

<a id="sym-565154"></a>

## UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160102

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 33 · function

```
UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160102(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 33–38

```
32 Захват лямбды — [this, InputPointData, OutputPointData]
34 Объявляет — FPCGPointInputRange InputRange{ InputPointData, StartReadIndex, Count };
35 Объявляет — FPCGPointOutputRange OutputRange{ OutputPointData, StartWriteIndex, Count };
37 Возвращает PointLoopBody(InputRange, OutputRange)
```

<a id="sym-565155"></a>

## UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160202

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 41 · function

```
UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160202(int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [OutputPointData]
42 Вызывает OutputPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-565156"></a>

## UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160302

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 46 · function

```
UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160302(int32 NumWritten)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [OutputPointData]
47 Вызывает OutputPointData->SetNumPoints(NumWritten)
```

<a id="sym-565157"></a>

## UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160402

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 57 · function

```
UPCGBlueprintPointProcessorElement::PointLoop::__anona8e8ac160402()
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Пустое тело функции.
```

<a id="sym-565158"></a>

## UPCGBlueprintPointProcessorElement::IterationLoopInitialize_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 66 · function

```
void UPCGBlueprintPointProcessorElement::IterationLoopInitialize_Implementation(int32 NumIterations,const UPCGBasePointData * InputPointDataA,const UPCGBasePointData * InputPointDataB,UPCGBasePointData * OutputPointData)
```

AST · строки 66–77

```
68 Объявляет — const UPCGBasePointData* InheritFromData = InputPointDataA ? InputPointDataA : InputPointDataB;
69 Если (InheritFromData)
71   Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(InheritFromData);
72   Записывает в InitializeFromDataParams.bInheritMetadata значение true
73   Записывает в InitializeFromDataParams.bInheritSpatialData значение false
74   Вызывает OutputPointData->InitializeFromDataWithParams(InitializeFromDataParams)
76 Вызывает OutputPointData->SetNumPoints(NumIterations)
```

<a id="sym-565159"></a>

## UPCGBlueprintPointProcessorElement::IterationLoop

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 79 · function

```
void UPCGBlueprintPointProcessorElement::IterationLoop(int32 NumIterations,const UPCGBasePointData * InputPointDataA,const UPCGBasePointData * InputPointDataB,UPCGBasePointData * & OutputPointData,bool bGameThread)
```

AST · строки 79–124

```
81 Если (bGameThread && !IsInGameThread())
83   Вызывает ThrowRequiresGameThreadException(CurrentContext, TEXT("IterationLoop"))
84   Завершает вызов без значения
87 Записывает в OutputPointData значение FPCGContext::NewPointData_AnyThread(CurrentContext)
88 Вызывает IterationLoopInitialize(NumIterations, InputPointDataA, InputPointDataB, OutputPointData)
90 Объявляет — auto ProcessFunc = [this, InputPointDataA, InputPointDataB, OutputPointData](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { // Give full input ranges as we don't know how those will be accessed in the nested loop body const FPCGPointInputRange InputRangeA{ InputPointDataA, 0, InputPointDataA ? InputPointDataA->GetNumPoints() : 0 }; const FPCGPointInputRange InputRangeB{ InputPointDataB, 0, InputPointDataB ? InputPointDataB->GetNumPoints() : 0 }; FPCGPointOutputRange OutputRange{ OutputPointData, StartWriteIndex, Count }; return IterationLoopBody(StartReadIndex, InputRangeA, InputRangeB, OutputRange); };
100 Объявляет — auto MoveDataRangeFunc = [OutputPointData](int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements) { OutputPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements); };
105 Объявляет — auto FinishedFunc = [OutputPointData](int32 NumWritten) { OutputPointData->SetNumPoints(NumWritten); };
111 Объявляет — TGuardValue<bool> IsCallingBlueprint(CurrentContext->AsyncState.bIsCallingBlueprint, true);
112 Объявляет — TGuardValue<int32> NumTaskOverride(CurrentContext->AsyncState.NumAvailableTasks, bGameThread ? 1 : CurrentContext->AsyncState.NumAvailableTasks);
114 Вызывает FPCGAsync::AsyncProcessingRangeEx( &CurrentContext->AsyncState, NumIterations, /*InitializeFunc=*/[]() {}, ProcessFunc, MoveDataRangeFunc, FinishedFunc, /*bEnableTimeSlicing=*/false )
```

<a id="sym-565160"></a>

## UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160502

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 91 · function

```
UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160502(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 91–98

```
90 Захват лямбды — [this, InputPointDataA, InputPointDataB, OutputPointData]
93 Объявляет — const FPCGPointInputRange InputRangeA{ InputPointDataA, 0, InputPointDataA ? InputPointDataA->GetNumPoints() : 0 };
94 Объявляет — const FPCGPointInputRange InputRangeB{ InputPointDataB, 0, InputPointDataB ? InputPointDataB->GetNumPoints() : 0 };
95 Объявляет — FPCGPointOutputRange OutputRange{ OutputPointData, StartWriteIndex, Count };
97 Возвращает IterationLoopBody(StartReadIndex, InputRangeA, InputRangeB, OutputRange)
```

<a id="sym-565161"></a>

## UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160602

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 101 · function

```
UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160602(int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements)
```

Лямбда AST · строки 101–103

```
100 Захват лямбды — [OutputPointData]
102 Вызывает OutputPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-565162"></a>

## UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160702

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 106 · function

```
UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160702(int32 NumWritten)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [OutputPointData]
107 Вызывает OutputPointData->SetNumPoints(NumWritten)
```

<a id="sym-565163"></a>

## UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160802

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorElement.cpp, строка 117 · function

```
UPCGBlueprintPointProcessorElement::IterationLoop::__anona8e8ac160802()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Пустое тело функции.
```

<a id="sym-565164"></a>

## UPCGBlueprintPointProcessorSimpleElement::UPCGBlueprintPointProcessorSimpleElement

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 13 · function

```
UPCGBlueprintPointProcessorSimpleElement::UPCGBlueprintPointProcessorSimpleElement()
```

AST · строки 13–20

```
14 Инициализирует — : UPCGBlueprintBaseElement()
16 Записывает в bHasDefaultInPin значение false
17 Записывает в bHasDefaultOutPin значение false
18 Вызывает CustomInputPins.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point).SetRequiredPin()
19 Вызывает CustomOutputPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point)
```

<a id="sym-565165"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 22 · function

```
void UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation(const FPCGDataCollection & Input,FPCGDataCollection & Output)
```

AST · строки 22–143

```
25 Объявляет — const TArray<FPCGPinProperties> InputPins = GetInputPins();
26 Объявляет — const TArray<FPCGPinProperties> OutputPins = GetOutputPins();
28 Объявляет — auto FindPinLabel = [](const TArray<FPCGPinProperties>& Pins, const FName DefaultLabel) { if (!Pins.ContainsByPredicate([&DefaultLabel](const FPCGPinProperties& Properties) { return Properties.Label == DefaultLabel; })) { if (const FPCGPinProperties* FirstPointProperties = Pins.FindByPredicate([](const FPCGPinProperties& Properties) { return Properties.AllowedTypes.Intersects(FPCGDataTypeInfoPoint::AsId()); })) { return FirstPointProperties->Label; } } return DefaultLabel; };
41 Объявляет — const FName InputPinLabel = FindPinLabel(InputPins, PCGPinConstants::DefaultInputLabel);
42 Объявляет — const FName OutputPinLabel = FindPinLabel(OutputPins, PCGPinConstants::DefaultOutputLabel);
44 Перебор — for (const FPCGTaggedData& InputData : Input.GetInputsByPin(InputPinLabel))
46   Объявляет — const UPCGBasePointData* InputPointData = Cast<const UPCGBasePointData>(InputData.Data);
47   Если (!InputPointData)
49     Переходит к следующей итерации — continue;
52   Объявляет — UPCGBasePointData* OutputPointData = FPCGContext::NewPointData_AnyThread(CurrentContext);
54   Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(InputPointData);
55   Записывает в InitializeFromDataParams.bInheritMetadata значение bInheritMetadata
56   Записывает в InitializeFromDataParams.bInheritSpatialData значение bInheritSpatialData
57   Вызывает OutputPointData->InitializeFromDataWithParams(InitializeFromDataParams)
58   Вызывает OutputPointData->SetNumPoints(InputPointData->GetNumPoints())
61   Если (!bInheritMetadata && bInheritSpatialData)
63     Вызывает OutputPointData->SetMetadataEntry(PCGInvalidEntryKey)
66   Вызывает OutputPointData->AllocateProperties((EPCGPointNativeProperties)PropertiesToAllocate)
68   Вызывает Initialize(InputPointData, OutputPointData)
70   Объявляет — TFunction<int32(int32, int32, int32)> RangeProcessFunc = [this, InputPointData, OutputPointData](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { FPCGPointInputRange InputRange{ InputPointData, StartReadIndex, Count }; FPCGPointOutputRange OutputRange{ OutputPointData, StartWriteIndex, Count }; return RangePointLoopBody(InputRange, OutputRange); };
80   Объявляет — const FConstPCGPointValueRanges InputValueRanges(InputPointData);
81   Объявляет — FPCGPointValueRanges OutputValueRanges(OutputPointData, /*bAllocate=*/false);
83   Объявляет — TFunction<int32(int32, int32, int32)> PerPointProcessFunc = [this, InputPointData, OutputPointData, &InputValueRanges, &OutputValueRanges](int32 StartReadIndex, int32 StartWriteIndex, int32 Count) { int32 NumWritten = 0; for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex) { if (ReadIndex % PCGBlueprintPointProcessorSimpleElement::RunawayResetFrequency == 0) { GInitRunaway(); // Reset periodically the iteration count, because we know we're in a fixed size loop. } FPCGPoint InPoint = InputValueRanges.GetPoint(ReadIndex); FPCGPoint OutPoint; if (bInheritSpatialData) { OutPoint = InPoint; } if (PointLoopBody(InputPointData, InPoint, OutputPointData, OutPoint, ReadIndex)) { OutputValueRanges.SetFromPoint(StartWriteIndex + NumWritten, OutPoint); ++NumWritten; } } return NumWritten; };
113   Объявляет — TFunction<int32(int32, int32, int32)> ProcessFunc = GetClass()->IsFunctionImplementedInScript(GET_FUNCTION_NAME_CHECKED(UPCGBlueprintPointProcessorSimpleElement, RangePointLoopBody)) ? RangeProcessFunc : PerPointProcessFunc;
115   Объявляет — auto MoveDataRangeFunc = [OutputPointData](int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements) { OutputPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements); };
120   Объявляет — auto FinishedFunc = [OutputPointData](int32 NumWritten) { OutputPointData->SetNumPoints(NumWritten); };
126   Объявляет — TGuardValue<bool> IsCallingBlueprint(CurrentContext->AsyncState.bIsCallingBlueprint, true);
128   Вызывает FPCGAsync::AsyncProcessingRangeEx( &CurrentContext->AsyncState, InputPointData->GetNumPoints(), /*InitializeFunc=*/[]() {}, ProcessFunc, MoveDataRangeFunc, FinishedFunc, /*bEnableTimeSlicing=*/false )
139   Объявляет — FPCGTaggedData& OutputData = Output.TaggedData.Emplace_GetRef(InputData);
140   Записывает в OutputData.Data значение OutputPointData
141   Записывает в OutputData.Pin значение OutputPinLabel
```

<a id="sym-565166"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400102

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 29 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400102(const TArray<FPCGPinProperties>& Pins, const FName DefaultLabel)
```

Лямбда AST · строки 29–39

```
28 Захват лямбды — []
30 Если (!Pins.ContainsByPredicate([&DefaultLabel](const FPCGPinProperties& Properties) { return Properties.Label == DefaultLabel; }))
32   Если (const FPCGPinProperties* FirstPointProperties = Pins.FindByPredicate([](const FPCGPinProperties& Properties) { return Properties.AllowedTypes.Intersects(FPCGDataTypeInfoPoint::AsId()); }))
34     Возвращает FirstPointProperties->Label
38 Возвращает DefaultLabel
```

<a id="sym-565167"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400102::__anonf46f07400202

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 30 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400102::__anonf46f07400202(const FPCGPinProperties& Properties)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — [&DefaultLabel]
30 Возвращает Properties.Label == DefaultLabel
```

<a id="sym-565168"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400102::__anonf46f07400302

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 32 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400102::__anonf46f07400302(const FPCGPinProperties& Properties)
```

Лямбда AST · строки 32–32

```
32 Захват лямбды — []
32 Возвращает Properties.AllowedTypes.Intersects(FPCGDataTypeInfoPoint::AsId())
```

<a id="sym-565169"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400402

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 71 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400402(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [this, InputPointData, OutputPointData]
72 Объявляет — FPCGPointInputRange InputRange{ InputPointData, StartReadIndex, Count };
73 Объявляет — FPCGPointOutputRange OutputRange{ OutputPointData, StartWriteIndex, Count };
75 Возвращает RangePointLoopBody(InputRange, OutputRange)
```

<a id="sym-565170"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400502

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 84 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400502(int32 StartReadIndex, int32 StartWriteIndex, int32 Count)
```

Лямбда AST · строки 84–111

```
83 Захват лямбды — [this, InputPointData, OutputPointData, &InputValueRanges, &OutputValueRanges]
85 Объявляет — int32 NumWritten = 0;
87 Цикл — for (int32 ReadIndex = StartReadIndex; ReadIndex < StartReadIndex + Count; ++ReadIndex)
89   Если (ReadIndex % PCGBlueprintPointProcessorSimpleElement::RunawayResetFrequency == 0)
91     Вызывает GInitRunaway()
94   Объявляет — FPCGPoint InPoint = InputValueRanges.GetPoint(ReadIndex);
96   Объявляет — FPCGPoint OutPoint;
98   Если (bInheritSpatialData)
100     Записывает в OutPoint значение InPoint
103   Если (PointLoopBody(InputPointData, InPoint, OutputPointData, OutPoint, ReadIndex))
105     Вызывает OutputValueRanges.SetFromPoint(StartWriteIndex + NumWritten, OutPoint)
106     Операция — ++NumWritten
110 Возвращает NumWritten
```

<a id="sym-565171"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400602

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 116 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400602(int32 RangeStartIndex, int32 MoveToIndex, int32 NumElements)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — [OutputPointData]
117 Вызывает OutputPointData->MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-565172"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400702

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 121 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400702(int32 NumWritten)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [OutputPointData]
122 Вызывает OutputPointData->SetNumPoints(NumWritten)
```

<a id="sym-565173"></a>

## UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400802

Plugins/PCG/Source/PCG/Private/Elements/Blueprint/PCGBlueprintPointProcessorSimpleElement.cpp, строка 131 · function

```
UPCGBlueprintPointProcessorSimpleElement::Execute_Implementation::__anonf46f07400802()
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — []
131 Пустое тело функции.
```

<a id="sym-565174"></a>

## UPCGBooleanSelectSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBooleanSelect.cpp, строка 22 · function

```
FText UPCGBooleanSelectSettings::GetDefaultNodeTitle() const
```

AST · строки 22–26

```
25 Возвращает PCGBooleanSelectConstants::NodeTitleBase
```

<a id="sym-565175"></a>

## UPCGBooleanSelectSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBooleanSelect.cpp, строка 28 · function

```
FText UPCGBooleanSelectSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Control flow node that will select all input data on either Pin A or Pin B only, based on the 'Use Input B' property - which can also be overridden.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("NodeTooltip", "Control flow node that will select all input data on either Pin A or Pin B only, based on the 'Use Input B' property - which can also be overridden.")
```

<a id="sym-565176"></a>

## UPCGBooleanSelectSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBooleanSelect.cpp, строка 34 · function

```
FPCGDataTypeIdentifier UPCGBooleanSelectSettings::GetCurrentPinTypesID(const UPCGPin * Pin) const
```

AST · строки 34–47

```
38 Если (Pin->IsOutputPin())
40   Объявляет — const FPCGDataTypeIdentifier InputTypeUnion = GetTypeUnionIDOfAllIncidentEdges({PCGBooleanSelectConstants::InputLabelA, PCGBooleanSelectConstants::InputLabelB});
41   Возвращает InputTypeUnion.IsValid() ? InputTypeUnion : FPCGDataTypeIdentifier{EPCGDataType::Any}
43 Иначе
45   Возвращает Super::GetCurrentPinTypesID(Pin)
```

<a id="sym-565177"></a>

## UPCGBooleanSelectSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBooleanSelect.cpp, строка 49 · function

```
TArray<FPCGPinProperties> UPCGBooleanSelectSettings::InputPinProperties() const
```

AST · строки 49–64

```
51 Объявляет — TArray<FPCGPinProperties> PinProperties;
52 Вызывает PinProperties.Emplace(PCGBooleanSelectConstants::InputLabelA, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("FirstInputPinTooltip", "Will only be used if 'Use Input B' (overridable) is false"))
57 Вызывает PinProperties.Emplace(PCGBooleanSelectConstants::InputLabelB, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("SecondInputPinTooltip", "Will only be used if 'Use Input B' (overridable) is true"))
63 Возвращает PinProperties
```

<a id="sym-565178"></a>

## UPCGBooleanSelectSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBooleanSelect.cpp, строка 66 · function

```
TArray<FPCGPinProperties> UPCGBooleanSelectSettings::OutputPinProperties() const
```

AST · строки 66–76

```
68 Объявляет — TArray<FPCGPinProperties> PinProperties;
69 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipV2", "All inputs will be gathered into a single data collection"))
75 Возвращает PinProperties
```

<a id="sym-565179"></a>

## UPCGBooleanSelectSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBooleanSelect.cpp, строка 78 · function

```
FPCGElementPtr UPCGBooleanSelectSettings::CreateElement() const
```

AST · строки 78–81

```
80 Возвращает MakeShared<FPCGBooleanSelectElement>()
```

<a id="sym-565180"></a>

## FPCGBooleanSelectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBooleanSelect.cpp, строка 83 · function

```
bool FPCGBooleanSelectElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 83–96

```
85 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGBooleanSelectElement::ExecuteInternal)
87 Объявляет — const UPCGBooleanSelectSettings* Settings = Context->GetInputSettings<UPCGBooleanSelectSettings>();
88 Вызывает check(Settings)
90 Объявляет — const FName SelectedPinLabel = Settings->bUseInputB ? PCGBooleanSelectConstants::InputLabelB : PCGBooleanSelectConstants::InputLabelA;
93 Записывает в Context->OutputData значение PCGGather::GatherDataForPin(Context->InputData, SelectedPinLabel)
95 Возвращает true
```

<a id="sym-565181"></a>

## UPCGBranchSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 22 · function

```
FText UPCGBranchSettings::GetDefaultNodeTitle() const
```

AST · строки 22–26

```
25 Возвращает PCGBranchConstants::NodeTitleBase
```

<a id="sym-565182"></a>

## UPCGBranchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 28 · function

```
FText UPCGBranchSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Control flow node that will route the input to either Output A or Output B, based on the 'Output To B' property - which can also be overridden.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает LOCTEXT("NodeTooltip", "Control flow node that will route the input to either Output A or Output B, based on the 'Output To B' property - which can also be overridden.")
```

<a id="sym-565183"></a>

## UPCGBranchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 33 · function

```
EPCGChangeType UPCGBranchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 33–45

```
35 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic;
38 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGBranchSettings, bEnabled) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGBranchSettings, bOutputToB))
41   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
44 Возвращает ChangeType
```

<a id="sym-565184"></a>

## UPCGBranchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 48 · function

```
TArray<FPCGPinProperties> UPCGBranchSettings::OutputPinProperties() const
```

AST · строки 48–63

```
50 Объявляет — TArray<FPCGPinProperties> PinProperties;
51 Вызывает PinProperties.Emplace(PCGBranchConstants::OutputLabelA, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipA", "Will only route input if 'Output To B' (overridable) is false"))
56 Вызывает PinProperties.Emplace(PCGBranchConstants::OutputLabelB, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipB", "Will only route input if 'Output To B' (overridable) is true"))
62 Возвращает PinProperties
```

<a id="sym-565185"></a>

## UPCGBranchSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 65 · function

```
FPCGElementPtr UPCGBranchSettings::CreateElement() const
```

AST · строки 65–68

```
67 Возвращает MakeShared<FPCGBranchElement>()
```

<a id="sym-565186"></a>

## UPCGBranchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 70 · function

```
bool UPCGBranchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

AST · строки 70–85

```
72 Если (!bEnabled)
75   Возвращает PinLabel == PCGBranchConstants::OutputLabelA
79 Если (IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGBranchSettings, bOutputToB)))
81   Возвращает true
84 Возвращает PinLabel == (bOutputToB ? PCGBranchConstants::OutputLabelB : PCGBranchConstants::OutputLabelA)
```

<a id="sym-565187"></a>

## UPCGBranchSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 87 · function

```
bool UPCGBranchSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

AST · строки 87–104

```
89 Если (!InPin->IsOutputPin())
91   Возвращает Super::IsPinUsedByNodeExecution(InPin)
95 Если (IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGBranchSettings, bOutputToB)))
97   Возвращает true
101 Объявляет — const FName ActiveOutputPinLabel = (bEnabled && bOutputToB) ? PCGBranchConstants::OutputLabelB : PCGBranchConstants::OutputLabelA;
103 Возвращает InPin->Properties.Label == ActiveOutputPinLabel
```

<a id="sym-565188"></a>

## FPCGBranchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGBranch.cpp, строка 106 · function

```
bool FPCGBranchElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 106–122

```
108 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGBranchElement::ExecuteInternal)
110 Объявляет — const UPCGBranchSettings* Settings = Context->GetInputSettings<UPCGBranchSettings>();
111 Вызывает check(Settings)
113 Объявляет — const FName SelectedPinLabel = Settings->bOutputToB ? PCGBranchConstants::OutputLabelB : PCGBranchConstants::OutputLabelA;
116 Записывает в Context->OutputData значение PCGGather::GatherDataForPin(Context->InputData, PCGPinConstants::DefaultInputLabel, SelectedPinLabel)
119 Записывает в Context->OutputData.InactiveOutputPinBitmask значение Settings->bOutputToB ? 1 : 2
121 Возвращает true
```

<a id="sym-565189"></a>

## FEnumSelector::GetDisplayName

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGControlFlow.cpp, строка 10 · function

```
FText FEnumSelector::GetDisplayName() const
```

AST · строки 10–13

```
12 Возвращает Class ? Class->GetDisplayNameTextByValue(Value) : FText{}
```

<a id="sym-565190"></a>

## FEnumSelector::GetCultureInvariantDisplayName

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGControlFlow.cpp, строка 15 · function

```
FString FEnumSelector::GetCultureInvariantDisplayName() const
```

AST · строки 15–18

```
17 Возвращает GetDisplayName().BuildSourceString()
```

<a id="sym-565191"></a>

## UPCGMultiSelectSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 18 · function

```
void UPCGMultiSelectSettings::PostLoad()
```

AST · строки 18–62

```
20 Вызывает Super::PostLoad()
22 Ветка препроцессора — #if WITH_EDITOR
26   Если (SelectionMode == EPCGControlFlowSelectionMode::Enum)
28     Объявляет — UPCGNode* OuterNode = Cast<UPCGNode>(GetOuter());
29     Если (OuterNode)
31       Объявляет — TArray<UPCGPin*> SerializedInputPins = OuterNode->GetInputPins();
34       Объявляет — const int32 OverridesPinIndex = SerializedInputPins.IndexOfByPredicate([](const UPCGPin* Pin) { return Pin && Pin->Properties.Label == PCGPinConstants::DefaultParamsLabel; });
35       Если (OverridesPinIndex != INDEX_NONE)
37         Вызывает SerializedInputPins.SetNum(OverridesPinIndex)
41       Если (SerializedInputPins.Num() == CachedPinLabels.Num())
44         Цикл — for (int32 i = 0; i < CachedPinLabels.Num() - 1; ++i)
46           Если (SerializedInputPins[i] && SerializedInputPins[i]->Properties.Label != CachedPinLabels[i])
48             Вызывает OuterNode->RenameInputPin(SerializedInputPins[i]->Properties.Label, CachedPinLabels[i], /*bBroadcastUpdate=*/false)
54     Если (EnumValueToPinLabelMapping.IsEmpty())
56       Вызывает CacheEnumValueToPinLabelsMapping()
61 Вызывает CachePinLabels()
```

<a id="sym-565192"></a>

## UPCGMultiSelectSettings::PostLoad::__anonbaa6957c0102

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 34 · function

```
UPCGMultiSelectSettings::PostLoad::__anonbaa6957c0102(const UPCGPin* Pin)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает Pin && Pin->Properties.Label == PCGPinConstants::DefaultParamsLabel
```

<a id="sym-565193"></a>

## UPCGMultiSelectSettings::UpdateSettings

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 64 · function

```
void UPCGMultiSelectSettings::UpdateSettings()
```

AST · строки 64–68

```
66 Вызывает CacheEnumValueToPinLabelsMapping()
67 Вызывает CachePinLabels()
```

<a id="sym-565194"></a>

## UPCGMultiSelectSettings::OnOverrideSettingsDuplicatedInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 70 · function

```
void UPCGMultiSelectSettings::OnOverrideSettingsDuplicatedInternal(bool bSkippedPostLoad)
```

AST · строки 70–78

```
72 Вызывает Super::OnOverrideSettingsDuplicatedInternal(bSkippedPostLoad)
73 Если (bSkippedPostLoad)
75   Вызывает CachePinLabels()
```

<a id="sym-565195"></a>

## UPCGMultiSelectSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 81 · function

```
void UPCGMultiSelectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 81–93

```
83 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
86 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGMultiSelectSettings, SelectionMode) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGMultiSelectSettings, IntOptions) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGMultiSelectSettings, StringOptions) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGMultiSelectSettings, EnumSelection))
91   Вызывает UpdateSettings()
```

<a id="sym-565196"></a>

## UPCGMultiSelectSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 95 · function

```
FText UPCGMultiSelectSettings::GetDefaultNodeTitle() const
```

AST · строки 95–98

```
97 Возвращает PCGMultiSelectConstants::NodeTitleBase
```

<a id="sym-565197"></a>

## UPCGMultiSelectSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 100 · function

```
FText UPCGMultiSelectSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Control flow node that will select all input data on a single input pin that matches a given selection mode and corresponding 'selection' property - which can also be overridden.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает LOCTEXT("NodeTooltip", "Control flow node that will select all input data on a single input pin that matches a given selection mode and corresponding 'selection' property - which can also be overridden.")
```

<a id="sym-565198"></a>

## UPCGMultiSelectSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 106 · function

```
FPCGDataTypeIdentifier UPCGMultiSelectSettings::GetCurrentPinTypesID(const UPCGPin * Pin) const
```

AST · строки 106–122

```
110 Если (Pin->IsOutputPin())
112   Объявляет — TArray<FName, TInlineAllocator<32>> PinLabels;
113   Вызывает Algo::TransformIf(Pin->Node->GetInputPins(), PinLabels, [](const UPCGPin* InPin) { return InPin && !InPin->Properties.IsAdvancedPin();}, [](const UPCGPin* InPin) { return InPin->Properties.Label; })
115   Объявляет — const FPCGDataTypeIdentifier InputTypeUnion = GetTypeUnionIDOfAllIncidentEdges(PinLabels);
116   Возвращает InputTypeUnion.IsValid() ? InputTypeUnion : FPCGDataTypeIdentifier{EPCGDataType::Any}
118 Иначе
120   Возвращает Super::GetCurrentPinTypesID(Pin)
```

<a id="sym-565199"></a>

## UPCGMultiSelectSettings::GetCurrentPinTypesID::__anonbaa6957c0202

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 113 · function

```
UPCGMultiSelectSettings::GetCurrentPinTypesID::__anonbaa6957c0202(const UPCGPin* InPin)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-565199)

<a id="sym-565200"></a>

## UPCGMultiSelectSettings::GetCurrentPinTypesID::__anonbaa6957c0302

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 113 · function

```
UPCGMultiSelectSettings::GetCurrentPinTypesID::__anonbaa6957c0302(const UPCGPin* InPin)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-565200)

<a id="sym-565201"></a>

## UPCGMultiSelectSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 124 · function

```
FString UPCGMultiSelectSettings::GetAdditionalTitleInformation() const
```

AST · строки 124–175

```
126 Выбор ветви — switch (SelectionMode)
128   Ветка EPCGControlFlowSelectionMode::Integer
130     Объявляет — FString Subtitle = PCGControlFlowConstants::SubtitleInt.ToString();
131     Если (!IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGMultiSelectSettings, IntegerSelection)))
133       Обновляет Subtitle операцией += с FString::Format(TEXT(": {0}"), {IntegerSelection})
136     Возвращает Subtitle
139   Ветка EPCGControlFlowSelectionMode::Enum
140     Если (EnumSelection.Class)
142       Объявляет — FString Subtitle = EnumSelection.Class->GetName();
143       Если (!IsPropertyOverriddenByPin({GET_MEMBER_NAME_CHECKED(UPCGMultiSelectSettings, EnumSelection), GET_MEMBER_NAME_CHECKED(FEnumSelector, Value)}))
145         Если (FName* EnumValueName = EnumValueToPinLabelMapping.Find(EnumSelection.Value))
147           Обновляет Subtitle операцией += с FString::Format(TEXT(": {0}"), { EnumValueName->ToString() })
151       Возвращает Subtitle
153     Иначе
155       Возвращает PCGControlFlowConstants::SubtitleEnum.ToString()
158   Ветка EPCGControlFlowSelectionMode::String
160     Объявляет — FString Subtitle = PCGControlFlowConstants::SubtitleString.ToString();
161     Если (!IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGMultiSelectSettings, StringSelection)))
163       Обновляет Subtitle операцией += с FString::Format(TEXT(": {0}"), {StringSelection})
166     Возвращает Subtitle
169   Ветка default
170     Вызывает checkNoEntry()
171     Выходит из ближайшего цикла или switch — break;
174 Возвращает PCGMultiSelectConstants::NodeTitleBase.ToString()
```

<a id="sym-565202"></a>

## UPCGMultiSelectSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 177 · function

```
TArray<FPCGPinProperties> UPCGMultiSelectSettings::InputPinProperties() const
```

AST · строки 177–213

```
179 Объявляет — TArray<FPCGPinProperties> PinProperties;
181 Выбор ветви — switch (SelectionMode)
183   Ветка EPCGControlFlowSelectionMode::Integer
184     Перебор — for (const int32 Value : IntOptions)
186       Вызывает PinProperties.Emplace(FName(FString::FromInt(Value)))
188     Выходит из ближайшего цикла или switch — break;
189   Ветка EPCGControlFlowSelectionMode::String
190     Перебор — for (const FString& Value : StringOptions)
192       Вызывает PinProperties.Emplace(FName(Value))
194     Выходит из ближайшего цикла или switch — break;
195   Ветка EPCGControlFlowSelectionMode::Enum
196     Если (EnumValueToPinLabelMapping.IsEmpty())
198       Вызывает CacheEnumValueToPinLabelsMapping()
201     Перебор — for (const auto& [Value, PinName] : EnumValueToPinLabelMapping)
203       Вызывает PinProperties.Emplace(PinName)
205     Выходит из ближайшего цикла или switch — break;
206   Ветка default
207     Выходит из ближайшего цикла или switch — break;
210 Вызывает PinProperties.Emplace(PCGControlFlowConstants::DefaultPathPinLabel)
212 Возвращает PinProperties
```

<a id="sym-565203"></a>

## UPCGMultiSelectSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 215 · function

```
TArray<FPCGPinProperties> UPCGMultiSelectSettings::OutputPinProperties() const
```

AST · строки 215–225

```
217 Объявляет — TArray<FPCGPinProperties> PinProperties;
218 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltip", "All input on the selected input pin will be forwarded directly to the output."))
224 Возвращает PinProperties
```

<a id="sym-565204"></a>

## UPCGMultiSelectSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 227 · function

```
FPCGElementPtr UPCGMultiSelectSettings::CreateElement() const
```

AST · строки 227–230

```
229 Возвращает MakeShared<FPCGMultiSelectElement>()
```

<a id="sym-565205"></a>

## UPCGMultiSelectSettings::IsValuePresent

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 232 · function

```
bool UPCGMultiSelectSettings::IsValuePresent(const int32 Value) const
```

Возвращает результат IntOptions.Contains с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает IntOptions.Contains(Value)
```

<a id="sym-565206"></a>

## UPCGMultiSelectSettings::IsValuePresent

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 237 · function

```
bool UPCGMultiSelectSettings::IsValuePresent(const FString & Value) const
```

Возвращает результат StringOptions.Contains с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает StringOptions.Contains(Value)
```

<a id="sym-565207"></a>

## UPCGMultiSelectSettings::IsValuePresent

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 242 · function

```
bool UPCGMultiSelectSettings::IsValuePresent(const int64 Value) const
```

AST · строки 242–251

```
244 Если (!EnumSelection.Class)
246   Возвращает false
249 Объявляет — const int64 Index = EnumSelection.Class->GetIndexByValue(Value);
250 Возвращает Index != INDEX_NONE && Index < EnumSelection.Class->NumEnums() - 1
```

<a id="sym-565208"></a>

## UPCGMultiSelectSettings::GetSelectedPinLabel

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 253 · function

```
bool UPCGMultiSelectSettings::GetSelectedPinLabel(FName & OutSelectedPinLabel) const
```

AST · строки 253–281

```
255 Если (CachedPinLabels.IsEmpty())
257   Возвращает false
260 Объявляет — int32 Index = INDEX_NONE;
261 Если (SelectionMode == EPCGControlFlowSelectionMode::Integer && IsValuePresent(IntegerSelection))
263   Записывает в Index значение IntOptions.IndexOfByKey(IntegerSelection)
265 Иначе
265   Если (SelectionMode == EPCGControlFlowSelectionMode::String && IsValuePresent(StringSelection))
267     Записывает в Index значение StringOptions.IndexOfByKey(StringSelection)
269   Иначе
269     Если (SelectionMode == EPCGControlFlowSelectionMode::Enum && IsValuePresent(EnumSelection.Value))
271       Объявляет — const FName* PinLabel = EnumValueToPinLabelMapping.Find(EnumSelection.Value);
274       Записывает в Index значение PinLabel ? CachedPinLabels.IndexOfByKey(*PinLabel) : INDEX_NONE
278 Записывает в OutSelectedPinLabel значение CachedPinLabels.IsValidIndex(Index) ? CachedPinLabels[Index] : PCGControlFlowConstants::DefaultPathPinLabel
280 Возвращает true
```

<a id="sym-565209"></a>

## UPCGMultiSelectSettings::CachePinLabels

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 283 · function

```
void UPCGMultiSelectSettings::CachePinLabels()
```

AST · строки 283–290

```
285 Вызывает CachedPinLabels.Empty()
286 Вызывает Algo::Transform(InputPinProperties(), CachedPinLabels, [](const FPCGPinProperties& Property) { return Property.Label; })
```

<a id="sym-565210"></a>

## UPCGMultiSelectSettings::CachePinLabels::__anonbaa6957c0402

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 287 · function

```
UPCGMultiSelectSettings::CachePinLabels::__anonbaa6957c0402(const FPCGPinProperties& Property)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — []
288 Возвращает Property.Label
```

<a id="sym-565211"></a>

## UPCGMultiSelectSettings::CacheEnumValueToPinLabelsMapping

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 292 · function

```
void UPCGMultiSelectSettings::CacheEnumValueToPinLabelsMapping() const
```

AST · строки 292–316

```
294 Вызывает EnumValueToPinLabelMapping.Empty()
296 Если (SelectionMode != EPCGControlFlowSelectionMode::Enum)
298   Завершает вызов без значения
302 Цикл — for (int32 Index = 0; EnumSelection.Class && Index < EnumSelection.Class->NumEnums() - 1; ++Index)
304   Объявляет — bool bHidden = false;
305   Ветка препроцессора — #if WITH_EDITOR
307     Записывает в bHidden значение EnumSelection.Class->HasMetaData(TEXT("Hidden"), Index) || EnumSelection.Class->HasMetaData(TEXT("Spacer"), Index)
310   Если (!bHidden)
312     Объявляет — const FString EnumDisplayName = EnumSelection.Class->GetDisplayNameTextByIndex(Index).BuildSourceString();
313     Вызывает EnumValueToPinLabelMapping.Emplace( EnumSelection.Class->GetValueByIndex(Index), FName(EnumDisplayName))
```

<a id="sym-565212"></a>

## FPCGMultiSelectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGMultiSelect.cpp, строка 318 · function

```
bool FPCGMultiSelectElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 318–336

```
320 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMultiSelectElement::ExecuteInternal)
322 Объявляет — const UPCGMultiSelectSettings* Settings = Context->GetInputSettings<UPCGMultiSelectSettings>();
323 Вызывает check(Settings)
325 Объявляет — FName SelectedPinLabel;
326 Если (!Settings->GetSelectedPinLabel(SelectedPinLabel))
328   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, LOCTEXT("ValueDoesNotExist", "Selected value is not a valid option."))
329   Возвращает true
333 Записывает в Context->OutputData значение PCGGather::GatherDataForPin(Context->InputData, SelectedPinLabel)
335 Возвращает true
```

<a id="sym-565213"></a>

## PCGPlatformSwitch::GetCurrentPlatformInfoFromEditor

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 30 · function

```
bool PCGPlatformSwitch::GetCurrentPlatformInfoFromEditor(FName & OutPlatform,FName & OutPlatformGroup)
```

AST · строки 30–68

```
33 Объявляет — FName IniPlatform;
34 Если (GEditor && GEditor->GetPreviewPlatformName(IniPlatform))
36   Записывает в OutPlatform значение IniPlatform
37   Записывает в OutPlatformGroup значение FDataDrivenPlatformInfoRegistry::GetPlatformInfo(IniPlatform).PlatformGroupName
38   Возвращает true
42 Объявляет — const TArray<ITargetPlatform*>& ActiveTPs = GetTargetPlatformManagerRef().GetActiveTargetPlatforms();
43 Если (ActiveTPs.Num() == 1 && ActiveTPs[0])
45   Записывает в OutPlatform значение ActiveTPs[0]->GetPlatformInfo().IniPlatformName
46   Записывает в OutPlatformGroup значение ActiveTPs[0]->GetPlatformInfo().PlatformGroupName
47   Возвращает true
51 Если (UDeviceProfile* ActiveProfile = UDeviceProfileManager::Get().GetActiveProfile())
54   Записывает в OutPlatform значение *ActiveProfile->DeviceType
55   Записывает в OutPlatformGroup значение FDataDrivenPlatformInfoRegistry::GetPlatformInfo(OutPlatform).PlatformGroupName
56   Возвращает true
60 Если (const ITargetPlatform* Running = GetTargetPlatformManagerRef().GetRunningTargetPlatform())
62   Записывает в OutPlatform значение Running->GetPlatformInfo().IniPlatformName
63   Записывает в OutPlatformGroup значение Running->GetPlatformInfo().PlatformGroupName
64   Возвращает true
67 Возвращает ensure(false)
```

<a id="sym-565214"></a>

## UPCGPlatformSwitchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 72 · function

```
bool UPCGPlatformSwitchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

AST · строки 72–99

```
74 Объявляет — FName CurrentPlatform, CurrentPlatformGroup;
76 Если (GetCurrentPlatformInfo(CurrentPlatform, CurrentPlatformGroup))
78   Если (PinLabel != PCGPlatformSwitch::DefaultLabel)
81     Возвращает IsPlatformSelected(PinLabel, CurrentPlatform, CurrentPlatformGroup)
83   Иначе
86     Перебор — for (FName Platform : GetSanitizedPlatforms())
88       Если (IsPlatformSelected(Platform, CurrentPlatform, CurrentPlatformGroup))
90         Возвращает false
94     Возвращает true
98 Возвращает false
```

<a id="sym-565215"></a>

## UPCGPlatformSwitchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 101 · function

```
FString UPCGPlatformSwitchSettings::GetAdditionalTitleInformation() const
```

AST · строки 101–122

```
103 Ветка препроцессора — #if WITH_EDITOR
104   Объявляет — FString Selection;
105   Если (PlatformOutputs.IsEmpty())
107     Записывает в Selection значение TEXT("None")
109   Иначе
109     Если (PlatformOutputs.Num() == 1)
111       Записывает в Selection значение PlatformOutputs[0].ToString()
113     Иначе
115       Записывает в Selection значение TEXT("Multiple")
118   Возвращает FString::Format(TEXT("Platform: {0}"), { Selection })
119   Ветка препроцессора — #else
120     Возвращает {}
```

<a id="sym-565216"></a>

## UPCGPlatformSwitchSettings::PreSave

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 125 · function

```
void UPCGPlatformSwitchSettings::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 125–133

```
127 Вызывает Super::PreSave(ObjectSaveContext)
129 Если (ObjectSaveContext.IsCooking())
131   Вызывает ensure(PCGPlatformSwitch::GetCurrentPlatformInfoFromEditor(CookedPlatform, CookedPlatformGroup))
```

<a id="sym-565217"></a>

## UPCGPlatformSwitchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 135 · function

```
FText UPCGPlatformSwitchSettings::GetNodeTooltipText() const
```

AST · строки 135–138

```
137 Возвращает LOCTEXT("NodeTooltip", "Statically activates/deactivates output pins based on the current platform or platform group (desktop/console/mobile), useful for culling downstream nodes.")
```

<a id="sym-565218"></a>

## UPCGPlatformSwitchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 140 · function

```
EPCGChangeType UPCGPlatformSwitchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 140–151

```
142 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic;
144 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGPlatformSwitchSettings, bEnabled) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGPlatformSwitchSettings, PlatformOutputs))
147   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
150 Возвращает ChangeType
```

<a id="sym-565219"></a>

## UPCGPlatformSwitchSettings::GetPlatformOptions

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 153 · function

```
TArray<FName> UPCGPlatformSwitchSettings::GetPlatformOptions() const
```

AST · строки 153–176

```
155 Объявляет — const TArray<const FDataDrivenPlatformInfo*>& SortedPlatforms = FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly);
158 Объявляет — TArray<FName> BasePlatformNameArray;
159 Объявляет — TArray<FName> PlatformGroupNameArray;
162 Перебор — for (const FDataDrivenPlatformInfo* DDPI : SortedPlatforms)
165   Если (!BasePlatformNameArray.Contains(DDPI->IniPlatformName))
167     Вызывает BasePlatformNameArray.Add(DDPI->IniPlatformName)
168     Вызывает PlatformGroupNameArray.AddUnique(DDPI->PlatformGroupName)
172 Объявляет — TArray<FName> PlatformOptions = MoveTemp(PlatformGroupNameArray);
173 Вызывает PlatformOptions.Append(BasePlatformNameArray)
175 Возвращает PlatformOptions
```

<a id="sym-565220"></a>

## UPCGPlatformSwitchSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 179 · function

```
TArray<FPCGPinProperties> UPCGPlatformSwitchSettings::InputPinProperties() const
```

AST · строки 179–186

```
181 Объявляет — TArray<FPCGPinProperties> PinProperties;
182 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltip", "All input will be forwarded directly to the active output pin."))
185 Возвращает PinProperties
```

<a id="sym-565221"></a>

## UPCGPlatformSwitchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 188 · function

```
TArray<FPCGPinProperties> UPCGPlatformSwitchSettings::OutputPinProperties() const
```

AST · строки 188–200

```
190 Объявляет — TArray<FPCGPinProperties> PinProperties;
192 Вызывает PinProperties.Emplace(PCGPlatformSwitch::DefaultLabel, EPCGDataType::Any)
194 Перебор — for (FName Platform : GetSanitizedPlatforms())
196   Вызывает PinProperties.Emplace(Platform, EPCGDataType::Any)
199 Возвращает PinProperties
```

<a id="sym-565222"></a>

## UPCGPlatformSwitchSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 202 · function

```
FPCGElementPtr UPCGPlatformSwitchSettings::CreateElement() const
```

AST · строки 202–205

```
204 Возвращает MakeShared<FPCGPlatformSwitchElement>()
```

<a id="sym-565223"></a>

## UPCGPlatformSwitchSettings::IsPlatformSelected

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 207 · function

```
bool UPCGPlatformSwitchSettings::IsPlatformSelected(FName InPlatform) const
```

AST · строки 207–217

```
209 Объявляет — FName CurrentPlatform, CurrentPlatformGroup;
211 Если (GetCurrentPlatformInfo(CurrentPlatform, CurrentPlatformGroup))
213   Возвращает IsPlatformSelected(InPlatform, CurrentPlatform, CurrentPlatformGroup)
216 Возвращает false
```

<a id="sym-565224"></a>

## UPCGPlatformSwitchSettings::IsPlatformSelected

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 219 · function

```
bool UPCGPlatformSwitchSettings::IsPlatformSelected(FName InPlatform,FName InCurrentPlatform,FName InCurrentPlatformGroup) const
```

AST · строки 219–224

```
221 Вызывает ensure(!InCurrentPlatform.IsNone())
223 Возвращает InPlatform == InCurrentPlatform || (InPlatform == InCurrentPlatformGroup && !InCurrentPlatformGroup.IsNone())
```

<a id="sym-565225"></a>

## UPCGPlatformSwitchSettings::GetCurrentPlatformInfo

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 226 · function

```
bool UPCGPlatformSwitchSettings::GetCurrentPlatformInfo(FName & OutPlatform,FName & OutPlatformGroup) const
```

AST · строки 226–235

```
228 Ветка препроцессора — #if WITH_EDITOR
229   Возвращает ensure(PCGPlatformSwitch::GetCurrentPlatformInfoFromEditor(OutPlatform, OutPlatformGroup))
230   Ветка препроцессора — #else
231     Записывает в OutPlatform значение CookedPlatform
232     Записывает в OutPlatformGroup значение CookedPlatformGroup
233     Возвращает true
```

<a id="sym-565226"></a>

## UPCGPlatformSwitchSettings::GetSanitizedPlatforms

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 237 · function

```
TArray<FName> UPCGPlatformSwitchSettings::GetSanitizedPlatforms() const
```

AST · строки 237–251

```
239 Объявляет — TArray<FName> Platforms;
240 Вызывает Platforms.Reserve(PlatformOutputs.Num())
242 Перебор — for (FName Platform : PlatformOutputs)
244   Если (!Platform.IsNone() && !Platforms.Contains(Platform))
246     Вызывает Platforms.Add(Platform)
250 Возвращает Platforms
```

<a id="sym-565227"></a>

## FPCGPlatformSwitchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitch.cpp, строка 253 · function

```
bool FPCGPlatformSwitchElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 253–295

```
255 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPlatformSwitchElement::ExecuteInternal)
257 Объявляет — const UPCGPlatformSwitchSettings* Settings = InContext->GetInputSettings<UPCGPlatformSwitchSettings>();
258 Вызывает check(Settings)
260 Объявляет — const FPCGDataCollection InputData = PCGGather::GatherDataForPin(InContext->InputData, PCGPinConstants::DefaultInputLabel, PCGPlatformSwitch::DefaultLabel);
262 Объявляет — const TArray<FName> Platforms = Settings->GetSanitizedPlatforms();
263 Вызывает InContext->OutputData.TaggedData.Reserve(InputData.TaggedData.Num() * (1 + Platforms.Num()))
265 Объявляет — FName CurrentPlatform, CurrentPlatformGroup;
266 Если (!Settings->GetCurrentPlatformInfo(CurrentPlatform, CurrentPlatformGroup))
268   Возвращает true
271 Объявляет — bool bAnyOutputSelected = false;
274 Перебор — for (FName Platform : Platforms)
276   Если (Settings->IsPlatformSelected(Platform, CurrentPlatform, CurrentPlatformGroup))
278     Перебор — for (FPCGTaggedData TaggedData : InputData.TaggedData)
280       Записывает в TaggedData.Pin значение Platform
281       Вызывает InContext->OutputData.TaggedData.Add(TaggedData)
284     Записывает в bAnyOutputSelected значение true
288 Если (!bAnyOutputSelected)
291   Вызывает InContext->OutputData.TaggedData.Append(InputData.TaggedData)
294 Возвращает true
```

<a id="sym-565228"></a>

## UPCGPlatformSwitchSettingsBase::PostInitProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 12 · function

```
void UPCGPlatformSwitchSettingsBase::PostInitProperties()
```

AST · строки 12–17

```
14 Вызывает Super::PostInitProperties()
16 Вызывает SetupPreviewPlatformChangeEvents()
```

<a id="sym-565229"></a>

## UPCGPlatformSwitchSettingsBase::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 19 · function

```
void UPCGPlatformSwitchSettingsBase::PostLoad()
```

AST · строки 19–24

```
21 Вызывает Super::PostLoad()
23 Вызывает SetupPreviewPlatformChangeEvents()
```

<a id="sym-565230"></a>

## UPCGPlatformSwitchSettingsBase::PostDuplicate

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 26 · function

```
void UPCGPlatformSwitchSettingsBase::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 26–31

```
28 Вызывает Super::PostDuplicate(bDuplicateForPIE)
30 Вызывает SetupPreviewPlatformChangeEvents()
```

<a id="sym-565231"></a>

## UPCGPlatformSwitchSettingsBase::PostEditImport

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 33 · function

```
void UPCGPlatformSwitchSettingsBase::PostEditImport()
```

AST · строки 33–38

```
35 Вызывает Super::PostEditImport()
37 Вызывает SetupPreviewPlatformChangeEvents()
```

<a id="sym-565232"></a>

## UPCGPlatformSwitchSettingsBase::BeginDestroy

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 40 · function

```
void UPCGPlatformSwitchSettingsBase::BeginDestroy()
```

AST · строки 40–45

```
42 Вызывает TearDownPreviewPlatformChangeEvents()
44 Вызывает Super::BeginDestroy()
```

<a id="sym-565233"></a>

## UPCGPlatformSwitchSettingsBase::SetupPreviewPlatformChangeEvents

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 47 · function

```
void UPCGPlatformSwitchSettingsBase::SetupPreviewPlatformChangeEvents()
```

AST · строки 47–56

```
49 Если (GEditor)
51   Если (!PreviewPlatformChangedHandle.IsValid())
53     Записывает в PreviewPlatformChangedHandle значение GEditor->OnPreviewShaderPlatformChanged().AddUObject(this, &UPCGPlatformSwitchSettingsBase::OnPreviewPlatformChanged)
```

<a id="sym-565234"></a>

## UPCGPlatformSwitchSettingsBase::TearDownPreviewPlatformChangeEvents

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 58 · function

```
void UPCGPlatformSwitchSettingsBase::TearDownPreviewPlatformChangeEvents()
```

AST · строки 58–67

```
60 Если (GEditor)
62   Если (PreviewPlatformChangedHandle.IsValid())
64     Вызывает GEditor->OnPreviewShaderPlatformChanged().Remove(PreviewPlatformChangedHandle)
```

<a id="sym-565235"></a>

## UPCGPlatformSwitchSettingsBase::OnPreviewPlatformChanged

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 69 · function

```
void UPCGPlatformSwitchSettingsBase::OnPreviewPlatformChanged(EShaderPlatform)
```

Передаёт управление OnSettingsChangedDelegate.Broadcast с аргументами this, EPCGChangeType::Cosmetic. Сам вызов записан как отдельная инструкция.

AST · строки 69–73

```
72 Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Cosmetic)
```

<a id="sym-565236"></a>

## UPCGPlatformSwitchSettingsBase::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGPlatformSwitchBase.cpp, строка 76 · function

```
bool UPCGPlatformSwitchSettingsBase::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

AST · строки 76–84

```
78 Если (!InPin->IsOutputPin())
80   Возвращает Super::IsPinUsedByNodeExecution(InPin)
83 Возвращает IsPinStaticallyActive(InPin->Properties.Label)
```

<a id="sym-565237"></a>

## UPCGQualityBranchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 19 · function

```
FText UPCGQualityBranchSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Control flow node that dynamically routes input data based on 'pcg.Quality' setting.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("NodeTooltip", "Control flow node that dynamically routes input data based on 'pcg.Quality' setting.")
```

<a id="sym-565238"></a>

## UPCGQualityBranchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 25 · function

```
FString UPCGQualityBranchSettings::GetAdditionalTitleInformation() const
```

AST · строки 25–28

```
27 Возвращает PCGQualityHelpers::GetQualityPinLabel().ToString()
```

<a id="sym-565239"></a>

## UPCGQualityBranchSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 30 · function

```
bool UPCGQualityBranchSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

AST · строки 30–78

```
32 Если (!InPin || !InPin->IsOutputPin())
34   Возвращает Super::IsPinUsedByNodeExecution(InPin)
37 Объявляет — const FName PinLabel = InPin->Properties.Label;
40 Если (!bEnabled)
42   Возвращает PinLabel == PCGQualityHelpers::PinLabelDefault
45 Объявляет — const int32 QualityLevel = UPCGSubsystem::GetPCGQualityLevel();
46 Объявляет — bool bIsQualityPinActive = false;
49 Выбор ветви — switch (QualityLevel)
51   Ветка 0
52     Записывает в bIsQualityPinActive значение bUseLowPin
53     Выходит из ближайшего цикла или switch — break;
54   Ветка 1
55     Записывает в bIsQualityPinActive значение bUseMediumPin
56     Выходит из ближайшего цикла или switch — break;
57   Ветка 2
58     Записывает в bIsQualityPinActive значение bUseHighPin
59     Выходит из ближайшего цикла или switch — break;
60   Ветка 3
61     Записывает в bIsQualityPinActive значение bUseEpicPin
62     Выходит из ближайшего цикла или switch — break;
63   Ветка 4
64     Записывает в bIsQualityPinActive значение bUseCinematicPin
65     Выходит из ближайшего цикла или switch — break;
66   Ветка default
67     Выходит из ближайшего цикла или switch — break;
70 Если (bIsQualityPinActive)
72   Возвращает PinLabel == PCGQualityHelpers::GetQualityPinLabel()
74 Иначе
76   Возвращает PinLabel == PCGQualityHelpers::PinLabelDefault
```

<a id="sym-565240"></a>

## UPCGQualityBranchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 80 · function

```
TArray<FPCGPinProperties> UPCGQualityBranchSettings::OutputPinProperties() const
```

AST · строки 80–136

```
82 Объявляет — TArray<FPCGPinProperties> PinProperties;
84 Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelDefault, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipDefault", "All unusued quality pins funnel through this default pin."))
90 Если (bUseLowPin)
92   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelLow, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipLow", "Active if pcg.Quality setting is set to 0."))
99 Если (bUseMediumPin)
101   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelMedium, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipMedium", "Active if pcg.Quality setting is set to 1."))
108 Если (bUseHighPin)
110   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelHigh, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipHigh", "Active if pcg.Quality setting is set to 2."))
117 Если (bUseEpicPin)
119   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelEpic, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipEpic", "Active if pcg.Quality setting is set to 3."))
126 Если (bUseCinematicPin)
128   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelCinematic, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltipCinematic", "Active if pcg.Quality setting is set to 4."))
135 Возвращает PinProperties
```

<a id="sym-565241"></a>

## UPCGQualityBranchSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 138 · function

```
FPCGElementPtr UPCGQualityBranchSettings::CreateElement() const
```

AST · строки 138–141

```
140 Возвращает MakeShared<FPCGQualityBranchElement>()
```

<a id="sym-565242"></a>

## FPCGQualityBranchElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 143 · function

```
void FPCGQualityBranchElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

AST · строки 143–152

```
145 Объявляет — FPCGCrc Crc;
146 Вызывает IPCGElement::GetDependenciesCrc(InParams, Crc)
149 Вызывает Crc.Combine(UPCGSubsystem::GetPCGQualityLevel())
151 Записывает в OutCrc значение Crc
```

<a id="sym-565243"></a>

## FPCGQualityBranchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 154 · function

```
bool FPCGQualityBranchElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 154–200

```
156 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGQualityBranchElement::ExecuteInternal)
158 Объявляет — const UPCGQualityBranchSettings* Settings = Context->GetInputSettings<UPCGQualityBranchSettings>();
159 Вызывает check(Settings)
161 Если (!PCGHelpers::IsRuntimeGeneration(Context->ExecutionSource.Get()))
163   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("UsedOutsideOfRuntimeGen", "Using Runtime Quality Branch node in a non-RuntimeGen execution domain. Set your PCG component's 'Generation Trigger' to 'Generate At Runtime'."), Context)
166 Объявляет — const int32 QualityLevel = UPCGSubsystem::GetPCGQualityLevel();
168 Объявляет — FName ActivePinNames[PCGQualityHelpers::NumPins];
169 Объявляет — int32 NumActivePins = 0;
170 Объявляет — int32 ActivePinIndex = 0;
172 Объявляет — auto ProcessQualityPin = [QualityLevel, &ActivePinIndex, &ActivePinNames, &NumActivePins](int32 PinQualityLevel, bool bIsPinActive, FName PinLabel) { if (bIsPinActive) { if (QualityLevel == PinQualityLevel) { ActivePinIndex = NumActivePins; } ActivePinNames[NumActivePins++] = PinLabel; } };
185 Записывает в ActivePinNames[NumActivePins++] значение PCGQualityHelpers::PinLabelDefault
186 Вызывает ProcessQualityPin(/*PinQualityLevel=*/0, Settings->bUseLowPin, PCGQualityHelpers::PinLabelLow)
187 Вызывает ProcessQualityPin(/*PinQualityLevel=*/1, Settings->bUseMediumPin, PCGQualityHelpers::PinLabelMedium)
188 Вызывает ProcessQualityPin(/*PinQualityLevel=*/2, Settings->bUseHighPin, PCGQualityHelpers::PinLabelHigh)
189 Вызывает ProcessQualityPin(/*PinQualityLevel=*/3, Settings->bUseEpicPin, PCGQualityHelpers::PinLabelEpic)
190 Вызывает ProcessQualityPin(/*PinQualityLevel=*/4, Settings->bUseCinematicPin, PCGQualityHelpers::PinLabelCinematic)
193 Записывает в Context->OutputData значение PCGGather::GatherDataForPin(Context->InputData, PCGPinConstants::DefaultInputLabel, ActivePinNames[ActivePinIndex])
196 Объявляет — const uint64 AllPinMask = (1ULL << NumActivePins) - 1;
197 Записывает в Context->OutputData.InactiveOutputPinBitmask значение (~(1ULL << ActivePinIndex)) & AllPinMask
199 Возвращает true
```

<a id="sym-565244"></a>

## FPCGQualityBranchElement::ExecuteInternal::__anon3c9f7c880102

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualityBranch.cpp, строка 173 · function

```
FPCGQualityBranchElement::ExecuteInternal::__anon3c9f7c880102(int32 PinQualityLevel, bool bIsPinActive, FName PinLabel)
```

Лямбда AST · строки 173–183

```
172 Захват лямбды — [QualityLevel, &ActivePinIndex, &ActivePinNames, &NumActivePins]
174 Если (bIsPinActive)
176   Если (QualityLevel == PinQualityLevel)
178     Записывает в ActivePinIndex значение NumActivePins
181   Записывает в ActivePinNames[NumActivePins++] значение PinLabel
```

<a id="sym-565245"></a>

## UPCGQualitySelectSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 19 · function

```
FText UPCGQualitySelectSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Selects from input pins based on 'pcg.Quality' setting.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("NodeTooltip", "Selects from input pins based on 'pcg.Quality' setting.")
```

<a id="sym-565246"></a>

## UPCGQualitySelectSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 25 · function

```
FString UPCGQualitySelectSettings::GetAdditionalTitleInformation() const
```

AST · строки 25–28

```
27 Возвращает PCGQualityHelpers::GetQualityPinLabel().ToString()
```

<a id="sym-565247"></a>

## UPCGQualitySelectSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 30 · function

```
FPCGDataTypeIdentifier UPCGQualitySelectSettings::GetCurrentPinTypesID(const UPCGPin * Pin) const
```

AST · строки 30–46

```
34 Если (Pin->IsOutputPin())
36   Объявляет — TArray<FName, TInlineAllocator<32>> PinLabels;
37   Вызывает Algo::TransformIf(Pin->Node->GetInputPins(), PinLabels, [](const UPCGPin* InPin) { return InPin && !InPin->Properties.IsAdvancedPin();}, [](const UPCGPin* InPin) { return InPin->Properties.Label; })
39   Объявляет — const FPCGDataTypeIdentifier InputTypeUnion = GetTypeUnionIDOfAllIncidentEdges(PinLabels);
40   Возвращает InputTypeUnion.IsValid() ? InputTypeUnion : FPCGDataTypeIdentifier{EPCGDataType::Any}
42 Иначе
44   Возвращает Super::GetCurrentPinTypesID(Pin)
```

<a id="sym-565248"></a>

## UPCGQualitySelectSettings::GetCurrentPinTypesID::__anon09e28b9a0102

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 37 · function

```
UPCGQualitySelectSettings::GetCurrentPinTypesID::__anon09e28b9a0102(const UPCGPin* InPin)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-565248)

<a id="sym-565249"></a>

## UPCGQualitySelectSettings::GetCurrentPinTypesID::__anon09e28b9a0202

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 37 · function

```
UPCGQualitySelectSettings::GetCurrentPinTypesID::__anon09e28b9a0202(const UPCGPin* InPin)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-565249)

<a id="sym-565250"></a>

## UPCGQualitySelectSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 48 · function

```
TArray<FPCGPinProperties> UPCGQualitySelectSettings::InputPinProperties() const
```

AST · строки 48–104

```
50 Объявляет — TArray<FPCGPinProperties> PinProperties;
52 Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelDefault, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("InputPinTooltipDefault", "This default pin will be used for any quality levels that do not have enabled pins."))
58 Если (bUseLowPin)
60   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelLow, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("InputPinTooltipLow", "Consumed if 'pcg.Quality' setting is set to 0."))
67 Если (bUseMediumPin)
69   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelMedium, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("InputPinTooltipMedium", "Consumed if 'pcg.Quality' setting is set to 1."))
76 Если (bUseHighPin)
78   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelHigh, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("InputPinTooltipHigh", "Consumed if 'pcg.Quality' setting is set to 2."))
85 Если (bUseEpicPin)
87   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelEpic, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("InputPinTooltipEpic", "Consumed if 'pcg.Quality' setting is set to 3."))
94 Если (bUseCinematicPin)
96   Вызывает PinProperties.Emplace(PCGQualityHelpers::PinLabelCinematic, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("InputPinTooltipCinematic", "Consumed if 'pcg.Quality' setting is set to 4."))
103 Возвращает PinProperties
```

<a id="sym-565251"></a>

## UPCGQualitySelectSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 106 · function

```
TArray<FPCGPinProperties> UPCGQualitySelectSettings::OutputPinProperties() const
```

AST · строки 106–112

```
108 Объявляет — TArray<FPCGPinProperties> PinProperties;
109 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
111 Возвращает PinProperties
```

<a id="sym-565252"></a>

## UPCGQualitySelectSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 114 · function

```
FPCGElementPtr UPCGQualitySelectSettings::CreateElement() const
```

AST · строки 114–117

```
116 Возвращает MakeShared<FPCGQualitySelectElement>()
```

<a id="sym-565253"></a>

## FPCGQualitySelectElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 119 · function

```
void FPCGQualitySelectElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

AST · строки 119–128

```
121 Объявляет — FPCGCrc Crc;
122 Вызывает IPCGElement::GetDependenciesCrc(InParams, Crc)
125 Вызывает Crc.Combine(UPCGSubsystem::GetPCGQualityLevel())
127 Записывает в OutCrc значение Crc
```

<a id="sym-565254"></a>

## FPCGQualitySelectElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 130 · function

```
bool FPCGQualitySelectElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 130–171

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGQualitySelectElement::ExecuteInternal)
134 Объявляет — const UPCGQualitySelectSettings* Settings = Context->GetInputSettings<UPCGQualitySelectSettings>();
135 Вызывает check(Settings)
137 Если (!PCGHelpers::IsRuntimeGeneration(Context->ExecutionSource.Get()))
139   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("UsedOutsideOfRuntimeGen", "Using Runtime Quality Select node in a non-RuntimeGen execution domain. Set your PCG component's 'Generation Trigger' to 'Generate At Runtime'."), Context)
142 Объявляет — const int32 QualityLevel = UPCGSubsystem::GetPCGQualityLevel();
144 Объявляет — FName ActivePinNames[PCGQualityHelpers::NumPins];
145 Объявляет — int32 NumActivePins = 0;
146 Объявляет — int32 ActivePinIndex = 0;
148 Объявляет — auto ProcessQualityPin = [QualityLevel, &ActivePinIndex, &ActivePinNames, &NumActivePins](int32 PinQualityLevel, bool bIsPinActive, FName PinLabel) { if (bIsPinActive) { if (QualityLevel == PinQualityLevel) { ActivePinIndex = NumActivePins; } ActivePinNames[NumActivePins++] = PinLabel; } };
161 Записывает в ActivePinNames[NumActivePins++] значение PCGQualityHelpers::PinLabelDefault
162 Вызывает ProcessQualityPin(/*PinQualityLevel=*/0, Settings->bUseLowPin, PCGQualityHelpers::PinLabelLow)
163 Вызывает ProcessQualityPin(/*PinQualityLevel=*/1, Settings->bUseMediumPin, PCGQualityHelpers::PinLabelMedium)
164 Вызывает ProcessQualityPin(/*PinQualityLevel=*/2, Settings->bUseHighPin, PCGQualityHelpers::PinLabelHigh)
165 Вызывает ProcessQualityPin(/*PinQualityLevel=*/3, Settings->bUseEpicPin, PCGQualityHelpers::PinLabelEpic)
166 Вызывает ProcessQualityPin(/*PinQualityLevel=*/4, Settings->bUseCinematicPin, PCGQualityHelpers::PinLabelCinematic)
168 Записывает в Context->OutputData значение PCGGather::GatherDataForPin(Context->InputData, ActivePinNames[ActivePinIndex], PCGPinConstants::DefaultOutputLabel)
170 Возвращает true
```

<a id="sym-565255"></a>

## FPCGQualitySelectElement::ExecuteInternal::__anon09e28b9a0302

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGQualitySelect.cpp, строка 149 · function

```
FPCGQualitySelectElement::ExecuteInternal::__anon09e28b9a0302(int32 PinQualityLevel, bool bIsPinActive, FName PinLabel)
```

Лямбда AST · строки 149–159

```
148 Захват лямбды — [QualityLevel, &ActivePinIndex, &ActivePinNames, &NumActivePins]
150 Если (bIsPinActive)
152   Если (QualityLevel == PinQualityLevel)
154     Записывает в ActivePinIndex значение NumActivePins
157   Записывает в ActivePinNames[NumActivePins++] значение PinLabel
```

<a id="sym-565256"></a>

## PCGShaderFeatureLevelSwitch::GetFeatureLevelFromName

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 27 · function

```
bool PCGShaderFeatureLevelSwitch::GetFeatureLevelFromName(FName InFeatureLevelName,ERHIFeatureLevel::Type & OutFeatureLevel)
```

AST · строки 27–49

```
29 Если (InFeatureLevelName == FName(TEXT("ES3_1")))
31   Записывает в OutFeatureLevel значение ERHIFeatureLevel::ES3_1
32   Возвращает true
34 Иначе
34   Если (InFeatureLevelName == FName(TEXT("SM5")))
36     Записывает в OutFeatureLevel значение ERHIFeatureLevel::SM5
37     Возвращает true
39   Иначе
39     Если (InFeatureLevelName == FName(TEXT("SM6")))
41       Записывает в OutFeatureLevel значение ERHIFeatureLevel::SM6
42       Возвращает true
44     Иначе
46       Записывает в OutFeatureLevel значение ERHIFeatureLevel::Num
47       Возвращает false
```

<a id="sym-565257"></a>

## PCGShaderFeatureLevelSwitch::GetCurrentFeatureLevel

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 52 · function

```
ERHIFeatureLevel::Type PCGShaderFeatureLevelSwitch::GetCurrentFeatureLevel()
```

AST · строки 52–94

```
54 Если (GEditor && GEditor->IsPreviewPlatformActive())
57   Если (!GEditor->PreviewPlatform.PreviewShaderFormatName.IsNone())
59     Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(GEditor->PreviewPlatform.PreviewShaderFormatName);
60     Если (ShaderPlatform != SP_NumPlatforms)
62       Возвращает GetMaxSupportedFeatureLevel(ShaderPlatform)
66   Возвращает GEditor->GetActiveFeatureLevelPreviewType()
68 Иначе
70   Объявляет — ERHIFeatureLevel::Type FeatureLevel = ERHIFeatureLevel::ES3_1;
72   Объявляет — TArray<FName> ShaderFormats;
74   Перебор — for (const ITargetPlatform* Platform : GetTargetPlatformManagerRef().GetActiveTargetPlatforms())
76     Если (!Platform)
78       Переходит к следующей итерации — continue;
81     Вызывает ShaderFormats.Reset()
82     Вызывает Platform->GetAllTargetedShaderFormats(ShaderFormats)
84     Перебор — for (FName Format : ShaderFormats)
86       Объявляет — const EShaderPlatform ShaderPlatform = ShaderFormatToLegacyShaderPlatform(Format);
87       Объявляет — const ERHIFeatureLevel::Type PlatformFeatureLevel = GetMaxSupportedFeatureLevel(ShaderPlatform);
88       Записывает в FeatureLevel значение FMath::Max(FeatureLevel, PlatformFeatureLevel)
92   Возвращает FeatureLevel
```

<a id="sym-565258"></a>

## UPCGShaderFeatureLevelSwitchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 98 · function

```
bool UPCGShaderFeatureLevelSwitchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

AST · строки 98–120

```
100 Объявляет — ERHIFeatureLevel::Type CurrentFeatureLevel = GetCurrentShaderFeatureLevel();
102 Если (PinLabel != PCGShaderFeatureLevelSwitch::DefaultLabel)
105   Возвращает IsRHIFeatureLevelSelected(PinLabel, CurrentFeatureLevel)
107 Иначе
110   Перебор — for (FName FeatureLevel : GetSanitizedRHIFeatureLevelNames())
112     Если (IsRHIFeatureLevelSelected(FeatureLevel, CurrentFeatureLevel))
114       Возвращает false
118   Возвращает true
```

<a id="sym-565259"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 122 · function

```
FString UPCGShaderFeatureLevelSwitchSettings::GetAdditionalTitleInformation() const
```

AST · строки 122–143

```
124 Ветка препроцессора — #if WITH_EDITOR
125   Объявляет — FString Selection;
126   Если (RHIFeatureLevelOutputs.IsEmpty())
128     Записывает в Selection значение TEXT("None")
130   Иначе
130     Если (RHIFeatureLevelOutputs.Num() == 1)
132       Записывает в Selection значение RHIFeatureLevelOutputs[0].ToString()
134     Иначе
136       Записывает в Selection значение TEXT("Multiple")
139   Возвращает FString::Format(TEXT("Max Feature Level: {0}"), { Selection })
140   Ветка препроцессора — #else
141     Возвращает {}
```

<a id="sym-565260"></a>

## UPCGShaderFeatureLevelSwitchSettings::PreSave

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 146 · function

```
void UPCGShaderFeatureLevelSwitchSettings::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 146–154

```
148 Вызывает Super::PreSave(ObjectSaveContext)
150 Если (ObjectSaveContext.IsCooking())
152   Записывает в CookedFeatureLevel значение PCGShaderFeatureLevelSwitch::GetCurrentFeatureLevel()
```

<a id="sym-565261"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 156 · function

```
FText UPCGShaderFeatureLevelSwitchSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Statically activates/deactivates output pins based on the maximum supported shader feature level, useful for culling downstream nodes.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает LOCTEXT("NodeTooltip", "Statically activates/deactivates output pins based on the maximum supported shader feature level, useful for culling downstream nodes.")
```

<a id="sym-565262"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 161 · function

```
EPCGChangeType UPCGShaderFeatureLevelSwitchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 161–172

```
163 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic;
165 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGShaderFeatureLevelSwitchSettings, bEnabled) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGShaderFeatureLevelSwitchSettings, RHIFeatureLevelOutputs))
168   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
171 Возвращает ChangeType
```

<a id="sym-565263"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetRHIFeatureLevelOptions

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 174 · function

```
TArray<FName> UPCGShaderFeatureLevelSwitchSettings::GetRHIFeatureLevelOptions() const
```

AST · строки 174–177

```
176 Возвращает { TEXT("ES3_1"), TEXT("SM5"), TEXT("SM6") }
```

<a id="sym-565264"></a>

## UPCGShaderFeatureLevelSwitchSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 180 · function

```
TArray<FPCGPinProperties> UPCGShaderFeatureLevelSwitchSettings::InputPinProperties() const
```

AST · строки 180–187

```
182 Объявляет — TArray<FPCGPinProperties> PinProperties;
183 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltip", "All input will be forwarded directly to the active output pin."))
186 Возвращает PinProperties
```

<a id="sym-565265"></a>

## UPCGShaderFeatureLevelSwitchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 189 · function

```
TArray<FPCGPinProperties> UPCGShaderFeatureLevelSwitchSettings::OutputPinProperties() const
```

AST · строки 189–201

```
191 Объявляет — TArray<FPCGPinProperties> PinProperties;
193 Вызывает PinProperties.Emplace(PCGShaderFeatureLevelSwitch::DefaultLabel, EPCGDataType::Any)
195 Перебор — for (FName FeatureLevelName : GetSanitizedRHIFeatureLevelNames())
197   Вызывает PinProperties.Emplace(FeatureLevelName, EPCGDataType::Any)
200 Возвращает PinProperties
```

<a id="sym-565266"></a>

## UPCGShaderFeatureLevelSwitchSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 203 · function

```
FPCGElementPtr UPCGShaderFeatureLevelSwitchSettings::CreateElement() const
```

AST · строки 203–206

```
205 Возвращает MakeShared<FPCGShaderFeatureLevelSwitchElement>()
```

<a id="sym-565267"></a>

## UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 208 · function

```
bool UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected(ERHIFeatureLevel::Type InFeatureLevel,ERHIFeatureLevel::Type InCurrentFeatureLevel) const
```

Результат определяет оператор == для левого операнда InFeatureLevel и правого операнда InCurrentFeatureLevel.

AST · строки 208–211

```
210 Возвращает InFeatureLevel == InCurrentFeatureLevel
```

<a id="sym-565268"></a>

## UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 213 · function

```
bool UPCGShaderFeatureLevelSwitchSettings::IsRHIFeatureLevelSelected(FName InFeatureLevelName,ERHIFeatureLevel::Type InCurrentFeatureLevel) const
```

AST · строки 213–217

```
215 Объявляет — ERHIFeatureLevel::Type FeatureLevel;
216 Возвращает PCGShaderFeatureLevelSwitch::GetFeatureLevelFromName(InFeatureLevelName, FeatureLevel) && IsRHIFeatureLevelSelected(FeatureLevel, InCurrentFeatureLevel)
```

<a id="sym-565269"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetCurrentShaderFeatureLevel

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 219 · function

```
ERHIFeatureLevel::Type UPCGShaderFeatureLevelSwitchSettings::GetCurrentShaderFeatureLevel() const
```

AST · строки 219–226

```
221 Ветка препроцессора — #if WITH_EDITOR
222   Возвращает PCGShaderFeatureLevelSwitch::GetCurrentFeatureLevel()
223   Ветка препроцессора — #else
224     Возвращает static_cast<ERHIFeatureLevel::Type>(CookedFeatureLevel)
```

<a id="sym-565270"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevels

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 228 · function

```
TArray<ERHIFeatureLevel::Type> UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevels() const
```

AST · строки 228–245

```
230 Объявляет — TArray<FName> FeatureLevelNames = GetSanitizedRHIFeatureLevelNames();
232 Объявляет — TArray<ERHIFeatureLevel::Type> FeatureLevels;
233 Вызывает FeatureLevels.Reserve(FeatureLevelNames.Num())
235 Перебор — for (FName FeatureLevelName : FeatureLevelNames)
237   Объявляет — ERHIFeatureLevel::Type FeatureLevel;
238   Если (GetFeatureLevelFromName(FeatureLevelName, FeatureLevel))
240     Вызывает FeatureLevels.Add(FeatureLevel)
244 Возвращает FeatureLevels
```

<a id="sym-565271"></a>

## UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevelNames

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 247 · function

```
TArray<FName> UPCGShaderFeatureLevelSwitchSettings::GetSanitizedRHIFeatureLevelNames() const
```

AST · строки 247–261

```
249 Объявляет — TArray<FName> FeatureLevels;
250 Вызывает FeatureLevels.Reserve(RHIFeatureLevelOutputs.Num())
252 Перебор — for (FName FeatureLevel : RHIFeatureLevelOutputs)
254   Если (!FeatureLevel.IsNone() && !FeatureLevels.Contains(FeatureLevel))
256     Вызывает FeatureLevels.Add(FeatureLevel)
260 Возвращает FeatureLevels
```

<a id="sym-565272"></a>

## FPCGShaderFeatureLevelSwitchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGShaderFeatureLevelSwitch.cpp, строка 263 · function

```
bool FPCGShaderFeatureLevelSwitchElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 263–301

```
265 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGShaderFeatureLevelSwitchElement::ExecuteInternal)
267 Объявляет — const UPCGShaderFeatureLevelSwitchSettings* Settings = InContext->GetInputSettings<UPCGShaderFeatureLevelSwitchSettings>();
268 Вызывает check(Settings)
270 Объявляет — const FPCGDataCollection InputData = PCGGather::GatherDataForPin(InContext->InputData, PCGPinConstants::DefaultInputLabel, PCGShaderFeatureLevelSwitch::DefaultLabel);
272 Объявляет — const TArray<FName> FeatureLevelNames = Settings->GetSanitizedRHIFeatureLevelNames();
273 Вызывает InContext->OutputData.TaggedData.Reserve(InputData.TaggedData.Num() * (1 + FeatureLevelNames.Num()))
275 Объявляет — ERHIFeatureLevel::Type CurrentFeatureLevel = Settings->GetCurrentShaderFeatureLevel();
277 Объявляет — bool bAnyOutputSelected = false;
280 Перебор — for (FName FeatureLevelName : FeatureLevelNames)
282   Если (Settings->IsRHIFeatureLevelSelected(FeatureLevelName, CurrentFeatureLevel))
284     Перебор — for (FPCGTaggedData TaggedData : InputData.TaggedData)
286       Записывает в TaggedData.Pin значение FeatureLevelName
287       Вызывает InContext->OutputData.TaggedData.Add(TaggedData)
290     Записывает в bAnyOutputSelected значение true
294 Если (!bAnyOutputSelected)
297   Вызывает InContext->OutputData.TaggedData.Append(InputData.TaggedData)
300 Возвращает true
```

<a id="sym-565273"></a>

## UPCGSwitchSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 18 · function

```
void UPCGSwitchSettings::PostLoad()
```

AST · строки 18–54

```
20 Вызывает Super::PostLoad()
22 Ветка препроцессора — #if WITH_EDITOR
26   Если (SelectionMode == EPCGControlFlowSelectionMode::Enum)
28     Объявляет — UPCGNode* OuterNode = Cast<UPCGNode>(GetOuter());
29     Если (OuterNode)
31       Объявляет — TArray<UPCGPin*> SerializedOutputPins = OuterNode->GetOutputPins();
33       Если (SerializedOutputPins.Num() == CachedPinLabels.Num())
36         Цикл — for (int32 i = 0; i < CachedPinLabels.Num() - 1; ++i)
38           Если (SerializedOutputPins[i] && SerializedOutputPins[i]->Properties.Label != CachedPinLabels[i])
40             Вызывает OuterNode->RenameOutputPin(SerializedOutputPins[i]->Properties.Label, CachedPinLabels[i], /*bBroadcastUpdate=*/false)
46     Если (EnumValueToPinLabelMapping.IsEmpty())
48       Вызывает CacheEnumValueToPinLabelsMapping()
53 Вызывает CachePinLabels()
```

<a id="sym-565274"></a>

## UPCGSwitchSettings::UpdateSettings

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 56 · function

```
void UPCGSwitchSettings::UpdateSettings()
```

AST · строки 56–60

```
58 Вызывает CacheEnumValueToPinLabelsMapping()
59 Вызывает CachePinLabels()
```

<a id="sym-565275"></a>

## UPCGSwitchSettings::OnOverrideSettingsDuplicatedInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 62 · function

```
void UPCGSwitchSettings::OnOverrideSettingsDuplicatedInternal(bool bSkippedPostLoad)
```

AST · строки 62–70

```
64 Вызывает Super::OnOverrideSettingsDuplicatedInternal(bSkippedPostLoad)
65 Если (bSkippedPostLoad)
67   Вызывает CachePinLabels()
```

<a id="sym-565276"></a>

## UPCGSwitchSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 73 · function

```
void UPCGSwitchSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 73–85

```
75 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
78 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, SelectionMode) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, IntOptions) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, StringOptions) || PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, EnumSelection))
83   Вызывает UpdateSettings()
```

<a id="sym-565277"></a>

## UPCGSwitchSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 87 · function

```
FText UPCGSwitchSettings::GetDefaultNodeTitle() const
```

AST · строки 87–90

```
89 Возвращает PCGSwitchConstants::NodeTitleBase
```

<a id="sym-565278"></a>

## UPCGSwitchSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 92 · function

```
FText UPCGSwitchSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Control flow node that passes through input data to a specific output pin that matches a given selection mode and corresponding 'selection' property - which can also be overridden.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает LOCTEXT("NodeTooltip", "Control flow node that passes through input data to a specific output pin that matches a given selection mode and corresponding 'selection' property - which can also be overridden.")
```

<a id="sym-565279"></a>

## UPCGSwitchSettings::IsPinStaticallyActive

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 98 · function

```
bool UPCGSwitchSettings::IsPinStaticallyActive(const FName & PinLabel) const
```

AST · строки 98–119

```
100 Если (!bEnabled)
103   Возвращает PinLabel == (CachedPinLabels.IsEmpty() ? PCGPinConstants::DefaultInputLabel : CachedPinLabels[0])
107 Если (IsSwitchDynamic())
109   Возвращает true
112 Объявляет — FName ActiveOutputPinLabel;
113 Если (!GetSelectedPinLabel(ActiveOutputPinLabel))
115   Возвращает false
118 Возвращает PinLabel == ActiveOutputPinLabel
```

<a id="sym-565280"></a>

## UPCGSwitchSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 121 · function

```
FString UPCGSwitchSettings::GetAdditionalTitleInformation() const
```

AST · строки 121–174

```
123 Выбор ветви — switch (SelectionMode)
125   Ветка EPCGControlFlowSelectionMode::Integer
127     Объявляет — FString Subtitle = PCGControlFlowConstants::SubtitleInt.ToString();
128     Если (!IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, IntegerSelection)))
130       Обновляет Subtitle операцией += с FString::Format(TEXT(": {0}"), {IntegerSelection})
133     Возвращает Subtitle
136   Ветка EPCGControlFlowSelectionMode::Enum
138     Если (EnumSelection.Class)
140       Объявляет — FString Subtitle = EnumSelection.Class->GetName();
141       Если (!IsPropertyOverriddenByPin({GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, EnumSelection), GET_MEMBER_NAME_CHECKED(FEnumSelector, Value)}))
143         Если (FName* EnumValueName = EnumValueToPinLabelMapping.Find(EnumSelection.Value))
145           Обновляет Subtitle операцией += с FString::Format(TEXT(": {0}"), { EnumValueName->ToString() })
149       Возвращает Subtitle
151     Иначе
153       Возвращает PCGControlFlowConstants::SubtitleEnum.ToString()
157   Ветка EPCGControlFlowSelectionMode::String
159     Объявляет — FString Subtitle = PCGControlFlowConstants::SubtitleString.ToString();
160     Если (!IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, StringSelection)))
162       Обновляет Subtitle операцией += с FString::Format(TEXT(": {0}"), {StringSelection})
165     Возвращает Subtitle
168   Ветка default
169     Вызывает checkNoEntry()
170     Выходит из ближайшего цикла или switch — break;
173 Возвращает PCGSwitchConstants::NodeTitleBase.ToString()
```

<a id="sym-565281"></a>

## UPCGSwitchSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 177 · function

```
EPCGChangeType UPCGSwitchSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 177–191

```
179 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic;
181 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, bEnabled) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, IntegerSelection) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, StringSelection) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, EnumSelection) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, SelectionMode))
187   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
190 Возвращает ChangeType
```

<a id="sym-565282"></a>

## UPCGSwitchSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 194 · function

```
TArray<FPCGPinProperties> UPCGSwitchSettings::InputPinProperties() const
```

AST · строки 194–206

```
196 Объявляет — TArray<FPCGPinProperties> PinProperties;
197 Объявляет — FPCGPinProperties& InputPinProperty = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true, LOCTEXT("OutputPinTooltip", "All input will be forwarded directly to the selected output pin."));
203 Вызывает InputPinProperty.SetRequiredPin()
205 Возвращает PinProperties
```

<a id="sym-565283"></a>

## UPCGSwitchSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 208 · function

```
TArray<FPCGPinProperties> UPCGSwitchSettings::OutputPinProperties() const
```

AST · строки 208–247

```
210 Объявляет — TArray<FPCGPinProperties> PinProperties;
212 Выбор ветви — switch (SelectionMode)
214   Ветка EPCGControlFlowSelectionMode::Integer
215     Перебор — for (const int32 Value : IntOptions)
217       Вызывает PinProperties.Emplace(FName(FString::FromInt(Value)))
219     Выходит из ближайшего цикла или switch — break;
221   Ветка EPCGControlFlowSelectionMode::String
222     Перебор — for (const FString& Value : StringOptions)
224       Вызывает PinProperties.Emplace(FName(Value))
226     Выходит из ближайшего цикла или switch — break;
228   Ветка EPCGControlFlowSelectionMode::Enum
229     Если (EnumValueToPinLabelMapping.IsEmpty())
231       Вызывает CacheEnumValueToPinLabelsMapping()
234     Перебор — for (const auto& [Value, PinName] : EnumValueToPinLabelMapping)
236       Вызывает PinProperties.Emplace(PinName)
238     Выходит из ближайшего цикла или switch — break;
240   Ветка default
241     Выходит из ближайшего цикла или switch — break;
244 Вызывает PinProperties.Emplace(PCGControlFlowConstants::DefaultPathPinLabel)
246 Возвращает PinProperties
```

<a id="sym-565284"></a>

## UPCGSwitchSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 249 · function

```
FPCGElementPtr UPCGSwitchSettings::CreateElement() const
```

AST · строки 249–252

```
251 Возвращает MakeShared<FPCGSwitchElement>()
```

<a id="sym-565285"></a>

## UPCGSwitchSettings::IsSwitchDynamic

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 254 · function

```
bool UPCGSwitchSettings::IsSwitchDynamic() const
```

AST · строки 254–263

```
256 Объявляет — bool bIsDynamic = false;
258 Обновляет bIsDynamic операцией |= с (SelectionMode == EPCGControlFlowSelectionMode::Integer && IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, IntegerSelection)))
259 Обновляет bIsDynamic операцией |= с (SelectionMode == EPCGControlFlowSelectionMode::String && IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, StringSelection)))
260 Обновляет bIsDynamic операцией |= с (SelectionMode == EPCGControlFlowSelectionMode::Enum && IsPropertyOverriddenByPin({GET_MEMBER_NAME_CHECKED(UPCGSwitchSettings, EnumSelection), GET_MEMBER_NAME_CHECKED(FEnumSelector, Value)}))
262 Возвращает bIsDynamic
```

<a id="sym-565286"></a>

## UPCGSwitchSettings::IsValuePresent

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 265 · function

```
bool UPCGSwitchSettings::IsValuePresent(const int32 Value) const
```

Возвращает результат IntOptions.Contains с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает IntOptions.Contains(Value)
```

<a id="sym-565287"></a>

## UPCGSwitchSettings::IsValuePresent

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 270 · function

```
bool UPCGSwitchSettings::IsValuePresent(const FString & Value) const
```

Возвращает результат StringOptions.Contains с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает StringOptions.Contains(Value)
```

<a id="sym-565288"></a>

## UPCGSwitchSettings::IsValuePresent

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 275 · function

```
bool UPCGSwitchSettings::IsValuePresent(const int64 Value) const
```

AST · строки 275–284

```
277 Если (!EnumSelection.Class)
279   Возвращает false
282 Объявляет — const int64 Index = EnumSelection.Class->GetIndexByValue(Value);
283 Возвращает Index != INDEX_NONE && Index < EnumSelection.Class->NumEnums() - 1
```

<a id="sym-565289"></a>

## UPCGSwitchSettings::GetSelectedOutputPinIndex

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 286 · function

```
int UPCGSwitchSettings::GetSelectedOutputPinIndex() const
```

AST · строки 286–310

```
288 Если (SelectionMode == EPCGControlFlowSelectionMode::Integer)
291   Объявляет — const int Index = IntOptions.IndexOfByKey(IntegerSelection);
292   Возвращает Index != INDEX_NONE ? Index : IntOptions.Num()
294 Иначе
294   Если (SelectionMode == EPCGControlFlowSelectionMode::String)
297     Объявляет — const int Index = StringOptions.IndexOfByKey(StringSelection);
298     Возвращает Index != INDEX_NONE ? Index : StringOptions.Num()
300   Иначе
300     Если (SelectionMode == EPCGControlFlowSelectionMode::Enum)
302       Объявляет — const FName* PinLabel = EnumValueToPinLabelMapping.Find(EnumSelection.Value);
305       Объявляет — const int FoundIndex = PinLabel ? CachedPinLabels.IndexOfByKey(*PinLabel) : INDEX_NONE;
306       Возвращает FoundIndex != INDEX_NONE ? FoundIndex : EnumValueToPinLabelMapping.Num()
309 Возвращает INDEX_NONE
```

<a id="sym-565290"></a>

## UPCGSwitchSettings::GetSelectedPinLabel

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 312 · function

```
bool UPCGSwitchSettings::GetSelectedPinLabel(FName & OutSelectedPinLabel) const
```

AST · строки 312–338

```
314 Если (CachedPinLabels.IsEmpty())
316   Возвращает false
319 Если ((SelectionMode == EPCGControlFlowSelectionMode::Integer && IsValuePresent(IntegerSelection)) || (SelectionMode == EPCGControlFlowSelectionMode::String && IsValuePresent(StringSelection)) || (SelectionMode == EPCGControlFlowSelectionMode::Enum && IsValuePresent(EnumSelection.Value)))
323   Объявляет — const int32 Index = GetSelectedOutputPinIndex();
325   Если (!CachedPinLabels.IsValidIndex(Index))
327     Возвращает false
330   Записывает в OutSelectedPinLabel значение CachedPinLabels[Index]
332 Иначе
334   Записывает в OutSelectedPinLabel значение PCGControlFlowConstants::DefaultPathPinLabel
337 Возвращает true
```

<a id="sym-565291"></a>

## UPCGSwitchSettings::CachePinLabels

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 340 · function

```
void UPCGSwitchSettings::CachePinLabels()
```

AST · строки 340–347

```
342 Вызывает CachedPinLabels.Empty()
343 Вызывает Algo::Transform(OutputPinProperties(), CachedPinLabels, [](const FPCGPinProperties& Property) { return Property.Label; })
```

<a id="sym-565292"></a>

## UPCGSwitchSettings::CachePinLabels::__anoncece7e830102

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 344 · function

```
UPCGSwitchSettings::CachePinLabels::__anoncece7e830102(const FPCGPinProperties& Property)
```

Лямбда AST · строки 344–346

```
343 Захват лямбды — []
345 Возвращает Property.Label
```

<a id="sym-565293"></a>

## UPCGSwitchSettings::CacheEnumValueToPinLabelsMapping

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 349 · function

```
void UPCGSwitchSettings::CacheEnumValueToPinLabelsMapping() const
```

AST · строки 349–373

```
351 Вызывает EnumValueToPinLabelMapping.Empty()
353 Если (SelectionMode != EPCGControlFlowSelectionMode::Enum)
355   Завершает вызов без значения
359 Цикл — for (int32 Index = 0; EnumSelection.Class && Index < EnumSelection.Class->NumEnums() - 1; ++Index)
361   Объявляет — bool bHidden = false;
362   Ветка препроцессора — #if WITH_EDITOR
364     Записывает в bHidden значение EnumSelection.Class->HasMetaData(TEXT("Hidden"), Index) || EnumSelection.Class->HasMetaData(TEXT("Spacer"), Index)
367   Если (!bHidden)
369     Объявляет — const FString EnumDisplayName = EnumSelection.Class->GetDisplayNameTextByIndex(Index).BuildSourceString();
370     Вызывает EnumValueToPinLabelMapping.Emplace( EnumSelection.Class->GetValueByIndex(Index), FName(EnumDisplayName))
```

<a id="sym-565294"></a>

## UPCGSwitchSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 375 · function

```
bool UPCGSwitchSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

AST · строки 375–405

```
377 Если (!InPin->IsOutputPin())
379   Возвращает Super::IsPinUsedByNodeExecution(InPin)
383 Если (IsSwitchDynamic())
385   Возвращает true
388 Если (CachedPinLabels.IsEmpty())
391   Возвращает true
394 Объявляет — const int SelectedPinIndex = GetSelectedOutputPinIndex();
395 Если (!CachedPinLabels.IsValidIndex(SelectedPinIndex))
397   Вызывает ensure(false)
398   Возвращает true
404 Возвращает InPin->Properties.Label == CachedPinLabels[SelectedPinIndex]
```

<a id="sym-565295"></a>

## FPCGSwitchElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGSwitch.cpp, строка 407 · function

```
bool FPCGSwitchElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 407–440

```
409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSwitchElement::ExecuteInternal)
411 Объявляет — const UPCGSwitchSettings* Settings = Context->GetInputSettings<UPCGSwitchSettings>();
412 Вызывает check(Settings)
414 Объявляет — FName SelectedPinLabel;
415 Если (!Settings->GetSelectedPinLabel(SelectedPinLabel))
417   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, LOCTEXT("ValueDoesNotExist", "Selected value is not a valid option."))
418   Возвращает true
422 Записывает в Context->OutputData значение PCGGather::GatherDataForPin(Context->InputData, PCGPinConstants::DefaultInputLabel, SelectedPinLabel)
425 Если (Context->Node)
427   Объявляет — const int NumOutputPins = Context->Node->GetOutputPins().Num();
428   Если (ensure(NumOutputPins > 0))
430     Объявляет — const int SelectedPinIndex = Settings->GetSelectedOutputPinIndex();
431     Если (ensure(SelectedPinIndex != INDEX_NONE))
433       Объявляет — const int AllPinsMask = (1 << NumOutputPins) - 1;
434       Записывает в Context->OutputData.InactiveOutputPinBitmask значение ~(1ULL << SelectedPinIndex) & AllPinsMask
439 Возвращает true
```

<a id="sym-565296"></a>

## UPCGWaitSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGWait.cpp, строка 11 · function

```
FPCGElementPtr UPCGWaitSettings::CreateElement() const
```

AST · строки 11–14

```
13 Возвращает MakeShared<FPCGWaitElement>()
```

<a id="sym-565297"></a>

## UPCGWaitSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGWait.cpp, строка 16 · function

```
TArray<FPCGPinProperties> UPCGWaitSettings::InputPinProperties() const
```

AST · строки 16–19

```
18 Возвращает {}
```

<a id="sym-565298"></a>

## UPCGWaitSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGWait.cpp, строка 21 · function

```
TArray<FPCGPinProperties> UPCGWaitSettings::OutputPinProperties() const
```

AST · строки 21–28

```
23 Объявляет — TArray<FPCGPinProperties> PinProperties;
24 Объявляет — FPCGPinProperties& DependencyPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true);
25 Записывает в DependencyPin.Usage значение EPCGPinUsage::DependencyOnly
27 Возвращает PinProperties
```

<a id="sym-565299"></a>

## FPCGWaitElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGWait.cpp, строка 30 · function

```
bool FPCGWaitElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 30–75

```
32 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWaitElement::Execute)
33 Вызывает check(InContext)
34 Объявляет — FPCGWaitContext* Context = static_cast<FPCGWaitContext*>(InContext);
35 Объявляет — const UPCGWaitSettings* Settings = Context->GetInputSettings<UPCGWaitSettings>();
36 Вызывает check(Settings)
38 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
39 Объявляет — const int64 CurrentEngineFrame = GFrameCounter;
40 Объявляет — const int64 CurrentRenderFrame = GFrameCounterRenderThread;
42 Если (!Context->bQueriedTimers)
44   Записывает в Context->StartTime значение CurrentTime
45   Записывает в Context->StartEngineFrame значение CurrentEngineFrame
46   Записывает в Context->StartRenderFrame значение CurrentRenderFrame
47   Записывает в Context->bQueriedTimers значение true
50 Объявляет — const bool bTimeDone = (CurrentTime - Context->StartTime) >= Settings->WaitTimeInSeconds;
51 Объявляет — const bool bEngineFramesDone = (CurrentEngineFrame - Context->StartEngineFrame) >= (uint64)Settings->WaitTimeInEngineFrames;
52 Объявляет — const bool bRenderFramesDone = (CurrentRenderFrame - Context->StartRenderFrame) >= (uint64)Settings->WaitTimeInRenderFrames;
54 Если ((Settings->bEndWaitWhenAllConditionsAreMet && bTimeDone && bEngineFramesDone && bRenderFramesDone) || (!Settings->bEndWaitWhenAllConditionsAreMet && (bTimeDone || bEngineFramesDone || bRenderFramesDone)))
57   Записывает в Context->OutputData значение Context->InputData
59   Возвращает true
61 Иначе
63   Записывает в Context->bIsPaused значение true
64   Вызывает FPCGModule::GetPCGModuleChecked().ExecuteNextTick([ContextHandle = Context->GetOrCreateHandle()]() { FPCGContext::FSharedContext<FPCGWaitContext> SharedContext(ContextHandle); if (FPCGWaitContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; } })
73   Возвращает false
```

<a id="sym-565300"></a>

## FPCGWaitElement::ExecuteInternal::__anon7b8129060102

Plugins/PCG/Source/PCG/Private/Elements/ControlFlow/PCGWait.cpp, строка 65 · function

```
FPCGWaitElement::ExecuteInternal::__anon7b8129060102()
```

Лямбда AST · строки 65–71

```
64 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
66 Объявляет — FPCGContext::FSharedContext<FPCGWaitContext> SharedContext(ContextHandle);
67 Если (FPCGWaitContext* ContextPtr = SharedContext.Get())
69   Записывает в ContextPtr->bIsPaused значение false
```

<a id="sym-565301"></a>

## UPCGReplaceDataByTagSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Data/PCGReplaceDataByTags.cpp, строка 18 · function

```
TArray<FPCGPinProperties> UPCGReplaceDataByTagSettings::InputPinProperties() const
```

AST · строки 18–25

```
20 Объявляет — TArray<FPCGPinProperties> PinProperties;
21 Вызывает PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any).SetRequiredPin()
22 Вызывает PinProperties.Emplace_GetRef(PCGReplaceDataByTags::Constants::ReplacementLabel).SetRequiredPin()
24 Возвращает PinProperties
```

<a id="sym-565302"></a>

## UPCGReplaceDataByTagSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Data/PCGReplaceDataByTags.cpp, строка 27 · function

```
TArray<FPCGPinProperties> UPCGReplaceDataByTagSettings::OutputPinProperties() const
```

AST · строки 27–33

```
29 Объявляет — TArray<FPCGPinProperties> PinProperties;
30 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
32 Возвращает PinProperties
```

<a id="sym-565303"></a>

## UPCGReplaceDataByTagSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/Data/PCGReplaceDataByTags.cpp, строка 35 · function

```
FPCGDataTypeIdentifier UPCGReplaceDataByTagSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

AST · строки 35–48

```
38 Если (InPin->IsOutputPin())
40   Объявляет — const FPCGDataTypeIdentifier InputTypeUnion = GetTypeUnionIDOfIncidentEdges(PCGPinConstants::DefaultInputLabel);
41   Объявляет — const FPCGDataTypeIdentifier ReplacementTypeUnion = GetTypeUnionIDOfIncidentEdges(PCGReplaceDataByTags::Constants::ReplacementLabel);
43   Объявляет — const FPCGDataTypeIdentifier FinalInputsUnion = (InputTypeUnion | ReplacementTypeUnion);
44   Возвращает FinalInputsUnion.IsValid() ? FinalInputsUnion : InPin->Properties.AllowedTypes
47 Возвращает InPin->Properties.AllowedTypes
```

<a id="sym-565304"></a>

## FPCGReplaceDataByTagElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Data/PCGReplaceDataByTags.cpp, строка 50 · function

```
bool FPCGReplaceDataByTagElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 50–127

```
52 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGReplaceDataByTagElement::Execute)
54 Вызывает check(Context)
56 Объявляет — const UPCGReplaceDataByTagSettings* Settings = Context->GetInputSettings<UPCGReplaceDataByTagSettings>();
57 Вызывает check(Settings)
59 Объявляет — TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
60 Объявляет — TArray<FPCGTaggedData> Replacements = Context->InputData.GetInputsByPin(PCGReplaceDataByTags::Constants::ReplacementLabel);
62 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
64 Объявляет — auto FindTag = [](const TSet<FString>& InTags, const FString& InTagToFind) -> FString { for(const FString& InTag : InTags) { // check for InTagToFind existence (either exactly the tag) or a Tag:Value. if (InTag == InTagToFind || InTag.StartsWith(InTagToFind + ":")) { return InTag; } } return FString(); };
78 Объявляет — TArray<FString> TagsFromSettings;
79 Перебор — for (const FString& Tag : Settings->Tags)
81   Вызывает TagsFromSettings.Append(PCGHelpers::GetStringArrayFromCommaSeparatedList(Tag))
85 Перебор — for (const FPCGTaggedData& Input : Inputs)
87   Объявляет — FPCGTaggedData& Output = Outputs.Add_GetRef(Input);
90   Перебор — for (const FPCGTaggedData& Replacement : Replacements)
92     Объявляет — bool bReplaceByThisData = false;
95     Если (TagsFromSettings.IsEmpty())
97       Записывает в bReplaceByThisData значение !Input.Tags.IsEmpty() && Replacement.Tags.Includes(Input.Tags)
100     Иначе
102       Записывает в bReplaceByThisData значение true
104       Перебор — for (const FString& Tag : TagsFromSettings)
106         Объявляет — FString TagFromInput = FindTag(Input.Tags, Tag);
107         Объявляет — FString TagFromReplacement = FindTag(Replacement.Tags, Tag);
110         Если (TagFromInput.IsEmpty() || TagFromInput != TagFromReplacement)
112           Записывает в bReplaceByThisData значение false
113           Выходит из ближайшего цикла или switch — break;
118     Если (bReplaceByThisData)
120       Записывает в Output значение Replacement
121       Выходит из ближайшего цикла или switch — break;
126 Возвращает true
```

<a id="sym-565305"></a>

## FPCGReplaceDataByTagElement::ExecuteInternal::__anon0509be520102

Plugins/PCG/Source/PCG/Private/Elements/Data/PCGReplaceDataByTags.cpp, строка 65 · function

```
FString FPCGReplaceDataByTagElement::ExecuteInternal::__anon0509be520102(const TSet<FString>& InTags, const FString& InTagToFind)
```

Лямбда AST · строки 65–76

```
64 Захват лямбды — []
66 Перебор — for(const FString& InTag : InTags)
69   Если (InTag == InTagToFind || InTag.StartsWith(InTagToFind + ":"))
71     Возвращает InTag
75 Возвращает FString()
```

<a id="sym-565306"></a>

## UPCGApplySplineToComponentSettings::UPCGApplySplineToComponentSettings

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGApplySplineToComponent.cpp, строка 21 · function

```
UPCGApplySplineToComponentSettings::UPCGApplySplineToComponentSettings()
```

Передаёт управление ComponentReferenceAttribute.SetAttributeName с аргументами PCGAddComponentConstants::ComponentReferenceAttribute. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает ComponentReferenceAttribute.SetAttributeName(PCGAddComponentConstants::ComponentReferenceAttribute)
```

<a id="sym-565307"></a>

## UPCGApplySplineToComponentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGApplySplineToComponent.cpp, строка 26 · function

```
TArray<FPCGPinProperties> UPCGApplySplineToComponentSettings::InputPinProperties() const
```

AST · строки 26–32

```
28 Объявляет — TArray<FPCGPinProperties> PinProperties;
29 Вызывает PinProperties.Emplace_GetRef(PCGApplySplineToComponentConstants::ComponentPinLabel, EPCGDataType::Param).SetRequiredPin()
30 Вызывает PinProperties.Emplace_GetRef(PCGApplySplineToComponentConstants::SplinePinLabel, EPCGDataType::Spline).SetRequiredPin()
31 Возвращает PinProperties
```

<a id="sym-565308"></a>

## UPCGApplySplineToComponentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGApplySplineToComponent.cpp, строка 34 · function

```
TArray<FPCGPinProperties> UPCGApplySplineToComponentSettings::OutputPinProperties() const
```

AST · строки 34–44

```
36 Объявляет — TArray<FPCGPinProperties> PinProperties;
37 Объявляет — FPCGPinProperties& DepPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any);
38 Ветка препроцессора — #if WITH_EDITOR
39   Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
41 Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
43 Возвращает PinProperties
```

<a id="sym-565309"></a>

## UPCGApplySplineToComponentSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGApplySplineToComponent.cpp, строка 46 · function

```
FPCGElementPtr UPCGApplySplineToComponentSettings::CreateElement() const
```

AST · строки 46–49

```
48 Возвращает MakeShared<FPCGApplySplineToComponentElement>()
```

<a id="sym-565310"></a>

## FPCGApplySplineToComponentElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGApplySplineToComponent.cpp, строка 51 · function

```
bool FPCGApplySplineToComponentElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 51–146

```
53 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGApplySplineToComponentElement::Execute)
54 Вызывает check(Context)
56 Объявляет — const UPCGApplySplineToComponentSettings* Settings = Context->GetInputSettings<UPCGApplySplineToComponentSettings>();
57 Вызывает check(Settings)
59 Объявляет — const TArray<FPCGTaggedData> ComponentReferenceInputs = Context->InputData.GetInputsByPin(PCGApplySplineToComponentConstants::ComponentPinLabel);
60 Объявляет — const TArray<FPCGTaggedData> SplineInputs = Context->InputData.GetInputsByPin(PCGApplySplineToComponentConstants::SplinePinLabel);
64 Объявляет — TArray<FSoftObjectPath> AllComponentPaths;
66 Цикл — for (int32 DataIndex = 0; DataIndex < ComponentReferenceInputs.Num(); ++DataIndex)
68   Объявляет — const UPCGData* Data = ComponentReferenceInputs[DataIndex].Data;
69   Если (!Data)
71     Переходит к следующей итерации — continue;
74   Объявляет — TArray<FSoftObjectPath> Paths;
75   Если (!PCGAttributeAccessorHelpers::ExtractAllValues(Data, Settings->ComponentReferenceAttribute, Paths, Context))
77     Переходит к следующей итерации — continue;
80   Если (Paths.Num() != 1 && ComponentReferenceInputs.Num() != 1)
82     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidComponentReferenceCardinality", "Number of entries in component reference data not expected - all attributes set should have a single entry or there should be a single attribute set."), Context)
83     Возвращает true
86   Вызывает AllComponentPaths.Append(MoveTemp(Paths))
89 Если (AllComponentPaths.IsEmpty())
92   Возвращает true
96 Объявляет — TArray<const UPCGSplineData*> AllSplineData;
97 Вызывает AllSplineData.Reserve(SplineInputs.Num())
99 Перебор — for (const FPCGTaggedData& TaggedData : SplineInputs)
101   Если (const UPCGSplineData* SplineData = Cast<const UPCGSplineData>(TaggedData.Data))
103     Вызывает AllSplineData.Add(SplineData)
107 Если (AllComponentPaths.Num() != AllSplineData.Num())
109   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("CardinalityMismatch", "Mismatch between component reference count ({0}) and spline data count ({1})."), AllComponentPaths.Num(), AllSplineData.Num()), Context)
110   Возвращает true
113 Ветка препроцессора — #if WITH_EDITOR
114   Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyToSplineComponentTransaction", "Applying PCG Data to Spline Components"), Context->ExecutionSource.Get() && Context->ExecutionSource->GetExecutionState().UseTransactions());
117 Объявляет — int32 UnresolvedCount = 0;
118 Цикл — for (int32 Index = 0; Index < AllComponentPaths.Num(); ++Index)
120   Объявляет — const FSoftObjectPath& ComponentPath = AllComponentPaths[Index];
122   Объявляет — UObject* ResolvedObject = ComponentPath.ResolveObject();
123   Если (!ResolvedObject)
125     Операция — ++UnresolvedCount
126     Переходит к следующей итерации — continue;
129   Объявляет — USplineComponent* SplineComponent = Cast<USplineComponent>(ResolvedObject);
130   Если (!SplineComponent)
132     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("NotASplineComponent", "Object at path '{0}' is not a USplineComponent and will be skipped."), FText::FromString(ComponentPath.ToString())), Context)
133     Переходит к следующей итерации — continue;
136   Вызывает SplineComponent->Modify()
137   Вызывает AllSplineData[Index]->ApplyTo(SplineComponent)
140 Если (!Settings->bSilenceWarningOnUnresolvedPath && UnresolvedCount > 0)
142   Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("UnresolvedPaths", "Encountered {0} empty or unloaded component path(s) that were skipped."), UnresolvedCount), Context)
145 Возвращает true
```

<a id="sym-565311"></a>

## PCGGetEditorCameras::Helpers::ViewportTypeToString

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorCameras.cpp, строка 37 · function

```
FString PCGGetEditorCameras::Helpers::ViewportTypeToString(ELevelViewportType InType)
```

AST · строки 37–51

```
39 Выбор ветви — switch (InType)
41   Ветка LVT_Perspective
41     Возвращает TEXT("Perspective")
42   Ветка LVT_OrthoXY
42     Возвращает TEXT("Top")
43   Ветка LVT_OrthoNegativeXY
43     Возвращает TEXT("Bottom")
44   Ветка LVT_OrthoNegativeYZ
44     Возвращает TEXT("Front")
45   Ветка LVT_OrthoYZ
45     Возвращает TEXT("Back")
46   Ветка LVT_OrthoNegativeXZ
46     Возвращает TEXT("Left")
47   Ветка LVT_OrthoXZ
47     Возвращает TEXT("Right")
48   Ветка LVT_OrthoFreelook
48     Возвращает TEXT("OrthoFreelook")
49   Ветка default
49     Возвращает TEXT("Unknown")
```

<a id="sym-565312"></a>

## UPCGGetEditorCamerasSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorCameras.cpp, строка 57 · function

```
FText UPCGGetEditorCamerasSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Get Editor Cameras". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает LOCTEXT("NodeTitle", "Get Editor Cameras")
```

<a id="sym-565313"></a>

## UPCGGetEditorCamerasSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorCameras.cpp, строка 62 · function

```
FText UPCGGetEditorCamerasSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Produces one point per editor viewport camera.\n" "Perspective viewports appear first.\n" "Each point carries camera attributes:\n" "IsPerspective, ViewportType, FOV, OrthoZoom, NearClipPlane, FarClipPlaneOverride.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–69

```
64 Возвращает LOCTEXT("NodeTooltip", "Produces one point per editor viewport camera.\n" "Perspective viewports appear first.\n" "Each point carries camera attributes:\n" "IsPerspective, ViewportType, FOV, OrthoZoom, NearClipPlane, FarClipPlaneOverride.")
```

<a id="sym-565314"></a>

## UPCGGetEditorCamerasSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorCameras.cpp, строка 72 · function

```
TArray<FPCGPinProperties> UPCGGetEditorCamerasSettings::OutputPinProperties() const
```

AST · строки 72–77

```
74 Объявляет — TArray<FPCGPinProperties> PinProperties;
75 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point)
76 Возвращает PinProperties
```

<a id="sym-565315"></a>

## UPCGGetEditorCamerasSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorCameras.cpp, строка 79 · function

```
FPCGElementPtr UPCGGetEditorCamerasSettings::CreateElement() const
```

AST · строки 79–82

```
81 Возвращает MakeShared<FPCGGetEditorCamerasElement>()
```

<a id="sym-565316"></a>

## FPCGGetEditorCamerasElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorCameras.cpp, строка 84 · function

```
bool FPCGGetEditorCamerasElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 84–194

```
86 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetEditorCamerasElement::Execute)
87 Вызывает check(Context)
89 Ветка препроцессора — #if WITH_EDITOR
90   Если (!GEditor)
92     Вызывает PCGE_LOG(Warning, GraphAndLog, LOCTEXT("NoEditor", "GEditor is not available; no data will be produced."))
93     Возвращает true
97   Объявляет — TArray<FEditorViewportClient*> PerspectiveClients;
98   Объявляет — TArray<FEditorViewportClient*> OrthoClients;
100   Перебор — for (FEditorViewportClient* Client : GEditor->GetAllViewportClients())
102     Если (!Client || !Client->IsVisible() || !Client->IsLevelEditorClient())
104       Переходит к следующей итерации — continue;
107     Если (Client->IsPerspective())
109       Вызывает PerspectiveClients.Add(Client)
111     Иначе
113       Вызывает OrthoClients.Add(Client)
117   Если (PerspectiveClients.IsEmpty() && OrthoClients.IsEmpty())
119     Вызывает PCGE_LOG(Verbose, LogOnly, LOCTEXT("NoViewports", "No visible viewport clients found."))
120     Возвращает true
123   Объявляет — const int32 TotalCount = PerspectiveClients.Num() + OrthoClients.Num();
125   Объявляет — UPCGBasePointData* PointData = FPCGContext::NewPointData_AnyThread(Context);
126   Вызывает PointData->SetNumPoints(TotalCount)
127   Вызывает PointData->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::Seed | EPCGPointNativeProperties::MetadataEntry)
129   Объявляет — TPCGValueRange<FTransform> TransformRange = PointData->GetTransformValueRange(/*bAllocate=*/false);
130   Объявляет — TPCGValueRange<int32> SeedRange = PointData->GetSeedValueRange(/*bAllocate=*/false);
131   Объявляет — TPCGValueRange<int64> MetadataEntryRange = PointData->GetMetadataEntryValueRange(/*bAllocate=*/false);
133   Объявляет — UPCGMetadata* Metadata = PointData->MutableMetadata();
134   Вызывает check(Metadata)
136   Объявляет — using namespace PCGGetEditorCameras::Constants;
138   Объявляет — FPCGMetadataAttribute<bool>* IsPerspectiveAttribute = Metadata->FindOrCreateAttribute<bool>(IsPerspectiveName, false, /*bAllowsInterpolation=*/false);
139   Объявляет — FPCGMetadataAttribute<FString>* ViewportTypeAttribute = Metadata->FindOrCreateAttribute<FString>(ViewportTypeName, FString(), /*bAllowsInterpolation=*/false);
140   Объявляет — FPCGMetadataAttribute<bool>* IsActiveAttribute = Metadata->FindOrCreateAttribute<bool>(IsActiveName, false, /*bAllowsInterpolation=*/false);
141   Объявляет — FPCGMetadataAttribute<float>* FOVAttribute = Metadata->FindOrCreateAttribute<float> (FOVName, 0.f, /*bAllowsInterpolation=*/true);
142   Объявляет — FPCGMetadataAttribute<float>* OrthoZoomAttribute = Metadata->FindOrCreateAttribute<float> (OrthoZoomName, 0.f, /*bAllowsInterpolation=*/true);
143   Объявляет — FPCGMetadataAttribute<float>* NearClipAttribute = Metadata->FindOrCreateAttribute<float> (NearClipPlaneName, 0.f, /*bAllowsInterpolation=*/true);
144   Объявляет — FPCGMetadataAttribute<float>* FarClipAttribute = Metadata->FindOrCreateAttribute<float> (FarClipPlaneOverrideName, -1.f, /*bAllowsInterpolation=*/true);
146   Объявляет — auto AddViewportPoint = [&TransformRange, &SeedRange, &MetadataEntryRange, Metadata, IsPerspectiveAttribute, ViewportTypeAttribute, IsActiveAttribute, FOVAttribute, OrthoZoomAttribute, NearClipAttribute, FarClipAttribute](FEditorViewportClient* Client, int32 PointIndex) { const FVector Location = Client->GetViewLocation(); const FRotator Rotation = Client->GetViewRotation(); TransformRange[PointIndex] = FTransform(Rotation, Location); SeedRange[PointIndex] = PCGHelpers::ComputeSeedFromPosition(Location); const PCGMetadataEntryKey Entry = Metadata->AddEntry(); MetadataEntryRange[PointIndex] = Entry; const bool bIsPerspective = Client->IsPerspective(); IsPerspectiveAttribute->SetValue(Entry, bIsPerspective); ViewportTypeAttribute->SetValue(Entry, PCGGetEditorCameras::Helpers::ViewportTypeToString(Client->GetViewportType())); const bool bIsLastActive = (Client == GLastKeyLevelEditingViewportClient); IsActiveAttribute->SetValue(Entry, bIsLastActive); if (bIsPerspective) { FOVAttribute->SetValue(Entry, Client->ViewFOV); } else { OrthoZoomAttribute->SetValue(Entry, Client->GetOrthoZoom()); } NearClipAttribute->SetValue(Entry, Client->GetNearClipPlane()); FarClipAttribute->SetValue(Entry, Client->GetFarClipPlaneOverride()); };
176   Объявляет — int32 PointIndex = 0;
177   Перебор — for (FEditorViewportClient* Client : PerspectiveClients)
179     Вызывает AddViewportPoint(Client, PointIndex++)
182   Перебор — for (FEditorViewportClient* Client : OrthoClients)
184     Вызывает AddViewportPoint(Client, PointIndex++)
187   Записывает в Context->OutputData.TaggedData.Emplace_GetRef().Data значение PointData
189   Ветка препроцессора — #else // WITH_EDITOR
190     Вызывает PCGE_LOG(Warning, GraphAndLog, LOCTEXT("NotAvailableAtRuntime", "Get Editor Cameras is only available in editor builds."))
193 Возвращает true
```

<a id="sym-565317"></a>

## FPCGGetEditorCamerasElement::ExecuteInternal::__anond68826e20102

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorCameras.cpp, строка 147 · function

```
FPCGGetEditorCamerasElement::ExecuteInternal::__anond68826e20102(FEditorViewportClient* Client, int32 PointIndex)
```

Лямбда AST · строки 147–174

```
146 Захват лямбды — [&TransformRange, &SeedRange, &MetadataEntryRange, Metadata, IsPerspectiveAttribute, ViewportTypeAttribute, IsActiveAttribute, FOVAttribute, OrthoZoomAttribute, NearClipAttribute, FarClipAttribute]
148 Объявляет — const FVector Location = Client->GetViewLocation();
149 Объявляет — const FRotator Rotation = Client->GetViewRotation();
151 Записывает в TransformRange[PointIndex] значение FTransform(Rotation, Location)
152 Записывает в SeedRange[PointIndex] значение PCGHelpers::ComputeSeedFromPosition(Location)
153 Объявляет — const PCGMetadataEntryKey Entry = Metadata->AddEntry();
154 Записывает в MetadataEntryRange[PointIndex] значение Entry
156 Объявляет — const bool bIsPerspective = Client->IsPerspective();
157 Вызывает IsPerspectiveAttribute->SetValue(Entry, bIsPerspective)
158 Вызывает ViewportTypeAttribute->SetValue(Entry, PCGGetEditorCameras::Helpers::ViewportTypeToString(Client->GetViewportType()))
160 Объявляет — const bool bIsLastActive = (Client == GLastKeyLevelEditingViewportClient);
161 Вызывает IsActiveAttribute->SetValue(Entry, bIsLastActive)
163 Если (bIsPerspective)
165   Вызывает FOVAttribute->SetValue(Entry, Client->ViewFOV)
167 Иначе
169   Вызывает OrthoZoomAttribute->SetValue(Entry, Client->GetOrthoZoom())
172 Вызывает NearClipAttribute->SetValue(Entry, Client->GetNearClipPlane())
173 Вызывает FarClipAttribute->SetValue(Entry, Client->GetFarClipPlaneOverride())
```

<a id="sym-565318"></a>

## UPCGGetEditorSelectionSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorSelection.cpp, строка 19 · function

```
FPCGElementPtr UPCGGetEditorSelectionSettings::CreateElement() const
```

AST · строки 19–22

```
21 Возвращает MakeShared<FPCGGetEditorSelectionElement>()
```

<a id="sym-565319"></a>

## FPCGGetEditorSelectionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGGetEditorSelection.cpp, строка 24 · function

```
bool FPCGGetEditorSelectionElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 24–91

```
26 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetEditorSelectionElement::Execute)
27 Вызывает check(Context)
29 Объявляет — const UPCGGetEditorSelectionSettings* Settings = Context->GetInputSettings<UPCGGetEditorSelectionSettings>();
30 Вызывает check(Settings)
32 Ветка препроцессора — #if WITH_EDITOR
33   Если (!GEditor)
35     Вызывает PCGE_LOG(Warning, GraphAndLog, LOCTEXT("NoEditor", "GEditor is not available; no data will be produced."))
36     Возвращает true
39   Объявляет — TArray<AActor*> SelectedActors;
40   Если (USelection* Selection = GEditor->GetSelectedActors())
42     Вызывает Selection->GetSelectedObjects<AActor>(SelectedActors)
45   Если (SelectedActors.IsEmpty())
47     Вызывает PCGE_LOG(Verbose, LogOnly, LOCTEXT("NoActorsSelected", "No actors are currently selected."))
48     Возвращает true
52   Объявляет — UPCGBasePointData* PointData = nullptr;
53   Объявляет — bool bAnyAttributeNameWasSanitized = false;
55   Перебор — for (AActor* Actor : SelectedActors)
57     Если (!Actor)
59       Переходит к следующей итерации — continue;
62     Если (!PointData)
64       Записывает в PointData значение FPCGContext::NewPointData_AnyThread(Context)
67     Объявляет — bool bAttributeNameWasSanitized = false;
68     Вызывает PointData->AddSinglePointFromActor(Actor, &bAttributeNameWasSanitized)
69     Обновляет bAnyAttributeNameWasSanitized операцией |= с bAttributeNameWasSanitized
72   Если (!PointData)
74     Вызывает PCGE_LOG(Warning, GraphAndLog, LOCTEXT("OnlyInvalidActors", "All selected actors were invalid, will not produce any data."))
75     Возвращает true
78   Если (bAnyAttributeNameWasSanitized && !Settings->bSilenceSanitizedAttributeNameWarnings)
80     Вызывает PCGE_LOG(Warning, GraphAndLog, LOCTEXT("TagAttributeNamesSanitized", "One or more tag names contained invalid characters and were sanitized when creating the corresponding attributes."))
83   Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
84   Записывает в TaggedData.Data значение PointData
86   Ветка препроцессора — #else // WITH_EDITOR
87     Вызывает PCGE_LOG(Warning, GraphAndLog, LOCTEXT("NotAvailableAtRuntime", "Get Data From Selection is only available in editor builds."))
90 Возвращает true
```

<a id="sym-565320"></a>

## UPCGRemoveActorsFromWorldSettings::UPCGRemoveActorsFromWorldSettings

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 23 · function

```
UPCGRemoveActorsFromWorldSettings::UPCGRemoveActorsFromWorldSettings()
```

Передаёт управление ActorReferenceAttribute.SetAttributeName с аргументами PCGPointDataConstants::ActorReferenceAttribute. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает ActorReferenceAttribute.SetAttributeName(PCGPointDataConstants::ActorReferenceAttribute)
```

<a id="sym-565321"></a>

## UPCGRemoveActorsFromWorldSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 29 · function

```
FText UPCGRemoveActorsFromWorldSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Remove Actors From World". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает LOCTEXT("NodeTitle", "Remove Actors From World")
```

<a id="sym-565322"></a>

## UPCGRemoveActorsFromWorldSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 34 · function

```
FText UPCGRemoveActorsFromWorldSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Removes actors from the world based on actor references stored in the input point data or param data.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("NodeTooltip", "Removes actors from the world based on actor references stored in the input point data or param data.")
```

<a id="sym-565323"></a>

## UPCGRemoveActorsFromWorldSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 40 · function

```
TArray<FPCGPinProperties> UPCGRemoveActorsFromWorldSettings::InputPinProperties() const
```

AST · строки 40–46

```
42 Объявляет — TArray<FPCGPinProperties> PinProperties;
43 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::PointOrParam);
44 Вызывает InputPin.SetRequiredPin()
45 Возвращает PinProperties
```

<a id="sym-565324"></a>

## UPCGRemoveActorsFromWorldSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 48 · function

```
TArray<FPCGPinProperties> UPCGRemoveActorsFromWorldSettings::OutputPinProperties() const
```

AST · строки 48–58

```
50 Объявляет — TArray<FPCGPinProperties> PinProperties;
51 Объявляет — FPCGPinProperties& DepPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any);
52 Ветка препроцессора — #if WITH_EDITOR
53   Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
55 Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
57 Возвращает PinProperties
```

<a id="sym-565325"></a>

## UPCGRemoveActorsFromWorldSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 60 · function

```
FPCGElementPtr UPCGRemoveActorsFromWorldSettings::CreateElement() const
```

AST · строки 60–63

```
62 Возвращает MakeShared<FPCGRemoveActorsFromWorldElement>()
```

<a id="sym-565326"></a>

## FPCGRemoveActorsFromWorldElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 65 · function

```
bool FPCGRemoveActorsFromWorldElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 65–151

```
67 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRemoveActorsFromWorldElement::ExecuteInternal)
69 Объявляет — const UPCGRemoveActorsFromWorldSettings* Settings = Context->GetInputSettings<UPCGRemoveActorsFromWorldSettings>();
70 Вызывает check(Settings)
73 Объявляет — UWorld* World = nullptr;
74 Если (const IPCGGraphExecutionSource* ExecutionSource = Context->ExecutionSource.Get())
76   Записывает в World значение ExecutionSource->GetExecutionState().GetWorld()
79 Если (!IsValid(World))
81   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoWorldContext", "No valid world context available."), Context)
82   Возвращает true
85 Объявляет — const TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
87 Объявляет — TArray<TSoftObjectPtr<AActor>> ActorsToRemove;
89 Перебор — for (const FPCGTaggedData& Input : Inputs)
91   Объявляет — const UPCGData* InputData = Input.Data;
92   Если (!InputData)
94     Переходит к следующей итерации — continue;
97   Объявляет — const FPCGAttributePropertyInputSelector ActorRefSelector = Settings->ActorReferenceAttribute.CopyAndFixLast(InputData);
98   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputData, ActorRefSelector);
99   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InputData, ActorRefSelector);
101   Если (!Accessor.IsValid() || !Keys.IsValid())
103     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(ActorRefSelector, Context)
104     Переходит к следующей итерации — continue;
107   Объявляет — const int32 NumEntries = Keys->GetNum();
108   Если (NumEntries == 0)
110     Переходит к следующей итерации — continue;
113   Объявляет — auto GatherActors = [&ActorsToRemove, Context, Settings](const TArrayView<FSoftObjectPath>& ActorPaths, int Start, int Range) { for (const FSoftObjectPath& ActorPath : ActorPaths) { if (ActorPath.IsNull()) { continue; } AActor* Actor = TSoftObjectPtr<AActor>(ActorPath).Get(); if (!IsValid(Actor)) { if (!Settings->bSilenceActorNotFoundWarnings) { PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("ActorNotFound", "Could not find actor '{0}' in the world. It may not be loaded or may have already been removed."), FText::FromString(ActorPath.ToString())), Context); } continue; } ActorsToRemove.Emplace(Actor); } };
136   Если (!PCGMetadataElementCommon::ApplyOnAccessorRange<FSoftObjectPath>(*Keys, *Accessor, GatherActors, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
138     Вызывает PCGLog::Metadata::LogFailToGetAttributeError<FString>(ActorRefSelector, Accessor.Get(), Context)
142 Если (!ActorsToRemove.IsEmpty())
144   Ветка препроцессора — #if WITH_EDITOR
145     Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveActorsFromPCG", "Removing actors from PCG"), Context->ExecutionSource->GetExecutionState().UseTransactions());
147   Вызывает UPCGActorHelpers::DeleteActors(World, ActorsToRemove)
150 Возвращает true
```

<a id="sym-565327"></a>

## FPCGRemoveActorsFromWorldElement::ExecuteInternal::__anon1b8dd8550102

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGRemoveActorsFromWorld.cpp, строка 114 · function

```
FPCGRemoveActorsFromWorldElement::ExecuteInternal::__anon1b8dd8550102(const TArrayView<FSoftObjectPath>& ActorPaths, int Start, int Range)
```

Лямбда AST · строки 114–134

```
113 Захват лямбды — [&ActorsToRemove, Context, Settings]
115 Перебор — for (const FSoftObjectPath& ActorPath : ActorPaths)
117   Если (ActorPath.IsNull())
119     Переходит к следующей итерации — continue;
122   Объявляет — AActor* Actor = TSoftObjectPtr<AActor>(ActorPath).Get();
123   Если (!IsValid(Actor))
125     Если (!Settings->bSilenceActorNotFoundWarnings)
127       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("ActorNotFound", "Could not find actor '{0}' in the world. It may not be loaded or may have already been removed."), FText::FromString(ActorPath.ToString())), Context)
129     Переходит к следующей итерации — continue;
132   Вызывает ActorsToRemove.Emplace(Actor)
```

<a id="sym-565328"></a>

## UPCGTeleportSettings::UPCGTeleportSettings

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGTeleportElement.cpp, строка 23 · function

```
UPCGTeleportSettings::UPCGTeleportSettings()
```

Передаёт управление TransformAttribute.SetPointProperty с аргументами EPCGPointProperties::Transform. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает TransformAttribute.SetPointProperty(EPCGPointProperties::Transform)
```

<a id="sym-565329"></a>

## UPCGTeleportSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGTeleportElement.cpp, строка 28 · function

```
TArray<FPCGPinProperties> UPCGTeleportSettings::InputPinProperties() const
```

AST · строки 28–33

```
30 Объявляет — TArray<FPCGPinProperties> PinProperties;
31 Вызывает PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point | EPCGDataType::Param).SetRequiredPin()
32 Возвращает PinProperties
```

<a id="sym-565330"></a>

## UPCGTeleportSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGTeleportElement.cpp, строка 35 · function

```
TArray<FPCGPinProperties> UPCGTeleportSettings::OutputPinProperties() const
```

AST · строки 35–45

```
37 Объявляет — TArray<FPCGPinProperties> PinProperties;
38 Объявляет — FPCGPinProperties& DepPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any);
39 Ветка препроцессора — #if WITH_EDITOR
40   Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
42 Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
44 Возвращает PinProperties
```

<a id="sym-565331"></a>

## UPCGTeleportSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGTeleportElement.cpp, строка 47 · function

```
FPCGElementPtr UPCGTeleportSettings::CreateElement() const
```

AST · строки 47–50

```
49 Возвращает MakeShared<FPCGTeleportElement>()
```

<a id="sym-565332"></a>

## FPCGTeleportElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Editor/PCGTeleportElement.cpp, строка 52 · function

```
bool FPCGTeleportElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 52–183

```
54 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTeleportElement::Execute)
55 Вызывает check(Context)
57 Объявляет — const UPCGTeleportSettings* Settings = Context->GetInputSettings<UPCGTeleportSettings>();
58 Вызывает check(Settings)
60 Объявляет — const TArray<FPCGTaggedData> InputTaggedData = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
63 Операция — struct FObjectTransformAccessors { TUniquePtr<const IPCGAttributeAccessor> TransformAccessor; TUniquePtr<const IPCGAttributeAccessorKeys> TransformKeys; TUniquePtr<const IPCGAttributeAccessor> ObjectAccessor; TUniquePtr<const IPCGAttributeAccessorKeys> ObjectKeys; }
71 Объявляет — TArray<FObjectTransformAccessors> ObjectTransformAccessors;
72 Вызывает ObjectTransformAccessors.Reserve(InputTaggedData.Num())
74 Цикл — for (int32 DataIndex = 0; DataIndex < InputTaggedData.Num(); ++DataIndex)
76   Объявляет — FObjectTransformAccessors DataAccessors;
78   Объявляет — const UPCGData* Data = InputTaggedData[DataIndex].Data;
79   Если (!Data)
81     Переходит к следующей итерации — continue;
86   Объявляет — const FPCGAttributePropertyInputSelector FixedSelector = Settings->TransformAttribute.CopyAndFixLast(Data);
87   Записывает в DataAccessors.TransformAccessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(Data, FixedSelector)
88   Записывает в DataAccessors.TransformKeys значение PCGAttributeAccessorHelpers::CreateConstKeys(Data, FixedSelector)
90   Если (!DataAccessors.TransformAccessor.IsValid() || !DataAccessors.TransformKeys.IsValid())
92     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("TransformAttributeNotFound", "Transform attribute '{0}' not found on input data at index {1}."), FText::FromName(FixedSelector.GetName()), DataIndex))
93     Переходит к следующей итерации — continue;
99   Объявляет — const FPCGAttributePropertyInputSelector FixedSelector = Settings->ObjectReferenceAttribute.CopyAndFixLast(Data);
100   Записывает в DataAccessors.ObjectAccessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(Data, FixedSelector)
101   Записывает в DataAccessors.ObjectKeys значение PCGAttributeAccessorHelpers::CreateConstKeys(Data, FixedSelector)
103   Если (!DataAccessors.ObjectAccessor.IsValid() || !DataAccessors.ObjectKeys.IsValid())
105     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("ObjectReferenceAttributeNotFound", "Object reference attribute '{0}' not found on input data at index {1}."), FText::FromName(FixedSelector.GetName()), DataIndex))
106     Переходит к следующей итерации — continue;
110   Вызывает ObjectTransformAccessors.Add(MoveTemp(DataAccessors))
113 Объявляет — TArray<FSoftObjectPath> ObjectPaths;
114 Объявляет — TArray<FTransform> ObjectTransforms;
116 Ветка препроцессора — #if WITH_EDITOR
117   Объявляет — FScopedTransaction Transaction(LOCTEXT("TeleportActorsTransaction", "Teleporting actors using PCG"), Context->ExecutionSource.Get() && Context->ExecutionSource->GetExecutionState().UseTransactions());
120 Перебор — for(FObjectTransformAccessors& ObjectTransformAccessor : ObjectTransformAccessors)
122   Вызывает check(ObjectTransformAccessor.TransformAccessor.IsValid() && ObjectTransformAccessor.TransformKeys.IsValid() && ObjectTransformAccessor.ObjectAccessor.IsValid() && ObjectTransformAccessor.ObjectKeys.IsValid())
125   Вызывает ObjectPaths.Reset()
126   Если (!PCGAttributeAccessorHelpers::ExtractAllValues(ObjectTransformAccessor.ObjectAccessor.Get(), ObjectTransformAccessor.ObjectKeys.Get(), ObjectPaths))
128     Переходит к следующей итерации — continue;
131   Вызывает ObjectTransforms.Reset()
132   Если (!PCGAttributeAccessorHelpers::ExtractAllValues(ObjectTransformAccessor.TransformAccessor.Get(), ObjectTransformAccessor.TransformKeys.Get(), ObjectTransforms))
134     Переходит к следующей итерации — continue;
138   Если (ObjectPaths.Num() != ObjectTransforms.Num())
140     Вызывает PCGE_LOG(Error, GraphAndLog, LOCTEXT("InvalidPathToTransformCardinality", "Expected the same number of paths as transforms. This data will be skipped."))
141     Переходит к следующей итерации — continue;
145   Объявляет — int32 EmptyOrNotLoadedCount = 0;
147   Цикл — for (int32 ElementIndex = 0; ElementIndex < ObjectPaths.Num(); ++ElementIndex)
149     Объявляет — const FSoftObjectPath& ObjectPath = ObjectPaths[ElementIndex];
150     Объявляет — const FTransform& ObjectTransform = ObjectTransforms[ElementIndex];
152     Объявляет — UObject* ResolvedObject = ObjectPath.ResolveObject();
153     Если (!ResolvedObject)
155       Операция — ++EmptyOrNotLoadedCount
156       Переходит к следующей итерации — continue;
159     Если (AActor* Actor = Cast<AActor>(ResolvedObject))
161       Вызывает Actor->Modify()
162       Вызывает Actor->SetActorTransform(ObjectTransform, /*bSweep=*/false, /*OutSweepHitResult=*/nullptr, ETeleportType::TeleportPhysics)
164     Иначе
164       Если (USceneComponent* SceneComponent = Cast<USceneComponent>(ResolvedObject))
166         Вызывает SceneComponent->Modify()
167         Вызывает SceneComponent->SetWorldTransform(ObjectTransform, /*bSweep=*/false, /*OutSweepHitResult=*/nullptr, ETeleportType::TeleportPhysics)
169       Иначе
171         Вызывает PCGE_LOG(Warning, GraphAndLog, FText::Format(LOCTEXT("ObjectNotActorOrComponent", "Object at path '{0}' is neither an Actor nor a SceneComponent and cannot be teleported."), FText::FromString(ObjectPath.ToString())))
176   Если (!Settings->bSilenceWarningOnUnresolvedPath && EmptyOrNotLoadedCount > 0)
178     Вызывает PCGE_LOG(Warning, GraphAndLog, FText::Format(LOCTEXT("UnresolvedObjectPaths", "Encountered '{0}' empty or unloaded object paths, that were skipped."), EmptyOrNotLoadedCount))
182 Возвращает true
```

<a id="sym-565333"></a>

## UPCGDuplicateCrossSectionsSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGDuplicateCrossSections.cpp, строка 19 · function

```
void UPCGDuplicateCrossSectionsSettings::PostLoad()
```

AST · строки 19–30

```
21 Вызывает Super::PostLoad()
23 Ветка препроцессора — #if WITH_EDITOR
24   Если (GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::ExtraOutputAttributesOnDataDomainPCG)
27     Записывает в bExtraOutputAttributesOnDataDomain значение false
```

<a id="sym-565334"></a>

## UPCGDuplicateCrossSectionsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGDuplicateCrossSections.cpp, строка 33 · function

```
FName UPCGDuplicateCrossSectionsSettings::GetDefaultNodeName() const
```

AST · строки 33–36

```
35 Возвращает FName(TEXT("DuplicateCrossSections"))
```

<a id="sym-565335"></a>

## UPCGDuplicateCrossSectionsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGDuplicateCrossSections.cpp, строка 38 · function

```
FText UPCGDuplicateCrossSectionsSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Duplicate Cross-Sections". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает LOCTEXT("NodeTitle", "Duplicate Cross-Sections")
```

<a id="sym-565336"></a>

## UPCGDuplicateCrossSectionsSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGDuplicateCrossSections.cpp, строка 44 · function

```
FPCGElementPtr UPCGDuplicateCrossSectionsSettings::CreateElement() const
```

AST · строки 44–47

```
46 Возвращает MakeShared<FPCGDuplicateCrossSectionsElement>()
```

<a id="sym-565337"></a>

## UPCGDuplicateCrossSectionsSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGDuplicateCrossSections.cpp, строка 49 · function

```
TArray<FPCGPinProperties> UPCGDuplicateCrossSectionsSettings::InputPinProperties() const
```

AST · строки 49–62

```
51 Объявляет — TArray<FPCGPinProperties> Result;
52 Объявляет — FPCGPinProperties& InputPin = Result.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Spline);
53 Вызывает InputPin.SetRequiredPin()
55 Если (bModuleInfoAsInput)
57   Объявляет — FPCGPinProperties& ModuleInfoPin = Result.Emplace_GetRef(PCGSubdivisionBase::Constants::ModulesInfoPinLabel, EPCGDataType::Param);
58   Вызывает ModuleInfoPin.SetRequiredPin()
61 Возвращает Result
```

<a id="sym-565338"></a>

## UPCGDuplicateCrossSectionsSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGDuplicateCrossSections.cpp, строка 64 · function

```
TArray<FPCGPinProperties> UPCGDuplicateCrossSectionsSettings::OutputPinProperties() const
```

AST · строки 64–70

```
66 Объявляет — TArray<FPCGPinProperties> Result;
67 Вызывает Result.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Spline)
69 Возвращает Result
```

<a id="sym-565339"></a>

## FPCGDuplicateCrossSectionsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGDuplicateCrossSections.cpp, строка 72 · function

```
bool FPCGDuplicateCrossSectionsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 72–237

```
74 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDuplicateCrossSectionsElement::Execute)
76 Вызывает check(InContext)
78 Объявляет — const UPCGDuplicateCrossSectionsSettings* Settings = InContext->GetInputSettings<UPCGDuplicateCrossSectionsSettings>();
79 Вызывает check(Settings)
81 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
82 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
84 Объявляет — const UPCGParamData* ModuleInfoParamData = nullptr;
85 Объявляет — PCGSubdivisionBase::FModuleInfoMap ModulesInfo = GetModulesInfoMap(InContext, Settings, ModuleInfoParamData);
87 Объявляет — const bool bMatchAndSetAttributes = Settings->bForwardAttributesFromModulesInfo && ModuleInfoParamData;
89 Перебор — for (const FPCGTaggedData& Input : Inputs)
91   Объявляет — const UPCGSplineData* InputSplineData = Cast<const UPCGSplineData>(Input.Data);
93   Если (!InputSplineData)
95     Переходит к следующей итерации — continue;
98   Объявляет — const TArray<FInterpCurvePointVector>& ControlPoints = InputSplineData->SplineStruct.GetSplinePointsPosition().Points;
99   Если (ControlPoints.Num() < 2)
101     Переходит к следующей итерации — continue;
104   Объявляет — FVector ExtrudeVector = Settings->ExtrudeVector;
106   Объявляет — auto GetValueFromAttribute = [InputSplineData, InContext]<typename T>(const FPCGAttributePropertyInputSelector& InSelector, T& OutValue) -> bool { const FPCGAttributePropertyInputSelector Selector = InSelector.CopyAndFixLast(InputSplineData); const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputSplineData, Selector); const TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InputSplineData, Selector); if (!Accessor || !Keys) { PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext); return false; } if (!Accessor->Get(OutValue, *Keys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)) { PCGLog::Metadata::LogFailToGetAttributeError<T>(Selector, Accessor.Get(), InContext); return false; } return true; };
126   Если (Settings->bExtrudeVectorAsAttribute && !GetValueFromAttribute(Settings->ExtrudeVectorAttribute, ExtrudeVector))
128     Переходит к следующей итерации — continue;
131   Объявляет — const double ExtrudeLength = ExtrudeVector.Length();
132   Если (FMath::IsNearlyZero(ExtrudeLength))
134     Переходит к следующей итерации — continue;
138   Объявляет — int32 AdditionalSeed = 0;
139   Если (Settings->bUseSeedAttribute)
141     Объявляет — const FPCGAttributePropertyInputSelector Selector = Settings->SeedAttribute.CopyAndFixLast(InputSplineData);
142     Объявляет — TUniquePtr<const IPCGAttributeAccessor> SeedAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputSplineData, Selector);
143     Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> SeedAccessorKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InputSplineData, Selector);
145     Если (!SeedAccessor || !SeedAccessorKeys)
147       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext)
150     Иначе
150       Если (!SeedAccessor->Get(AdditionalSeed, *SeedAccessorKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
152         Вызывает PCGLog::Metadata::LogFailToGetAttributeError<int32>(Selector, SeedAccessor.Get(), InContext)
156   Объявляет — const FVector ExtrudeDirection = ExtrudeVector / ExtrudeLength;
158   Объявляет — double MinSize = 0.0;
159   Объявляет — PCGGrammar::FTokenizedGrammar TokenizedGrammar = GetTokenizedGrammar(InContext, InputSplineData, Settings, ModulesInfo, MinSize);
161   Если (!TokenizedGrammar.IsValid())
163     Переходит к следующей итерации — continue;
166   Объявляет — TArray<PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>> Instances;
167   Объявляет — double RemainingLength = 0.0;
168   Объявляет — const bool bHeightSubdivideSuccess = PCGSubdivisionBase::Subdivide(*TokenizedGrammar.ModuleGrammar, ExtrudeLength, Instances, RemainingLength, InContext, AdditionalSeed);
170   Если (!bHeightSubdivideSuccess)
172     Если (!Settings->bSilenceGrammarDoesNotFitErrors)
174       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("GrammarDoesNotFit", "Grammar does not fit for this segment."), InContext)
177     Переходит к следующей итерации — continue;
180   Объявляет — FVector CurrentDisplacement = FVector::ZeroVector;
181   Объявляет — int32 SplineIndex = 0;
183   Перебор — for (const PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>& Instance : Instances)
185     Объявляет — const FName Symbol = Instance.Module->Descriptor->Symbol;
186     Объявляет — const FPCGSubdivisionSubmodule& CurrentBlock = ModulesInfo[Symbol];
187     Объявляет — const FVector Size = ExtrudeDirection * CurrentBlock.Size * (FVector::OneVector + Instance.ExtraScale);
189     Объявляет — FPCGSplineStruct NewSpline = InputSplineData->SplineStruct;
190     Вызывает NewSpline.Transform.AddToTranslation(CurrentDisplacement)
192     Объявляет — UPCGSplineData* NewSplineData = FPCGContext::NewObject_AnyThread<UPCGSplineData>(InContext);
193     Вызывает NewSplineData->Initialize(NewSpline)
194     Вызывает NewSplineData->InitializeFromData(InputSplineData)
196     Вызывает check(NewSplineData->MutableMetadata())
198     Объявляет — FPCGMetadataDomain* MetadataDomain = Settings->bExtraOutputAttributesOnDataDomain ? NewSplineData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Data) : NewSplineData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Elements);
202     Вызывает check(MetadataDomain)
204     Вызывает MetadataDomain->FindOrCreateAttribute<FName>(Settings->SymbolAttributeName, Symbol, false, false)
206     Если (!bMatchAndSetAttributes && Settings->bOutputDebugColorAttribute)
208       Вызывает MetadataDomain->FindOrCreateAttribute<FVector4>(Settings->DebugColorAttributeName, FVector4(CurrentBlock.DebugColor, 1.0), false, false)
211     Если (Settings->bOutputSizeAttribute)
213       Вызывает MetadataDomain->FindOrCreateAttribute<FVector>(Settings->SizeAttributeName, Size, false, false)
216     Если (!bMatchAndSetAttributes && Settings->bOutputScalableAttribute)
218       Вызывает MetadataDomain->FindOrCreateAttribute<bool>(Settings->ScalableAttributeName, CurrentBlock.bScalable, false, false)
221     Если (Settings->bOutputSplineIndexAttribute)
223       Вызывает MetadataDomain->FindOrCreateAttribute<int32>(Settings->SplineIndexAttributeName, SplineIndex++, false, false)
226     Записывает в Outputs.Add_GetRef(Input).Data значение NewSplineData
227     Обновляет CurrentDisplacement операцией += с Size
231 Если (bMatchAndSetAttributes)
233   Вызывает MatchAndSetAttributes(Inputs, Outputs, ModuleInfoParamData, Settings, Settings->bExtraOutputAttributesOnDataDomain ? PCGMetadataDomainID::Data : PCGMetadataDomainID::Elements)
236 Возвращает true
```

<a id="sym-565340"></a>

## UPCGPrintGrammarSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGPrintGrammar.cpp, строка 19 · function

```
TArray<FPCGPinProperties> UPCGPrintGrammarSettings::OutputPinProperties() const
```

AST · строки 19–24

```
21 Объявляет — TArray<FPCGPinProperties> PinProperties;
22 Вызывает PinProperties.Emplace(PCGPrintGrammarConstants::OutputLabel, EPCGDataType::Param)
23 Возвращает PinProperties
```

<a id="sym-565341"></a>

## UPCGPrintGrammarSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGPrintGrammar.cpp, строка 26 · function

```
FPCGElementPtr UPCGPrintGrammarSettings::CreateElement() const
```

AST · строки 26–29

```
28 Возвращает MakeShared<FPCGPrintGrammarElement>()
```

<a id="sym-565342"></a>

## FPCGPrintGrammarElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGPrintGrammar.cpp, строка 31 · function

```
bool FPCGPrintGrammarElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 31–132

```
33 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPrintGrammarElement::Execute)
35 Объявляет — const UPCGPrintGrammarSettings* Settings = Context->GetInputSettings<UPCGPrintGrammarSettings>();
37 Объявляет — FPCGGrammarResult Result = PCGGrammar::Parse(Settings->Grammar);
39 Объявляет — TStringBuilder<0> Description;
41 Перебор — for (const FPCGGrammarResult::FLog& Log : Result.GetLogs())
43   Выбор ветви — switch (Log.Verbosity)
45     Ветка FPCGGrammarResult::ELogType::Log
46       Вызывает UE_LOGF(LogPCG, Log, "%ls", *Log.Message.ToString())
47       Выходит из ближайшего цикла или switch — break;
48     Ветка FPCGGrammarResult::ELogType::Warning
49       Вызывает PCGLog::LogWarningOnGraph(Log.Message, Context)
50       Выходит из ближайшего цикла или switch — break;
51     Ветка FPCGGrammarResult::ELogType::Error
52       Вызывает PCGLog::LogErrorOnGraph(Log.Message, Context)
53       Выходит из ближайшего цикла или switch — break;
54     Ветка default
55       Вызывает checkNoEntry()
56       Выходит из ближайшего цикла или switch — break;
60 Если (!Result.bSuccess)
62   Возвращает true
65 Объявляет — auto PrintDescriptor = [&Description](const PCGGrammar::FModuleDescriptor& Descriptor, auto&& PrintRecurse) -> void { Description.Append("Module["); switch (Descriptor.Type) { case PCGGrammar::EModuleType::Root: Description.Append("Root"); break; case PCGGrammar::EModuleType::Literal: Description.Append("Literal: "); Description.Append(Descriptor.Symbol.ToString()); Description.Append(" Weight: "); Description.Append(FString::FromInt(Descriptor.Weight)); break; case PCGGrammar::EModuleType::Sequence: Description.Append("Sequence"); break; case PCGGrammar::EModuleType::Stochastic: Description.Append("Stochastic"); break; case PCGGrammar::EModuleType::Priority: Description.Append("Priority"); break; } Description.Append("] - Repetitions: "); if (Descriptor.Repetitions == PCGGrammar::InfiniteRepetition) { Description.Append("0 or more"); } else if(Descriptor.Repetitions == PCGGrammar::AtLeastOneRepetition) { Description.Append("1 or more"); } else { Description.Append(FString::FromInt(Descriptor.Repetitions)); } Description.Append("\n"); for (const PCGGrammar::FModuleDescriptor& Submodule : Descriptor.Submodules) { PrintRecurse(Submodule, PrintRecurse); } };
111 Вызывает PrintDescriptor(Result.Root, PrintDescriptor)
113 Объявляет — FPCGTaggedData& OutData = Context->OutputData.TaggedData.Emplace_GetRef();
115 Объявляет — const UPCGParamData* OutParamData = NewObject<UPCGParamData>();
116 Объявляет — UPCGMetadata* Metadata = OutParamData->Metadata;
117 Вызывает check(OutParamData && Metadata)
119 Записывает в OutData.Data значение OutParamData
121 Если (FPCGMetadataAttribute<FString>* Attribute = Metadata->CreateAttribute(PCGPrintGrammarConstants::OutputLabel, FString(), false, true))
123   Вызывает Attribute->SetValue(0, Description)
125 Иначе
127   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("CreateAttributeFailed", "Couldn't create new attribute for the description."), Context)
128   Возвращает true
131 Возвращает true
```

<a id="sym-565343"></a>

## FPCGPrintGrammarElement::ExecuteInternal::__anonebac2c930102

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGPrintGrammar.cpp, строка 66 · function

```
void FPCGPrintGrammarElement::ExecuteInternal::__anonebac2c930102(const PCGGrammar::FModuleDescriptor& Descriptor, auto&& PrintRecurse)
```

Лямбда AST · строки 66–109

```
65 Захват лямбды — [&Description]
67 Вызывает Description.Append("Module[")
68 Выбор ветви — switch (Descriptor.Type)
70   Ветка PCGGrammar::EModuleType::Root
71     Вызывает Description.Append("Root")
72     Выходит из ближайшего цикла или switch — break;
73   Ветка PCGGrammar::EModuleType::Literal
74     Вызывает Description.Append("Literal: ")
75     Вызывает Description.Append(Descriptor.Symbol.ToString())
76     Вызывает Description.Append(" Weight: ")
77     Вызывает Description.Append(FString::FromInt(Descriptor.Weight))
78     Выходит из ближайшего цикла или switch — break;
79   Ветка PCGGrammar::EModuleType::Sequence
80     Вызывает Description.Append("Sequence")
81     Выходит из ближайшего цикла или switch — break;
82   Ветка PCGGrammar::EModuleType::Stochastic
83     Вызывает Description.Append("Stochastic")
84     Выходит из ближайшего цикла или switch — break;
85   Ветка PCGGrammar::EModuleType::Priority
86     Вызывает Description.Append("Priority")
87     Выходит из ближайшего цикла или switch — break;
90 Вызывает Description.Append("] - Repetitions: ")
91 Если (Descriptor.Repetitions == PCGGrammar::InfiniteRepetition)
93   Вызывает Description.Append("0 or more")
95 Иначе
95   Если (Descriptor.Repetitions == PCGGrammar::AtLeastOneRepetition)
97     Вызывает Description.Append("1 or more")
99   Иначе
101     Вызывает Description.Append(FString::FromInt(Descriptor.Repetitions))
103 Вызывает Description.Append("\n")
105 Перебор — for (const PCGGrammar::FModuleDescriptor& Submodule : Descriptor.Submodules)
107   Вызывает PrintRecurse(Submodule, PrintRecurse)
```

<a id="sym-565344"></a>

## PCGSelectGrammar::FGrammarSizePair::FGrammarSizePair

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 34 · function

```
PCGSelectGrammar::FGrammarSizePair::FGrammarSizePair(const FString & InGrammar,double InSize)
```

AST · строки 34–37

```
35 Инициализирует — : Grammar(InGrammar) , Size(InSize)
37 Пустое тело функции.
```

<a id="sym-565345"></a>

## PCGSelectGrammar::__anon8628ca860102

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 50 · function

```
PCGSelectGrammar::__anon8628ca860102()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает true
```

<a id="sym-565346"></a>

## PCGSelectGrammar::__anon8628ca860202

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 53 · function

```
PCGSelectGrammar::__anon8628ca860202()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает PCG::Private::MetadataTraits<T>::Equal(LHS, RHS)
```

<a id="sym-565347"></a>

## PCGSelectGrammar::__anon8628ca860302

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 65 · function

```
PCGSelectGrammar::__anon8628ca860302()
```

Лямбда AST · строки 65–65

```
65 Захват лямбды — []
65 Возвращает PCG::Private::MetadataTraits<T>::Greater(Value, Start) && PCG::Private::MetadataTraits<T>::Less(Value, End)
```

<a id="sym-565348"></a>

## PCGSelectGrammar::__anon8628ca860402

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 67 · function

```
PCGSelectGrammar::__anon8628ca860402()
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает PCG::Private::MetadataTraits<T>::GreaterOrEqual(Value, Start) && PCG::Private::MetadataTraits<T>::LessOrEqual(Value, End)
```

<a id="sym-565349"></a>

## UPCGSelectGrammarSettings::UPCGSelectGrammarSettings

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 71 · function

```
UPCGSelectGrammarSettings::UPCGSelectGrammarSettings()
```

AST · строки 71–75

```
73 Вызывает ComparedValueAttribute.Update(PCGSelectGrammar::Constants::ComparedValueAttributeString)
74 Вызывает OutputGrammarAttribute.SetAttributeName(PCGSelectGrammar::Constants::OutputGrammarAttributeName)
```

<a id="sym-565350"></a>

## UPCGSelectGrammarSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 78 · function

```
FName UPCGSelectGrammarSettings::GetDefaultNodeName() const
```

AST · строки 78–81

```
80 Возвращает FName(TEXT("SelectGrammar"))
```

<a id="sym-565351"></a>

## UPCGSelectGrammarSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 83 · function

```
FText UPCGSelectGrammarSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Select Grammar". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает LOCTEXT("NodeTitle", "Select Grammar")
```

<a id="sym-565352"></a>

## UPCGSelectGrammarSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 88 · function

```
FText UPCGSelectGrammarSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Select a grammar by comparing an input attribute against a provided criteria.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает LOCTEXT("NodeTooltip", "Select a grammar by comparing an input attribute against a provided criteria.")
```

<a id="sym-565353"></a>

## UPCGSelectGrammarSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 94 · function

```
FPCGElementPtr UPCGSelectGrammarSettings::CreateElement() const
```

AST · строки 94–97

```
96 Возвращает MakeShared<FPCGSelectGrammarElement>()
```

<a id="sym-565354"></a>

## UPCGSelectGrammarSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 99 · function

```
void UPCGSelectGrammarSettings::PostLoad()
```

AST · строки 99–119

```
101 Вызывает Super::PostLoad()
103 Ветка препроцессора — #if WITH_EDITOR
104   Если (!Criteria.IsEmpty())
106     Перебор — for (FPCGSelectGrammarCriterion& Criterion : Criteria)
108       Если (Criterion.Comparator == EPCGSelectGrammarComparator::BinaryOps)
110         Записывает в Criterion.Comparator значение EPCGSelectGrammarComparator::Select
112       Иначе
112         Если (Criterion.Comparator == EPCGSelectGrammarComparator::TernaryOps)
114           Записывает в Criterion.Comparator значение EPCGSelectGrammarComparator::RangeExclusive
```

<a id="sym-565355"></a>

## UPCGSelectGrammarSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 121 · function

```
TArray<FPCGPinProperties> UPCGSelectGrammarSettings::InputPinProperties() const
```

AST · строки 121–141

```
123 Объявляет — TArray<FPCGPinProperties> PinProperties;
125 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, FPCGDataTypeIdentifier::Construct(FPCGDataTypeInfoPoint::AsId(), FPCGDataTypeInfoSpline::AsId()));
126 Вызывает InputPin.SetRequiredPin()
127 Ветка препроцессора — #if WITH_EDITOR
128   Записывает в InputPin.Tooltip значение LOCTEXT("InputPinTooltip", "A grammar will be selected based on criteria for all points.")
131 Если (bCriteriaAsInput)
133   Объявляет — FPCGPinProperties& CriteriaPin = PinProperties.Emplace_GetRef(PCGSelectGrammar::Constants::CriteriaDataPinLabel, EPCGDataType::Param, false, false);
134   Вызывает CriteriaPin.SetRequiredPin()
135   Ветка препроцессора — #if WITH_EDITOR
136     Записывает в CriteriaPin.Tooltip значение LOCTEXT("CriteriaPinTooltip", "Criteria to compare against an input value for conditionally selecting a grammar. Will be evaluated in sequential order.")
140 Возвращает PinProperties
```

<a id="sym-565356"></a>

## UPCGSelectGrammarSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 143 · function

```
TArray<FPCGPinProperties> UPCGSelectGrammarSettings::OutputPinProperties() const
```

AST · строки 143–149

```
145 Объявляет — TArray<FPCGPinProperties> PinProperties;
146 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, FPCGDataTypeIdentifier::Construct(FPCGDataTypeInfoPoint::AsId(), FPCGDataTypeInfoSpline::AsId()))
148 Возвращает PinProperties
```

<a id="sym-565357"></a>

## FPCGSelectGrammarElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 151 · function

```
bool FPCGSelectGrammarElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 151–410

```
153 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSelectGrammarElement::Execute)
155 Объявляет — const UPCGSelectGrammarSettings* Settings = InContext->GetInputSettings<UPCGSelectGrammarSettings>();
156 Вызывает check(Settings)
158 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
159 Объявляет — const TArray<FPCGTaggedData> CriteriaDataInputs = InContext->InputData.GetInputsByPin(PCGSelectGrammar::Constants::CriteriaDataPinLabel);
161 Если (Inputs.IsEmpty())
163   Возвращает true
166 Объявляет — TArray<FPCGSelectGrammarCriterion> Criteria = Settings->bCriteriaAsInput ? TArray<FPCGSelectGrammarCriterion>{} : Settings->Criteria;
167 Если (Settings->bCriteriaAsInput && !CriteriaDataInputs.IsEmpty())
169   Если (CriteriaDataInputs.Num() != 1)
171     Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGSelectGrammar::Constants::CriteriaDataPinLabel, InContext)
175   Если (const UPCGParamData* CriteriaParamData = Cast<UPCGParamData>(CriteriaDataInputs[0].Data))
177     Вызывает check(CriteriaParamData->Metadata)
179     Объявляет — const FPCGSelectGrammarCriteriaAttributeNames& CriteriaAttributeNames = Settings->bRemapCriteriaAttributeNames ? Settings->CriteriaAttributeNames : FPCGSelectGrammarCriteriaAttributeNames();
185     Объявляет — TMap<FName, TTuple<FName, bool>> PropertyNameMapping;
186     Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSelectGrammarCriterion, Key), {CriteriaAttributeNames.KeyAttributeName, /*bCanBeDefaulted=*/true})
187     Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSelectGrammarCriterion, FirstValue), {CriteriaAttributeNames.FirstValueAttributeName, /*bCanBeDefaulted=*/true})
188     Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSelectGrammarCriterion, Comparator), {CriteriaAttributeNames.ComparatorAttributeName, /*bCanBeDefaulted=*/true})
189     Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSelectGrammarCriterion, SecondValue), {CriteriaAttributeNames.SecondValueAttributeName, /*bCanBeDefaulted=*/true})
190     Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSelectGrammarCriterion, Grammar), {CriteriaAttributeNames.GrammarAttributeName, /*bCanBeDefaulted=*/true})
192     Записывает в Criteria значение PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs<FPCGSelectGrammarCriterion>(CriteriaParamData, &PropertyNameMapping, InContext)
194   Иначе
196     Вызывает PCGLog::InputOutput::LogTypedDataNotFoundWarning(EPCGDataType::Param, PCGSelectGrammar::Constants::CriteriaDataPinLabel, InContext)
197     Возвращает true
202 Если (Criteria.IsEmpty())
204   Записывает в InContext->OutputData значение InContext->InputData
205   Возвращает true
209 Объявляет — int32 NumSelectCriteria = 0;
211 Перебор — for (const FPCGSelectGrammarCriterion& Criterion : Criteria)
213   Выбор ветви — switch (Criterion.Comparator)
215     Ветка EPCGSelectGrammarComparator::Select
217       Операция — ++NumSelectCriteria
219       Выходит из ближайшего цикла или switch — break;
221     Ветка EPCGSelectGrammarComparator::RangeExclusive
222     Ветка EPCGSelectGrammarComparator::RangeInclusive
224       Если (Criterion.FirstValue > Criterion.SecondValue)
226         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidCriteriaRange", "Criteria range is inverted for criterion with Key->Grammar: '{0}'->'{1}'"), FText::FromName(Criterion.Key), FText::FromString(Criterion.Grammar)), InContext)
227         Возвращает true
230       Выходит из ближайшего цикла или switch — break;
232     Ветка default
233       Выходит из ближайшего цикла или switch — break;
238 Объявляет — const bool bBypassCriteria = NumSelectCriteria == Criteria.Num();
241 Объявляет — TMap<FName, TArray<FPCGSelectGrammarCriterion, TInlineAllocator<16>>> CriteriaMap;
242 Перебор — for (FPCGSelectGrammarCriterion& Criterion : Criteria)
244   Если (!CriteriaMap.Contains(Criterion.Key))
246     Вызывает CriteriaMap.Emplace(Criterion.Key, {})
249   Вызывает CriteriaMap[Criterion.Key].Emplace(std::move(Criterion))
252 Перебор — for (const TTuple<FName, TArray<FPCGSelectGrammarCriterion, TInlineAllocator<16>>>& Tuple : CriteriaMap)
254   Объявляет — const int32 SelectionCount = Algo::CountIf(Tuple.Get<1>(), [](const FPCGSelectGrammarCriterion& InCriterion) { return InCriterion.Comparator == EPCGSelectGrammarComparator::Select; });
255   Если (SelectionCount > 1)
257     Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("MultipleSelectSameCriteria", "Multiple 'Select' comparators found on the criteria with same key: {0}"), FText::FromName(Tuple.Get<0>())), InContext)
261 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
262 Перебор — for (const FPCGTaggedData& Input : Inputs)
264   Объявляет — const UPCGData* InputData = Input.Data;
265   Если (!InputData || (!InputData->IsA<UPCGBasePointData>() && !InputData->IsA<UPCGSplineData>()))
267     Переходит к следующей итерации — continue;
270   Объявляет — FPCGAttributePropertyInputSelector KeySelector = Settings->KeyAttribute.CopyAndFixLast(InputData);
271   Объявляет — TUniquePtr<const IPCGAttributeAccessor> InputKeyAccessor;
272   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> InputKeys;
274   Если (Settings->bKeyAsAttribute)
276     Записывает в InputKeyAccessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(InputData, KeySelector)
277     Записывает в InputKeys значение PCGAttributeAccessorHelpers::CreateConstKeys(InputData, KeySelector)
279   Иначе
281     Записывает в InputKeyAccessor значение MakeUnique<const FPCGConstantValueAccessor<FName>>(Settings->Key)
283     Записывает в InputKeys значение MakeUnique<FPCGAttributeAccessorKeysSingleObjectPtr<void>>()
286   Если (!InputKeyAccessor || !InputKeys)
288     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(KeySelector, InContext)
289     Переходит к следующей итерации — continue;
292   Объявляет — UPCGData* OutputData = InputData->DuplicateData(InContext);
293   Записывает в Outputs.Emplace_GetRef(Input).Data значение OutputData
295   Объявляет — FPCGAttributePropertyOutputSelector OutputGrammarSelector = Settings->OutputGrammarAttribute.CopyAndFixSource(&KeySelector);
296   Объявляет — FPCGMetadataDomain* MetadataDomain = OutputData->MutableMetadata()->GetMetadataDomainFromSelector(OutputGrammarSelector);
297   Объявляет — FPCGMetadataAttribute<FString>* OutputAttribute = MetadataDomain->FindOrCreateAttribute(OutputGrammarSelector.GetName(), FString{}, /*bAllowsInterpolation=*/false);
298   Объявляет — TUniquePtr<IPCGAttributeAccessor> WriteGrammarAccessor = PCGAttributeAccessorHelpers::CreateAccessor(OutputAttribute, MetadataDomain);
299   Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> OutputKeys = PCGAttributeAccessorHelpers::CreateKeys(OutputData, OutputGrammarSelector);
300   Если (!WriteGrammarAccessor || !OutputKeys)
302     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(OutputGrammarSelector, InContext)
303     Переходит к следующей итерации — continue;
306   Объявляет — auto ProcessWithoutCriteria = [&WriteGrammarAccessor, &OutputKeys, &CriteriaMap, bPassThroughKey = Settings->bCopyKeyForUnselectedGrammar](const TArrayView<FName>& KeyValues, int32 Start, int32 Range) { TArray<FString, TInlineAllocator<PCGMetadataElementCommon::DefaultChunkSize>> Grammars; Grammars.SetNum(Range); // Iterate through this chunk of points and evaluate the selection criteria for each point for (int32 i = 0; i < Range; ++i) { const FName& Key = KeyValues[i]; if (!CriteriaMap.Contains(Key) || CriteriaMap[Key].IsEmpty()) { continue; } Grammars[i] = CriteriaMap[Key][0].Grammar; } WriteGrammarAccessor->SetRange<FString>(Grammars, Start, *OutputKeys); };
326   Объявляет — auto ProcessWithCriteria = [&WriteGrammarAccessor, &OutputKeys, &CriteriaMap, bPassThroughKey = Settings->bCopyKeyForUnselectedGrammar](const TArrayView<FName>& KeyValues, const TArrayView<double>& CompareValues, int32 Start, int32 Range) { TArray<FString, TInlineAllocator<PCGMetadataElementCommon::DefaultChunkSize>> Grammars; Grammars.SetNum(Range); // Iterate through this chunk of points and evaluate the selection criteria for each point for (int32 i = 0; i < Range; ++i) { bool bFoundGrammar = false; const FName& Key = KeyValues[i]; if (!CriteriaMap.Contains(Key) || CriteriaMap[Key].IsEmpty()) { continue; } const TArray<FPCGSelectGrammarCriterion, TInlineAllocator<16>>& CriteriaForThisKey = CriteriaMap[Key]; for (const FPCGSelectGrammarCriterion& Criterion : CriteriaForThisKey) { check(Key == Criterion.Key); // Find the comparison function based on the enum selection const uint16 EnumIndex = static_cast<uint16>(Criterion.Comparator); if (EnumIndex < PCGSelectGrammar::Constants::TernaryEnumIndex) // Binary comparison { // Convert enum index to static function array index const uint16 CompIndex = EnumIndex - PCGSelectGrammar::Constants::BinaryEnumIndex; check(CompIndex < std::size(PCGSelectGrammar::BinaryCompare<double>)) if (PCGSelectGrammar::BinaryCompare<double>[CompIndex](CompareValues[i], Criterion.FirstValue)) { bFoundGrammar = true; Grammars[i] = Criterion.Grammar; break; } } else // Ternary comparison { const uint16 CompIndex = EnumIndex - PCGSelectGrammar::Constants::TernaryEnumIndex; check(CompIndex < std::size(PCGSelectGrammar::TernaryCompare<double>)) if (PCGSelectGrammar::TernaryCompare<double>[CompIndex](CompareValues[i], Criterion.FirstValue, Criterion.SecondValue)) { bFoundGrammar = true; Grammars[i] = Criterion.Grammar; break; } } } if (bPassThroughKey && !bFoundGrammar) { Grammars[i] = KeyValues[i].ToString(); } } WriteGrammarAccessor->SetRange<FString>(Grammars, Start, *OutputKeys); };
383   Если (bBypassCriteria)
385     Вызывает PCGMetadataElementCommon::ApplyOnAccessorRange<FName>(*InputKeys, *InputKeyAccessor, ProcessWithoutCriteria)
387   Иначе
389     Объявляет — FPCGAttributePropertyInputSelector ComparedValueSelector = Settings->ComparedValueAttribute.CopyAndFixLast(InputData);
390     Объявляет — TUniquePtr<const IPCGAttributeAccessor> ComparedValuesAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputData, ComparedValueSelector);
391     Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> ComparedValuesKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InputData, ComparedValueSelector);
393     Если (!ComparedValuesAccessor || !ComparedValuesKeys)
395       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(ComparedValueSelector, InContext)
396       Переходит к следующей итерации — continue;
400     Объявляет — TStaticArray<const IPCGAttributeAccessor*, 2> Accessors = {InputKeyAccessor.Get(), ComparedValuesAccessor.Get()};
401     Объявляет — TStaticArray<const IPCGAttributeAccessorKeys*, 2> Keys = {InputKeys.Get(), ComparedValuesKeys.Get()};
404     Объявляет — const int32 Count = OutputKeys->GetNum();
405     Вызывает PCGMetadataElementCommon::ApplyOnMultiAccessorsRange<FName, double>(Keys, Accessors, ProcessWithCriteria, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible, PCGMetadataElementCommon::DefaultChunkSize, Count)
409 Возвращает true
```

<a id="sym-565358"></a>

## FPCGSelectGrammarElement::ExecuteInternal::__anon8628ca860502

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 254 · function

```
FPCGSelectGrammarElement::ExecuteInternal::__anon8628ca860502(const FPCGSelectGrammarCriterion& InCriterion)
```

Лямбда AST · строки 254–254

```
254 Захват лямбды — []
254 Возвращает InCriterion.Comparator == EPCGSelectGrammarComparator::Select
```

<a id="sym-565359"></a>

## FPCGSelectGrammarElement::ExecuteInternal::__anon8628ca860602

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 307 · function

```
FPCGSelectGrammarElement::ExecuteInternal::__anon8628ca860602(const TArrayView<FName>& KeyValues, int32 Start, int32 Range)
```

Лямбда AST · строки 307–324

```
306 Захват лямбды — [&WriteGrammarAccessor, &OutputKeys, &CriteriaMap, bPassThroughKey = Settings->bCopyKeyForUnselectedGrammar]
308 Объявляет — TArray<FString, TInlineAllocator<PCGMetadataElementCommon::DefaultChunkSize>> Grammars;
309 Вызывает Grammars.SetNum(Range)
312 Цикл — for (int32 i = 0; i < Range; ++i)
314   Объявляет — const FName& Key = KeyValues[i];
315   Если (!CriteriaMap.Contains(Key) || CriteriaMap[Key].IsEmpty())
317     Переходит к следующей итерации — continue;
320   Записывает в Grammars[i] значение CriteriaMap[Key][0].Grammar
323 Вызывает WriteGrammarAccessor->SetRange<FString>(Grammars, Start, *OutputKeys)
```

<a id="sym-565360"></a>

## FPCGSelectGrammarElement::ExecuteInternal::__anon8628ca860702

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSelectGrammar.cpp, строка 327 · function

```
FPCGSelectGrammarElement::ExecuteInternal::__anon8628ca860702(const TArrayView<FName>& KeyValues, const TArrayView<double>& CompareValues, int32 Start, int32 Range)
```

Лямбда AST с фрагментами · строки 327–381

```
326 Захват лямбды — [&WriteGrammarAccessor, &OutputKeys, &CriteriaMap, bPassThroughKey = Settings->bCopyKeyForUnselectedGrammar]
328 Объявляет — TArray<FString, TInlineAllocator<PCGMetadataElementCommon::DefaultChunkSize>> Grammars;
329 Вызывает Grammars.SetNum(Range)
332 Цикл — for (int32 i = 0; i < Range; ++i)
334   Объявляет — bool bFoundGrammar = false;
336   Объявляет — const FName& Key = KeyValues[i];
337   Если (!CriteriaMap.Contains(Key) || CriteriaMap[Key].IsEmpty())
339     Переходит к следующей итерации — continue;
342   Объявляет — const TArray<FPCGSelectGrammarCriterion, TInlineAllocator<16>>& CriteriaForThisKey = CriteriaMap[Key];
343   Перебор — for (const FPCGSelectGrammarCriterion& Criterion : CriteriaForThisKey)
345     Вызывает check(Key == Criterion.Key)
348     Объявляет — const uint16 EnumIndex = static_cast<uint16>(Criterion.Comparator);
349     Если (EnumIndex < PCGSelectGrammar::Constants::TernaryEnumIndex)
352       Объявляет — const uint16 CompIndex = EnumIndex - PCGSelectGrammar::Constants::BinaryEnumIndex;
353       Вызывает check(CompIndex < std::size(PCGSelectGrammar::BinaryCompare<double>))
354       Если (PCGSelectGrammar::BinaryCompare<double>[CompIndex](CompareValues[i], Criterion.FirstValue))
356         Записывает в bFoundGrammar значение true
357         Записывает в Grammars[i] значение Criterion.Grammar
358         Выходит из ближайшего цикла или switch — break;
361     Иначе
363       Объявляет — const uint16 CompIndex = EnumIndex - PCGSelectGrammar::Constants::TernaryEnumIndex;
364       Вызывает check(CompIndex < std::size(PCGSelectGrammar::TernaryCompare<double>))
365       Если (PCGSelectGrammar::TernaryCompare<double>[CompIndex](CompareValues[i], Criterion.FirstValue, Criterion.SecondValue))
367         Записывает в bFoundGrammar значение true
368         Записывает в Grammars[i] значение Criterion.Grammar
369         Выходит из ближайшего цикла или switch — break;
374   Если (bPassThroughKey && !bFoundGrammar)
376     Записывает в Grammars[i] значение KeyValues[i].ToString()
380 Вызывает WriteGrammarAccessor->SetRange<FString>(Grammars, Start, *OutputKeys)
```

<a id="sym-565361"></a>

## PCGSplineToSegment::CreateAttributeWithLog

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 26 · function

```
FPCGMetadataAttribute<T> * PCGSplineToSegment::CreateAttributeWithLog(const FName AttributeName,const bool bAllowInterpolation,UPCGMetadata * Metadata,FPCGContext * Context,T DefaultValue=PCG::Private::MetadataTraits<T>::ZeroValue ())
```

AST · строки 26–35

```
28 Объявляет — FPCGMetadataAttribute<T>* Attribute = Metadata->FindOrCreateAttribute<T>(AttributeName, DefaultValue, bAllowInterpolation, false);
29 Если (!Attribute)
31   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("FailCreateAttribute", "Failed to create attribute {0}."), FText::FromName(AttributeName)), Context)
34 Возвращает Attribute
```

<a id="sym-565362"></a>

## UPCGSplineToSegmentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 39 · function

```
FName UPCGSplineToSegmentSettings::GetDefaultNodeName() const
```

AST · строки 39–42

```
41 Возвращает FName(TEXT("SplineToSegment"))
```

<a id="sym-565363"></a>

## UPCGSplineToSegmentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 44 · function

```
FText UPCGSplineToSegmentSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Spline to Segment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает LOCTEXT("NodeTitle", "Spline to Segment")
```

<a id="sym-565364"></a>

## UPCGSplineToSegmentSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 49 · function

```
FText UPCGSplineToSegmentSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Take a spline as input and create a point data, with each point being a segment defined by 2 connected control points.\n" "The point position will be in the middle of those 2 control points, and the extents of the point will be half the difference between those 2 control points.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–53

```
51 Возвращает LOCTEXT("NodeTooltip", "Take a spline as input and create a point data, with each point being a segment defined by 2 connected control points.\n" "The point position will be in the middle of those 2 control points, and the extents of the point will be half the difference between those 2 control points.")
```

<a id="sym-565365"></a>

## UPCGSplineToSegmentSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 56 · function

```
FPCGElementPtr UPCGSplineToSegmentSettings::CreateElement() const
```

AST · строки 56–59

```
58 Возвращает MakeShared<FPCGSplineToSegmentElement>()
```

<a id="sym-565366"></a>

## UPCGSplineToSegmentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 61 · function

```
TArray<FPCGPinProperties> UPCGSplineToSegmentSettings::InputPinProperties() const
```

AST · строки 61–68

```
63 Объявляет — TArray<FPCGPinProperties> Result;
64 Объявляет — FPCGPinProperties& InputPin = Result.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Spline);
65 Вызывает InputPin.SetRequiredPin()
67 Возвращает Result
```

<a id="sym-565367"></a>

## UPCGSplineToSegmentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 70 · function

```
TArray<FPCGPinProperties> UPCGSplineToSegmentSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-565368"></a>

## FPCGSplineToSegmentElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 75 · function

```
bool FPCGSplineToSegmentElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 75–257

```
77 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSegmentSplineElement::Execute)
79 Вызывает check(InContext)
81 Объявляет — const UPCGSplineToSegmentSettings* Settings = InContext->GetInputSettings<UPCGSplineToSegmentSettings>();
82 Вызывает check(Settings)
84 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
85 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
87 Перебор — for (const FPCGTaggedData& Input : Inputs)
89   Объявляет — const UPCGSplineData* InputSplineData = Cast<const UPCGSplineData>(Input.Data);
91   Если (!InputSplineData)
93     Переходит к следующей итерации — continue;
96   Объявляет — UPCGBasePointData* OutputPointData = FPCGContext::NewPointData_AnyThread(InContext);
97   Вызывает OutputPointData->InitializeFromData(InputSplineData)
99   Объявляет — const int32 NumSegments = InputSplineData->GetNumSegments();
100   Если (NumSegments < 1)
103     Записывает в Outputs.Emplace_GetRef(Input).Data значение OutputPointData
104     Переходит к следующей итерации — continue;
107   Объявляет — FPCGMetadataAttribute<FVector>* PreviousTangentAttribute = nullptr;
108   Объявляет — FPCGMetadataAttribute<FVector>* NextTangentAttribute = nullptr;
109   Объявляет — FPCGMetadataAttribute<int32>* SegmentIndexAttribute = nullptr;
110   Объявляет — FPCGMetadataAttribute<int32>* PreviousIndexAttribute = nullptr;
111   Объявляет — FPCGMetadataAttribute<int32>* NextIndexAttribute = nullptr;
112   Объявляет — FPCGMetadataAttribute<double>* PreviousAngleAttribute = nullptr;
113   Объявляет — FPCGMetadataAttribute<double>* NextAngleAttribute = nullptr;
115   Объявляет — bool bHasMetadata = false;
117   Если (Settings->bExtractTangents)
119     Записывает в PreviousTangentAttribute значение PCGSplineToSegment::CreateAttributeWithLog<FVector>(PCGSplineToSegment::PreviousTangentAttributeName, false, OutputPointData->Metadata, InContext)
120     Записывает в NextTangentAttribute значение PCGSplineToSegment::CreateAttributeWithLog<FVector>(PCGSplineToSegment::NextTangentAttributeName, false, OutputPointData->Metadata, InContext)
122     Если (!PreviousTangentAttribute || !NextTangentAttribute)
124       Переходит к следующей итерации — continue;
127     Записывает в bHasMetadata значение true
130   Если (Settings->bExtractAngles)
132     Записывает в PreviousAngleAttribute значение PCGSplineToSegment::CreateAttributeWithLog<double>(PCGSplineToSegment::PreviousAngleAttributeName, true, OutputPointData->Metadata, InContext)
133     Записывает в NextAngleAttribute значение PCGSplineToSegment::CreateAttributeWithLog<double>(PCGSplineToSegment::NextAngleAttributeName, true, OutputPointData->Metadata, InContext)
135     Если (!PreviousAngleAttribute || !NextAngleAttribute)
137       Переходит к следующей итерации — continue;
140     Записывает в bHasMetadata значение true
143   Если (Settings->bExtractConnectivityInfo)
145     Записывает в PreviousIndexAttribute значение PCGSplineToSegment::CreateAttributeWithLog<int32>(PCGSplineToSegment::PreviousIndexAttributeName, false, OutputPointData->Metadata, InContext, INDEX_NONE)
146     Записывает в NextIndexAttribute значение PCGSplineToSegment::CreateAttributeWithLog<int32>(PCGSplineToSegment::NextIndexAttributeName, false, OutputPointData->Metadata, InContext)
147     Записывает в SegmentIndexAttribute значение PCGSplineToSegment::CreateAttributeWithLog<int32>(PCGSplineToSegment::SegmentIndexAttributeName, false, OutputPointData->Metadata, InContext)
149     Если (!PreviousIndexAttribute || !NextIndexAttribute || !SegmentIndexAttribute)
151       Переходит к следующей итерации — continue;
154     Записывает в bHasMetadata значение true
157   Вызывает OutputPointData->SetNumPoints(NumSegments)
158   Вызывает OutputPointData->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::Seed | EPCGPointNativeProperties::MetadataEntry | EPCGPointNativeProperties::BoundsMin | EPCGPointNativeProperties::BoundsMax)
160   Объявляет — FPCGPointValueRanges OutRanges(OutputPointData, /*bAllocate*/false);
162   Объявляет — TArray<FBox> Segments;
163   Вызывает Segments.Reserve(NumSegments)
164   Объявляет — double CumulativeAngle = 0.0;
165   Объявляет — double FirstAngle = 0.0;
166   Объявляет — const bool bIsClosed = InputSplineData->SplineStruct.IsClosedLoop();
168   Цикл — for (int32 Index = 0; Index < NumSegments; ++Index)
170     Объявляет — const FVector ControlPoint = InputSplineData->SplineStruct.GetLocationAtSplineInputKey(Index, ESplineCoordinateSpace::World);
172     Объявляет — const FVector NextControlPoint = InputSplineData->SplineStruct.GetLocationAtSplineInputKey(Index + 1, ESplineCoordinateSpace::World);
173     Объявляет — const FVector ControlPointZUp = InputSplineData->SplineStruct.GetQuaternionAtSplineInputKey(Index, ESplineCoordinateSpace::World).GetAxisZ();
175     Объявляет — FVector ArriveTangent, LeaveTangent;
177     Вызывает InputSplineData->GetTangentsAtSegmentStart(Index, ArriveTangent, LeaveTangent)
178     Объявляет — const double CrossProduct = (ArriveTangent.X * LeaveTangent.Y - ArriveTangent.Y * LeaveTangent.X);
179     Объявляет — const double AbsAngle = FMath::Acos(ArriveTangent.CosineAngle2D(LeaveTangent));
180     Объявляет — const double Angle = FMath::RadiansToDegrees(FMath::Sign(CrossProduct) * AbsAngle);
182     Если (bHasMetadata)
184       Вызывает OutputPointData->Metadata->InitializeOnSet(OutRanges.MetadataEntryRange[Index])
189     Объявляет — const FVector Extents = (NextControlPoint - ControlPoint) * 0.5;
190     Объявляет — const double ExtentsLength = Extents.Length();
191     Вызывает OutRanges.TransformRange[Index].SetLocation(ControlPoint + Extents)
192     Вызывает OutRanges.TransformRange[Index].SetRotation(FRotationMatrix::MakeFromXZ(Extents, ControlPointZUp).ToQuat())
193     Записывает в OutRanges.BoundsMinRange[Index] значение FVector(-ExtentsLength, 0.0, 0.0)
194     Записывает в OutRanges.BoundsMaxRange[Index] значение FVector(ExtentsLength, 1.0, 1.0)
196     Записывает в OutRanges.SeedRange[Index] значение PCGHelpers::ComputeSeedFromPosition(OutRanges.TransformRange[Index].GetLocation())
198     Объявляет — auto SetMetadata = [&](const int32 Index, const FVector& Tangent, const double Angle) { const int32 PreviousIndex = (Index + NumSegments - 1) % NumSegments; const PCGMetadataEntryKey PreviousPointKey = OutRanges.MetadataEntryRange[PreviousIndex]; const PCGMetadataEntryKey CurrentPointKey = OutRanges.MetadataEntryRange[Index]; if (PreviousTangentAttribute && NextTangentAttribute) { NextTangentAttribute->SetValue(PreviousPointKey, Tangent); PreviousTangentAttribute->SetValue(CurrentPointKey, Tangent); } if (PreviousAngleAttribute && NextAngleAttribute) { NextAngleAttribute->SetValue(PreviousPointKey, Angle); PreviousAngleAttribute->SetValue(CurrentPointKey, Angle); } if (PreviousIndexAttribute && NextIndexAttribute) { NextIndexAttribute->SetValue(PreviousPointKey, Index); PreviousIndexAttribute->SetValue(CurrentPointKey, PreviousIndex); SegmentIndexAttribute->SetValue(CurrentPointKey, Index); } };
224     Если (Index > 0)
226       Обновляет CumulativeAngle операцией += с Angle
228       Если (bHasMetadata)
230         Вызывает SetMetadata(Index, ArriveTangent, Angle)
233     Иначе
236       Записывает в FirstAngle значение Angle
241     Если (bIsClosed && bHasMetadata && Index == (NumSegments - 1))
243       Вызывает SetMetadata(0, LeaveTangent, FirstAngle)
247   Если (Settings->bExtractClockwiseInfo)
249     Вызывает PCGSplineToSegment::CreateAttributeWithLog<bool>(PCGSplineToSegment::ClockwiseAttributeName, false, OutputPointData->Metadata, InContext, CumulativeAngle <= 0.0)
252   Объявляет — FPCGTaggedData& Output = Outputs.Emplace_GetRef(Input);
253   Записывает в Output.Data значение OutputPointData
256 Возвращает true
```

<a id="sym-565369"></a>

## FPCGSplineToSegmentElement::ExecuteInternal::__anonb9fe88c00102

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSplineToSegment.cpp, строка 199 · function

```
FPCGSplineToSegmentElement::ExecuteInternal::__anonb9fe88c00102(const int32 Index, const FVector& Tangent, const double Angle)
```

Лямбда AST · строки 199–222

```
198 Захват лямбды — [&]
200 Объявляет — const int32 PreviousIndex = (Index + NumSegments - 1) % NumSegments;
201 Объявляет — const PCGMetadataEntryKey PreviousPointKey = OutRanges.MetadataEntryRange[PreviousIndex];
202 Объявляет — const PCGMetadataEntryKey CurrentPointKey = OutRanges.MetadataEntryRange[Index];
204 Если (PreviousTangentAttribute && NextTangentAttribute)
206   Вызывает NextTangentAttribute->SetValue(PreviousPointKey, Tangent)
207   Вызывает PreviousTangentAttribute->SetValue(CurrentPointKey, Tangent)
210 Если (PreviousAngleAttribute && NextAngleAttribute)
212   Вызывает NextAngleAttribute->SetValue(PreviousPointKey, Angle)
213   Вызывает PreviousAngleAttribute->SetValue(CurrentPointKey, Angle)
216 Если (PreviousIndexAttribute && NextIndexAttribute)
218   Вызывает NextIndexAttribute->SetValue(PreviousPointKey, Index)
219   Вызывает PreviousIndexAttribute->SetValue(CurrentPointKey, PreviousIndex)
220   Вызывает SegmentIndexAttribute->SetValue(CurrentPointKey, Index)
```

<a id="sym-565370"></a>

## PCGSubdivideSegmentHelpers::Process

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 45 · function

```
void PCGSubdivideSegmentHelpers::Process(FParameters & InOutParameters,const FString & InGrammar,const bool bFlipAxis,int32 AdditionalSeed,int32 Index)
```

AST · строки 45–174

```
47 Если (!InOutParameters.CachedModules.Contains(InGrammar))
49   Объявляет — double MinSize;
50   Вызывает InOutParameters.CachedModules.Emplace(InGrammar, PCGSubdivisionBase::GetTokenizedGrammar(InOutParameters.Context, InGrammar, InOutParameters.ModulesInfo, MinSize))
53 Объявляет — const PCGGrammar::FTokenizedGrammar& CurrentTokenizedGrammar = InOutParameters.CachedModules[InGrammar];
55 Если (!CurrentTokenizedGrammar.IsValid())
57   Завершает вызов без значения
60 Объявляет — FConstPCGPointValueRanges InRanges(InOutParameters.InPointData);
61 Объявляет — const FPCGPoint Point = InRanges.GetPoint(Index);
63 Объявляет — FTransform TransformNoTranslation = Point.Transform;
64 Вызывает TransformNoTranslation.SetLocation(FVector::ZeroVector)
66 Объявляет — FBox Segment = Point.GetLocalBounds();
67 Объявляет — FVector PointScaledSize = Point.GetScaledLocalSize();
68 Если (bFlipAxis)
71   Объявляет — const FVector PreviousMin = Segment.Min;
72   Записывает в Segment.Min значение Segment.Min * InOutParameters.PerpendicularSubdivisionDirection + Segment.Max * InOutParameters.SubdivisionDirection
73   Записывает в Segment.Max значение Segment.Max * InOutParameters.PerpendicularSubdivisionDirection + PreviousMin * InOutParameters.SubdivisionDirection
76 Объявляет — const FVector Direction = TransformNoTranslation.TransformVectorNoScale(bFlipAxis ? -InOutParameters.SubdivisionDirection : InOutParameters.SubdivisionDirection).GetSafeNormal();
77 Объявляет — const FVector OtherDirection = TransformNoTranslation.TransformVectorNoScale(PointScaledSize * InOutParameters.PerpendicularSubdivisionDirection) * 0.5;
78 Объявляет — const FVector HalfExtents2D = PointScaledSize * InOutParameters.PerpendicularSubdivisionDirection * 0.5;
79 Объявляет — const double Size = FMath::Abs(PointScaledSize.Dot(InOutParameters.SubdivisionDirection));
81 Объявляет — TArray<PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>> ModulesInstances;
82 Объявляет — double RemainingSubdivide;
83 Объявляет — const bool bSubdivideSuccess = PCGSubdivisionBase::Subdivide(*CurrentTokenizedGrammar.ModuleGrammar, Size, ModulesInstances, RemainingSubdivide, InOutParameters.Context, AdditionalSeed);
85 Если (!bSubdivideSuccess)
87   Если (!InOutParameters.Settings->bSilenceGrammarDoesNotFitErrors)
89     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("GrammarDoesNotFit", "Grammar does not fit for this segment."), InOutParameters.Context)
92   Завершает вызов без значения
95 Если (!InOutParameters.Settings->bAcceptIncompleteSubdivision && !FMath::IsNearlyZero(RemainingSubdivide))
97   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("FailSubdivisionFullLength", "One segment has an incomplete subdivision (grammar does not fit the whole segment)."), InOutParameters.Context)
98   Завершает вызов без значения
102 Объявляет — const FVector InitialPos = Point.Transform.TransformPosition(Segment.Min);
103 Объявляет — FVector CurrentPos = InitialPos;
104 Объявляет — int32 ModuleIndex = 0;
106 Объявляет — const int32 FirstModuleIndex = InOutParameters.OutPointData->GetNumPoints();
108 Вызывает InOutParameters.OutPointData->SetNumPoints(InOutParameters.OutPointData->GetNumPoints() + ModulesInstances.Num(), /*bInitializeValues=*/false)
109 Вызывает InOutParameters.OutPointData->AllocateProperties(InOutParameters.InPointData->GetAllocatedProperties())
110 Вызывает InOutParameters.OutPointData->CopyUnallocatedPropertiesFrom(InOutParameters.InPointData)
112 Объявляет — FPCGPointValueRanges OutRanges(InOutParameters.OutPointData, /*bAllocateProperties=*/false);
114 Цикл — for (int32 ModuleInstanceIndex = 0; ModuleInstanceIndex < ModulesInstances.Num(); ModuleInstanceIndex++)
116   Объявляет — const PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>& ModuleInstance = ModulesInstances[ModuleInstanceIndex];
118   Объявляет — const FName Symbol = ModuleInstance.Module->Descriptor->Symbol;
119   Объявляет — const FVector Scale = FVector::OneVector + (InOutParameters.SubdivisionDirection * ModuleInstance.ExtraScale);
120   Объявляет — const FPCGSubdivisionSubmodule& SubdivisionSubmodule = InOutParameters.ModulesInfo[Symbol];
121   Объявляет — const bool bIsFirstModule = (ModuleInstanceIndex == 0);
122   Объявляет — const bool bIsFinalModule = (ModuleInstanceIndex == ModulesInstances.Num() - 1);
124   Объявляет — const double HalfDisplacement = SubdivisionSubmodule.Size * 0.5;
125   Объявляет — const double HalfScaledDisplacement = Scale.Dot(InOutParameters.SubdivisionDirection) * HalfDisplacement;
127   Объявляет — const FVector LocalBoundsExtents = InOutParameters.SubdivisionDirection * HalfDisplacement + HalfExtents2D;
128   Объявляет — const FVector HalfStep = HalfScaledDisplacement * Direction;
129   Объявляет — const FVector Position = CurrentPos + HalfStep;
130   Записывает в CurrentPos значение Position + HalfStep
132   Объявляет — FPCGPoint OutPoint(Point);
133   Записывает в OutPoint.Transform значение FTransform(Point.Transform.GetRotation(), Position + OtherDirection, Scale)
134   Вызывает OutPoint.SetLocalBounds(FBox(-LocalBoundsExtents, LocalBoundsExtents))
135   Вызывает InOutParameters.OutPointData->Metadata->InitializeOnSet(OutPoint.MetadataEntry)
136   Если (InOutParameters.SymbolAttribute)
138     Вызывает InOutParameters.SymbolAttribute->SetValue(OutPoint.MetadataEntry, Symbol)
141   Если (InOutParameters.DebugColorAttribute)
143     Вызывает InOutParameters.DebugColorAttribute->SetValue(OutPoint.MetadataEntry, FVector4(SubdivisionSubmodule.DebugColor, 1.0))
146   Если (InOutParameters.ModuleIndexAttribute)
148     Вызывает InOutParameters.ModuleIndexAttribute->SetValue(OutPoint.MetadataEntry, ModuleIndex++)
151   Если (bIsFirstModule && InOutParameters.IsFirstPointAttribute)
153     Вызывает InOutParameters.IsFirstPointAttribute->SetValue(OutPoint.MetadataEntry, true)
156   Если (bIsFinalModule && InOutParameters.IsFinalPointAttribute)
158     Вызывает InOutParameters.IsFinalPointAttribute->SetValue(OutPoint.MetadataEntry, true)
161   Вызывает OutRanges.SetFromPoint(FirstModuleIndex + ModuleInstanceIndex, OutPoint)
164 Если (bFlipAxis)
166   Вызывает InOutParameters.CornerIndexes.Add(InOutParameters.OutPointData->GetNumPoints() - 1)
167   Вызывает InOutParameters.CornerIndexes.Add(FirstModuleIndex)
169 Иначе
171   Вызывает InOutParameters.CornerIndexes.Add(FirstModuleIndex)
172   Вызывает InOutParameters.CornerIndexes.Add(InOutParameters.OutPointData->GetNumPoints() - 1)
```

<a id="sym-565371"></a>

## UPCGSubdivideSegmentSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 178 · function

```
FName UPCGSubdivideSegmentSettings::GetDefaultNodeName() const
```

AST · строки 178–181

```
180 Возвращает FName(TEXT("SubdivideSegment"))
```

<a id="sym-565372"></a>

## UPCGSubdivideSegmentSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 183 · function

```
FText UPCGSubdivideSegmentSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Subdivide Segment". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает LOCTEXT("NodeTitle", "Subdivide Segment")
```

<a id="sym-565373"></a>

## UPCGSubdivideSegmentSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 189 · function

```
FPCGElementPtr UPCGSubdivideSegmentSettings::CreateElement() const
```

AST · строки 189–192

```
191 Возвращает MakeShared<FPCGSegmentSubdivisionElement>()
```

<a id="sym-565374"></a>

## UPCGSubdivideSegmentSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 194 · function

```
TArray<FPCGPinProperties> UPCGSubdivideSegmentSettings::InputPinProperties() const
```

AST · строки 194–207

```
196 Объявляет — TArray<FPCGPinProperties> Result;
197 Объявляет — FPCGPinProperties& InputPin = Result.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point);
198 Вызывает InputPin.SetRequiredPin()
200 Если (bModuleInfoAsInput)
202   Объявляет — FPCGPinProperties& ModuleInfoPin = Result.Emplace_GetRef(PCGSubdivisionBase::Constants::ModulesInfoPinLabel, EPCGDataType::Param);
203   Вызывает ModuleInfoPin.SetRequiredPin()
206 Возвращает Result
```

<a id="sym-565375"></a>

## UPCGSubdivideSegmentSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 209 · function

```
TArray<FPCGPinProperties> UPCGSubdivideSegmentSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-565376"></a>

## FPCGSegmentSubdivisionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 214 · function

```
bool FPCGSegmentSubdivisionElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 214–391

```
216 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubdivideSegmentElement::Execute)
218 Вызывает check(InContext)
220 Объявляет — const UPCGSubdivideSegmentSettings* Settings = InContext->GetInputSettings<UPCGSubdivideSegmentSettings>();
221 Вызывает check(Settings)
223 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
224 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
226 Объявляет — PCGSubdivideSegmentHelpers::FParameters Parameters{};
228 Записывает в Parameters.SubdivisionDirection значение FVector::ZeroVector
230 Выбор ветви — switch (Settings->SubdivisionAxis)
232   Ветка EPCGSplitAxis::X
233     Записывает в Parameters.SubdivisionDirection значение FVector::XAxisVector
234     Выходит из ближайшего цикла или switch — break;
235   Ветка EPCGSplitAxis::Y
236     Записывает в Parameters.SubdivisionDirection значение FVector::YAxisVector
237     Выходит из ближайшего цикла или switch — break;
238   Ветка EPCGSplitAxis::Z
239     Записывает в Parameters.SubdivisionDirection значение FVector::ZAxisVector
240     Выходит из ближайшего цикла или switch — break;
241   Ветка default
242     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidAxis", "Invalid Subdivision Axis enum value."), InContext)
243     Возвращает true
246 Записывает в Parameters.PerpendicularSubdivisionDirection значение FVector::OneVector - Parameters.SubdivisionDirection
248 Объявляет — const UPCGParamData* ModuleInfoParamData = nullptr;
249 Записывает в Parameters.ModulesInfo значение GetModulesInfoMap(InContext, Settings, ModuleInfoParamData)
251 Перебор — for (const FPCGTaggedData& Input : Inputs)
253   Объявляет — const UPCGBasePointData* InputPointData = Cast<const UPCGBasePointData>(Input.Data);
255   Если (!InputPointData)
257     Переходит к следующей итерации — continue;
260   Объявляет — TUniquePtr<const IPCGAttributeAccessor> GrammarAccessor;
261   Объявляет — TUniquePtr<const IPCGAttributeAccessor> FlipAxisAccessor;
262   Объявляет — TUniquePtr<const IPCGAttributeAccessor> SeedAccessor;
263   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> GrammarKeys;
264   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> FlipAxisKeys;
265   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> SeedKeys;
268   Объявляет — const bool bShouldUseAccessors = Settings->GrammarSelection.bGrammarAsAttribute || Settings->bFlipAxisAsAttribute || Settings->bUseSeedAttribute;
269   Объявляет — constexpr int32 DefaultAdditionalSeed = 0;
271   Если (bShouldUseAccessors)
274     Объявляет — auto CreateAccessorAndKeys = [InputPointData, InContext]<typename T>(TUniquePtr<const IPCGAttributeAccessor>&OutAccessor, TUniquePtr<const IPCGAttributeAccessorKeys>& OutKeys, bool bValueAsAttribute, const FPCGAttributePropertyInputSelector & InputSelector, const T& ConstantValue) -> bool { if (bValueAsAttribute) { const FPCGAttributePropertyInputSelector Selector = InputSelector.CopyAndFixLast(InputPointData); OutAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputPointData, Selector); OutKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InputPointData, Selector); if (!OutAccessor || !OutKeys) { PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext); return false; } } else { OutAccessor = MakeUnique<FPCGConstantValueAccessor<T>>(ConstantValue); // Dummy single key OutKeys = MakeUnique<FPCGAttributeAccessorKeysSingleObjectPtr<void>>(); } return true; };
298     Если (!CreateAccessorAndKeys(GrammarAccessor, GrammarKeys, Settings->GrammarSelection.bGrammarAsAttribute, Settings->GrammarSelection.GrammarAttribute, Settings->GrammarSelection.GrammarString) || !CreateAccessorAndKeys(FlipAxisAccessor, FlipAxisKeys, Settings->bFlipAxisAsAttribute, Settings->FlipAxisAttribute, Settings->bShouldFlipAxis) || !CreateAccessorAndKeys(SeedAccessor, SeedKeys, Settings->bUseSeedAttribute, Settings->SeedAttribute, DefaultAdditionalSeed))
302       Переходит к следующей итерации — continue;
306   Объявляет — UPCGBasePointData* OutputPointData = FPCGContext::NewPointData_AnyThread(InContext);
308   Объявляет — FPCGInitializeFromDataParams InitializeFromDataParams(InputPointData);
309   Записывает в InitializeFromDataParams.bInheritSpatialData значение false
310   Вызывает OutputPointData->InitializeFromDataWithParams(InitializeFromDataParams)
312   Записывает в Parameters.Settings значение Settings
313   Записывает в Parameters.Context значение InContext
314   Записывает в Parameters.InPointData значение InputPointData
315   Записывает в Parameters.OutPointData значение OutputPointData
317   Объявляет — auto CreateAndValidateAttribute = [InContext, OutputMetadata = OutputPointData->Metadata]<typename T>(const FName AttributeName, const T DefaultValue, const bool bShouldCreate, FPCGMetadataAttribute<T>*& OutAttribute) -> bool { if (bShouldCreate) { OutAttribute = OutputMetadata->FindOrCreateAttribute<T>(AttributeName, DefaultValue, false, true); if (!OutAttribute) { PCGLog::Metadata::LogFailToCreateAttributeError<T>(AttributeName, InContext); return false; } } return true; };
332   Если (!CreateAndValidateAttribute(Settings->SymbolAttributeName, FName(NAME_None), true, Parameters.SymbolAttribute) || !CreateAndValidateAttribute(Settings->DebugColorAttributeName, FVector4::Zero(), Settings->bOutputDebugColorAttribute, Parameters.DebugColorAttribute) || !CreateAndValidateAttribute(Settings->ModuleIndexAttributeName, -1, Settings->bOutputModuleIndexAttribute, Parameters.ModuleIndexAttribute) || !CreateAndValidateAttribute(Settings->IsFirstAttributeName, false, Settings->bOutputExtremityAttributes, Parameters.IsFirstPointAttribute) || !CreateAndValidateAttribute(Settings->IsFinalAttributeName, false, Settings->bOutputExtremityAttributes, Parameters.IsFinalPointAttribute) || !CreateAndValidateAttribute(Settings->ExtremityNeighborIndexAttributeName, -1, Settings->bOutputExtremityNeighborIndexAttribute, Parameters.ExtremityNeighborIndexAttribute))
339     Переходит к следующей итерации — continue;
342   Если (bShouldUseAccessors)
344     Вызывает check(GrammarAccessor && FlipAxisAccessor && SeedAccessor)
345     Объявляет — auto Process = [&Parameters](const FString& InGrammar, const bool bFlipAxis, int32 AdditionalSeed, int32 Index) -> void { PCGSubdivideSegmentHelpers::Process(Parameters, InGrammar, bFlipAxis, AdditionalSeed, Index); };
350     Вызывает PCGMetadataElementCommon::ApplyOnMultiAccessors<FString, bool, int32>({GrammarKeys.Get(), FlipAxisKeys.Get(), SeedKeys.Get()}, { GrammarAccessor.Get(), FlipAxisAccessor.Get(), SeedAccessor.Get()}, Process)
352   Иначе
354     Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Parameters.InPointData->GetNumPoints(); ++SegmentIndex)
356       Вызывает PCGSubdivideSegmentHelpers::Process(Parameters, Settings->GrammarSelection.GrammarString, Settings->bShouldFlipAxis, DefaultAdditionalSeed, SegmentIndex)
360   Если (!Parameters.OutPointData->IsEmpty())
363     Если (Parameters.ExtremityNeighborIndexAttribute)
365       Объявляет — TPCGValueRange<int64> MetadataEntryRange = Parameters.OutPointData->GetMetadataEntryValueRange(/*bAllocate=*/true);
368       Вызывает check(Parameters.CornerIndexes.Num() % 2 == 0)
370       Цикл — for (int32 j = 0; j < Parameters.CornerIndexes.Num(); j += 2)
372         Объявляет — const int32 PreviousModuleIndex = Parameters.CornerIndexes[j == 0 ? Parameters.CornerIndexes.Num() - 1 : j - 1];
373         Объявляет — const int32 NextModuleIndex = Parameters.CornerIndexes[j == Parameters.CornerIndexes.Num() - 2 ? 0 : j + 2];
375         Вызывает Parameters.ExtremityNeighborIndexAttribute->SetValue(MetadataEntryRange[Parameters.CornerIndexes[j]], PreviousModuleIndex)
376         Вызывает Parameters.ExtremityNeighborIndexAttribute->SetValue(MetadataEntryRange[Parameters.CornerIndexes[j+1]], NextModuleIndex)
380     Объявляет — FPCGTaggedData& Output = Outputs.Emplace_GetRef(Input);
381     Записывает в Output.Data значение OutputPointData
385 Если (Settings->bForwardAttributesFromModulesInfo && ModuleInfoParamData)
387   Вызывает MatchAndSetAttributes(Inputs, Outputs, ModuleInfoParamData, Settings)
390 Возвращает true
```

<a id="sym-565377"></a>

## FPCGSegmentSubdivisionElement::ExecuteInternal::__anon4289c5910102

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSegment.cpp, строка 346 · function

```
void FPCGSegmentSubdivisionElement::ExecuteInternal::__anon4289c5910102(const FString& InGrammar, const bool bFlipAxis, int32 AdditionalSeed, int32 Index)
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — [&Parameters]
347 Вызывает PCGSubdivideSegmentHelpers::Process(Parameters, InGrammar, bFlipAxis, AdditionalSeed, Index)
```

<a id="sym-565378"></a>

## PCGSubdivideSplineHelpers::GetLinearDistanceBetweenPolyLineAlphas

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 41 · function

```
double PCGSubdivideSplineHelpers::GetLinearDistanceBetweenPolyLineAlphas(const UPCGPolyLineData * PolyLineData,double FirstAlpha,double SecondAlpha)
```

AST · строки 41–50

```
43 Вызывает check(PolyLineData)
45 Записывает в FirstAlpha значение FMath::Clamp(FirstAlpha, 0, 1)
46 Записывает в SecondAlpha значение FMath::Clamp(SecondAlpha, 0, 1)
47 Объявляет — const FVector FirstPoint = PolyLineData->GetLocationAtAlpha(FirstAlpha);
48 Объявляет — const FVector SecondPoint = PolyLineData->GetLocationAtAlpha(SecondAlpha);
49 Возвращает FVector::Distance(FirstPoint, SecondPoint)
```

<a id="sym-565379"></a>

## PCGSubdivideSplineHelpers::FindRootAtLinearDistance_Bisection

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 53 · function

```
double PCGSubdivideSplineHelpers::FindRootAtLinearDistance_Bisection(const UPCGPolyLineData * PolyLineData,const double SegmentLength,const double StartingAlpha,const double Tolerance)
```

AST · строки 53–88

```
55 Вызывает check(PolyLineData)
58 Объявляет — static constexpr uint16 BisectionCountLimit = 64u;
60 Объявляет — double Low = StartingAlpha;
61 Объявляет — double High = 1.0;
62 Объявляет — double Estimate = 0.0;
64 Цикл — for (uint16 BisectionCount = 0u; BisectionCount < BisectionCountLimit; ++BisectionCount)
66   Записывает в Estimate значение (Low + High) * 0.5
68   Объявляет — const double LinearDistance = GetLinearDistanceBetweenPolyLineAlphas(PolyLineData, StartingAlpha, Estimate);
69   Вызывает check(LinearDistance >= 0)
71   Если (FMath::IsNearlyEqual(LinearDistance, SegmentLength, Tolerance))
73     Возвращает Estimate
76   Если (LinearDistance < SegmentLength)
78     Записывает в Low значение Estimate
80   Иначе
82     Записывает в High значение Estimate
87 Возвращает (Low + High) * 0.5
```

<a id="sym-565380"></a>

## PCGSubdivideSplineHelpers::Process

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 90 · function

```
void PCGSubdivideSplineHelpers::Process(FParameters & InOutParameters,const FString & InGrammar)
```

AST · строки 90–304

```
92 Если (!InOutParameters.CachedModules.Contains(InGrammar))
94   Объявляет — double MinSize;
95   Вызывает InOutParameters.CachedModules.Emplace(InGrammar, PCGSubdivisionBase::GetTokenizedGrammar(InOutParameters.Context, InGrammar, InOutParameters.ModulesInfo, MinSize))
98 Объявляет — const PCGGrammar::FTokenizedGrammar& CurrentTokenizedGrammar = InOutParameters.CachedModules[InGrammar];
100 Если (!CurrentTokenizedGrammar.IsValid())
102   Завершает вызов без значения
105 Объявляет — const double SplineLength = InOutParameters.PolyLineData->GetLength();
106 Объявляет — const double HalfModuleHeight = InOutParameters.ModuleHeight / 2;
111 Объявляет — TArray<PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>> ModulesInstances;
112 Объявляет — double RemainingSubdivide;
113 Если (!Subdivide(*CurrentTokenizedGrammar.ModuleGrammar, SplineLength, ModulesInstances, RemainingSubdivide, InOutParameters.Context, InOutParameters.AdditionalSeed))
115   Если (!InOutParameters.Settings->bSilenceGrammarDoesNotFitErrors)
117     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("GrammarDoesNotFit", "Grammar does not fit for this spline."), InOutParameters.Context)
120   Завершает вызов без значения
123 Если (!InOutParameters.bAcceptIncompleteSubdivision && !FMath::IsNearlyZero(RemainingSubdivide))
125   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("FailSubdivisionFullLength", "The spline has an incomplete subdivision (grammar doesn't fit the whole segment)."), InOutParameters.Context)
126   Завершает вызов без значения
132 Объявляет — TArray<double> ModuleAlphas;
133 Объявляет — int LengthConvergencePass = 0;
134 Объявляет — const int MaxLengthConvergencePass = 10;
136 Объявляет — constexpr double OvershootToleranceFactor = 0.02;
137 Объявляет — constexpr double OvershootToleranceMax = 5.0;
138 Объявляет — double MinimumModuleSize = std::numeric_limits<double>::max();
139 Перебор — for (const PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>& ModuleInstance : ModulesInstances)
141   Объявляет — const FName Symbol = ModuleInstance.Module->Descriptor->Symbol;
142   Объявляет — const FPCGSubdivisionSubmodule& SubdivisionSubmodule = InOutParameters.ModulesInfo[Symbol];
143   Записывает в MinimumModuleSize значение FMath::Min(MinimumModuleSize, SubdivisionSubmodule.Size)
146 Объявляет — const double OvershootTolerance = FMath::Min(MinimumModuleSize * OvershootToleranceFactor, OvershootToleranceMax);
148 Цикл — for(;LengthConvergencePass < MaxLengthConvergencePass; ++LengthConvergencePass)
150   Вызывает ModuleAlphas.Reset(ModulesInstances.Num() + 1)
151   Вызывает ModuleAlphas.Emplace(0.0)
153   Объявляет — double ScaledLength = 0.0;
154   Объявляет — double OvershootDistance = 0.0;
155   Объявляет — bool bAtSplineEnd = false;
157   Перебор — for (const PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>& ModuleInstance : ModulesInstances)
159     Объявляет — const FName Symbol = ModuleInstance.Module->Descriptor->Symbol;
160     Объявляет — const FPCGSubdivisionSubmodule& SubdivisionSubmodule = InOutParameters.ModulesInfo[Symbol];
161     Объявляет — const double SubmoduleSize = SubdivisionSubmodule.Size * (1.0 + ModuleInstance.ExtraScale);
164     Если (ModuleInstance.ExtraScale > 0)
166       Обновляет ScaledLength операцией += с SubdivisionSubmodule.Size * ModuleInstance.ExtraScale
169     Если (!bAtSplineEnd)
171       Объявляет — const double PreviousAlpha = ModuleAlphas.Last();
172       Объявляет — const double BisectionTolerance = FMath::Max(FMath::Min(InOutParameters.BisectionTolerance, SubmoduleSize), PCGSubdivideSplineConstants::MinimumBisectionTolerance);
173       Объявляет — const double CurrentAlpha = FindRootAtLinearDistance_Bisection(InOutParameters.PolyLineData, SubmoduleSize, PreviousAlpha, BisectionTolerance);
175       Вызывает ModuleAlphas.Add(CurrentAlpha)
177       Если (FMath::IsNearlyEqual(CurrentAlpha, 1.0))
179         Записывает в bAtSplineEnd значение true
182         Объявляет — const FVector SubmoduleStartPoint = InOutParameters.PolyLineData->GetLocationAtAlpha(ModuleAlphas.Last(1));
183         Объявляет — const FVector SplineEndPoint = InOutParameters.PolyLineData->GetLocationAtAlpha(ModuleAlphas.Last());
185         Объявляет — const double LastSegmentOvershoot = SubmoduleSize - (SplineEndPoint - SubmoduleStartPoint).Length();
186         Если (LastSegmentOvershoot > 0)
188           Обновляет OvershootDistance операцией += с LastSegmentOvershoot
192     Иначе
194       Обновляет OvershootDistance операцией += с SubmoduleSize
199   Если (LengthConvergencePass < MaxLengthConvergencePass && OvershootDistance > OvershootTolerance && ScaledLength > 0)
201     Объявляет — double UpdateExtraScaleFactor = 1.0;
204     Если (OvershootDistance > ScaledLength)
206       Записывает в UpdateExtraScaleFactor значение 0.0
209     Иначе
211       Записывает в UpdateExtraScaleFactor значение 0.25 * (3.0 + ((ScaledLength - OvershootDistance) / ScaledLength))
212       Вызывает check(UpdateExtraScaleFactor >= 0.0 && UpdateExtraScaleFactor <= 1.0)
215     Перебор — for (PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>& ModuleInstance : ModulesInstances)
217       Если (ModuleInstance.ExtraScale > 0)
219         Обновляет ModuleInstance.ExtraScale операцией *= с UpdateExtraScaleFactor
223   Иначе
226     Выходит из ближайшего цикла или switch — break;
230 Объявляет — const bool bHasMetadata = InOutParameters.SymbolAttribute || InOutParameters.DebugColorAttribute || InOutParameters.ModuleIndexAttribute || InOutParameters.IsFirstPointAttribute || InOutParameters.IsFinalPointAttribute;
232 Объявляет — FVector PreviousSegmentEndPoint = (ModuleAlphas.IsEmpty() ? FVector::Zero() : InOutParameters.PolyLineData->GetLocationAtAlpha(ModuleAlphas[0]));
233 Объявляет — const int32 NumIterations = FMath::Min(ModulesInstances.Num(), ModuleAlphas.Num() - 1);
235 Объявляет — const int32 WriteIndex = InOutParameters.OutputPointData->GetNumPoints();
236 Вызывает InOutParameters.OutputPointData->SetNumPoints(WriteIndex + NumIterations, /*bInitializeValues=*/false)
237 Вызывает InOutParameters.OutputPointData->AllocateProperties(EPCGPointNativeProperties::Transform | EPCGPointNativeProperties::BoundsMin | EPCGPointNativeProperties::BoundsMax | EPCGPointNativeProperties::Seed | EPCGPointNativeProperties::MetadataEntry)
238 Объявляет — FPCGPointValueRanges OutRanges(InOutParameters.OutputPointData, /*bAllocate=*/false);
240 Цикл — for (int32 ModuleInstanceIndex = 0; ModuleInstanceIndex < NumIterations; ModuleInstanceIndex++)
242   Объявляет — const PCGSubdivisionBase::TModuleInstance<PCGGrammar::FTokenizedModule>& ModuleInstance = ModulesInstances[ModuleInstanceIndex];
243   Объявляет — const FName Symbol = ModuleInstance.Module->Descriptor->Symbol;
245   Объявляет — const FPCGSubdivisionSubmodule& SubdivisionSubmodule = InOutParameters.ModulesInfo[Symbol];
247   Объявляет — const double& PreviousAlpha = ModuleAlphas[ModuleInstanceIndex];
248   Объявляет — const double& SplineAlpha = ModuleAlphas[ModuleInstanceIndex + 1];
251   Объявляет — const FVector SegmentStartPoint = PreviousSegmentEndPoint;
252   Объявляет — const FVector SegmentEndPoint = InOutParameters.PolyLineData->GetLocationAtAlpha(SplineAlpha);
253   Записывает в PreviousSegmentEndPoint значение SegmentEndPoint
254   Объявляет — const FVector SubdivisionVector = SegmentEndPoint - SegmentStartPoint;
255   Объявляет — const FVector SubdivisionDirection = SubdivisionVector.GetSafeNormal();
258   Объявляет — FTransform CenterPointTransform = InOutParameters.PolyLineData->GetTransformAtAlpha((SplineAlpha + PreviousAlpha) * 0.5);
260   Объявляет — const FVector Position = SegmentStartPoint + (SubdivisionVector * 0.5) + FVector(0, 0, InOutParameters.ModuleHeight * 0.5);
261   Объявляет — const FRotator Rotation = FRotationMatrix::MakeFromXZ(SubdivisionDirection, CenterPointTransform.GetRotation().GetUpVector()).Rotator();
262   Объявляет — const FVector Scale = FVector(1.0 + ModuleInstance.ExtraScale, 1.0, 1.0);
264   Объявляет — FPCGPoint OutPoint(FTransform(Rotation, Position, Scale), /*InDensity=*/1, PCGHelpers::ComputeSeedFromPosition(Position));
266   Объявляет — const double HalfSubmoduleSize = SubdivisionSubmodule.Size * 0.5;
267   Объявляет — const double OffsetZ = InOutParameters.Settings->bCenterBounds ? 0.0 : HalfModuleHeight;
268   Вызывает OutPoint.SetLocalBounds(FBox(FVector(-HalfSubmoduleSize, 0, -HalfModuleHeight + OffsetZ), FVector(HalfSubmoduleSize, 1, HalfModuleHeight + OffsetZ)))
271   Если (bHasMetadata)
273     Вызывает InOutParameters.OutputPointData->Metadata->InitializeOnSet(OutPoint.MetadataEntry)
274     Если (InOutParameters.SymbolAttribute)
276       Вызывает InOutParameters.SymbolAttribute->SetValue(OutPoint.MetadataEntry, Symbol)
279     Если (InOutParameters.DebugColorAttribute)
281       Вызывает InOutParameters.DebugColorAttribute->SetValue(OutPoint.MetadataEntry, FVector4(SubdivisionSubmodule.DebugColor, 1.0))
284     Если (InOutParameters.ModuleIndexAttribute)
286       Вызывает InOutParameters.ModuleIndexAttribute->SetValue(OutPoint.MetadataEntry, ModuleInstanceIndex)
289     Объявляет — const bool bIsFirstModule = (ModuleInstanceIndex == 0);
290     Если (bIsFirstModule && InOutParameters.IsFirstPointAttribute)
292       Вызывает InOutParameters.IsFirstPointAttribute->SetValue(OutPoint.MetadataEntry, true)
295     Объявляет — const bool bIsFinalModule = (ModuleInstanceIndex == NumIterations - 1);
296     Если (bIsFinalModule && InOutParameters.IsFinalPointAttribute)
298       Вызывает InOutParameters.IsFinalPointAttribute->SetValue(OutPoint.MetadataEntry, true)
302   Вызывает OutRanges.SetFromPoint(WriteIndex + ModuleInstanceIndex, OutPoint)
```

<a id="sym-565381"></a>

## UPCGSubdivideSplineSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 307 · function

```
FPCGElementPtr UPCGSubdivideSplineSettings::CreateElement() const
```

AST · строки 307–310

```
309 Возвращает MakeShared<FPCGSubdivideSplineElement>()
```

<a id="sym-565382"></a>

## UPCGSubdivideSplineSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 312 · function

```
void UPCGSubdivideSplineSettings::PostLoad()
```

AST · строки 312–323

```
314 Вызывает Super::PostLoad()
316 Ветка препроцессора — #if WITH_EDITOR
317   Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGMeshSamplerDefaultColorPCGSubdivideSplineBoundsFixes)
320     Записывает в bCenterBounds значение false
```

<a id="sym-565383"></a>

## UPCGSubdivideSplineSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 325 · function

```
TArray<FPCGPinProperties> UPCGSubdivideSplineSettings::InputPinProperties() const
```

AST · строки 325–338

```
327 Объявляет — TArray<FPCGPinProperties> PinProperties;
328 Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::PolyLine);
329 Вызывает InputPin.SetRequiredPin()
331 Если (bModuleInfoAsInput)
333   Объявляет — FPCGPinProperties& ModuleInfoPin = PinProperties.Emplace_GetRef(PCGSubdivisionBase::Constants::ModulesInfoPinLabel, EPCGDataType::Param);
334   Вызывает ModuleInfoPin.SetRequiredPin()
337 Возвращает PinProperties
```

<a id="sym-565384"></a>

## UPCGSubdivideSplineSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 340 · function

```
TArray<FPCGPinProperties> UPCGSubdivideSplineSettings::OutputPinProperties() const
```

Возвращает результат Super::DefaultPointOutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает Super::DefaultPointOutputPinProperties()
```

<a id="sym-565385"></a>

## FPCGSubdivideSplineElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivideSpline.cpp, строка 345 · function

```
bool FPCGSubdivideSplineElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 345–486

```
347 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubdivideSplineElement::Execute)
349 Объявляет — const UPCGSubdivideSplineSettings* Settings = InContext->GetInputSettings<UPCGSubdivideSplineSettings>();
350 Вызывает check(Settings)
352 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
353 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
355 Объявляет — const UPCGParamData* ModuleInfoParamData = nullptr;
356 Объявляет — const FModuleInfoMap ModulesInfo = GetModulesInfoMap(InContext, Settings, ModuleInfoParamData);
358 Объявляет — double ModuleHeight = Settings->bModuleHeightAsAttribute ? 0.0 : Settings->ModuleHeight;
360 Объявляет — PCGSubdivideSplineHelpers::FParameters Parameters { .Context = InContext, .Settings = Settings, .ModulesInfo = ModulesInfo, .bAcceptIncompleteSubdivision = Settings->bAcceptIncompleteSubdivision, .BisectionTolerance = Settings->ModulePlacementTolerance };
369 Перебор — for (const FPCGTaggedData& Input : Inputs)
371   Объявляет — const UPCGPolyLineData* InputPolyLineData = Cast<const UPCGPolyLineData>(Input.Data);
372   Если (!InputPolyLineData)
374     Переходит к следующей итерации — continue;
377   Если (Settings->bModuleHeightAsAttribute)
379     Вызывает check(InputPolyLineData->Metadata)
380     Объявляет — const FPCGAttributePropertyInputSelector Selector = Settings->ModuleHeightAttribute.CopyAndFixLast(InputPolyLineData);
381     Объявляет — TUniquePtr<const IPCGAttributeAccessor> HeightAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputPolyLineData, Selector);
382     Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> HeightAccessorKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InputPolyLineData, Selector);
384     Если (!HeightAccessor || !HeightAccessorKeys)
386       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext)
387       Переходит к следующей итерации — continue;
390     Если (!HeightAccessor->Get<double>(ModuleHeight, *HeightAccessorKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
392       Вызывает PCGLog::Metadata::LogFailToGetAttributeError(Selector, InContext)
393       Переходит к следующей итерации — continue;
397   Объявляет — UPCGBasePointData* OutputPointData = FPCGContext::NewPointData_AnyThread(InContext);
398   Вызывает OutputPointData->InitializeFromData(InputPolyLineData)
399   Вызывает OutputPointData->SetDensity(1.0f)
401   Объявляет — FPCGTaggedData& Output = Outputs.Emplace_GetRef(Input);
402   Записывает в Output.Data значение OutputPointData
405   Записывает в Parameters.PolyLineData значение InputPolyLineData
406   Записывает в Parameters.OutputPointData значение OutputPointData
407   Записывает в Parameters.ModuleHeight значение ModuleHeight
409   Объявляет — auto CreateAndValidateAttribute = [InContext, OutputMetadata = OutputPointData->Metadata]<typename T>(const FName AttributeName, const T DefaultValue, const bool bShouldCreate, FPCGMetadataAttribute<T>*& OutAttribute) -> bool { if (bShouldCreate) { OutAttribute = OutputMetadata->FindOrCreateAttribute<T>(AttributeName, DefaultValue, false, true); if (!OutAttribute) { PCGLog::Metadata::LogFailToCreateAttributeError<T>(AttributeName, InContext); return false; } } return true; };
424   Если (!CreateAndValidateAttribute(Settings->SymbolAttributeName, FName(NAME_None), true, Parameters.SymbolAttribute) || !CreateAndValidateAttribute(Settings->DebugColorAttributeName, FVector4::Zero(), Settings->bOutputDebugColorAttribute, Parameters.DebugColorAttribute) || !CreateAndValidateAttribute(Settings->ModuleIndexAttributeName, -1, Settings->bOutputModuleIndexAttribute, Parameters.ModuleIndexAttribute) || !CreateAndValidateAttribute(Settings->IsFirstAttributeName, false, Settings->bOutputExtremityAttributes, Parameters.IsFirstPointAttribute) || !CreateAndValidateAttribute(Settings->IsFinalAttributeName, false, Settings->bOutputExtremityAttributes, Parameters.IsFinalPointAttribute))
430     Переходит к следующей итерации — continue;
434   Записывает в Parameters.AdditionalSeed значение 0
435   Если (Settings->bUseSeedAttribute)
437     Объявляет — const FPCGAttributePropertyInputSelector Selector = Settings->SeedAttribute.CopyAndFixLast(InputPolyLineData);
438     Объявляет — const TUniquePtr<const IPCGAttributeAccessor> SeedAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputPolyLineData, Selector);
439     Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> SeedAccessorKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InputPolyLineData, Selector);
441     Если (!SeedAccessor || !SeedAccessorKeys)
443       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext)
446     Иначе
446       Если (!SeedAccessor->Get(Parameters.AdditionalSeed, *SeedAccessorKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
448         Вызывает PCGLog::Metadata::LogFailToGetAttributeError<int32>(Selector, SeedAccessor.Get(), InContext)
452   Если (Settings->GrammarSelection.bGrammarAsAttribute)
454     Объявляет — const FPCGAttributePropertyInputSelector Selector = Settings->GrammarSelection.GrammarAttribute.CopyAndFixLast(InputPolyLineData);
455     Объявляет — const TUniquePtr<const IPCGAttributeAccessor> GrammarAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputPolyLineData, Selector);
456     Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> GrammarAccessorKeys = PCGAttributeAccessorHelpers::CreateConstKeys(InputPolyLineData, Selector);
457     Если (!GrammarAccessor || !GrammarAccessorKeys)
459       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext)
460       Переходит к следующей итерации — continue;
464     Объявляет — FString Grammar;
465     Если (GrammarAccessor->Get(Grammar, *GrammarAccessorKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
467       Вызывает PCGSubdivideSplineHelpers::Process(Parameters, Grammar)
469     Иначе
471       Вызывает PCGLog::Metadata::LogFailToGetAttributeError<int32>(Selector, GrammarAccessor.Get(), InContext)
474   Иначе
476     Вызывает PCGSubdivideSplineHelpers::Process(Parameters, Settings->GrammarSelection.GrammarString)
480 Если (Settings->bForwardAttributesFromModulesInfo && ModuleInfoParamData)
482   Вызывает MatchAndSetAttributes(Inputs, Outputs, ModuleInfoParamData, Settings)
485 Возвращает true
```

<a id="sym-565386"></a>

## UPCGSubdivisionBaseSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 24 · function

```
void UPCGSubdivisionBaseSettings::PostLoad()
```

AST с фрагментами · строки 24–43

```
26 Вызывает Super::PostLoad()
28 Ветка препроцессора — #if WITH_EDITOR
29   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (bGrammarAsAttribute_DEPRECATED != false)
32   Записывает в GrammarSelection.bGrammarAsAttribute значение bGrammarAsAttribute_DEPRECATED
33   Записывает в bGrammarAsAttribute_DEPRECATED значение false
36   Если (!Grammar_DEPRECATED.IsEmpty())
38     Записывает в GrammarSelection.GrammarString значение Grammar_DEPRECATED
39     Вызывает Grammar_DEPRECATED.Empty()
41   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-565387"></a>

## FPCGSubdivisionBaseElement::GetModulesInfoMap

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 45 · function

```
FPCGSubdivisionBaseElement::FModuleInfoMap FPCGSubdivisionBaseElement::GetModulesInfoMap(FPCGContext * InContext,const TArray<FPCGSubdivisionSubmodule> & SubmodulesInfo,const UPCGParamData * & OutModuleInfoParamData) const
```

AST · строки 45–63

```
47 Объявляет — PCGSubdivisionBase::FModuleInfoMap ModulesInfo;
48 Записывает в OutModuleInfoParamData значение nullptr
50 Вызывает ModulesInfo.Reserve(SubmodulesInfo.Num())
51 Перебор — for (const FPCGSubdivisionSubmodule& SubdivisionModule : SubmodulesInfo)
53   Если (ModulesInfo.Contains(SubdivisionModule.Symbol))
55     Вызывает PCGLog::LogWarningOnGraph(FText::Format(PCGSubdivisionBase::DuplicatedSymbolText, FText::FromName(SubdivisionModule.Symbol)), InContext)
56     Переходит к следующей итерации — continue;
59   Вызывает ModulesInfo.Emplace(SubdivisionModule.Symbol, SubdivisionModule)
62 Возвращает ModulesInfo
```

<a id="sym-565388"></a>

## FPCGSubdivisionBaseElement::GetModulesInfoMap

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 65 · function

```
FPCGSubdivisionBaseElement::FModuleInfoMap FPCGSubdivisionBaseElement::GetModulesInfoMap(FPCGContext * InContext,const FPCGSubdivisionModuleAttributeNames & InSubdivisionModuleAttributeNames,const UPCGParamData * & OutModuleInfoParamData) const
```

AST · строки 65–109

```
67 Объявляет — PCGSubdivisionBase::FModuleInfoMap ModulesInfo;
68 Записывает в OutModuleInfoParamData значение nullptr
70 Объявляет — const TArray<FPCGTaggedData> ModulesInfoInputs = InContext->InputData.GetInputsByPin(PCGSubdivisionBase::Constants::ModulesInfoPinLabel);
72 Если (ModulesInfoInputs.IsEmpty())
74   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("NoModuleInfo", "No data was found on the module info pin."), InContext)
75   Возвращает ModulesInfo
78 Объявляет — const UPCGParamData* ParamData = Cast<UPCGParamData>(ModulesInfoInputs[0].Data);
79 Если (!ParamData)
81   Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("ModuleInfoWrongType", "Module info input is not of type attribute set."), InContext)
82   Возвращает ModulesInfo
85 Объявляет — TMap<FName, TTuple<FName, bool>> PropertyNameMapping;
86 Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSubdivisionSubmodule, Symbol), {InSubdivisionModuleAttributeNames.SymbolAttributeName, /*bCanBeDefaulted=*/false})
87 Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSubdivisionSubmodule, Size), {InSubdivisionModuleAttributeNames.SizeAttributeName, /*bCanBeDefaulted=*/false})
88 Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSubdivisionSubmodule, bScalable), {InSubdivisionModuleAttributeNames.ScalableAttributeName, /*bCanBeDefaulted=*/!InSubdivisionModuleAttributeNames.bProvideScalable})
89 Вызывает PropertyNameMapping.Emplace(GET_MEMBER_NAME_CHECKED(FPCGSubdivisionSubmodule, DebugColor), {InSubdivisionModuleAttributeNames.DebugColorAttributeName, /*bCanBeDefaulted=*/!InSubdivisionModuleAttributeNames.bProvideDebugColor})
91 Объявляет — const TArray<FPCGSubdivisionSubmodule> AllModules = PCGPropertyHelpers::ExtractAttributeSetAsArrayOfStructs<FPCGSubdivisionSubmodule>(ParamData, &PropertyNameMapping, InContext);
93 Вызывает ModulesInfo.Reserve(AllModules.Num())
95 Цикл — for (int32 i = 0; i < AllModules.Num(); ++i)
97   Если (ModulesInfo.Contains(AllModules[i].Symbol))
99     Вызывает PCGLog::LogWarningOnGraph(FText::Format(PCGSubdivisionBase::DuplicatedSymbolText, FText::FromName(AllModules[i].Symbol)), InContext)
100     Переходит к следующей итерации — continue;
103   Вызывает ModulesInfo.Emplace(AllModules[i].Symbol, std::move(AllModules[i]))
106 Записывает в OutModuleInfoParamData значение ParamData
108 Возвращает ModulesInfo
```

<a id="sym-565389"></a>

## FPCGSubdivisionBaseElement::GetModulesInfoMap

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 111 · function

```
PCGSubdivisionBase::FModuleInfoMap FPCGSubdivisionBaseElement::GetModulesInfoMap(FPCGContext * InContext,const UPCGSubdivisionBaseSettings * InSettings,const UPCGParamData * & OutModuleInfoParamData) const
```

AST · строки 111–121

```
113 Если (InSettings->bModuleInfoAsInput)
115   Возвращает GetModulesInfoMap(InContext, InSettings->ModulesInfoAttributeNames, OutModuleInfoParamData)
117 Иначе
119   Возвращает GetModulesInfoMap(InContext, InSettings->ModulesInfo, OutModuleInfoParamData)
```

<a id="sym-565390"></a>

## FPCGSubdivisionBaseElement::GetTokenizedGrammar

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 123 · function

```
PCGGrammar::FTokenizedGrammar FPCGSubdivisionBaseElement::GetTokenizedGrammar(FPCGContext * InContext,const UPCGData * InputData,const UPCGSubdivisionBaseSettings * InSettings,const FModuleInfoMap & InModulesInfo,double & OutMinSize) const
```

AST · строки 123–146

```
125 Объявляет — FString Grammar = InSettings->GrammarSelection.GrammarString;
127 Если (InSettings->GrammarSelection.bGrammarAsAttribute)
129   Объявляет — const FPCGAttributePropertyInputSelector Selector = InSettings->GrammarSelection.GrammarAttribute.CopyAndFixLast(InputData);
130   Объявляет — const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputData, Selector);
131   Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InputData, Selector);
132   Если (!Accessor || !Keys)
134     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext)
135     Возвращает {}
138   Если (!Accessor->Get(Grammar, *Keys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
140     Вызывает PCGLog::Metadata::LogFailToGetAttributeError<FString>(Selector, Accessor.Get(), InContext)
141     Возвращает {}
145 Возвращает PCGSubdivisionBase::GetTokenizedGrammar(InContext, Grammar, InModulesInfo, OutMinSize)
```

<a id="sym-565391"></a>

## PCGSubdivisionBase::GetTokenizedGrammar

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 148 · function

```
PCGGrammar::FTokenizedGrammar PCGSubdivisionBase::GetTokenizedGrammar(FPCGContext * InContext,const FString & InGrammar,const FModuleInfoMap & InModulesInfo,double & OutMinSize)
```

AST · строки 148–276

```
150 Объявляет — FPCGGrammarResult Result = PCGGrammar::Parse(InGrammar);
154 Если (!Result.bSuccess)
156   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("GrammarParseFail", "Problem while parsing grammar:"), InContext)
159 Перебор — for (const FPCGGrammarResult::FLog& Log : Result.GetLogs())
161   Выбор ветви — switch (Log.Verbosity)
163     Ветка FPCGGrammarResult::ELogType::Error
164       Вызывает PCGLog::LogErrorOnGraph(Log.Message, InContext)
165       Выходит из ближайшего цикла или switch — break;
166     Ветка FPCGGrammarResult::ELogType::Warning
167       Вызывает PCGLog::LogWarningOnGraph(Log.Message, InContext)
168       Выходит из ближайшего цикла или switch — break;
169     Ветка default
170       Вызывает UE_LOGF(LogPCG, Log, "%ls", *Log.Message.ToString())
171       Выходит из ближайшего цикла или switch — break;
176 Если (!Result.bSuccess)
178   Возвращает {}
182 Объявляет — TSet<FName> UnmatchedTokens;
183 Объявляет — auto BuildNode = [&UnmatchedTokens, &InModulesInfo](PCGGrammar::FTokenizedModule& Module, const PCGGrammar::FModuleDescriptor& Descriptor, auto& RecursiveFn) -> void { if(Descriptor.Type == PCGGrammar::EModuleType::Literal) { if (const FPCGSubdivisionSubmodule* It = InModulesInfo.Find(Descriptor.Symbol)) { Module.UnitSize = It->Size; Module.ConcreteUnitSize = It->Size; Module.bScalable = It->bScalable; Module.bIsValid = true; } else { UnmatchedTokens.Add(Descriptor.Symbol); } } else { // Go through submodules Module.Submodules.Reserve(Descriptor.Submodules.Num()); // In any of the modules that can be expanded, the minimum concrete size is going to be either the MinSize if it's greater than 0, otherwise it will be the minimum of the minimum concrete sizes of all submodules double MinSubmoduleConcreteSize = 0.0; for (const PCGGrammar::FModuleDescriptor& SubDescriptor : Descriptor.Submodules) { PCGGrammar::FTokenizedModule& Submodule = Module.Submodules.Emplace_GetRef(&SubDescriptor); RecursiveFn(Submodule, SubDescriptor, RecursiveFn); if (Submodule.bIsValid) { // Update size/scalable, with Sequence/Root: sum and Stochastic/Priority : min if (Descriptor.Type == PCGGrammar::EModuleType::Root || Descriptor.Type == PCGGrammar::EModuleType::Sequence) { Module.UnitSize += Submodule.GetMinSize(); } else if (Descriptor.Type == PCGGrammar::EModuleType::Stochastic || Descriptor.Type == PCGGrammar::EModuleType::Priority) { if (Module.bIsValid) { Module.UnitSize = FMath::Min(Module.UnitSize, Submodule.GetMinSize()); } else { Module.UnitSize = Submodule.GetMinSize(); } } if (Module.bIsValid) { MinSubmoduleConcreteSize = FMath::Min(MinSubmoduleConcreteSize, Submodule.GetMinConcreteSize()); } else { MinSubmoduleConcreteSize = Submodule.GetMinConcreteSize(); } Module.bScalable |= Submodule.bScalable; Module.bIsValid = true; } } // If all expansions of the module lead to nothing, we might as well remove it. if (Module.bIsValid && MinSubmoduleConcreteSize > 0) { Module.ConcreteUnitSize = FMath::Max(Module.UnitSize, MinSubmoduleConcreteSize); } else { Module.bIsValid = false; } } };
257 Если (Result.Root.Submodules.IsEmpty())
259   Возвращает {}
262 Объявляет — PCGGrammar::FTokenizedGrammar TokenizedGrammar;
263 Записывает в TokenizedGrammar.ParsedGrammar значение MakeShared<PCGGrammar::FModuleDescriptor>(MoveTemp(Result.Root))
264 Записывает в TokenizedGrammar.ModuleGrammar значение MakeShared<PCGGrammar::FTokenizedModule>(TokenizedGrammar.ParsedGrammar.Get())
265 Вызывает BuildNode(*TokenizedGrammar.ModuleGrammar, *TokenizedGrammar.ParsedGrammar, BuildNode)
266 Записывает в OutMinSize значение TokenizedGrammar.ModuleGrammar->GetMinSize()
269 Перебор — for (FName UnmatchedToken : UnmatchedTokens)
271   Объявляет — FText WarningMessage = FText::Format(LOCTEXT("UnmatchedTokensInGrammar", "Unmatched token found in grammar: {0}."), FText::FromName(UnmatchedToken));
272   Вызывает PCGLog::LogWarningOnGraph(WarningMessage, InContext)
275 Возвращает TokenizedGrammar
```

<a id="sym-565392"></a>

## PCGSubdivisionBase::GetTokenizedGrammar::__anon61c38aa90102

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 184 · function

```
void PCGSubdivisionBase::GetTokenizedGrammar::__anon61c38aa90102(PCGGrammar::FTokenizedModule& Module, const PCGGrammar::FModuleDescriptor& Descriptor, auto& RecursiveFn)
```

Лямбда AST · строки 184–255

```
183 Захват лямбды — [&UnmatchedTokens, &InModulesInfo]
185 Если (Descriptor.Type == PCGGrammar::EModuleType::Literal)
187   Если (const FPCGSubdivisionSubmodule* It = InModulesInfo.Find(Descriptor.Symbol))
189     Записывает в Module.UnitSize значение It->Size
190     Записывает в Module.ConcreteUnitSize значение It->Size
191     Записывает в Module.bScalable значение It->bScalable
192     Записывает в Module.bIsValid значение true
194   Иначе
196     Вызывает UnmatchedTokens.Add(Descriptor.Symbol)
199 Иначе
202   Вызывает Module.Submodules.Reserve(Descriptor.Submodules.Num())
205   Объявляет — double MinSubmoduleConcreteSize = 0.0;
207   Перебор — for (const PCGGrammar::FModuleDescriptor& SubDescriptor : Descriptor.Submodules)
209     Объявляет — PCGGrammar::FTokenizedModule& Submodule = Module.Submodules.Emplace_GetRef(&SubDescriptor);
210     Вызывает RecursiveFn(Submodule, SubDescriptor, RecursiveFn)
212     Если (Submodule.bIsValid)
215       Если (Descriptor.Type == PCGGrammar::EModuleType::Root || Descriptor.Type == PCGGrammar::EModuleType::Sequence)
217         Обновляет Module.UnitSize операцией += с Submodule.GetMinSize()
219       Иначе
219         Если (Descriptor.Type == PCGGrammar::EModuleType::Stochastic || Descriptor.Type == PCGGrammar::EModuleType::Priority)
221           Если (Module.bIsValid)
223             Записывает в Module.UnitSize значение FMath::Min(Module.UnitSize, Submodule.GetMinSize())
225           Иначе
227             Записывает в Module.UnitSize значение Submodule.GetMinSize()
231       Если (Module.bIsValid)
233         Записывает в MinSubmoduleConcreteSize значение FMath::Min(MinSubmoduleConcreteSize, Submodule.GetMinConcreteSize())
235       Иначе
237         Записывает в MinSubmoduleConcreteSize значение Submodule.GetMinConcreteSize()
240       Обновляет Module.bScalable операцией |= с Submodule.bScalable
241       Записывает в Module.bIsValid значение true
246   Если (Module.bIsValid && MinSubmoduleConcreteSize > 0)
248     Записывает в Module.ConcreteUnitSize значение FMath::Max(Module.UnitSize, MinSubmoduleConcreteSize)
250   Иначе
252     Записывает в Module.bIsValid значение false
```

<a id="sym-565393"></a>

## FPCGSubdivisionBaseElement::GetTokenizedGrammarForPoints

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 278 · function

```
TMap<FString,PCGGrammar::FTokenizedGrammar> FPCGSubdivisionBaseElement::GetTokenizedGrammarForPoints(FPCGContext * InContext,const UPCGBasePointData * InputData,const UPCGSubdivisionBaseSettings * InSettings,const FModuleInfoMap & InModulesInfo,double & OutMinSize) const
```

AST · строки 278–318

```
280 Объявляет — TMap<FString, PCGGrammar::FTokenizedGrammar> Result;
282 Если (InSettings->GrammarSelection.bGrammarAsAttribute)
284   Объявляет — const FPCGAttributePropertyInputSelector Selector = InSettings->GrammarSelection.GrammarAttribute.CopyAndFixLast(InputData);
285   Объявляет — const TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(InputData, Selector);
286   Объявляет — const TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(InputData, Selector);
287   Если (!Accessor || !Keys)
289     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Selector, InContext)
290     Возвращает Result
293   Объявляет — const bool bSuccess = PCGMetadataElementCommon::ApplyOnAccessor<FString>(*Keys, *Accessor, [&Result](const FString& InValue, int32) { if (!Result.Contains(InValue)) { Result.Emplace(InValue); } });
301   Если (!bSuccess)
303     Вызывает PCGLog::Metadata::LogFailToGetAttributeError<FString>(Selector, Accessor.Get(), InContext)
304     Возвращает Result
307 Иначе
309   Вызывает Result.Emplace(InSettings->GrammarSelection.GrammarString)
312 Перебор — for (auto& [Grammar, TokenizeGrammar] : Result)
314   Записывает в TokenizeGrammar значение PCGSubdivisionBase::GetTokenizedGrammar(InContext, Grammar, InModulesInfo, OutMinSize)
317 Возвращает Result
```

<a id="sym-565394"></a>

## FPCGSubdivisionBaseElement::GetTokenizedGrammarForPoints::__anon61c38aa90202

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 294 · function

```
FPCGSubdivisionBaseElement::GetTokenizedGrammarForPoints::__anon61c38aa90202(const FString& InValue, int32)
```

Лямбда AST · строки 294–299

```
293 Захват лямбды — [&Result]
295 Если (!Result.Contains(InValue))
297   Вызывает Result.Emplace(InValue)
```

<a id="sym-565395"></a>

## FPCGSubdivisionBaseElement::MatchAndSetAttributes

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 320 · function

```
bool FPCGSubdivisionBaseElement::MatchAndSetAttributes(const TArray<FPCGTaggedData> & InputData,TArray<FPCGTaggedData> & OutputData,const UPCGParamData * InModuleInfoParamData,const UPCGSubdivisionBaseSettings * InSettings,const FPCGMetadataDomainID & InTargetDomain) const
```

AST · строки 320–515

```
322 Вызывает check(InModuleInfoParamData && InModuleInfoParamData->Metadata)
324 Объявляет — const UPCGMetadata* InputMetadata = InModuleInfoParamData->Metadata;
329 Объявляет — TMap<FName, PCGMetadataEntryKey> SymbolToEntryKeyMapping;
330 Если (const FPCGMetadataAttribute<FName>* InSymbolNameAttribute = InputMetadata->GetConstTypedAttribute<FName>(PCGSubdivisionBase::Constants::SymbolAttributeName))
332   Цикл — for (PCGMetadataEntryKey EntryKey = InputMetadata->GetItemKeyCountForParent(); EntryKey < InputMetadata->GetItemCountForChild(); ++EntryKey)
334     Объявляет — const FName Symbol = InSymbolNameAttribute->GetValueFromItemKey(EntryKey);
335     Если (!SymbolToEntryKeyMapping.Contains(Symbol))
337       Вызывает SymbolToEntryKeyMapping.Emplace(Symbol, EntryKey)
341 Иначе
341   Если (const FPCGMetadataAttribute<FString>* InSymbolStrAttribute = InputMetadata->GetConstTypedAttribute<FString>(PCGSubdivisionBase::Constants::SymbolAttributeName))
343     Цикл — for (PCGMetadataEntryKey EntryKey = InputMetadata->GetItemKeyCountForParent(); EntryKey < InputMetadata->GetItemCountForChild(); ++EntryKey)
345       Объявляет — const FName Symbol(InSymbolStrAttribute->GetValueFromItemKey(EntryKey));
346       Если (!SymbolToEntryKeyMapping.Contains(Symbol))
348         Вызывает SymbolToEntryKeyMapping.Emplace(Symbol, EntryKey)
352   Иначе
354     Возвращает false
358 Объявляет — TArray<FName> AttributeNames;
359 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
360 Вызывает InModuleInfoParamData->Metadata->GetAttributes(AttributeNames, AttributeTypes)
361 Вызывает check(AttributeNames.Num() == AttributeTypes.Num())
363 Перебор — for (FPCGTaggedData& TaggedData : OutputData)
366   Если (InputData.ContainsByPredicate([TaggedData](const FPCGTaggedData& InData) { return InData.Data == TaggedData.Data; }))
368     Переходит к следующей итерации — continue;
371   Объявляет — UPCGData* OutData = const_cast<UPCGData*>(TaggedData.Data.Get());
372   Вызывает check(OutData && OutData->MutableMetadata())
374   Объявляет — UPCGMetadata* OutputMetadata = OutData->MutableMetadata();
375   Вызывает check(OutputMetadata)
377   Объявляет — FPCGMetadataDomain* OutputMetadataDomain = OutputMetadata->GetMetadataDomain(InTargetDomain);
379   Если (!OutputMetadataDomain)
381     Переходит к следующей итерации — continue;
384   Объявляет — const bool bSupportMultipleValues = OutputMetadataDomain->SupportsMultiEntries();
387   Объявляет — const FPCGMetadataAttribute<FName>* OutSymbolAttribute = OutputMetadataDomain->GetConstTypedAttribute<FName>(InSettings->SymbolAttributeName);
388   Если (!OutSymbolAttribute)
390     Переходит к следующей итерации — continue;
393   Если (UPCGBasePointData* OutPointData = Cast<UPCGBasePointData>(OutData))
395     Объявляет — TArray<const FPCGMetadataAttributeBase*> InAttributes;
396     Объявляет — TArray<FPCGMetadataAttributeBase*> OutAttributes;
398     Вызывает InAttributes.Reserve(AttributeNames.Num())
399     Вызывает OutAttributes.Reserve(AttributeNames.Num())
402     Перебор — for (const FName AttributeName : AttributeNames)
405       Если (AttributeName == PCGSubdivisionBase::Constants::SymbolAttributeName)
407         Переходит к следующей итерации — continue;
411       Если (OutputMetadataDomain->HasAttribute(AttributeName))
413         Вызывает OutputMetadataDomain->DeleteAttribute(AttributeName)
416       Вызывает InAttributes.Add(InputMetadata->GetConstAttribute(AttributeName))
417       Вызывает OutAttributes.Add(OutputMetadataDomain->CopyAttribute(InAttributes.Last(), AttributeName, /*bKeepParent=*/false, /*bCopyEntries=*/false, /*bCopyValues=*/bSupportMultipleValues))
421     Если (bSupportMultipleValues)
423       Объявляет — TPCGValueRange<int64> MetadataEntryRange = OutPointData->GetMetadataEntryValueRange(/*bAllocate=*/true);
424       Цикл — for (int32 Index = 0; Index < OutPointData->GetNumPoints(); ++Index)
426         Объявляет — const FName Symbol = OutSymbolAttribute->GetValueFromItemKey(MetadataEntryRange[Index]);
428         Если (!SymbolToEntryKeyMapping.Contains(Symbol))
430           Переходит к следующей итерации — continue;
433         Объявляет — const PCGMetadataEntryKey InputEntryKey = SymbolToEntryKeyMapping[Symbol];
435         Если (InputEntryKey == PCGInvalidEntryKey)
437           Переходит к следующей итерации — continue;
440         Цикл — for (int32 i = 0; i < InAttributes.Num(); ++i)
442           Объявляет — PCGMetadataValueKey InputValueKey = InAttributes[i]->GetValueKey(InputEntryKey);
443           Вызывает OutAttributes[i]->SetValueFromValueKey(MetadataEntryRange[Index], InputValueKey)
447     Иначе
449       Объявляет — const FName Symbol = OutSymbolAttribute->GetValueFromItemKey(PCGFirstEntryKey);
451       Если (!SymbolToEntryKeyMapping.Contains(Symbol))
453         Переходит к следующей итерации — continue;
456       Объявляет — const PCGMetadataEntryKey InputEntryKey = SymbolToEntryKeyMapping[Symbol];
458       Если (InputEntryKey == PCGInvalidEntryKey)
460         Переходит к следующей итерации — continue;
463       Если (OutputMetadataDomain->GetItemCountForChild() == 0)
465         Вызывает OutputMetadataDomain->AddEntry()
468       Цикл — for (int32 i = 0; i < InAttributes.Num(); ++i)
470         Вызывает OutAttributes[i]->SetValue(PCGFirstEntryKey, InAttributes[i], InputEntryKey)
474   Иначе
478     Объявляет — const FName Symbol = OutSymbolAttribute->GetValue(PCGDefaultValueKey);
479     Объявляет — const PCGMetadataEntryKey InputEntryKey = SymbolToEntryKeyMapping[Symbol];
481     Объявляет — auto AddAttribute = [InputMetadata, OutputMetadataDomain, InputEntryKey]<typename T>(T Dummy, const FName AttributeName) { const FPCGMetadataAttribute<T>* InAttribute = InputMetadata->GetConstTypedAttribute<T>(AttributeName); check(InAttribute); // Overwrite any existing attribute if (OutputMetadataDomain->HasAttribute(AttributeName)) { OutputMetadataDomain->DeleteAttribute(AttributeName); } OutputMetadataDomain->CreateAttribute<T>(AttributeName, InAttribute->GetValueFromItemKey(InputEntryKey), InAttribute->AllowsInterpolation(), /*bOverrideParent=*/true); };
495     Цикл — for (int32 i = 0; i < AttributeNames.Num(); ++i)
498       Если (AttributeNames[i] == PCGSubdivisionBase::Constants::SymbolAttributeName)
500         Переходит к следующей итерации — continue;
504       Если (OutputMetadataDomain->HasAttribute(AttributeNames[i]))
506         Переходит к следующей итерации — continue;
509       Вызывает PCGMetadataAttribute::CallbackWithRightType(static_cast<int16>(AttributeTypes[i]), AddAttribute, AttributeNames[i])
514 Возвращает true
```

<a id="sym-565396"></a>

## FPCGSubdivisionBaseElement::MatchAndSetAttributes::__anon61c38aa90302

Plugins/PCG/Source/PCG/Private/Elements/Grammar/PCGSubdivisionBase.cpp, строка 366 · function

```
FPCGSubdivisionBaseElement::MatchAndSetAttributes::__anon61c38aa90302(const FPCGTaggedData& InData)
```

Лямбда AST · строки 366–366

```
366 Захват лямбды — [TaggedData]
366 Возвращает InData.Data == TaggedData.Data
```

<a id="sym-565397"></a>

## UPCGLoadDataTableSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 22 · function

```
void UPCGLoadDataTableSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 22–32

```
24 Если (DataTable.IsNull() || IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGLoadDataTableSettings, DataTable)))
26   Завершает вызов без значения
29 Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(DataTable.ToSoftObjectPath());
31 Вызывает OutKeysToSettings.FindOrAdd(Key).Emplace(this, /*bCulling=*/false)
```

<a id="sym-565398"></a>

## UPCGLoadDataTableSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 34 · function

```
FText UPCGLoadDataTableSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Load Data Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает LOCTEXT("NodeTitle", "Load Data Table")
```

<a id="sym-565399"></a>

## UPCGLoadDataTableSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 39 · function

```
FText UPCGLoadDataTableSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Loads data from DataTable asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает LOCTEXT("NodeTooltip", "Loads data from DataTable asset")
```

<a id="sym-565400"></a>

## UPCGLoadDataTableSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 46 · function

```
TArray<FPCGPinProperties> UPCGLoadDataTableSettings::OutputPinProperties() const
```

AST · строки 46–52

```
48 Объявляет — TArray<FPCGPinProperties> PinProperties;
49 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
51 Возвращает PinProperties
```

<a id="sym-565401"></a>

## UPCGLoadDataTableSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 54 · function

```
FPCGDataTypeIdentifier UPCGLoadDataTableSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

AST · строки 54–64

```
56 Вызывает check(InPin)
57 Если (!InPin->IsOutputPin())
59   Возвращает Super::GetCurrentPinTypesID(InPin)
62 Объявляет — FPCGDataTypeIdentifier Result = UPCGDataTypeIdentifierHelpers::GetIdentifierFromLegacyType(OutputType);
63 Возвращает Result.IsValid() ? Result : Super::GetCurrentPinTypesID(InPin)
```

<a id="sym-565402"></a>

## UPCGLoadDataTableSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 66 · function

```
FPCGElementPtr UPCGLoadDataTableSettings::CreateElement() const
```

AST · строки 66–69

```
68 Возвращает MakeShared<FPCGLoadDataTableElement>()
```

<a id="sym-565403"></a>

## FPCGLoadDataTableElement::PrepareLoad

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 71 · function

```
bool FPCGLoadDataTableElement::PrepareLoad(FPCGExternalDataContext * Context) const
```

AST · строки 71–211

```
73 Вызывает check(Context)
74 Объявляет — const UPCGLoadDataTableSettings* Settings = Context->GetInputSettings<UPCGLoadDataTableSettings>();
75 Вызывает check(Settings)
78 Если (Settings->DataTable.IsNull())
80   Возвращает true
84 Если (!Context->WasLoadRequested())
86   Если (!Context->RequestResourceLoad(Context, { Settings->DataTable.ToSoftObjectPath() }, !Settings->bSynchronousLoad))
88     Возвращает false
92 Объявляет — UDataTable* DataTable = Settings->DataTable.Get();
93 Если (!DataTable)
95   Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("DataTableNotLoaded", "Provided Data Table ('{0}') could not be loaded."), FText::FromString(Settings->DataTable.ToString())))
96   Возвращает true
100 Объявляет — const UScriptStruct* RowStruct = DataTable->GetRowStruct();
101 Если (!RowStruct)
103   Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("DataTableNoRowStruct", "Provided Data Table ('{0}') does not have a valid row definition."), FText::FromString(Settings->DataTable.ToString())))
104   Возвращает true
108 Если (DataTable->GetRowMap().IsEmpty())
110   Вызывает PCGE_LOG(Warning, GraphAndLog, FText::Format(LOCTEXT("DataTableIsEmpty", "Provided Data Table ('{0}') is empty."), FText::FromString(Settings->DataTable.ToString())))
111   Возвращает true
115 Объявляет — UPCGData* OutData = nullptr;
116 Объявляет — UPCGMetadata* OutMetadata = nullptr;
118 Если (Settings->OutputType == EPCGExclusiveDataType::Point)
120   Объявляет — UPCGBasePointData* PointData = FPCGContext::NewPointData_AnyThread(Context);
123   Вызывает PointData->SetNumPoints(DataTable->GetRowMap().Num())
125   Вызывает check(PointData)
126   Записывает в OutData значение PointData
127   Записывает в OutMetadata значение PointData->MutableMetadata()
129 Иначе
129   Если (Settings->OutputType == EPCGExclusiveDataType::Param)
131     Объявляет — UPCGParamData* ParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
132     Вызывает check(ParamData)
133     Записывает в OutData значение ParamData
134     Записывает в OutMetadata значение ParamData->MutableMetadata()
136   Иначе
138     Вызывает ensure(0)
139     Вызывает PCGE_LOG(Error, GraphAndLog, LOCTEXT("Output format not supported", "Unable to load data table to selected output type"))
140     Возвращает true
143 Объявляет — FPCGExternalDataContext::FPointDataAccessorsMapping& PointDataAccessorMapping = Context->PointDataAccessorsMapping.Emplace_GetRef();
144 Записывает в PointDataAccessorMapping.Data значение OutData
145 Записывает в PointDataAccessorMapping.Metadata значение OutMetadata
148 Цикл — for (TFieldIterator<const FProperty> FieldIt(RowStruct, EFieldIterationFlags::IncludeSuper); FieldIt; ++FieldIt)
150   Объявляет — FString FieldName = RowStruct->GetAuthoredNameForField(*FieldIt);
153   Объявляет — TUniquePtr<IPCGAttributeAccessor> DataAccessor = PCGAttributeAccessorHelpers::CreatePropertyAccessor(*FieldIt);
155   Если (!DataAccessor)
157     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("DataTableFieldTypeNotSupported", "Provided Data Table ('{0}') property '{1}' is not of a supported type."), FText::FromString(Settings->DataTable.ToString()), FText::FromString(RowStruct->GetAuthoredNameForField(*FieldIt))))
158     Переходит к следующей итерации — continue;
162   Объявляет — FPCGAttributePropertyOutputSelector PointPropertySelector;
164   Если (const FPCGAttributePropertySelector* MappedField = Settings->AttributeMapping.Find(FieldName))
166     Вызывает PointPropertySelector.ImportFromOtherSelector(*MappedField)
167     Записывает в FieldName значение PointPropertySelector.GetName().ToString()
169   Иначе
171     Вызывает PointPropertySelector.Update(FieldName)
174   Если (PointPropertySelector.GetSelection() == EPCGAttributePropertySelection::Attribute)
177     Объявляет — const void* FirstRow = DataTable->GetRowMap().CreateConstIterator().Value();
178     Вызывает OutMetadata->CreateAttributeFromDataProperty(FName(FieldName), FirstRow, *FieldIt)
181   Объявляет — TUniquePtr<IPCGAttributeAccessor> PointPropertyAccessor = PCGAttributeAccessorHelpers::CreateAccessor(OutData, PointPropertySelector);
183   Если (!PointPropertyAccessor)
185     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("UnableToCreatePointProperty", "Unable to create/access point property/attribute '{0}'."), FText::FromString(FieldName)))
186     Переходит к следующей итерации — continue;
190   Если (!PCG::Private::IsBroadcastable(DataAccessor->GetUnderlyingType(), PointPropertyAccessor->GetUnderlyingType()))
192     Объявляет — FText InputTypeName = FText::FromString(PCG::Private::GetTypeName(DataAccessor->GetUnderlyingType()));
193     Объявляет — FText OutputTypeName = FText::FromString(PCG::Private::GetTypeName(PointPropertyAccessor->GetUnderlyingType()));
195     Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("CannotBroadcastTypes", "Cannot convert input type '{0}' into output type '{1}'"), InputTypeName, OutputTypeName))
196     Переходит к следующей итерации — continue;
199   Вызывает PointDataAccessorMapping.RowToPointAccessors.Emplace(MoveTemp(DataAccessor), MoveTemp(PointPropertyAccessor), PointPropertySelector)
202 Если (!Context->PointDataAccessorsMapping.IsEmpty())
204   Объявляет — FPCGTaggedData& OutTaggedData = Context->OutputData.TaggedData.Emplace_GetRef();
205   Записывает в OutTaggedData.Data значение OutData
207   Записывает в Context->bDataPrepared значение true
210 Возвращает true
```

<a id="sym-565404"></a>

## FPCGLoadDataTableElement::ExecuteLoad

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataTableElement.cpp, строка 214 · function

```
bool FPCGLoadDataTableElement::ExecuteLoad(FPCGExternalDataContext * Context) const
```

AST · строки 214–281

```
216 Вызывает check(Context)
218 Если (Context->PointDataAccessorsMapping.IsEmpty())
220   Возвращает true
223 Объявляет — const UPCGLoadDataTableSettings* Settings = Context->GetInputSettings<UPCGLoadDataTableSettings>();
224 Вызывает check(Settings)
227 Объявляет — UDataTable* DataTable = Settings->DataTable.LoadSynchronous();
228 Вызывает check(DataTable)
231 Вызывает check(Context->PointDataAccessorsMapping.Num() == 1)
232 Объявляет — FPCGExternalDataContext::FPointDataAccessorsMapping& PointDataAccessorMapping = Context->PointDataAccessorsMapping[0];
235 Объявляет — UPCGData* Data = PointDataAccessorMapping.Data;
236 Вызывает check(Data)
238 Если (UPCGParamData* ParamData = Cast<UPCGParamData>(Data))
240   Вызывает check(ParamData->Metadata)
241   Объявляет — TArray<FName> AttributeNames;
242   Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
243   Вызывает ParamData->Metadata->GetAttributes(AttributeNames, AttributeTypes)
245   Объявляет — TArray<FPCGMetadataAttributeBase*> Attributes;
246   Перебор — for (const FName AttributeName : AttributeNames)
248     Вызывает Attributes.Add(ParamData->Metadata->GetMutableAttribute(AttributeName))
251   Цикл — for (int32 EntryIndex = 0; EntryIndex < DataTable->GetRowMap().Num(); ++EntryIndex)
253     Объявляет — const PCGMetadataEntryKey EntryKey = ParamData->Metadata->AddEntry();
256     Перебор — for (FPCGMetadataAttributeBase* Attribute : Attributes)
258       Вызывает Attribute->SetValueFromValueKey(EntryKey, PCGDefaultValueKey)
263 Объявляет — TArray<void*> AllRows;
264 Вызывает AllRows.Reserve(DataTable->GetRowMap().Num())
265 Цикл — for (TMap<FName, uint8*>::TConstIterator RowMapIter(DataTable->GetRowMap().CreateConstIterator()); RowMapIter; ++RowMapIter)
267   Вызывает AllRows.Add(RowMapIter.Value())
270 Записывает в PointDataAccessorMapping.RowKeys значение MakeUnique<FPCGAttributeAccessorKeysGenericPtrs>(AllRows)
272 Ветка препроцессора — #if WITH_EDITOR
274   Если (Context->IsValueOverriden(GET_MEMBER_NAME_CHECKED(UPCGLoadDataTableSettings, DataTable)))
276     Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(Context, FPCGSelectionKey::CreateFromPath(DataTable), /*bIsCulled=*/false)
280 Возвращает FPCGExternalDataElement::ExecuteLoad(Context)
```

<a id="sym-565405"></a>

## UPCGDataViewToStringSettings::UPCGDataViewToStringSettings

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 13 · function

```
UPCGDataViewToStringSettings::UPCGDataViewToStringSettings()
```

AST · строки 13–16

```
15 Вызывает ConverterParameters.InitializeAs(FPCGDataViewCSVParameters::StaticStruct())
```

<a id="sym-565406"></a>

## UPCGDataViewToStringSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 19 · function

```
EPCGChangeType UPCGDataViewToStringSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 19–29

```
21 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
23 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGDataViewToStringSettings, ConverterClass))
25   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
28 Возвращает ChangeType
```

<a id="sym-565407"></a>

## UPCGDataViewToStringSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 31 · function

```
void UPCGDataViewToStringSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 31–46

```
33 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
35 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGDataViewToStringSettings, ConverterClass))
37   Если (const UPCGDataViewConverterBase* ConverterCDO = ConverterClass ? ConverterClass->GetDefaultObject<UPCGDataViewConverterBase>() : nullptr)
39     Вызывает ConverterParameters.InitializeAs(ConverterCDO->GetParameterStruct())
41   Иначе
43     Вызывает ConverterParameters.Reset()
```

<a id="sym-565408"></a>

## UPCGDataViewToStringSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 49 · function

```
TArray<FPCGPinProperties> UPCGDataViewToStringSettings::InputPinProperties() const
```

AST · строки 49–54

```
51 Объявляет — TArray<FPCGPinProperties> PinProperties;
52 Вызывает PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, FPCGDataTypeInfoDataView::AsId()).SetRequiredPin()
53 Возвращает PinProperties
```

<a id="sym-565409"></a>

## UPCGDataViewToStringSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 56 · function

```
TArray<FPCGPinProperties> UPCGDataViewToStringSettings::OutputPinProperties() const
```

AST · строки 56–63

```
58 Объявляет — TArray<FPCGPinProperties> PinProperties;
59 Объявляет — FPCGDataTypeIdentifier StringType = EPCGDataType::Param;
60 Записывает в StringType.CustomSubtype значение static_cast<int32>(EPCGMetadataTypes::String)
61 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, StringType)
62 Возвращает PinProperties
```

<a id="sym-565410"></a>

## UPCGDataViewToStringSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 65 · function

```
FPCGElementPtr UPCGDataViewToStringSettings::CreateElement() const
```

AST · строки 65–68

```
67 Возвращает MakeShared<FPCGDataViewToStringElement>()
```

<a id="sym-565411"></a>

## UPCGDataViewToStringSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 71 · function

```
TArray<FPCGSettingsOverridableParam> UPCGDataViewToStringSettings::GatherOverridableParams() const
```

AST · строки 71–83

```
73 Объявляет — TArray<FPCGSettingsOverridableParam> OverridableParams = Super::GatherOverridableParams();
75 Если (ConverterParameters.IsValid())
77   Объявляет — PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig Config{};
78   Записывает в Config.bExtractArrays значение true
79   Возвращает PCGSettingsHelpers::GetAllOverridableParams(ConverterParameters.GetScriptStruct(), Config)
82 Возвращает {}
```

<a id="sym-565412"></a>

## UPCGDataViewToStringSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 86 · function

```
void UPCGDataViewToStringSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

AST · строки 86–105

```
88 Объявляет — bool bFound = false;
90 Если (!Param.PropertiesNames.IsEmpty() && !Param.Properties.IsEmpty())
92   Объявляет — const UScriptStruct* ScriptStruct = ConverterParameters.GetScriptStruct();
93   Объявляет — const FProperty* Property = ScriptStruct ? ScriptStruct->FindPropertyByName(Param.PropertiesNames[0]) : nullptr;
94   Если (Property && ensure(Param.Properties[0]->GetOwnerStruct() == ScriptStruct))
96     Записывает в Param.PropertyClass значение ScriptStruct
97     Записывает в bFound значение true
101 Если (!bFound)
103   Вызывает Super::FixingOverridableParamPropertyClass(Param)
```

<a id="sym-565413"></a>

## FPCGDataViewToStringExecutionContext::GetExternalStructContainerForOverridableParam

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 107 · function

```
FStructView FPCGDataViewToStringExecutionContext::GetExternalStructContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

AST · строки 107–118

```
109 Объявляет — UPCGDataViewToStringSettings* Settings = GetMutableInputSettings<UPCGDataViewToStringSettings>();
110 Если (Settings && Settings->ConverterParameters.IsValid() && !InParam.PropertiesNames.IsEmpty() && Settings->ConverterParameters.GetScriptStruct()->FindPropertyByName(InParam.PropertiesNames[0]))
112   Возвращает Settings->ConverterParameters
114 Иначе
116   Возвращает nullptr
```

<a id="sym-565414"></a>

## FPCGDataViewToStringElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 120 · function

```
bool FPCGDataViewToStringElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 120–173

```
122 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataViewToStringElement::Execute)
124 Объявляет — const UPCGDataViewToStringSettings* Settings = InContext->GetInputSettings<UPCGDataViewToStringSettings>();
125 Вызывает check(Settings)
127 Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
128 Если (Inputs.IsEmpty())
130   Возвращает true
133 Если (!Settings->ConverterClass)
135   Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidConverterClass", "Converter class is invalid."), InContext)
136   Возвращает true
139 Перебор — for (const FPCGTaggedData& Input : Inputs)
141   Объявляет — const UPCGDataViewData* DataViewData = Cast<UPCGDataViewData>(Input.Data);
142   Если (!DataViewData)
144     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
145     Возвращает true
148   Объявляет — const FPCGDataView& DataView = DataViewData->GetDataView();
149   Если (!DataView.IsValid())
151     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidDataView", "Data View selection is empty or internal data is no longer valid."))
152     Возвращает true
155   Объявляет — const UPCGDataViewConverterBase* ConverterCDO = Settings->ConverterClass->GetDefaultObject<UPCGDataViewConverterBase>();
156   Объявляет — TValueOrError<FString, FText> Result = ConverterCDO->SerializeToString(DataView, Settings->ConverterParameters);
157   Если (Result.HasError())
159     Вызывает PCGLog::LogErrorOnGraph(Result.GetError(), InContext)
160     Возвращает true
163   Объявляет — UPCGParamData* ParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
164   Объявляет — FPCGMetadataAttribute<FString>* Attribute = ParamData->Metadata->CreateAttribute<FString>(DataView.ViewedData->GetFName(), Result.GetValue(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false);
165   Вызывает check(Attribute)
166   Вызывает ParamData->Metadata->AddEntry()
168   Объявляет — FPCGTaggedData& Out = InContext->OutputData.TaggedData.Emplace_GetRef(Input);
169   Записывает в Out.Data значение ParamData
172 Возвращает true
```

<a id="sym-565415"></a>

## FPCGDataViewToStringElement::GetDependenciesCrc

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGDataViewToStringElement.cpp, строка 175 · function

```
void FPCGDataViewToStringElement::GetDependenciesCrc(const FPCGGetDependenciesCrcParams & InParams,FPCGCrc & OutCrc) const
```

AST · строки 175–184

```
177 Объявляет — FPCGCrc Crc;
178 Вызывает IPCGElement::GetDependenciesCrc(InParams, Crc)
180 Объявляет — const UPCGDataViewToStringSettings* Settings = CastChecked<UPCGDataViewToStringSettings>(InParams.Settings);
181 Вызывает Crc.Combine(Settings->GetOrComputeCrc(/*bFullDataCrc=*/false))
183 Записывает в OutCrc значение Crc
```

<a id="sym-565416"></a>

## PCGExportSelectedAttributes::Helpers::AddAllPointPropertySelectors

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 49 · function

```
void PCGExportSelectedAttributes::Helpers::AddAllPointPropertySelectors(TArray<FPCGAttributePropertySelector> & InOutSelectors)
```

AST · строки 49–59

```
52 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties::Transform))
53 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties::Density))
54 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties::BoundsMin))
55 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties::BoundsMax))
56 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties::Color))
57 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties::Steepness))
58 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePointPropertySelector(EPCGPointProperties::Seed))
```

<a id="sym-565417"></a>

## PCGExportSelectedAttributes::Helpers::AddAllSplinePropertySelectors

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 61 · function

```
void PCGExportSelectedAttributes::Helpers::AddAllSplinePropertySelectors(TArray<FPCGAttributePropertySelector> & InOutSelectors)
```

AST · строки 61–69

```
63 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePropertySelector(TEXT("Position")))
64 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePropertySelector(TEXT("Rotation")))
65 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePropertySelector(TEXT("Scale")))
66 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePropertySelector(TEXT("ArriveTangent")))
67 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePropertySelector(TEXT("LeaveTangent")))
68 Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreatePropertySelector(TEXT("InterpType")))
```

<a id="sym-565418"></a>

## PCGExportSelectedAttributes::Helpers::AddAllAttributeSelectors

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 71 · function

```
void PCGExportSelectedAttributes::Helpers::AddAllAttributeSelectors(const UPCGData * InData,TArray<FPCGAttributePropertySelector> & InOutSelectors)
```

AST · строки 71–85

```
73 Вызывает check(InData)
74 Вызывает check(InData->ConstMetadata())
76 Объявляет — TArray<FPCGAttributeIdentifier> AttributeNames;
77 Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
78 Вызывает InData->ConstMetadata()->GetAllAttributes(AttributeNames, AttributeTypes)
79 Вызывает check(AttributeNames.Num() == AttributeTypes.Num())
81 Цикл — for (int32 Index = 0; Index < AttributeNames.Num(); ++Index)
83   Вызывает InOutSelectors.Add(FPCGAttributePropertySelector::CreateAttributeSelector(AttributeNames[Index].Name))
```

<a id="sym-565419"></a>

## PCGExportSelectedAttributes::Helpers::String::MergeFileName

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 89 · function

```
FString PCGExportSelectedAttributes::Helpers::String::MergeFileName(const FString & Path,const FString & File,const FString & Ext)
```

AST · строки 89–97

```
91 Если (Path.IsEmpty() || File.IsEmpty() || Ext.IsEmpty())
93   Возвращает FString()
96 Возвращает FString::Format(TEXT("{0}/{1}{2}"), {Path, File, Ext})
```

<a id="sym-565420"></a>

## PCGExportSelectedAttributes::Helpers::String::ToPrecisionString

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 99 · function

```
void PCGExportSelectedAttributes::Helpers::String::ToPrecisionString(const double Value,const int32 Precision,FString & OutString)
```

AST · строки 99–102

```
101 Записывает в OutString значение FString::SanitizeFloat(Value, Precision)
```

<a id="sym-565421"></a>

## UPCGExportSelectedAttributesSettings::UPCGExportSelectedAttributesSettings

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 109 · function

```
UPCGExportSelectedAttributesSettings::UPCGExportSelectedAttributesSettings()
```

Передаёт управление AttributeSelectors.Emplace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–113

```
112 Вызывает AttributeSelectors.Emplace()
```

<a id="sym-565422"></a>

## UPCGExportSelectedAttributesSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 115 · function

```
TArray<FPCGPinProperties> UPCGExportSelectedAttributesSettings::InputPinProperties() const
```

AST · строки 115–121

```
117 Объявляет — TArray<FPCGPinProperties> PinProperties;
118 Вызывает PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/false, /*bInAllowMultipleData=*/false).SetRequiredPin()
120 Возвращает PinProperties
```

<a id="sym-565423"></a>

## UPCGExportSelectedAttributesSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 123 · function

```
TArray<FPCGPinProperties> UPCGExportSelectedAttributesSettings::OutputPinProperties() const
```

AST · строки 123–133

```
125 Объявляет — TArray<FPCGPinProperties> PinProperties;
126 Объявляет — FPCGPinProperties& DepPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any);
127 Ветка препроцессора — #if WITH_EDITOR
128   Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
130 Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
132 Возвращает PinProperties
```

<a id="sym-565424"></a>

## UPCGExportSelectedAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 135 · function

```
FPCGElementPtr UPCGExportSelectedAttributesSettings::CreateElement() const
```

AST · строки 135–138

```
137 Возвращает MakeShared<FPCGExportSelectedAttributesElement>()
```

<a id="sym-565425"></a>

## FPCGExportSelectedAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 140 · function

```
bool FPCGExportSelectedAttributesElement::ExecuteInternal(FPCGContext * Context) const
```

AST с фрагментами · строки 140–437

```
142 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGExportSelectedAttributesElement::Execute)
143 Объявляет — using namespace PCGExportSelectedAttributes;
146 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX || PLATFORM_MAC
148   Объявляет — const UPCGExportSelectedAttributesSettings* Settings = Context->GetInputSettings<UPCGExportSelectedAttributesSettings>();
149   Вызывает check(Settings)
151   Объявляет — const TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
153   Если (Inputs.IsEmpty() || Settings->AttributeSelectors.IsEmpty())
155     Возвращает true
159   Если (Inputs.Num() > 1)
161     Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultInputLabel, Context)
165   Объявляет — FString OutputDirectory = Settings->Path.Path;
166   Если (OutputDirectory.IsEmpty())
168     Ветка препроцессора — #if WITH_EDITOR
169       Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
170       Объявляет — const bool bSuccess = DesktopPlatform->OpenDirectoryDialog(nullptr, TEXT("Choose output directory"), FPaths::GameUserDeveloperDir(), OutputDirectory);
172       Если (!bSuccess || OutputDirectory.IsEmpty())
172         Операция — 
175     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidDirectoryError", "Invalid or empty export directory: {0}"), FText::FromString(OutputDirectory)), Context)
176     Возвращает true
180   Если (Settings->FileName.IsEmpty())
182     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("EmptyFileName", "A valid file name is required."), Context)
183     Возвращает true
186   Ветка препроцессора — #if WITH_EDITOR
187     Объявляет — FScopedTransaction Transaction(LOCTEXT("ExportingSelectedAttributes", "Exporting Selected Attributes from PCG"), Context->ExecutionSource.Get() && Context->ExecutionSource->GetExecutionState().UseTransactions());
191   Объявляет — FArchive* Archive = nullptr;
192   Объявляет — TSharedPtr<FJsonObject> RootJsonObject = nullptr;
194   Объявляет — using namespace PCG::IO::Constants;
196   Если (Settings->Format == EPCGExportAttributesFormat::Binary)
198     Объявляет — FString FinalPath = *Helpers::String::MergeFileName(OutputDirectory, Settings->FileName, PCG::IO::Binary::Constants::Extension);
199     Записывает в Archive значение IFileManager::Get().CreateFileWriter(*FinalPath)
200     Если (!Archive)
202       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("FileWriterInvalidPath", "Could not create a valid archive writer with path: {0}"), FText::FromString(FinalPath)), Context)
203       Возвращает true
207     Вызывает Archive->SetCustomVersion(FCustomExportVersion::GUID, FCustomExportVersion::LatestVersion, FCustomExportVersion::GetFriendlyName())
210     Если (Settings->bAddCustomDataVersion)
212       Объявляет — int32 CustomVersion = Settings->CustomVersion;
213       Операция — *Archive << CustomVersion
216   Иначе
216     Если (Settings->Format == EPCGExportAttributesFormat::Json)
218       Записывает в RootJsonObject значение MakeShared<FJsonObject>()
221       Объявляет — TSharedPtr<FJsonObject> JsonHeaderObject = MakeShared<FJsonObject>();
222       Вызывает PCG::IO::Json::Helpers::AppendVersionToHeader(JsonHeaderObject, FCustomExportVersion::LatestVersion)
223       Вызывает JsonHeaderObject->SetNumberField(TEXT("custom_data_version"), Settings->bAddCustomDataVersion ? Settings->CustomVersion : -1)
224       Вызывает RootJsonObject->SetObjectField(TEXT("Header"), std::move(JsonHeaderObject))
227   Объявляет — const UPCGData* InputData = Inputs[0].Data;
228   Объявляет — const UPCGMetadata* Metadata = InputData ? InputData->ConstMetadata() : nullptr;
229   Если (!InputData || !Metadata)
231     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(Context)
232     Возвращает true
235   Объявляет — TArray<FPCGAttributePropertySelector> AttributeSelectors;
237   Если (Settings->bExportAllAttributes)
239     Объявляет — using namespace Helpers;
244     Если (InputData->IsA<UPCGBasePointData>())
246       Вызывает AddAllPointPropertySelectors(AttributeSelectors)
248     Иначе
248       Если (InputData->IsA<UPCGSplineData>())
250         Вызывает AddAllSplinePropertySelectors(AttributeSelectors)
253     Вызывает AddAllAttributeSelectors(InputData, AttributeSelectors)
255   Иначе
257     Перебор — for (const FPCGAttributePropertyInputSelector& Selector : Settings->AttributeSelectors)
259       Вызывает AttributeSelectors.Emplace(Selector.CopyAndFixLast(InputData))
264   Объявляет — FSourceDataArray SourceData;
265   Вызывает SourceData.Reserve(Settings->AttributeSelectors.Num())
267   Перебор — for (FPCGAttributePropertySelector& Selector : AttributeSelectors)
269     Объявляет — FAccessorData Data;
270     Записывает в Data.Selector значение std::move(Selector)
271     Записывает в Data.Accessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(InputData, Data.Selector)
272     Записывает в Data.Keys значение PCGAttributeAccessorHelpers::CreateConstKeys(InputData, Data.Selector)
273     Если (Data.Accessor && Data.Keys)
275       Вызывает SourceData.Emplace(std::move(Data))
277     Иначе
279       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(Data.Selector, Context)
283   Если (SourceData.IsEmpty())
285     Возвращает true
288   Если (Settings->Format == EPCGExportAttributesFormat::Binary)
290     Вызывает check(Archive)
293     Перебор — for (const FAccessorData& Data : SourceData)
295       Вызывает PCGMetadataAttribute::CallbackWithRightType(Data.Accessor->GetUnderlyingType(), [Archive, &Data, Context]<typename T>(const T&) { TArray<T> Values; if (PCGAttributeAccessorHelpers::ExtractAllValues(Data.Accessor.Get(), Data.Keys.Get(), Values, EPCGAttributeAccessorFlags::StrictType)) { *Archive << Values; } else { PCGLog::Metadata::LogFailToGetAttributeError(Data.Selector, Context); } })
309   Иначе
309     Если (Settings->Format == EPCGExportAttributesFormat::Json)
311       Вызывает check(RootJsonObject)
313       Объявляет — TArray<TTuple<FString, TArray<TSharedPtr<FJsonValue>>>> AllSourceJsonValues;
314       Вызывает AllSourceJsonValues.SetNum(SourceData.Num())
316       Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceData.Num(); ++SourceIndex)
318         Объявляет — FAccessorData& Data = SourceData[SourceIndex];
319         Объявляет — FString& SourceName = AllSourceJsonValues[SourceIndex].Get<0>();
320         Записывает в SourceName значение Data.Selector.ToString()
322         Объявляет — TArray<TSharedPtr<FJsonValue>>& SourceJsonValues = AllSourceJsonValues[SourceIndex].Get<1>();
324         Вызывает PCGMetadataAttribute::CallbackWithRightType(Data.Accessor->GetUnderlyingType(), [&Data, &SourceJsonValues]<typename T>(const T&) { // For floating point values and containers (FVector, FRotator, FTransform, etc.), use the Json numerical to maintain precision. if constexpr (PCG::Private::MetadataTraits<T>::IsFloatingPoint) { TArray<T> Values; PCGAttributeAccessorHelpers::ExtractAllValues(Data.Accessor.Get(), Data.Keys.Get(), Values, EPCGAttributeAccessorFlags::StrictType); SourceJsonValues.Reserve(Values.Num()); Algo::Transform(Values, SourceJsonValues, [&Data](const T& Value) { return PCG::IO::Json::Helpers::ConvertFloatingPointType(Value); }); } else // For everything else, automatically broadcast it to string { TArray<FString> Values; PCGAttributeAccessorHelpers::ExtractAllValues(Data.Accessor.Get(), Data.Keys.Get(), Values, EPCGAttributeAccessorFlags::AllowBroadcast); SourceJsonValues.Reserve(Values.Num()); Algo::Transform(Values, SourceJsonValues, [](const FString& Value) { return MakeShared<FJsonValueString>(Value); }); } })
353       Если (Settings->Layout == EPCGExportAttributesLayout::ByElement)
355         Вызывает check(!SourceData.IsEmpty())
357         Объявляет — const int32 ElementNum = SourceData[0].Keys->GetNum();
358         Цикл — for (int32 ElementIndex = 0; ElementIndex < ElementNum; ++ElementIndex)
360           Объявляет — TSharedPtr<FJsonObject> ElementJsonObject = MakeShared<FJsonObject>();
362           Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceData.Num(); ++SourceIndex)
364             Вызывает check(AllSourceJsonValues.IsValidIndex(SourceIndex))
366             Объявляет — TArray<TSharedPtr<FJsonValue>>& SourceValues = AllSourceJsonValues[SourceIndex].Get<1>();
367             Объявляет — const FString& SourceName = AllSourceJsonValues[SourceIndex].Get<0>();
369             Вызывает check(SourceValues.IsValidIndex(ElementIndex))
371             Вызывает check(SourceValues[ElementIndex]->Type == EJson::Array || SourceValues[ElementIndex]->Type == EJson::Number || SourceValues[ElementIndex]->Type == EJson::String || SourceValues[ElementIndex]->Type == EJson::Object)
376             Вызывает ElementJsonObject->SetField(SourceName, std::move(SourceValues[ElementIndex]))
379           Вызывает RootJsonObject->SetObjectField( FText::Format(LOCTEXT("JsonElementPrefixFormat", "Element [{0}]"), FText::AsNumber(ElementIndex)).ToString(), std::move(ElementJsonObject))
384       Иначе
384         Если (Settings->Layout == EPCGExportAttributesLayout::ByAttribute)
386           Цикл — for (int32 SourceIndex = 0; SourceIndex < SourceData.Num(); ++SourceIndex)
388             Вызывает check(AllSourceJsonValues.IsValidIndex(SourceIndex))
390             Объявляет — TArray<TSharedPtr<FJsonValue>>& SourceValues = AllSourceJsonValues[SourceIndex].Get<1>();
391             Объявляет — const FString& SourceName = AllSourceJsonValues[SourceIndex].Get<0>();
393             Вызывает RootJsonObject->SetArrayField(SourceName, std::move(SourceValues))
396         Иначе
398           Вызывает checkNoEntry()
399           Возвращает true
404   Если (Archive)
406     Вызывает Archive->Close()
408   Иначе
408     Если (RootJsonObject)
410       Объявляет — FString JsonString;
412       Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonString);
413       Если (!FJsonSerializer::Serialize(RootJsonObject.ToSharedRef(), JsonWriter))
415         Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("JsonSerializationError", "Serialization of Json data failed."), Context)
416         Возвращает true
419       Объявляет — const FString FinalPath = Helpers::String::MergeFileName(OutputDirectory, Settings->FileName, TEXT(".json"));
420       Если (!FFileHelper::SaveStringToFile(JsonString, *FinalPath))
422         Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("JsonInvalidPath", "Could not create a valid Json file with path: {0}"), FText::FromString(FinalPath)), Context)
423         Возвращает true
426     Иначе
429       Вызывает checkNoEntry()
432   Ветка препроцессора — #else // Not Windows, Linux, or Mac
433     Вызывает UE_LOGF(LogPCG, Verbose, "Running 'Export Selected Attributes' node, which has been disabled on this platform.")
436 Возвращает true
```

<a id="sym-565426"></a>

## FPCGExportSelectedAttributesElement::ExecuteInternal::__anone1a849620102

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 334 · function

```
FPCGExportSelectedAttributesElement::ExecuteInternal::__anone1a849620102(const T& Value)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — [&Data]
335 Возвращает PCG::IO::Json::Helpers::ConvertFloatingPointType(Value)
```

<a id="sym-565427"></a>

## FPCGExportSelectedAttributesElement::ExecuteInternal::__anone1a849620202

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExportSelectedAttributes.cpp, строка 345 · function

```
FPCGExportSelectedAttributesElement::ExecuteInternal::__anone1a849620202(const FString& Value)
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — []
346 Возвращает MakeShared<FJsonValueString>(Value)
```

<a id="sym-565428"></a>

## FPCGExternalDataElement::CreateContext

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExternalData.cpp, строка 12 · function

```
FPCGContext * FPCGExternalDataElement::CreateContext()
```

AST · строки 12–15

```
14 Возвращает new FPCGExternalDataContext()
```

<a id="sym-565429"></a>

## FPCGExternalDataElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExternalData.cpp, строка 17 · function

```
bool FPCGExternalDataElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 17–24

```
19 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGExternalDataElement::PrepareData)
20 Объявляет — FPCGExternalDataContext* Context = static_cast<FPCGExternalDataContext*>(InContext);
21 Вызывает check(Context)
23 Возвращает PrepareLoad(Context)
```

<a id="sym-565430"></a>

## FPCGExternalDataElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExternalData.cpp, строка 26 · function

```
bool FPCGExternalDataElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 26–38

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGExternalDataElement::Execute)
29 Объявляет — FPCGExternalDataContext* Context = static_cast<FPCGExternalDataContext*>(InContext);
30 Вызывает check(Context)
32 Если (!Context->bDataPrepared)
34   Возвращает true
37 Возвращает ExecuteLoad(Context)
```

<a id="sym-565431"></a>

## FPCGExternalDataElement::ExecuteLoad

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExternalData.cpp, строка 40 · function

```
bool FPCGExternalDataElement::ExecuteLoad(FPCGExternalDataContext * Context) const
```

AST · строки 40–90

```
42 Вызывает check(Context)
45 Перебор — for (FPCGExternalDataContext::FPointDataAccessorsMapping& PointDataAccessorMapping : Context->PointDataAccessorsMapping)
47   Объявляет — UPCGData* Data = PointDataAccessorMapping.Data;
48   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys>& RowKeys = PointDataAccessorMapping.RowKeys;
50   Перебор — for (FPCGExternalDataContext::FRowToPointAccessors& RowToPointAccessor : PointDataAccessorMapping.RowToPointAccessors)
52     Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> PointKeys = PCGAttributeAccessorHelpers::CreateKeys(Data, RowToPointAccessor.Selector);
54     Объявляет — auto Operation = [&RowKeys, &RowToPointAccessor, &PointKeys](auto Dummy) { using OutputType = decltype(Dummy); OutputType Value{}; EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast; const int32 NumberOfElements = PointKeys->GetNum(); constexpr int32 ChunkSize = 256; TArray<OutputType, TInlineAllocator<ChunkSize>> TempValues; TempValues.SetNum(ChunkSize); const int32 NumberOfIterations = (NumberOfElements + ChunkSize - 1) / ChunkSize; for (int32 i = 0; i < NumberOfIterations; ++i) { const int32 StartIndex = i * ChunkSize; const int32 Range = FMath::Min(NumberOfElements - StartIndex, ChunkSize); TArrayView<OutputType> View(TempValues.GetData(), Range); RowToPointAccessor.RowAccessor->GetRange<OutputType>(View, StartIndex, *RowKeys, Flags); RowToPointAccessor.PointAccessor->SetRange<OutputType>(View, StartIndex, *PointKeys, Flags); } return true; };
82     Если (!PCGMetadataAttribute::CallbackWithRightType(RowToPointAccessor.PointAccessor->GetUnderlyingType(), Operation))
84       Вызывает PCGE_LOG(Warning, GraphAndLog, LOCTEXT("ErrorGettingSettingValues", "Error while getting/setting values"))
89 Возвращает true
```

<a id="sym-565432"></a>

## FPCGExternalDataElement::ExecuteLoad::__anon1d7bbc8d0102

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGExternalData.cpp, строка 55 · function

```
FPCGExternalDataElement::ExecuteLoad::__anon1d7bbc8d0102(auto Dummy)
```

Лямбда AST · строки 55–80

```
54 Захват лямбды — [&RowKeys, &RowToPointAccessor, &PointKeys]
56 Операция — using OutputType = decltype(Dummy);
57 Объявляет — OutputType Value{};
59 Объявляет — EPCGAttributeAccessorFlags Flags = EPCGAttributeAccessorFlags::AllowBroadcast;
61 Объявляет — const int32 NumberOfElements = PointKeys->GetNum();
62 Объявляет — constexpr int32 ChunkSize = 256;
64 Объявляет — TArray<OutputType, TInlineAllocator<ChunkSize>> TempValues;
65 Вызывает TempValues.SetNum(ChunkSize)
67 Объявляет — const int32 NumberOfIterations = (NumberOfElements + ChunkSize - 1) / ChunkSize;
69 Цикл — for (int32 i = 0; i < NumberOfIterations; ++i)
71   Объявляет — const int32 StartIndex = i * ChunkSize;
72   Объявляет — const int32 Range = FMath::Min(NumberOfElements - StartIndex, ChunkSize);
73   Объявляет — TArrayView<OutputType> View(TempValues.GetData(), Range);
75   Вызывает RowToPointAccessor.RowAccessor->GetRange<OutputType>(View, StartIndex, *RowKeys, Flags)
76   Вызывает RowToPointAccessor.PointAccessor->SetRange<OutputType>(View, StartIndex, *PointKeys, Flags)
79 Возвращает true
```

<a id="sym-565433"></a>

## UPCGGetAssetListSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGGetAssetList.cpp, строка 29 · function

```
TArray<FPCGPinProperties> UPCGGetAssetListSettings::OutputPinProperties() const
```

AST · строки 29–35

```
31 Объявляет — TArray<FPCGPinProperties> PinProperties;
32 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param)
34 Возвращает PinProperties
```

<a id="sym-565434"></a>

## FPCGGetAssetListElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGGetAssetList.cpp, строка 37 · function

```
bool FPCGGetAssetListElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 37–137

```
39 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGetAssetListElement::Execute)
41 Вызывает check(Context)
43 Объявляет — const UPCGGetAssetListSettings* Settings = Context->GetInputSettings<UPCGGetAssetListSettings>();
44 Вызывает check(Settings)
46 Ветка препроцессора — #if WITH_EDITOR
47   Объявляет — TArray<FAssetData> Assets;
49   Объявляет — FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(TEXT("AssetRegistry"));
50   Если (!AssetRegistryModule)
52     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("AssetRegistryNotLoaded", "The asset registry module is not loaded."), Context)
53     Возвращает true
56   Если (Settings->AssetListSource == EPCGAssetListSource::Folder)
58     Если (!AssetRegistryModule->Get().GetAssetsByPath(FName(*Settings->Directory.Path), Assets, /*bRecursive=*/true))
60       Если (!Settings->bQuiet)
62         Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("FolderInvalid", "Unable to retrieve assets from folder."), Context)
66   Иначе
66     Если (Settings->AssetListSource == EPCGAssetListSource::Collection)
68       Объявляет — FCollectionManagerModule* CollectionManagerPtr = FModuleManager::GetModulePtr<FCollectionManagerModule>("CollectionManager");
69       Если (!CollectionManagerPtr)
71         Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("CollectionManagerModuleNotLoaded", "The collection manager module isn't loaded."), Context)
72         Возвращает true
75       Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer = CollectionManagerPtr->Get().GetProjectCollectionContainer();
76       Если (CollectionContainer)
78         Объявляет — TArray<FSoftObjectPath> AssetPaths;
79         Если (!CollectionContainer->GetAssetsInCollection(Settings->Collection, ECollectionShareType::CST_All, AssetPaths, ECollectionRecursionFlags::SelfAndChildren))
82           Если (!Settings->bQuiet)
84             Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("CollectionEmptyOrInexistant", "Unable to retrieve collection or it is empty."), Context)
87           Возвращает true
89         Иначе
91           Вызывает Algo::Transform(AssetPaths, Assets, [AssetRegistryModule](const FSoftObjectPath& AssetPath) { return AssetRegistryModule->Get().GetAssetByObjectPath(AssetPath); })
94       Иначе
96         Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("UnableToGetCollectionContainer", "Unable to retrieve project collection container."), Context)
97         Возвращает true
100     Иначе
102       Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidAssetListSource", "Invalid asset list source."), Context)
103       Возвращает true
106   Объявляет — UPCGParamData* ParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
107   Вызывает check(ParamData && ParamData->Metadata)
109   Объявляет — FPCGMetadataAttribute<FSoftObjectPath>* AssetReferenceAttribute = ParamData->MutableMetadata()->CreateAttribute<FSoftObjectPath>(PCGGetAsset::AssetReferenceLabel, FSoftObjectPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false);
110   Объявляет — FPCGMetadataAttribute<FSoftClassPath>* ClassPathAttribute = Settings->bGetClassPath ? ParamData->MutableMetadata()->CreateAttribute<FSoftClassPath>(PCGGetAsset::ClassPathLabel, FSoftClassPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false) : nullptr;
111   Объявляет — FPCGMetadataAttribute<FSoftClassPath>* BPClassPathAttribute = Settings->bGetClassPath ? ParamData->MutableMetadata()->CreateAttribute<FSoftClassPath>(PCGGetAsset::BlueprintGeneratedClassPathLabel, FSoftClassPath(), /*bAllowsInterpolation=*/false, /*bOverrideParent=*/false) : nullptr;
113   Перебор — for(const FAssetData& Asset : Assets)
115     Объявляет — PCGMetadataEntryKey Entry = ParamData->MutableMetadata()->AddEntry();
116     Вызывает AssetReferenceAttribute->SetValue(Entry, Asset.GetSoftObjectPath())
118     Если (ClassPathAttribute)
120       Вызывает ClassPathAttribute->SetValue(Entry, FSoftClassPath(Asset.AssetClassPath.ToString()))
123     Объявляет — FString BPClassPath;
124     Если (BPClassPathAttribute && Asset.GetTagValue(FBlueprintTags::GeneratedClassPath, BPClassPath))
126       Вызывает BPClassPathAttribute->SetValue(Entry, FSoftClassPath(BPClassPath))
130   Объявляет — FPCGTaggedData& OutputData = Context->OutputData.TaggedData.Emplace_GetRef();
131   Записывает в OutputData.Data значение ParamData
132   Ветка препроцессора — #else
133     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NodeWorksOnlyInEdior", "The Get Asset List node works only in editor contexts."), Context)
136 Возвращает true
```

<a id="sym-565435"></a>

## FPCGGetAssetListElement::ExecuteInternal::__anon36ef770c0102

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGGetAssetList.cpp, строка 91 · function

```
FPCGGetAssetListElement::ExecuteInternal::__anon36ef770c0102(const FSoftObjectPath& AssetPath)
```

Лямбда AST · строки 91–91

```
91 Захват лямбды — [AssetRegistryModule]
91 Возвращает AssetRegistryModule->Get().GetAssetByObjectPath(AssetPath)
```

<a id="sym-565436"></a>

## UPCGLoadDataAssetSettings::UPCGLoadDataAssetSettings

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 34 · function

```
UPCGLoadDataAssetSettings::UPCGLoadDataAssetSettings()
```

AST · строки 34–38

```
36 Записывает в Pins значение Super::OutputPinProperties()
37 Записывает в bTagOutputsBasedOnOutputPins значение true
```

<a id="sym-565437"></a>

## UPCGLoadDataAssetSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 40 · function

```
void UPCGLoadDataAssetSettings::PostLoad()
```

AST · строки 40–47

```
42 Вызывает Super::PostLoad()
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает UpdateFromData(/*bShouldLoadAsset=*/false)
```

<a id="sym-565438"></a>

## UPCGLoadDataAssetSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 50 · function

```
void UPCGLoadDataAssetSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & OutVisitedGraphs) const
```

AST · строки 50–60

```
52 Если (Asset.IsNull() || IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGLoadDataAssetSettings, Asset)))
54   Завершает вызов без значения
57 Объявляет — FPCGSelectionKey Key = FPCGSelectionKey::CreateFromPath(Asset.ToSoftObjectPath());
59 Вызывает OutKeysToSettings.FindOrAdd(Key).Emplace(this, /*bCulling=*/false)
```

<a id="sym-565439"></a>

## UPCGLoadDataAssetSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 62 · function

```
void UPCGLoadDataAssetSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 62–70

```
64 Если (PropertyChangedEvent.Property && PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGLoadDataAssetSettings, Asset))
66   Вызывает UpdateFromData()
69 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-565440"></a>

## UPCGLoadDataAssetSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 72 · function

```
EPCGChangeType UPCGLoadDataAssetSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 72–84

```
74 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic;
76 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGLoadDataAssetSettings, bLoadFromInput) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGLoadDataAssetSettings, Asset) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGLoadDataAssetSettings, bSetDefaultAttributeOverridesFromInput))
80   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
83 Возвращает ChangeType
```

<a id="sym-565441"></a>

## UPCGLoadDataAssetSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 87 · function

```
FPCGElementPtr UPCGLoadDataAssetSettings::CreateElement() const
```

AST · строки 87–90

```
89 Возвращает MakeShared<FPCGLoadDataAssetElement>()
```

<a id="sym-565442"></a>

## UPCGLoadDataAssetSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 92 · function

```
TArray<FPCGPinProperties> UPCGLoadDataAssetSettings::InputPinProperties() const
```

AST · строки 92–109

```
94 Объявляет — TArray<FPCGPinProperties> PinProperties;
96 Если (bLoadFromInput)
98   Объявляет — FPCGPinProperties& InputPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Param);
99   Вызывает InputPin.SetRequiredPin()
102 Если (bSetDefaultAttributeOverridesFromInput)
104   Объявляет — FPCGPinProperties& DefaultsPin = PinProperties.Emplace_GetRef(PCGLoadDataAsset::DefaultProviderPinLabel, EPCGDataType::Param);
105   Вызывает DefaultsPin.SetNormalPin()
108 Возвращает PinProperties
```

<a id="sym-565443"></a>

## UPCGLoadDataAssetSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 111 · function

```
FString UPCGLoadDataAssetSettings::GetAdditionalTitleInformation() const
```

AST с фрагментами · строки 111–124

```
113 Ветка препроцессора — #if WITH_EDITOR
114   Если (bLoadFromInput || IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGLoadDataAssetSettings, Asset)))
117     Возвращает FString()
119   Фрагмент с неоднозначным синтаксисом — else
122 Возвращает AssetName.IsEmpty() ? Asset.ToSoftObjectPath().GetAssetName() : AssetName
```

<a id="sym-565444"></a>

## UPCGLoadDataAssetSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 126 · function

```
FPCGDataTypeIdentifier UPCGLoadDataAssetSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

AST · строки 126–132

```
130 Вызывает check(InPin)
131 Возвращает InPin->Properties.AllowedTypes
```

<a id="sym-565445"></a>

## UPCGLoadDataAssetSettings::SetFromAsset

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 134 · function

```
void UPCGLoadDataAssetSettings::SetFromAsset(const FAssetData & InAsset)
```

AST · строки 134–154

```
137 Объявляет — const UClass* AssetClass = InAsset.GetClass();
138 Объявляет — const bool bIsRightClass = AssetClass && AssetClass->IsChildOf(UPCGDataAsset::StaticClass());
140 Объявляет — FSoftObjectPath InAssetPath = InAsset.GetSoftObjectPath();
141 Если (bIsRightClass && InAssetPath == Asset.ToSoftObjectPath())
144   Завершает вызов без значения
148 Записывает в Asset значение bIsRightClass ? TSoftObjectPtr<UPCGDataAsset>(MoveTemp(InAssetPath)) : TSoftObjectPtr<UPCGDataAsset>{}
150 Вызывает UpdateFromData()
151 Ветка препроцессора — #if WITH_EDITOR
152   Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Structural)
```

<a id="sym-565446"></a>

## UPCGLoadDataAssetSettings::UpdateFromData

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 156 · function

```
void UPCGLoadDataAssetSettings::UpdateFromData(bool bShouldLoadAsset)
```

AST · строки 156–194

```
158 Вызывает Modify(/*bAlwaysMarkDirty=*/bShouldLoadAsset)
160 Если (Asset.IsNull())
162   Записывает в Pins значение Super::OutputPinProperties()
163   Записывает в bTagOutputsBasedOnOutputPins значение true
165   Записывает в AssetName значение FString()
166   Ветка препроцессора — #if WITH_EDITOR
167     Записывает в AssetDescription значение FText::GetEmpty()
168     Записывает в AssetColor значение FLinearColor::White
171 Иначе
173   Объявляет — PCGDataAsset::FGetAssetDataOutput AssetRegistryData = UPCGDataAsset::GetAssetRegistryData(Asset, bShouldLoadAsset);
175   Записывает в bTagOutputsBasedOnOutputPins значение false
178   Записывает в AssetName значение MoveTemp(AssetRegistryData.Name)
180   Ветка препроцессора — #if WITH_EDITOR
182     Если (AssetRegistryData.CachedPins.bHasCachedPins)
184       Записывает в Pins значение MoveTemp(AssetRegistryData.CachedPins.CachedPins)
187     Записывает в AssetDescription значение MoveTemp(AssetRegistryData.Description)
188     Если (AssetRegistryData.Color.IsSet())
190       Записывает в AssetColor значение MoveTemp(AssetRegistryData.Color.GetValue())
```

<a id="sym-565447"></a>

## UPCGLoadDataAssetSettings::OnPreObjectSaved

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 197 · function

```
void UPCGLoadDataAssetSettings::OnPreObjectSaved(UObject * Object,FObjectPreSaveContext SaveContext)
```

AST · строки 197–204

```
199 Если (Object && Asset == Object)
201   Вызывает UpdateFromData()
202   Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Structural)
```

<a id="sym-565448"></a>

## FPCGLoadDataAssetElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 207 · function

```
bool FPCGLoadDataAssetElement::PrepareDataInternal(FPCGContext * InContext) const
```

AST · строки 207–263

```
209 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGLoadDataAssetElement::PrepareData)
211 Вызывает check(InContext)
212 Объявляет — FPCGLoadDataAssetContext* Context = static_cast<FPCGLoadDataAssetContext*>(InContext);
214 Объявляет — const UPCGLoadDataAssetSettings* Settings = Context->GetInputSettings<UPCGLoadDataAssetSettings>();
215 Вызывает check(Settings)
219 Если (Settings->bSetDefaultAttributeOverridesFromInput)
221   Объявляет — const TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
222   Объявляет — const TArray<FPCGTaggedData> DefaultProviders = Context->InputData.GetInputsByPin(PCGLoadDataAsset::DefaultProviderPinLabel);
224   Если (DefaultProviders.Num() != 0 && DefaultProviders.Num() != 1 && DefaultProviders.Num() != Inputs.Num())
226     Вызывает PCGLog::InputOutput::LogInvalidCardinalityError(PCGPinConstants::DefaultInputLabel, PCGLoadDataAsset::DefaultProviderPinLabel, Context)
227     Возвращает true
230   Если (!DefaultProviders.IsEmpty())
232     Вызывает Algo::Transform(DefaultProviders, Context->DefaultProviders, [](const FPCGTaggedData& TaggedData) { return Cast<UPCGParamData>(TaggedData.Data); })
235 Иначе
235   Если (!Settings->CommaSeparatedDefaultAttributeOverrides.IsEmpty() || !Settings->DefaultAttributeOverrides.IsEmpty())
237     Объявляет — TArray<FString> OverriddenDefaultValues;
238     Объявляет — const TArray<FString>* DefaultValues = nullptr;
240     Если (!Settings->CommaSeparatedDefaultAttributeOverrides.IsEmpty())
242       Записывает в OverriddenDefaultValues значение PCGHelpers::GetStringArrayFromCommaSeparatedList(Settings->CommaSeparatedDefaultAttributeOverrides)
243       Записывает в DefaultValues значение &OverriddenDefaultValues
245     Иначе
247       Записывает в DefaultValues значение &Settings->DefaultAttributeOverrides
250     Вызывает check(DefaultValues)
251     Вызывает Context->DefaultValueTags.Reserve(DefaultValues->Num())
252     Вызывает Algo::Transform(*DefaultValues, Context->DefaultValueTags, [](const FString& InTagValue) { return PCG::Private::FParseTagResult(InTagValue); })
255 Записывает в Context->bDefaultsMatchInput значение true
257 Возвращает Context->InitializeAndRequestLoad(PCGPinConstants::DefaultInputLabel, Settings->AssetReferenceSelector, { Settings->Asset.ToSoftObjectPath() }, /*bPersistAllData=*/false, /*bSilenceErrorOnEmptyObjectPath*/!Settings->bWarnIfNoAsset, /*bSynchronousLoad=*/Settings->bSynchronousLoad)
```

<a id="sym-565449"></a>

## FPCGLoadDataAssetElement::PrepareDataInternal::__anonb1f6f19a0102

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 232 · function

```
FPCGLoadDataAssetElement::PrepareDataInternal::__anonb1f6f19a0102(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает Cast<UPCGParamData>(TaggedData.Data)
```

<a id="sym-565450"></a>

## FPCGLoadDataAssetElement::PrepareDataInternal::__anonb1f6f19a0202

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 252 · function

```
FPCGLoadDataAssetElement::PrepareDataInternal::__anonb1f6f19a0202(const FString& InTagValue)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — []
252 Возвращает PCG::Private::FParseTagResult(InTagValue)
```

<a id="sym-565451"></a>

## FPCGLoadDataAssetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 265 · function

```
bool FPCGLoadDataAssetElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 265–431

```
267 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataAssetElement::Execute)
269 Вызывает check(InContext)
270 Объявляет — FPCGLoadDataAssetContext* Context = static_cast<FPCGLoadDataAssetContext*>(InContext);
271 Объявляет — const UPCGLoadDataAssetSettings* Settings = Context->GetInputSettings<UPCGLoadDataAssetSettings>();
272 Вызывает check(Settings)
275 Если (!Context->bDefaultsMatchInput)
277   Возвращает true
280 Ветка препроцессора — #if WITH_EDITOR
281   Объявляет — FPCGDynamicTrackingHelper DynamicTracking;
282   Объявляет — const bool bRequiresDynamicTracking = Context->IsValueOverriden(GET_MEMBER_NAME_CHECKED(UPCGLoadDataAssetSettings, Asset)) || (Settings->bLoadFromInput && !Context->PathsToObjectsAndDataIndex.IsEmpty());
283   Если (bRequiresDynamicTracking)
285     Вызывает DynamicTracking.EnableAndInitialize(Context, Context->PathsToObjectsAndDataIndex.Num())
290 Перебор — for(const TTuple<FSoftObjectPath, int32, int32>& AssetPath : Context->PathsToObjectsAndDataIndex)
292   Объявляет — TSoftObjectPtr<UPCGDataAsset> Asset(AssetPath.Get<0>());
293   Объявляет — UPCGDataAsset* AssetData = Asset.LoadSynchronous();
294   Если (AssetData)
296     Объявляет — const int TaggedDataOffset = Context->OutputData.TaggedData.Num();
297     Вызывает Context->OutputData.TaggedData.Append(AssetData->Data.TaggedData)
300     Если (!Context->DefaultProviders.IsEmpty())
303       Объявляет — const int32 InputIndex = AssetPath.Get<1>();
304       Объявляет — TObjectPtr<const UPCGParamData> DefaultProvider = Context->DefaultProviders[InputIndex % Context->DefaultProviders.Num()];
305       Объявляет — const UPCGMetadata* DefaultMetadata = DefaultProvider ? DefaultProvider->ConstMetadata() : nullptr;
308       Если (DefaultProvider && DefaultMetadata && DefaultMetadata->GetItemCountForChild() > 0)
310         Объявляет — TArray<FPCGAttributeIdentifier> DefaultAttributesNames;
311         Объявляет — TArray<EPCGMetadataTypes> DefaultAttributesTypes;
312         Вызывает DefaultMetadata->GetAllAttributes(DefaultAttributesNames, DefaultAttributesTypes)
314         Цикл — for (int TaggedDataIndex = TaggedDataOffset; TaggedDataIndex < Context->OutputData.TaggedData.Num(); ++TaggedDataIndex)
316           Объявляет — const UPCGData* OriginalData = Context->OutputData.TaggedData[TaggedDataIndex].Data.Get();
317           Если (!OriginalData)
319             Переходит к следующей итерации — continue;
322           Объявляет — UPCGData* DuplicateData = OriginalData->DuplicateData(Context);
323           Объявляет — UPCGMetadata* Metadata = DuplicateData->MutableMetadata();
325           Записывает в Context->OutputData.TaggedData[TaggedDataIndex].Data значение DuplicateData
327           Перебор — for (const FPCGAttributeIdentifier& DefaultAttributeName : DefaultAttributesNames)
329             Объявляет — const FPCGMetadataAttributeBase* DefaultAttribute = DefaultMetadata->GetConstAttribute(DefaultAttributeName);
330             Вызывает check(DefaultAttribute)
332             Объявляет — FPCGMetadataAttributeBase* Attribute = Metadata->GetMutableAttribute(DefaultAttributeName);
333             Если (!Attribute)
336               Вызывает Metadata->AddAttribute(DefaultMetadata, DefaultAttributeName)
337               Записывает в Attribute значение Metadata->GetMutableAttribute(DefaultAttributeName)
339             Иначе
341               Если (!PCG::Private::IsBroadcastableOrConstructible(DefaultAttribute->GetTypeId(), Attribute->GetTypeId()))
343                 Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("DefaultTypeDoesNotMatchAssetType", "Default value '{0}' does not have a compatible type ('{1}') to its original type ('{2}') in the asset. Will be skipped."), FText::FromName(DefaultAttributeName.Name), PCG::Private::GetTypeNameText(DefaultAttribute->GetTypeId()), PCG::Private::GetTypeNameText(Attribute->GetTypeId())), Context)
344                 Переходит к следующей итерации — continue;
348               Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateAccessor(Attribute, Metadata);
349               Объявляет — auto SetDefaultValueOperation = [&Accessor, DefaultMetadata, DefaultAttribute](auto Dummy) { using AttributeType = decltype(Dummy); const FPCGMetadataAttribute<AttributeType>* TypedDefaultAttribute = static_cast<const FPCGMetadataAttribute<AttributeType>*>(DefaultAttribute); const AttributeType DefaultValue = TypedDefaultAttribute->GetValueFromItemKey(0); // first key should always be zero. FPCGAttributeAccessorKeysEntries DefaultEntry(PCGInvalidEntryKey); Accessor->Set(DefaultValue, DefaultEntry, EPCGAttributeAccessorFlags::AllowSetDefaultValue | EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible); };
359               Вызывает PCGMetadataAttribute::CallbackWithRightType(DefaultAttribute->GetTypeId(), SetDefaultValueOperation)
366     Иначе
366       Если (!Context->DefaultValueTags.IsEmpty())
368         Цикл — for (int TaggedDataIndex = TaggedDataOffset; TaggedDataIndex < Context->OutputData.TaggedData.Num(); ++TaggedDataIndex)
370           Объявляет — const UPCGData* OriginalData = Context->OutputData.TaggedData[TaggedDataIndex].Data.Get();
371           Если (!OriginalData)
373             Переходит к следующей итерации — continue;
376           Объявляет — UPCGData* DuplicateData = OriginalData->DuplicateData(Context);
377           Объявляет — UPCGMetadata* Metadata = DuplicateData->MutableMetadata();
379           Записывает в Context->OutputData.TaggedData[TaggedDataIndex].Data значение DuplicateData
381           Перебор — for (const PCG::Private::FParseTagResult& TagData : Context->DefaultValueTags)
383             Если (!PCG::Private::SetAttributeFromTag(TagData, Metadata, PCGInvalidEntryKey, PCG::Private::ESetAttributeFromTagFlags::CreateAttribute | PCG::Private::ESetAttributeFromTagFlags::SetDefaultValue))
385               Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("TagFailedToSetDefaultValue", "Default Tag Value '{0}' failed to set its value to the target asset data, most likely due to type mismatch."), FText::FromString(TagData.GetOriginalAttribute())), Context)
391     Если (Settings->bTagOutputsBasedOnOutputPins || Settings->InputIndexTag != NAME_None || Settings->DataIndexTag != NAME_None)
393       Цикл — for (int TaggedDataIndex = TaggedDataOffset; TaggedDataIndex < Context->OutputData.TaggedData.Num(); ++TaggedDataIndex)
395         Объявляет — FPCGTaggedData& TaggedData = Context->OutputData.TaggedData[TaggedDataIndex];
397         Если (Settings->bTagOutputsBasedOnOutputPins && TaggedData.Pin != NAME_None)
399           Вызывает TaggedData.Tags.Add(TaggedData.Pin.ToString())
402         Если (Settings->InputIndexTag != NAME_None)
404           Вызывает TaggedData.Tags.Add(FString::Format(TEXT("{0}:{1}"), { Settings->InputIndexTag.ToString(), AssetPath.Get<1>() }))
407         Если (Settings->DataIndexTag != NAME_None)
409           Вызывает TaggedData.Tags.Add(FString::Format(TEXT("{0}:{1}"), { Settings->DataIndexTag.ToString(), AssetPath.Get<2>() }))
414     Ветка препроцессора — #if WITH_EDITOR
415       Если (bRequiresDynamicTracking)
417         Вызывает DynamicTracking.AddToTracking(FPCGSelectionKey::CreateFromPath(AssetPath.Get<0>()), /*bIsCulled=*/false)
423 Ветка препроцессора — #if WITH_EDITOR
424   Если (bRequiresDynamicTracking)
426     Вызывает DynamicTracking.Finalize(Context)
430 Возвращает true
```

<a id="sym-565452"></a>

## FPCGLoadDataAssetElement::ExecuteInternal::__anonb1f6f19a0302

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 350 · function

```
FPCGLoadDataAssetElement::ExecuteInternal::__anonb1f6f19a0302(auto Dummy)
```

Лямбда AST · строки 350–357

```
349 Захват лямбды — [&Accessor, DefaultMetadata, DefaultAttribute]
351 Операция — using AttributeType = decltype(Dummy);
352 Объявляет — const FPCGMetadataAttribute<AttributeType>* TypedDefaultAttribute = static_cast<const FPCGMetadataAttribute<AttributeType>*>(DefaultAttribute);
353 Объявляет — const AttributeType DefaultValue = TypedDefaultAttribute->GetValueFromItemKey(0);
354 Объявляет — FPCGAttributeAccessorKeysEntries DefaultEntry(PCGInvalidEntryKey);
356 Вызывает Accessor->Set(DefaultValue, DefaultEntry, EPCGAttributeAccessorFlags::AllowSetDefaultValue | EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
```

<a id="sym-565453"></a>

## FPCGLoadDataAssetChangeTracker::FPCGLoadDataAssetChangeTracker

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 434 · function

```
FPCGLoadDataAssetChangeTracker::FPCGLoadDataAssetChangeTracker()
```

AST · строки 434–437

```
436 Записывает в Handle значение FCoreUObjectDelegates::OnObjectPreSave.AddStatic(&FPCGLoadDataAssetChangeTracker::OnPreObjectSaved)
```

<a id="sym-565454"></a>

## FPCGLoadDataAssetChangeTracker::~FPCGLoadDataAssetChangeTracker

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 439 · function

```
FPCGLoadDataAssetChangeTracker::~FPCGLoadDataAssetChangeTracker()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPreSave.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает FCoreUObjectDelegates::OnObjectPreSave.Remove(Handle)
```

<a id="sym-565455"></a>

## FPCGLoadDataAssetChangeTracker::OnPreObjectSaved

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGLoadAssetElement.cpp, строка 444 · function

```
void FPCGLoadDataAssetChangeTracker::OnPreObjectSaved(UObject * InObject,FObjectPreSaveContext InSaveContext)
```

AST · строки 444–453

```
446 Если (InObject->IsA<UPCGDataAsset>())
448   Цикл — for (TObjectIterator<UPCGLoadDataAssetSettings> It; It; ++It)
450     Вызывает It->OnPreObjectSaved(InObject, InSaveContext)
```

<a id="sym-565456"></a>

## UPCGDataCollectionExporter::ExportAsset

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 17 · function

```
bool UPCGDataCollectionExporter::ExportAsset(const FString & PackageName,UPCGDataAsset * Asset)
```

AST · строки 17–31

```
19 Если (!ShouldSave(Asset))
21   Возвращает false
25 Записывает в Asset->Data значение Data
26 Ветка препроцессора — #if WITH_EDITOR
27   Записывает в Asset->Description значение FText::FromString(AssetDescription)
28   Записывает в Asset->Color значение AssetColor
30 Возвращает true
```

<a id="sym-565457"></a>

## UPCGDataCollectionExporter::UpdateAsset

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 33 · function

```
UPackage * UPCGDataCollectionExporter::UpdateAsset(const FAssetData & PCGAsset)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 33–36

```
35 Возвращает nullptr
```

<a id="sym-565458"></a>

## UPCGDataCollectionExporter::ShouldSave

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 38 · function

```
bool UPCGDataCollectionExporter::ShouldSave(const UPCGDataAsset * Asset)
```

AST · строки 38–47

```
40 Вызывает Data.ComputeCrcs(/*bFullDataCrc=*/true)
42 Ветка препроцессора — #if WITH_EDITOR
43   Возвращает Data.DataCrcs != Asset->Data.DataCrcs || AssetColor != Asset->Color || AssetDescription != Asset->Description.ToString()
44   Ветка препроцессора — #else
45     Возвращает Data.DataCrcs != Asset->Data.DataCrcs
```

<a id="sym-565459"></a>

## UPCGSaveDataAssetSettings::UPCGSaveDataAssetSettings

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 49 · function

```
UPCGSaveDataAssetSettings::UPCGSaveDataAssetSettings()
```

AST · строки 49–52

```
51 Записывает в Pins значение Super::InputPinProperties()
```

<a id="sym-565460"></a>

## UPCGSaveDataAssetSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 54 · function

```
TArray<FPCGPinProperties> UPCGSaveDataAssetSettings::OutputPinProperties() const
```

AST · строки 54–59

```
56 Объявляет — TArray<FPCGPinProperties> Properties;
57 Вызывает Properties.Emplace(TEXT("AssetPath"), EPCGDataType::Param, false, false)
58 Возвращает Properties
```

<a id="sym-565461"></a>

## UPCGSaveDataAssetSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 61 · function

```
FPCGElementPtr UPCGSaveDataAssetSettings::CreateElement() const
```

AST · строки 61–64

```
63 Возвращает MakeShared<FPCGSaveDataAssetElement>()
```

<a id="sym-565462"></a>

## FPCGSaveDataAssetElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 66 · function

```
bool FPCGSaveDataAssetElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 66–121

```
68 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSaveDataAssetElement::Execute)
69 Вызывает check(Context)
70 Объявляет — const UPCGSaveDataAssetSettings* Settings = Context->GetInputSettings<UPCGSaveDataAssetSettings>();
71 Вызывает check(Settings)
73 Объявляет — UPCGDataCollectionExporter* Exporter = nullptr;
75 Если (Settings->CustomDataCollectionExporterClass)
77   Записывает в Exporter значение NewObject<UPCGDataCollectionExporter>(GetTransientPackage(), Settings->CustomDataCollectionExporterClass)
80 Если (!Exporter)
82   Записывает в Exporter значение NewObject<UPCGDataCollectionExporter>()
85 Объявляет — TArray<FPCGPinProperties> InputPins = Settings->InputPinProperties();
87 Вызывает check(Exporter)
89 Перебор — for (const FPCGTaggedData& TaggedData : Context->InputData.TaggedData)
92   Если (InputPins.FindByPredicate([&TaggedData](const FPCGPinProperties& Pin) { return TaggedData.Pin == Pin.Label; }))
94     Вызывает Exporter->Data.TaggedData.Add(TaggedData)
98 Ветка препроцессора — #if WITH_EDITOR
99   Записывает в Exporter->AssetDescription значение Settings->AssetDescription
100   Записывает в Exporter->AssetColor значение Settings->AssetColor
103 Ветка препроцессора — #if WITH_EDITOR
104   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("PCGSaveDataAssetSettings", "ExportingAsset", "Exporting data asset from PCG"), Context->ExecutionSource.Get() && Context->ExecutionSource->GetExecutionState().UseTransactions());
106 Объявляет — UPackage* OutPackage = UPCGAssetExporterUtils::CreateAsset(Exporter, Settings->Params, Context);
107 Объявляет — UObject* OutObject = OutPackage ? OutPackage->FindAssetInPackage() : nullptr;
109 Если (!OutPackage || !OutObject)
111   Возвращает true
114 Объявляет — UPCGParamData* OutParamData = NewObject<UPCGParamData>();
115 Вызывает OutParamData->Metadata->CreateAttribute<FSoftObjectPath>(TEXT("AssetPath"), FSoftObjectPath(OutObject), false, false)
116 Вызывает OutParamData->Metadata->AddEntry()
118 Записывает в Context->OutputData.TaggedData.Emplace_GetRef().Data значение OutParamData
120 Возвращает true
```

<a id="sym-565463"></a>

## FPCGSaveDataAssetElement::ExecuteInternal::__anonb5c24d690102

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveAssetElement.cpp, строка 92 · function

```
FPCGSaveDataAssetElement::ExecuteInternal::__anonb5c24d690102(const FPCGPinProperties& Pin)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [&TaggedData]
92 Возвращает TaggedData.Pin == Pin.Label
```

<a id="sym-565464"></a>

## UPCGSaveDataViewSettings::UPCGSaveDataViewSettings

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 21 · function

```
UPCGSaveDataViewSettings::UPCGSaveDataViewSettings()
```

AST · строки 21–24

```
23 Вызывает ConverterParameters.InitializeAs(FPCGDataViewJsonParameters::StaticStruct())
```

<a id="sym-565465"></a>

## UPCGSaveDataViewSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 27 · function

```
EPCGChangeType UPCGSaveDataViewSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 27–37

```
29 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
31 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSaveDataViewSettings, ConverterClass))
33   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
36 Возвращает ChangeType
```

<a id="sym-565466"></a>

## UPCGSaveDataViewSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 39 · function

```
void UPCGSaveDataViewSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 39–54

```
41 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
43 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGSaveDataViewSettings, ConverterClass))
45   Если (const UPCGDataViewConverterBase* ConverterCDO = ConverterClass ? ConverterClass->GetDefaultObject<UPCGDataViewConverterBase>() : nullptr)
47     Вызывает ConverterParameters.InitializeAs(ConverterCDO->GetParameterStruct())
49   Иначе
51     Вызывает ConverterParameters.Reset()
```

<a id="sym-565467"></a>

## UPCGSaveDataViewSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 57 · function

```
TArray<FPCGPinProperties> UPCGSaveDataViewSettings::InputPinProperties() const
```

AST · строки 57–65

```
59 Объявляет — TArray<FPCGPinProperties> PinProperties;
62 Вызывает PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, FPCGDataTypeInfoDataView::AsId(), /*bInAllowMultipleConnections=*/false, /*bAllowMultipleData=*/false).SetRequiredPin()
64 Возвращает PinProperties
```

<a id="sym-565468"></a>

## UPCGSaveDataViewSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 67 · function

```
TArray<FPCGPinProperties> UPCGSaveDataViewSettings::OutputPinProperties() const
```

AST · строки 67–77

```
69 Объявляет — TArray<FPCGPinProperties> PinProperties;
70 Объявляет — FPCGPinProperties& DepPin = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any);
71 Ветка препроцессора — #if WITH_EDITOR
72   Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
74 Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
76 Возвращает PinProperties
```

<a id="sym-565469"></a>

## UPCGSaveDataViewSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 79 · function

```
FPCGElementPtr UPCGSaveDataViewSettings::CreateElement() const
```

AST · строки 79–82

```
81 Возвращает MakeShared<FPCGSaveDataViewElement>()
```

<a id="sym-565470"></a>

## UPCGSaveDataViewSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 85 · function

```
TArray<FPCGSettingsOverridableParam> UPCGSaveDataViewSettings::GatherOverridableParams() const
```

AST · строки 85–96

```
87 Объявляет — TArray<FPCGSettingsOverridableParam> OverridableParams = Super::GatherOverridableParams();
89 Если (ConverterParameters.IsValid())
91   Объявляет — const PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig Config;
92   Вызывает OverridableParams.Append(PCGSettingsHelpers::GetAllOverridableParams(ConverterParameters.GetScriptStruct(), Config))
95 Возвращает OverridableParams
```

<a id="sym-565471"></a>

## UPCGSaveDataViewSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 99 · function

```
void UPCGSaveDataViewSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

AST · строки 99–117

```
101 Объявляет — bool bFound = false;
103 Если (!Param.PropertiesNames.IsEmpty())
105   Объявляет — const UScriptStruct* ScriptStruct = ConverterParameters.GetScriptStruct();
106   Если (ScriptStruct && ScriptStruct->FindPropertyByName(Param.PropertiesNames[0]))
108     Записывает в Param.PropertyClass значение ScriptStruct
109     Записывает в bFound значение true
113 Если (!bFound)
115   Вызывает Super::FixingOverridableParamPropertyClass(Param)
```

<a id="sym-565472"></a>

## FPCGSaveDataViewExecutionContext::GetExternalStructContainerForOverridableParam

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 119 · function

```
FStructView FPCGSaveDataViewExecutionContext::GetExternalStructContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

AST · строки 119–130

```
121 Объявляет — UPCGSaveDataViewSettings* Settings = GetMutableInputSettings<UPCGSaveDataViewSettings>();
122 Если (Settings && Settings->ConverterParameters.IsValid() && !InParam.PropertiesNames.IsEmpty() && Settings->ConverterParameters.GetScriptStruct()->FindPropertyByName(InParam.PropertiesNames[0]))
124   Возвращает Settings->ConverterParameters
126 Иначе
128   Возвращает nullptr
```

<a id="sym-565473"></a>

## FPCGSaveDataViewElement::CreateContext

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 132 · function

```
FPCGContext * FPCGSaveDataViewElement::CreateContext()
```

AST · строки 132–135

```
134 Возвращает new FPCGSaveDataViewExecutionContext()
```

<a id="sym-565474"></a>

## FPCGSaveDataViewElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/IO/PCGSaveDataViewElement.cpp, строка 137 · function

```
bool FPCGSaveDataViewElement::ExecuteInternal(FPCGContext * InContext) const
```

AST с фрагментами · строки 137–240

```
139 Объявляет — using namespace PCG::IO;
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSaveDataViewElement::Execute)
143 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX || PLATFORM_MAC
144   Объявляет — const UPCGSaveDataViewSettings* Settings = InContext->GetInputSettings<UPCGSaveDataViewSettings>();
145   Вызывает check(Settings)
147   Объявляет — const TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
148   Если (Inputs.IsEmpty())
150     Возвращает true
154   Если (Inputs.Num() > 1)
156     Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultInputLabel, InContext)
159   Объявляет — const FPCGTaggedData& Input = Inputs[0];
161   Объявляет — const UPCGDataViewData* DataViewData = Cast<UPCGDataViewData>(Input.Data);
162   Если (!DataViewData)
164     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(InContext)
165     Возвращает true
168   Ветка препроцессора — #if WITH_EDITOR
169     Объявляет — FScopedTransaction Transaction(LOCTEXT("SavingDataView", "Saving Data View from PCG"), InContext->ExecutionSource.Get() && InContext->ExecutionSource->GetExecutionState().UseTransactions());
172   Объявляет — bool bOverwriteFile = Settings->bOverwriteExistingFile;
174   Объявляет — FString FilePath = Settings->FilePath.FilePath;
175   Ветка препроцессора — #if WITH_EDITOR
176     Если (Settings->FilePath.FilePath.IsEmpty() && Settings->bOpenDialogueOnEmptyPath)
178       Объявляет — TArray<FString> OutFiles;
179       Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
180       Если (DesktopPlatform->SaveFileDialog( nullptr, LOCTEXT("OpenFileDialogue", "Choose output file path").ToString(), FPaths::GameUserDeveloperDir(), Settings->FilePath.FilePath.IsEmpty() ? FPaths::SetExtension(InContext->GetTaskName(), Json::Constants::Extension) : Settings->FilePath.FilePath, Json::Constants::Extension, EFileDialogFlags::None, OutFiles))
189         Обновляет check(!OutFiles.IsEmpty()) операцией FilePath = с OutFiles[0]
192         Записывает в bOverwriteFile значение true
197   Если (FilePath.IsEmpty())
199     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidFilePathError", "Invalid or empty export file path: {0}"), FilePath.IsEmpty() ? LOCTEXT("Empty", "Empty") : FText::FromString(FilePath)), InContext)
200     Возвращает true
203   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
204   Объявляет — const bool bFileExists = PlatformFile.FileExists(*FilePath);
206   Если (!bOverwriteFile && bFileExists)
208     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoOverwriteFile", "File would be overwritten. Enable 'Overwrite Existing File' to bypass this check."))
209     Возвращает true
212   Если (bFileExists && PlatformFile.IsReadOnly(*FilePath))
214     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ReadOnlyFile", "Cannot save to read-only file '{0}'. If it is under source control, check it out (or clear the read-only flag) before saving."), FText::FromString(FilePath)), InContext)
215     Возвращает true
218   Объявляет — const FPCGDataView DataView = DataViewData->GetDataView();
219   Если (!DataView.IsValid())
221     Вызывает PCGLog::LogWarningOnGraph(LOCTEXT("InvalidDataView", "Data View selection is empty or internal data is no longer invalid."))
222     Возвращает true
225   Если (Settings->ConverterClass)
227     Объявляет — const UPCGDataViewConverterBase* ConverterCDO = Settings->ConverterClass->GetDefaultObject<UPCGDataViewConverterBase>();
228     Объявляет — TValueOrError<void, FText> Result = ConverterCDO->SerializeToFile(DataView, Settings->ConverterParameters, FilePath);
229     Если (Result.HasError())
231       Вызывает PCGLog::LogErrorOnGraph(Result.GetError(), InContext)
232       Возвращает true
236   Ветка препроцессора — #else // PLATFORM_WINDOWS || PLATFORM_LINUX || PLATFORM_MAC - This is not Windows, Linux, or Mac
237     Вызывает UE_LOGF(LogPCG, Verbose, "The 'Save Data View' node has been disabled on this platform.")
239 Возвращает true
```

<a id="sym-565475"></a>

## UPCGWaitLandscapeReadySettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 12 · function

```
TArray<FPCGPinProperties> UPCGWaitLandscapeReadySettings::InputPinProperties() const
```

AST · строки 12–19

```
14 Объявляет — TArray<FPCGPinProperties> PinProperties;
15 Объявляет — FPCGPinProperties& InputPinProperty = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any);
16 Вызывает InputPinProperty.SetRequiredPin()
18 Возвращает PinProperties
```

<a id="sym-565476"></a>

## UPCGWaitLandscapeReadySettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 21 · function

```
TArray<FPCGPinProperties> UPCGWaitLandscapeReadySettings::OutputPinProperties() const
```

AST · строки 21–27

```
23 Объявляет — TArray<FPCGPinProperties> PinProperties;
24 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
26 Возвращает PinProperties
```

<a id="sym-565477"></a>

## UPCGWaitLandscapeReadySettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 29 · function

```
FPCGElementPtr UPCGWaitLandscapeReadySettings::CreateElement() const
```

AST · строки 29–32

```
31 Возвращает MakeShared<FPCGWaitLandscapeReadyElement>()
```

<a id="sym-565478"></a>

## FPCGWaitLandscapeReadyElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 34 · function

```
bool FPCGWaitLandscapeReadyElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 34–125

```
36 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWaitLandscapeReadyElement::Execute)
37 Вызывает check(InContext)
38 Объявляет — FPCGWaitLandscapeReadyElementContext* Context = static_cast<FPCGWaitLandscapeReadyElementContext*>(InContext);
39 Объявляет — const UPCGWaitLandscapeReadySettings* Settings = Context->GetInputSettings<UPCGWaitLandscapeReadySettings>();
40 Вызывает check(Settings)
42 Если (!Context->bLandscapeQueryDone)
44   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWaitLandscapeReadyElement::Execute::LandscapeQuery)
45   Вызывает check(Context->Landscapes.IsEmpty())
46   Записывает в Context->bLandscapeQueryDone значение true
49   Объявляет — FPCGActorSelectorSettings ActorSelector;
50   Записывает в ActorSelector.ActorFilter значение EPCGActorFilter::AllWorldActors
51   Записывает в ActorSelector.ActorSelection значение EPCGActorSelection::ByClass
52   Записывает в ActorSelector.ActorSelectionClass значение ALandscapeProxy::StaticClass()
53   Записывает в ActorSelector.bSelectMultiple значение true
55   Объявляет — auto BoundsCheck = [](const AActor*) -> bool { return true; };
56   Объявляет — auto SelfIgnoreCheck = [](const AActor*) -> bool { return true; };
58   Объявляет — TArray<AActor*> FoundLandscapeProxies = PCGActorSelector::FindActors(ActorSelector, Context->ExecutionSource.Get(), BoundsCheck, SelfIgnoreCheck);
60   Перебор — for (AActor* Proxy : FoundLandscapeProxies)
62     Если (ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Proxy))
64       Объявляет — TWeakObjectPtr<ALandscape> Landscape(LandscapeProxy->GetLandscapeActor());
65       Вызывает Context->Landscapes.AddUnique(Landscape)
70 Если (!Context->bLandscapeReady)
72   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWaitLandscapeReadyElement::Execute::CheckingIfLandscapeAreReady)
73   Вызывает check(Context->bLandscapeQueryDone)
75   Объявляет — bool bAllLandscapesAreReady = true;
76   Перебор — for (const TWeakObjectPtr<ALandscape>& Landscape : Context->Landscapes)
78     Если (Landscape.IsValid() && !Landscape->IsUpToDate())
80       Записывает в bAllLandscapesAreReady значение false
81       Выходит из ближайшего цикла или switch — break;
85   Если (bAllLandscapesAreReady)
87     Записывает в Context->bLandscapeReady значение true
92 Если (Context->bLandscapeReady || Context->OutputData.bCancelExecution)
94   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGWaitLandscapeReadyElement::Execute::FinalizeExecution)
95   Записывает в Context->OutputData значение Context->InputData
96   Возвращает true
100 Записывает в Context->bIsPaused значение true
102 Вызывает Context->ScheduleGeneric(FPCGScheduleGenericParams( [ContextHandle = Context->GetOrCreateHandle()](FPCGContext*) // Normal execution: wake up the current task { FPCGContext::FSharedContext<FPCGWaitLandscapeReadyElementContext> SharedContext(ContextHandle); if (FPCGWaitLandscapeReadyElementContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; } return true; }, [ContextHandle = Context->GetOrCreateHandle()](FPCGContext*) // On abort: wakeup and cancel { FPCGContext::FSharedContext<FPCGWaitLandscapeReadyElementContext> SharedContext(ContextHandle); if (FPCGWaitLandscapeReadyElementContext* ContextPtr = SharedContext.Get()) { ContextPtr->bIsPaused = false; ContextPtr->OutputData.bCancelExecution = true; } }, Context->ExecutionSource.Get(), {}))
124 Возвращает false
```

<a id="sym-565479"></a>

## FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380102

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 55 · function

```
bool FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380102(const AActor*)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает true
```

<a id="sym-565480"></a>

## FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380202

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 56 · function

```
bool FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380202(const AActor*)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Возвращает true
```

<a id="sym-565481"></a>

## FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380302

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 104 · function

```
FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380302(FPCGContext*)
```

Лямбда AST · строки 104–111

```
103 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
105 Объявляет — FPCGContext::FSharedContext<FPCGWaitLandscapeReadyElementContext> SharedContext(ContextHandle);
106 Если (FPCGWaitLandscapeReadyElementContext* ContextPtr = SharedContext.Get())
108   Записывает в ContextPtr->bIsPaused значение false
110 Возвращает true
```

<a id="sym-565482"></a>

## FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380402

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 113 · function

```
FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380402(FPCGContext*)
```

Лямбда AST · строки 113–120

```
112 Захват лямбды — [ContextHandle = Context->GetOrCreateHandle()]
114 Объявляет — FPCGContext::FSharedContext<FPCGWaitLandscapeReadyElementContext> SharedContext(ContextHandle);
115 Если (FPCGWaitLandscapeReadyElementContext* ContextPtr = SharedContext.Get())
117   Записывает в ContextPtr->bIsPaused значение false
118   Записывает в ContextPtr->OutputData.bCancelExecution значение true
```

<a id="sym-565483"></a>

## FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380502

Plugins/PCG/Source/PCG/Private/Elements/Landscape/PCGWaitLandscapeReady.cpp, строка 122 · function

```
FPCGWaitLandscapeReadyElement::ExecuteInternal::__anon53e4bd380502(FPCGContext*)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-565483)

<a id="sym-565484"></a>

## UPCGAttributeCastSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGAttributeCast.cpp, строка 17 · function

```
TArray<FPCGPinProperties> UPCGAttributeCastSettings::OutputPinProperties() const
```

AST · строки 17–23

```
19 Объявляет — TArray<FPCGPinProperties> PinProperties;
20 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
22 Возвращает PinProperties
```

<a id="sym-565485"></a>

## UPCGAttributeCastSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGAttributeCast.cpp, строка 25 · function

```
FPCGElementPtr UPCGAttributeCastSettings::CreateElement() const
```

AST · строки 25–28

```
27 Возвращает MakeShared<FPCGAttributeCastElement>()
```

<a id="sym-565486"></a>

## UPCGAttributeCastSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGAttributeCast.cpp, строка 31 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGAttributeCastSettings::GetPreconfiguredInfo() const
```

AST · строки 31–34

```
33 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGMetadataTypes>({ EPCGMetadataTypes::Count, EPCGMetadataTypes::Unknown }, FTextFormat(LOCTEXT("PreconfigureInfo", "Cast to {0}")))
```

<a id="sym-565487"></a>

## UPCGAttributeCastSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGAttributeCast.cpp, строка 37 · function

```
FString UPCGAttributeCastSettings::GetAdditionalTitleInformation() const
```

AST · строки 37–57

```
39 Ветка препроцессора — #if WITH_EDITOR
40   Объявляет — const bool bIsTypeOverridden = IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGAttributeCastSettings, OutputType));
41   Объявляет — const bool bSelectorOverridden = IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGAttributeCastSettings, InputSource)) || IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGAttributeCastSettings, OutputTarget));
43   Если (bIsTypeOverridden)
45     Возвращает FString()
47   Иначе
49     Если (bSelectorOverridden)
51       Возвращает FText::Format(LOCTEXT("CastType", "To {0}"), PCG::Private::GetTypeNameText((uint16)OutputType)).ToString()
56 Возвращает FText::Format(LOCTEXT("FullInfo", "{0} -> {1} as {2}"), InputSource.GetDisplayText(), OutputTarget.GetDisplayText(), PCG::Private::GetTypeNameText((uint16)OutputType)).ToString()
```

<a id="sym-565488"></a>

## UPCGAttributeCastSettings::AdditionalTaskName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGAttributeCast.cpp, строка 59 · function

```
FName UPCGAttributeCastSettings::AdditionalTaskName() const
```

AST · строки 59–62

```
61 Возвращает FName(*FText::Format(LOCTEXT("AdditionalTaskName", "Attribute Cast: {0}"), PCG::Private::GetTypeNameText(static_cast<uint16>(OutputType))).ToString())
```

<a id="sym-565489"></a>

## UPCGAttributeCastSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGAttributeCast.cpp, строка 64 · function

```
void UPCGAttributeCastSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

AST · строки 64–73

```
66 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataTypes>())
68   Если (EnumPtr->IsValidEnumValue(PreconfiguredInfo.PreconfiguredIndex))
70     Записывает в OutputType значение EPCGMetadataTypes(PreconfiguredInfo.PreconfiguredIndex)
```

<a id="sym-565490"></a>

## FPCGAttributeCastElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGAttributeCast.cpp, строка 75 · function

```
bool FPCGAttributeCastElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 75–116

```
77 Вызывает check(Context)
79 Объявляет — const UPCGAttributeCastSettings* Settings = Context->GetInputSettings<UPCGAttributeCastSettings>();
80 Вызывает check(Settings)
82 Объявляет — TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
84 Цикл — for (int32 i = 0; i < Inputs.Num(); ++i)
86   Объявляет — const FPCGTaggedData& Input = Inputs[i];
89   Если (!ensure(Input.Data) || !Input.Data->ConstMetadata())
91     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("InvalidData", "Only support Spatial and Attribute Set, Input {0} is neither of them. Skipped"), FText::AsNumber(i)))
92     Переходит к следующей итерации — continue;
95   Объявляет — FPCGTaggedData& Output = Context->OutputData.TaggedData.Add_GetRef(Input);
97   Объявляет — UPCGData* OutputData = Input.Data->DuplicateData(Context);
98   Вызывает check(OutputData)
100   Объявляет — PCGMetadataHelpers::FPCGCopyAttributeParams Params{};
101   Записывает в Params.SourceData значение Input.Data
102   Записывает в Params.TargetData значение OutputData
103   Записывает в Params.InputSource значение Settings->InputSource
104   Записывает в Params.OutputTarget значение Settings->OutputTarget
105   Записывает в Params.OptionalContext значение Context
106   Записывает в Params.bSameOrigin значение true
107   Записывает в Params.OutputType значение Settings->OutputType
109   Если (PCGMetadataHelpers::CopyAttribute(Params))
111     Записывает в Output.Data значение OutputData
115 Возвращает true
```

<a id="sym-565491"></a>

## UPCGCreateComplexConstantSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 13 · function

```
FName UPCGCreateComplexConstantSettings::GetDefaultNodeName() const
```

AST · строки 13–16

```
15 Возвращает "CreateComplexConstant"
```

<a id="sym-565492"></a>

## UPCGCreateComplexConstantSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 18 · function

```
FText UPCGCreateComplexConstantSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "CreateNodeTitle", "Create Complex Constant". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("CreateNodeTitle", "Create Complex Constant")
```

<a id="sym-565493"></a>

## UPCGCreateComplexConstantSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 23 · function

```
FText UPCGCreateComplexConstantSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "CreateNodeTooltip", "Create a new attribute set containing the content of the Properties structure.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("CreateNodeTooltip", "Create a new attribute set containing the content of the Properties structure.")
```

<a id="sym-565494"></a>

## UPCGCreateComplexConstantSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 30 · function

```
FPCGElementPtr UPCGCreateComplexConstantSettings::CreateElement() const
```

AST · строки 30–33

```
32 Возвращает MakeShared<FPCGCreateComplexConstantElement>()
```

<a id="sym-565495"></a>

## UPCGCreateComplexConstantSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 35 · function

```
bool UPCGCreateComplexConstantSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-565496"></a>

## UPCGCreateComplexConstantSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 40 · function

```
FPCGDataTypeIdentifier UPCGCreateComplexConstantSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

AST · строки 40–77

```
42 Если (InPin && InPin->Properties.Label == PCGPinConstants::DefaultOutputLabel)
44   Объявляет — const UPCGNode* Node = Cast<const UPCGNode>(GetOuter());
45   Если (!Node || !Node->IsInputPinConnected(PCGPinConstants::DefaultInputLabel))
47     Объявляет — FPCGDataTypeIdentifier Id = FPCGDataTypeIdentifier::Construct<UPCGParamData>();
50     Объявляет — const UPropertyBag* PropertyBag = Properties.GetPropertyBagStruct();
51     Если (PropertyBag && PropertyBag->GetPropertyDescs().Num() == 1)
53       Объявляет — const FPropertyBagPropertyDesc& Desc = PropertyBag->GetPropertyDescs()[0];
54       Если (Desc.ContainerTypes.IsEmpty() || Desc.ContainerTypes[0] != EPropertyBagContainerType::Map)
57         Если (Desc.ValueType == EPropertyBagPropertyType::Byte)
59           Записывает в Id.CustomSubtype значение static_cast<int32>(EPCGMetadataTypes::Integer32)
61         Иначе
61           Если (Desc.ValueType == EPropertyBagPropertyType::Enum)
63             Записывает в Id.CustomSubtype значение static_cast<int32>(EPCGMetadataTypes::Integer64)
65           Иначе
67             Записывает в Id.CustomSubtype значение static_cast<int32>(FPCGMetadataAttributeDesc::CreateFromProperty(Desc.CachedProperty).ValueType)
72     Возвращает Id
76 Возвращает Super::GetCurrentPinTypesID(InPin)
```

<a id="sym-565497"></a>

## UPCGCreateComplexConstantSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 79 · function

```
FString UPCGCreateComplexConstantSettings::GetAdditionalTitleInformation() const
```

AST · строки 79–101

```
81 Объявляет — TStringBuilder<256> Title;
82 Если (TargetMetadataDomain != NAME_None)
84   Обновляет Title операцией += с TEXT("@")
85   Обновляет Title операцией += с TargetMetadataDomain.ToString()
89 Объявляет — const UPropertyBag* PropertyBag = Properties.GetPropertyBagStruct();
90 Если (PropertyBag && PropertyBag->GetPropertyDescs().Num() == 1)
92   Если (TargetMetadataDomain != NAME_None)
94     Обновляет Title операцией += с TEXT(".")
97   Обновляет Title операцией += с PropertyBag->GetPropertyDescs()[0].Name.ToString()
100 Возвращает Title.ToString()
```

<a id="sym-565498"></a>

## UPCGCreateComplexConstantSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 103 · function

```
TArray<FPCGPinProperties> UPCGCreateComplexConstantSettings::InputPinProperties() const
```

AST · строки 103–106

```
105 Возвращает {}
```

<a id="sym-565499"></a>

## UPCGCreateComplexConstantSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 108 · function

```
TArray<FPCGPinProperties> UPCGCreateComplexConstantSettings::OutputPinProperties() const
```

AST · строки 108–118

```
110 Объявляет — TArray<FPCGPinProperties> Result;
111 Вызывает Result.Emplace( PCGPinConstants::DefaultOutputLabel, FPCGDataTypeIdentifier::Construct<UPCGParamData>(), /*bAllowMultipleConnections=*/true, /*bAllowMultipleData=*/false)
117 Возвращает Result
```

<a id="sym-565500"></a>

## UPCGAddComplexConstantSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 121 · function

```
FName UPCGAddComplexConstantSettings::GetDefaultNodeName() const
```

AST · строки 121–124

```
123 Возвращает "AddComplexConstant"
```

<a id="sym-565501"></a>

## UPCGAddComplexConstantSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 126 · function

```
FText UPCGAddComplexConstantSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "AddNode", "Add Complex Constant". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает LOCTEXT("AddNode", "Add Complex Constant")
```

<a id="sym-565502"></a>

## UPCGAddComplexConstantSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 131 · function

```
FText UPCGAddComplexConstantSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AddNodeTooltip", "Add new attributes from the content of the Properties structure.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает LOCTEXT("AddNodeTooltip", "Add new attributes from the content of the Properties structure.")
```

<a id="sym-565503"></a>

## UPCGAddComplexConstantSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 137 · function

```
TArray<FPCGPinProperties> UPCGAddComplexConstantSettings::InputPinProperties() const
```

AST · строки 137–149

```
139 Объявляет — TArray<FPCGPinProperties> Result;
140 Объявляет — FPCGPinProperties& PinProperties = Result.Emplace_GetRef( PCGPinConstants::DefaultInputLabel, FPCGDataTypeIdentifier::Construct<UPCGData>(), /*bAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true);
146 Вызывает PinProperties.SetRequiredPin()
148 Возвращает Result
```

<a id="sym-565504"></a>

## UPCGAddComplexConstantSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 151 · function

```
TArray<FPCGPinProperties> UPCGAddComplexConstantSettings::OutputPinProperties() const
```

AST · строки 151–161

```
153 Объявляет — TArray<FPCGPinProperties> Result;
154 Вызывает Result.Emplace( PCGPinConstants::DefaultOutputLabel, FPCGDataTypeIdentifier::Construct<UPCGData>(), /*bAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true)
160 Возвращает Result
```

<a id="sym-565505"></a>

## FPCGCreateComplexConstantElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 163 · function

```
bool FPCGCreateComplexConstantElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 163–277

```
165 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGCreateConstantElement::Execute)
167 Вызывает check(InContext)
169 Объявляет — const UPCGCreateComplexConstantSettings* Settings = InContext->GetInputSettings<UPCGCreateComplexConstantSettings>();
170 Вызывает check(Settings)
172 Объявляет — const UPropertyBag* PropertyBag = Settings->Properties.GetPropertyBagStruct();
173 Если (!PropertyBag || PropertyBag->GetPropertyDescs().IsEmpty())
175   Возвращает true
178 Объявляет — bool bHasInput = true;
180 Объявляет — TArray<FPCGTaggedData> Outputs;
181 Если (InContext->Node && InContext->Node->IsInputPinConnected(PCGPinConstants::DefaultInputLabel))
183   Вызывает Algo::Transform(InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel), Outputs, [InContext](const FPCGTaggedData& TaggedData) { FPCGTaggedData OutTaggedData = TaggedData; OutTaggedData.Data = TaggedData.Data ? TaggedData.Data->DuplicateData(InContext) : nullptr; return OutTaggedData; })
190 Иначе
192   Объявляет — UPCGParamData* ParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
193   Вызывает check(ParamData)
194   Записывает в Outputs.Emplace_GetRef().Data значение ParamData
195   Записывает в bHasInput значение false
198 Перебор — for (FPCGTaggedData& Output : Outputs)
200   Если (!Output.Data)
202     Переходит к следующей итерации — continue;
205   Объявляет — UPCGData* OutputData = const_cast<UPCGData*>(Output.Data.Get());
207   Объявляет — FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(NAME_None, Settings->TargetMetadataDomain);
208   Объявляет — const FPCGMetadataDomainID DomainID = OutputData->GetMetadataDomainIDFromSelector(Selector);
209   Объявляет — FPCGMetadataDomain* Domain = OutputData->MutableMetadata()->GetMetadataDomain(DomainID);
211   Если (!Domain)
213     Переходит к следующей итерации — continue;
216   Если (!bHasInput)
218     Вызывает Domain->AddEntry()
221   Объявляет — const void* SrcPtr =Settings->Properties.GetValue().GetMemory();
222   Объявляет — const FPCGAttributeAccessorKeysGenericPtrs PropertyKeys(MakeArrayView(&SrcPtr, 1));
223   Объявляет — FPCGAttributeAccessorKeysEntries AttributeKeys(PCGInvalidEntryKey);
225   Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs())
227     Объявляет — const FProperty* Property = Desc.CachedProperty;
228     Вызывает check(Property)
231     Объявляет — FPCGMetadataAttributeDesc AttributeDesc{};
232     Объявляет — bool bUseGenericAccessors = true;
233     Объявляет — const bool bSingleValue = Desc.ContainerTypes.IsEmpty();
234     Если (bSingleValue && Property->IsA<FByteProperty>())
236       Записывает в AttributeDesc значение PCG::Private::MakeAttributeDesc<int32>(Desc.Name)
237       Записывает в bUseGenericAccessors значение false
239     Иначе
239       Если (bSingleValue && Property->IsA<FEnumProperty>())
241         Записывает в AttributeDesc значение PCG::Private::MakeAttributeDesc<int64>(Desc.Name)
242         Записывает в bUseGenericAccessors значение false
244       Иначе
246         Записывает в AttributeDesc значение FPCGMetadataAttributeDesc::CreateFromProperty(Property)
249     Если (!AttributeDesc.IsValid())
251       Переходит к следующей итерации — continue;
254     Объявляет — const TUniquePtr<IPCGAttributeAccessor> PropertyAccessor = PCGAttributeAccessorHelpers::CreatePropertyAccessor(Property, /*bUseGenericAccessor=*/bUseGenericAccessors);
255     Вызывает Selector.SetAttributeName(Desc.Name)
256     Объявляет — PCGAttributeAccessorHelpers::FPCGCreateAccessorWithAttributeCreationParams Params = { .InData = OutputData, .InSelector = &Selector, .InExpectedDesc = AttributeDesc, };
263     Объявляет — TUniquePtr<IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(Params);
264     Если (!AttributeAccessor)
266       Вызывает PCGLog::Metadata::LogFailToCreateAttributeError(AttributeDesc)
267       Переходит к следующей итерации — continue;
270     Вызывает PropertyAccessor->CopyTo(PropertyKeys, *AttributeAccessor, AttributeKeys, /*Index=*/0, /*Count=*/1, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible | EPCGAttributeAccessorFlags::AllowSetDefaultValue)
273   Вызывает InContext->OutputData.TaggedData.Emplace(Output)
276 Возвращает true
```

<a id="sym-565506"></a>

## FPCGCreateComplexConstantElement::ExecuteInternal::__anone185d1190102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 184 · function

```
FPCGCreateComplexConstantElement::ExecuteInternal::__anone185d1190102(const FPCGTaggedData& TaggedData)
```

Лямбда AST · строки 184–188

```
183 Захват лямбды — [InContext]
185 Объявляет — FPCGTaggedData OutTaggedData = TaggedData;
186 Записывает в OutTaggedData.Data значение TaggedData.Data ? TaggedData.Data->DuplicateData(InContext) : nullptr
187 Возвращает OutTaggedData
```

<a id="sym-565507"></a>

## FPCGCreateComplexConstantElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 279 · function

```
bool FPCGCreateComplexConstantElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 279–282

```
281 Возвращает true
```

<a id="sym-565508"></a>

## FPCGCreateComplexConstantElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.cpp, строка 284 · function

```
EPCGElementExecutionLoopMode FPCGCreateComplexConstantElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 284–287

```
286 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-565509"></a>

## UPCGCreateComplexConstantSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 22 · prototype

```
FName UPCGCreateComplexConstantSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565491)

<a id="sym-565510"></a>

## UPCGCreateComplexConstantSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 23 · prototype

```
FText UPCGCreateComplexConstantSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565492)

<a id="sym-565511"></a>

## UPCGCreateComplexConstantSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 24 · prototype

```
FText UPCGCreateComplexConstantSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565493)

<a id="sym-565512"></a>

## UPCGCreateComplexConstantSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 27 · prototype

```
bool UPCGCreateComplexConstantSettings::HasDynamicPins() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565495)

<a id="sym-565513"></a>

## UPCGCreateComplexConstantSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 28 · prototype

```
FPCGDataTypeIdentifier UPCGCreateComplexConstantSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565496)

<a id="sym-565514"></a>

## UPCGCreateComplexConstantSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 30 · prototype

```
FString UPCGCreateComplexConstantSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565497)

<a id="sym-565515"></a>

## UPCGCreateComplexConstantSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 33 · prototype

```
FPCGElementPtr UPCGCreateComplexConstantSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565494)

<a id="sym-565516"></a>

## UPCGCreateComplexConstantSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 34 · prototype

```
TArray<FPCGPinProperties> UPCGCreateComplexConstantSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565498)

<a id="sym-565517"></a>

## UPCGCreateComplexConstantSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 35 · prototype

```
TArray<FPCGPinProperties> UPCGCreateComplexConstantSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565499)

<a id="sym-565518"></a>

## UPCGAddComplexConstantSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 57 · prototype

```
FName UPCGAddComplexConstantSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565500)

<a id="sym-565519"></a>

## UPCGAddComplexConstantSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 58 · prototype

```
FText UPCGAddComplexConstantSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565501)

<a id="sym-565520"></a>

## UPCGAddComplexConstantSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 59 · prototype

```
FText UPCGAddComplexConstantSettings::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565502)

<a id="sym-565521"></a>

## UPCGAddComplexConstantSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 63 · prototype

```
TArray<FPCGPinProperties> UPCGAddComplexConstantSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565503)

<a id="sym-565522"></a>

## UPCGAddComplexConstantSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 64 · prototype

```
TArray<FPCGPinProperties> UPCGAddComplexConstantSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565504)

<a id="sym-565523"></a>

## FPCGCreateComplexConstantElement::CanExecuteOnlyOnMainThread

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 71 · function

```
bool FPCGCreateComplexConstantElement::CanExecuteOnlyOnMainThread(FPCGContext * Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-565524"></a>

## FPCGCreateComplexConstantElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 73 · prototype

```
bool FPCGCreateComplexConstantElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565505)

<a id="sym-565525"></a>

## FPCGCreateComplexConstantElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 74 · prototype

```
bool FPCGCreateComplexConstantElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565507)

<a id="sym-565526"></a>

## FPCGCreateComplexConstantElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGCreateComplexConstantElement.h, строка 75 · prototype

```
EPCGElementExecutionLoopMode FPCGCreateComplexConstantElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565508)

<a id="sym-565527"></a>

## UPCGDataAttributesAndTagsSettingsBase::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 13 · function

```
TArray<FPCGPinProperties> UPCGDataAttributesAndTagsSettingsBase::InputPinProperties() const
```

AST · строки 13–18

```
15 Объявляет — TArray<FPCGPinProperties> Properties;
16 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any).SetRequiredPin()
17 Возвращает Properties
```

<a id="sym-565528"></a>

## UPCGDataAttributesAndTagsSettingsBase::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 20 · function

```
TArray<FPCGPinProperties> UPCGDataAttributesAndTagsSettingsBase::OutputPinProperties() const
```

AST · строки 20–25

```
22 Объявляет — TArray<FPCGPinProperties> Properties;
23 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
24 Возвращает Properties
```

<a id="sym-565529"></a>

## UPCGDataAttributesToTagsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 30 · function

```
FName UPCGDataAttributesToTagsSettings::GetDefaultNodeName() const
```

AST · строки 30–33

```
32 Возвращает FName(TEXT("DataAttributesToTags"))
```

<a id="sym-565530"></a>

## UPCGDataAttributesToTagsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 35 · function

```
FText UPCGDataAttributesToTagsSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitleDAToTags", "Data Attributes To Tags". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает LOCTEXT("NodeTitleDAToTags", "Data Attributes To Tags")
```

<a id="sym-565531"></a>

## UPCGDataAttributesToTagsSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 40 · function

```
FText UPCGDataAttributesToTagsSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltipDAToTags", "Copy data attributes and their values to tags.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("NodeTooltipDAToTags", "Copy data attributes and their values to tags.")
```

<a id="sym-565532"></a>

## UPCGDataAttributesToTagsSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 46 · function

```
FPCGElementPtr UPCGDataAttributesToTagsSettings::CreateElement() const
```

AST · строки 46–49

```
48 Возвращает MakeShared<FPCGDataAttributesToTagsElement>()
```

<a id="sym-565533"></a>

## UPCGTagsToDataAttributesSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 54 · function

```
FName UPCGTagsToDataAttributesSettings::GetDefaultNodeName() const
```

AST · строки 54–57

```
56 Возвращает FName(TEXT("TagsToDataAttributes"))
```

<a id="sym-565534"></a>

## UPCGTagsToDataAttributesSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 59 · function

```
FText UPCGTagsToDataAttributesSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitleTagsToDA", "Tags to Data Attributes". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает LOCTEXT("NodeTitleTagsToDA", "Tags to Data Attributes")
```

<a id="sym-565535"></a>

## UPCGTagsToDataAttributesSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 64 · function

```
FText UPCGTagsToDataAttributesSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltipTagsToDA", "Parse tags and create data attributes from it.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает LOCTEXT("NodeTooltipTagsToDA", "Parse tags and create data attributes from it.")
```

<a id="sym-565536"></a>

## UPCGTagsToDataAttributesSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 70 · function

```
FPCGElementPtr UPCGTagsToDataAttributesSettings::CreateElement() const
```

AST · строки 70–73

```
72 Возвращает MakeShared<FPCGTagsToDataAttributesElement>()
```

<a id="sym-565537"></a>

## FPCGDataAttributesToTagsElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 77 · function

```
bool FPCGDataAttributesToTagsElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 77–215

```
79 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGDataAttributesToTagsElement::Execute)
81 Вызывает check(InContext)
83 Объявляет — const UPCGDataAttributesToTagsSettings* Settings = InContext->GetInputSettings<UPCGDataAttributesToTagsSettings>();
84 Вызывает check(Settings)
86 Объявляет — TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
87 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
89 Перебор — for (const FPCGTaggedData& Input : Inputs)
91   Объявляет — const FPCGMetadataDomain* DataDomain = (Input.Data && Input.Data->ConstMetadata()) ? Input.Data->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Data) : nullptr;
92   Если (!Input.Data)
94     Переходит к следующей итерации — continue;
97   Если (!DataDomain)
100     Вызывает Outputs.Emplace(Input)
101     Переходит к следующей итерации — continue;
104   Объявляет — TArray<FName> AttributeNames;
106   Если (Settings->AttributesTagsMapping.IsEmpty())
108     Объявляет — TArray<EPCGMetadataTypes> AttributeTypes;
109     Вызывает DataDomain->GetAttributes(AttributeNames, AttributeTypes)
111   Иначе
113     Вызывает Algo::Transform(Settings->AttributesTagsMapping, AttributeNames, [](const auto& It) -> FName { return *It.Key; })
116   Объявляет — FPCGTaggedData& OutputTaggedData = Outputs.Emplace_GetRef(Input);
117   Объявляет — FPCGMetadataDomain* OutputMetadata = nullptr;
119   Если (Settings->bDeleteInputsAfterOperation)
121     Объявляет — UPCGData* OutputData = Input.Data->DuplicateData(InContext);
122     Вызывает check(OutputData && OutputData->MutableMetadata())
123     Записывает в OutputMetadata значение OutputData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Data)
124     Вызывает check(OutputMetadata)
126     Записывает в OutputTaggedData.Data значение OutputData
129   Перебор — for (const FName& AttributeName : AttributeNames)
131     Объявляет — const FPCGMetadataAttributeBase* Attribute = DataDomain->GetConstAttribute(AttributeName);
132     Если (!Attribute)
134       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("AttributeNotFound", "Attribute '{0} does not exist on the data domain."), FText::FromName(AttributeName)), InContext)
135       Переходит к следующей итерации — continue;
138     Объявляет — FString TagName = Attribute->Name.ToString();
139     Объявляет — const FPCGAttributePropertyOutputSelector* OutSelector = Settings->AttributesTagsMapping.Find(TagName);
142     Если (!Settings->AttributesTagsMapping.IsEmpty() && !OutSelector)
144       Переходит к следующей итерации — continue;
147     Если (OutSelector)
149       Объявляет — const FPCGAttributePropertyInputSelector InSelector = FPCGAttributePropertySelector::CreateAttributeSelector<FPCGAttributePropertyInputSelector>(*TagName);
150       Объявляет — const FPCGAttributePropertyOutputSelector FixedOutSelector = OutSelector->CopyAndFixSource(&InSelector, Input.Data);
152       Записывает в TagName значение FixedOutSelector.GetName().ToString()
156     Объявляет — auto SetTag = [Attribute, Settings, &OutputTaggedData, &TagName]<typename T>(T) -> bool { if constexpr (!PCG::Private::IsOfTypes<T, float, double, int32, int64, bool, FName, FString>()) { if (!Settings->bDiscardNonParseableAttributeTypes) { OutputTaggedData.Tags.Add(std::move(TagName)); return true; } else { return false; } } else { if (Settings->bDiscardAttributeValue) { OutputTaggedData.Tags.Add(std::move(TagName)); } else { const T Value = static_cast<const FPCGMetadataAttribute<T>*>(Attribute)->GetValueFromItemKey(PCGFirstEntryKey); if constexpr (PCG::Private::IsOfTypes<T, FString, FName>()) { if (Settings->bTreatStringAttributesAsTags) { FString StringValue = PCG::Private::MetadataTraits<T>::ToString(Value); const TArray<FString> TagAndValues = PCGHelpers::GetStringArrayFromCommaSeparatedList(StringValue); for (const FString& TagAndValue : TagAndValues) { OutputTaggedData.Tags.Add(TagAndValue); } return true; } } // Otherwise/default case OutputTaggedData.Tags.Add(FString::Format(TEXT("{0}:{1}"), {std::move(TagName), PCG::Private::MetadataTraits<T>::ToString(Value)})); } return true; } };
204     Объявляет — const bool bWasAdded = PCGMetadataAttribute::CallbackWithRightType(Attribute->GetTypeId(), SetTag);
206     Если (bWasAdded && Settings->bDeleteInputsAfterOperation)
208       Вызывает check(OutputMetadata)
209       Вызывает OutputMetadata->DeleteAttribute(Attribute->Name)
214 Возвращает true
```

<a id="sym-565538"></a>

## FPCGDataAttributesToTagsElement::ExecuteInternal::__anon9829975c0102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 113 · function

```
FName FPCGDataAttributesToTagsElement::ExecuteInternal::__anon9829975c0102(const auto& It)
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — []
113 Возвращает *It.Key
```

<a id="sym-565539"></a>

## FPCGTagsToDataAttributesElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 219 · function

```
bool FPCGTagsToDataAttributesElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 219–300

```
221 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTagsToDataAttributesElement::Execute)
223 Вызывает check(InContext)
225 Объявляет — const UPCGTagsToDataAttributesSettings* Settings = InContext->GetInputSettings<UPCGTagsToDataAttributesSettings>();
226 Вызывает check(Settings)
228 Объявляет — TArray<FPCGTaggedData> Inputs = InContext->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
229 Объявляет — TArray<FPCGTaggedData>& Outputs = InContext->OutputData.TaggedData;
231 Перебор — for (const FPCGTaggedData& Input : Inputs)
233   Если (!Input.Data)
235     Переходит к следующей итерации — continue;
238   Если (!Input.Data->IsSupportedMetadataDomainID(PCGMetadataDomainID::Data))
241     Вызывает Outputs.Emplace(Input)
242     Переходит к следующей итерации — continue;
246   Объявляет — TMap<const FString*, PCG::Private::FParseTagResult> ParsedTags;
247   Вызывает ParsedTags.Reserve(Input.Tags.Num())
248   Вызывает Algo::Transform(Input.Tags, ParsedTags, [](const FString& Tag) { return MakeTuple(&Tag, PCG::Private::ParseTag(Tag));})
250   Объявляет — FPCGTaggedData& OutputTaggedData = Outputs.Emplace_GetRef(Input);
251   Объявляет — UPCGData* OutputData = Input.Data->DuplicateData(InContext);
252   Вызывает check(OutputData && OutputData->MutableMetadata())
253   Объявляет — FPCGMetadataDomain* OutputMetadata = OutputData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Data);
254   Вызывает check(OutputMetadata)
256   Если (OutputMetadata->GetItemCountForChild() == 0)
258     Вызывает OutputMetadata->AddEntry()
261   Записывает в OutputTaggedData.Data значение OutputData
263   Перебор — for (const auto& It : ParsedTags)
265     Объявляет — const PCG::Private::FParseTagResult& ParsedResult = It.Value;
266     Объявляет — const FString& Tag = ParsedResult.GetOriginalAttribute();
267     Объявляет — const FPCGAttributePropertyOutputSelector* OutSelector = Settings->AttributesTagsMapping.Find(Tag);
270     Если (!Settings->AttributesTagsMapping.IsEmpty() && !OutSelector)
272       Переходит к следующей итерации — continue;
275     Объявляет — FName AttributeName = *ParsedResult.Attribute;
277     Если (OutSelector)
279       Объявляет — const FPCGAttributePropertyInputSelector InSelector = FPCGAttributePropertySelector::CreateAttributeSelector<FPCGAttributePropertyInputSelector>(AttributeName);
280       Объявляет — const FPCGAttributePropertyOutputSelector FixedOutSelector = OutSelector->CopyAndFixSource(&InSelector, Input.Data);
282       Записывает в AttributeName значение FixedOutSelector.GetName()
285     Если (!PCG::Private::SetAttributeFromTag(ParsedResult, OutputMetadata, PCGFirstEntryKey, PCG::Private::ESetAttributeFromTagFlags::CreateAttribute, AttributeName))
287       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidTag", "Failed to parse tag {0}"), FText::FromString(Tag)), InContext)
288       Переходит к следующей итерации — continue;
291     Если (Settings->bDeleteInputsAfterOperation)
293       Вызывает check(It.Key)
294       Вызывает OutputTaggedData.Tags.Remove(*It.Key)
299 Возвращает true
```

<a id="sym-565540"></a>

## FPCGTagsToDataAttributesElement::ExecuteInternal::__anon9829975c0202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGDataAttributesAndTags.cpp, строка 248 · function

```
FPCGTagsToDataAttributesElement::ExecuteInternal::__anon9829975c0202(const FString& Tag)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — []
248 Возвращает MakeTuple(&Tag, PCG::Private::ParseTag(Tag))
```

<a id="sym-565541"></a>

## PCGExtractAttribute::ExtractAttribute

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 18 · function

```
void PCGExtractAttribute::ExtractAttribute(const PCGExtractAttribute::FExtractAttributeParams & Params)
```

AST с фрагментами · строки 18–101

```
20 Операция — check(Params.Context && Params.InputSource && Params.OutputAttributeName) TArray<FPCGTaggedData> Inputs = Params.Context->InputData.GetInputsByPin(Params.InputLabel)
23 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
25   Объявляет — const FPCGTaggedData& Input = Inputs[InputIndex];
27   Если (!Input.Data || (Params.OptionalClassRequirement.IsSet() && *Params.OptionalClassRequirement && !Input.Data->IsA(*Params.OptionalClassRequirement)))
29     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(Params.Context)
30     Переходит к следующей итерации — continue;
33   Объявляет — TArray<FPCGTaggedData>& Outputs = Params.Context->OutputData.TaggedData;
35   Объявляет — const FPCGAttributePropertyInputSelector InputSource = Params.InputSource->CopyAndFixLast(Input.Data);
36   Объявляет — FPCGAttributePropertyOutputSelector OutputTarget = Params.OutputAttributeName->CopyAndFixSource(&InputSource);
38   Вызывает OutputTarget.SetAttributeName(OutputTarget.GetName(), /*bResetExtraNames=*/true)
40   Если (Params.bForceOutputAttributeToBeInElementsDomain)
42     Вызывает OutputTarget.SetDomainName(NAME_None)
45   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateConstAccessor(Input.Data, InputSource);
46   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(Input.Data, InputSource);
48   Если (!Accessor || !Keys)
50     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(InputSource, Params.Context)
51     Переходит к следующей итерации — continue;
54   Объявляет — const int32 Index = Params.Index;
56   Если (Index < 0 || Index >= Keys->GetNum())
58     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("IndexOutOfBounds", "Index for input {0} is out of bounds. Index: {1}; Number of Elements: {2}"), InputIndex, Index, Keys->GetNum()), Params.Context)
59     Переходит к следующей итерации — continue;
62   Объявляет — UPCGParamData* OutputParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Params.Context);
63   Объявляет — FPCGMetadataDomain* Domain = OutputParamData->MutableMetadata()->GetMetadataDomainFromSelector(OutputTarget);
65   Если (!Domain)
67     Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(OutputTarget)
68     Переходит к следующей итерации — continue;
71   Вызывает Domain->AddEntry()
73   Объявляет — PCGAttributeAccessorHelpers::FPCGCreateAccessorWithAttributeCreationParams CreationParams = { .InData = OutputParamData, .InSelector = &OutputTarget, .InExpectedDesc = Accessor->GetUnderlyingDesc() };
80   Объявляет — TUniquePtr<IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(CreationParams);
81   Объявляет — FPCGAttributeAccessorKeysEntries AccessorKeys(PCGInvalidEntryKey);
83   Если (!AttributeAccessor)
85     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(OutputTarget)
86     Переходит к следующей итерации — continue;
89   Если (Accessor->CopyTo(*Keys, *AttributeAccessor, AccessorKeys, /*InputIndex=*/Index, /*OutputIndex=*/0, /*Count=*/1, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible | EPCGAttributeAccessorFlags::AllowSetDefaultValue))
91     Объявляет — FPCGTaggedData& Output = Outputs.Add_GetRef(Input);
92     Записывает в Output.Data значение OutputParamData
93     Записывает в Output.Pin значение Params.OutputLabel
95     Если (Params.OnSuccessExtractionCallback.IsSet())
97       Вызывает Params.OnSuccessExtractionCallback(Input)
```

<a id="sym-565542"></a>

## UPCGExtractAttributeSettings::UPCGExtractAttributeSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 103 · function

```
UPCGExtractAttributeSettings::UPCGExtractAttributeSettings()
```

AST · строки 103–109

```
105 Если (PCGHelpers::IsNewObjectAndNotDefault(this))
107   Записывает в bForceOutputAttributeToBeInElementsDomain значение false
```

<a id="sym-565543"></a>

## UPCGExtractAttributeSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 112 · function

```
FName UPCGExtractAttributeSettings::GetDefaultNodeName() const
```

AST · строки 112–115

```
114 Возвращает FName(TEXT("ExtractAttributeAtIndex"))
```

<a id="sym-565544"></a>

## UPCGExtractAttributeSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 117 · function

```
FText UPCGExtractAttributeSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Extract Attribute at Index". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает LOCTEXT("NodeTitle", "Extract Attribute at Index")
```

<a id="sym-565545"></a>

## UPCGExtractAttributeSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 122 · function

```
FText UPCGExtractAttributeSettings::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Extract an attribute at a given index into a new attribute set.\n" "Support any domain. Index needs to be in range of valid indexes for the given domain.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–126

```
124 Возвращает LOCTEXT("NodeTooltip", "Extract an attribute at a given index into a new attribute set.\n" "Support any domain. Index needs to be in range of valid indexes for the given domain.")
```

<a id="sym-565546"></a>

## UPCGExtractAttributeSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 129 · function

```
FString UPCGExtractAttributeSettings::GetAdditionalTitleInformation() const
```

AST · строки 129–132

```
131 Возвращает FString::Printf(TEXT("%s -> %s"), *InputSource.ToString(), *OutputAttributeName.ToString())
```

<a id="sym-565547"></a>

## UPCGExtractAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 134 · function

```
FPCGElementPtr UPCGExtractAttributeSettings::CreateElement() const
```

AST · строки 134–137

```
136 Возвращает MakeShared<FPCGExtractAttributeElement>()
```

<a id="sym-565548"></a>

## UPCGExtractAttributeSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 139 · function

```
TArray<FPCGPinProperties> UPCGExtractAttributeSettings::InputPinProperties() const
```

AST · строки 139–144

```
141 Объявляет — TArray<FPCGPinProperties> Properties;
142 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any).SetRequiredPin()
143 Возвращает Properties
```

<a id="sym-565549"></a>

## UPCGExtractAttributeSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 146 · function

```
TArray<FPCGPinProperties> UPCGExtractAttributeSettings::OutputPinProperties() const
```

AST · строки 146–151

```
148 Объявляет — TArray<FPCGPinProperties> Properties;
149 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Param)
150 Возвращает Properties
```

<a id="sym-565550"></a>

## FPCGExtractAttributeElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractAttribute.cpp, строка 153 · function

```
bool FPCGExtractAttributeElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 153–174

```
155 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGExtractAttributeElement::Execute)
157 Вызывает check(Context)
159 Объявляет — const UPCGExtractAttributeSettings* Settings = Context->GetInputSettings<UPCGExtractAttributeSettings>();
160 Вызывает check(Settings)
162 Объявляет — PCGExtractAttribute::FExtractAttributeParams Params = { .Context = Context, .InputSource = &Settings->InputSource, .Index = Settings->Index, .OutputAttributeName = &Settings->OutputAttributeName, .bForceOutputAttributeToBeInElementsDomain = Settings->bForceOutputAttributeToBeInElementsDomain };
171 Вызывает PCGExtractAttribute::ExtractAttribute(Params)
173 Возвращает true
```

<a id="sym-565551"></a>

## PCGExtractMemberFromStruct::ExtractMemberFromStruct

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 20 · function

```
void PCGExtractMemberFromStruct::ExtractMemberFromStruct(const PCGExtractMemberFromStruct::FExtractMemberFromStructParams & Params)
```

AST с фрагментами · строки 20–250

```
22 Операция — check(Params.Context && Params.InputSource && Params.OutputAttributeName) TArray<FPCGTaggedData> Inputs = Params.Context->InputData.GetInputsByPin(Params.InputLabel)
25 Цикл — for (int32 InputIndex = 0; InputIndex < Inputs.Num(); ++InputIndex)
27   Объявляет — const FPCGTaggedData& Input = Inputs[InputIndex];
29   Если (!Input.Data || (Params.OptionalClassRequirement.IsSet() && *Params.OptionalClassRequirement && !Input.Data->IsA(*Params.OptionalClassRequirement)))
31     Вызывает PCGLog::InputOutput::LogInvalidInputDataError(Params.Context)
32     Переходит к следующей итерации — continue;
35   Объявляет — TArray<FPCGTaggedData>& Outputs = Params.Context->OutputData.TaggedData;
37   Объявляет — const FPCGAttributePropertyInputSelector InputSource = Params.InputSource->CopyAndFixLast(Input.Data);
38   Объявляет — TUniquePtr<const IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateConstKeys(Input.Data, InputSource);
40   Если (!Keys)
42     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(InputSource, Params.Context)
43     Переходит к следующей итерации — continue;
46   Объявляет — TUniquePtr<const IPCGAttributeAccessor> Accessor;
47   Объявляет — TArray<const void*> StructPtrs;
50   Если (InputSource.GetExtraNames().IsEmpty() && !Params.bExtractAll)
52     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidExtraName", "No member specified to extract in attribute {0}."), InputSource.GetDisplayText()))
53     Переходит к следующей итерации — continue;
56   Объявляет — const int32 Count = Keys->GetNum();
57   Объявляет — const int32 StartIndex = 0;
59   Вызывает StructPtrs.SetNumUninitialized(Count)
60   Объявляет — const FPCGAttributePropertySelector RootSelector = FPCGAttributePropertySelector::CreateAttributeSelector(InputSource.GetName(), InputSource.GetDomainName());
61   Записывает в Accessor значение PCGAttributeAccessorHelpers::CreateConstAccessor(Input.Data, RootSelector)
62   Если (!Accessor)
64     Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(InputSource)
65     Переходит к следующей итерации — continue;
68   Объявляет — const FPCGMetadataAttributeDesc& AccessorDesc = Accessor->GetUnderlyingDesc();
70   Если (!AccessorDesc.IsSingleValue() || AccessorDesc.ValueType != EPCGMetadataTypes::Struct || AccessorDesc.ValueTypeObject == nullptr)
72     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidStruct", "Attribute '{0}' is not a valid struct"), RootSelector.GetDisplayText()))
73     Переходит к следующей итерации — continue;
76   Объявляет — PCG::Private::FOutValuesByPtr OutValues = { .OutValues = StructPtrs, .UnderlyingDesc = &AccessorDesc };
82   Если (!Accessor->GetRange(PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesByPtr>{}, MoveTemp(OutValues)}, AccessorDesc, Count, /*Index=*/0, *Keys, EPCGAttributeAccessorFlags::StrictType))
84     Вызывает PCGLog::Metadata::LogFailToGetAttributeError(InputSource)
85     Переходит к следующей итерации — continue;
88   Записывает в Keys значение MakeUnique<FPCGAttributeAccessorKeysGenericPtrs>(StructPtrs)
89   Объявляет — TArray<FName> PropertyNames;
90   Объявляет — TArray<const FProperty*> PropertyChain;
91   Вызывает PropertyNames.Reserve(InputSource.GetExtraNames().Num())
92   Вызывает Algo::Transform(InputSource.GetExtraNames(), PropertyNames, [](const FString& Item) { return FName{Item}; })
93   Если (!PCGAttributeAccessorHelpers::GetPropertyChain(PropertyNames, Cast<UScriptStruct>(AccessorDesc.ValueTypeObject), PropertyChain))
95     Переходит к следующей итерации — continue;
102   Объявляет — const int32 ArrayPropertyIndex = PropertyChain.IndexOfByPredicate([](const FProperty* Property) { return Property && Property->IsA<FArrayProperty>(); });
103   Если (ArrayPropertyIndex != INDEX_NONE)
105     Если (ArrayPropertyIndex == PropertyChain.Num() - 2)
107       Вызывает PropertyChain.Pop()
109     Иначе
111       Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("ArrayPropertyFound", "There is an array property in the chain '{0}', this is unsupported."), InputSource.GetDisplayText()))
112       Переходит к следующей итерации — continue;
116   Объявляет — TArray<TTuple<TUniquePtr<const IPCGAttributeAccessor>, FPCGAttributePropertyOutputSelector>> PropertyAccessorsAndSelectors;
119   Если (Params.bExtractAll && (PropertyChain.IsEmpty() || PropertyChain.Last()->IsA<FStructProperty>()))
121     Объявляет — PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig Config{};
122     Записывает в Config.ShouldKeepPropertyFunc значение [](const FProperty* InProperty, int32) -> bool { return InProperty && InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible); }
123     Записывает в Config.MaxStructDepth значение 0
124     Записывает в Config.bExtractArrays значение true
125     Записывает в Config.bDiscardLeafStructProperty значение false
127     Объявляет — const UScriptStruct* Struct = PropertyChain.IsEmpty() ? CastChecked<UScriptStruct>(AccessorDesc.ValueTypeObject) : CastFieldChecked<FStructProperty>(PropertyChain.Last())->Struct;
129     Объявляет — TArray<FPCGSettingsOverridableParam> ExtractedProperties = PCGSettingsHelpers::GetAllOverridableParams(Struct, Config);
131     Перебор — for (const FPCGSettingsOverridableParam& ExtractedProperty : ExtractedProperties)
134       Вызывает check(ExtractedProperty.Properties.Num() <= 2)
135       Объявляет — const FProperty* ThisProperty = ExtractedProperty.Properties[0];
136       Вызывает check(ThisProperty)
137       Объявляет — TArray<const FProperty*> ExtendedPropertyChain = PropertyChain;
138       Вызывает ExtendedPropertyChain.Add(ThisProperty)
141       Записывает в Accessor значение PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(TArray<const FProperty*>(ExtendedPropertyChain), /*bUseGenericAccessor=*/false)
142       Если (!Accessor)
144         Записывает в Accessor значение PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(MoveTemp(ExtendedPropertyChain), /*bUseGenericAccessor=*/true)
147       Если (!Accessor)
149         Переходит к следующей итерации — continue;
153       Объявляет — const FPCGAttributePropertyInputSelector LeafSelector = FPCGAttributePropertySelector::CreateAttributeSelector<FPCGAttributePropertyInputSelector>(ExtractedProperty.PropertiesNames[0], InputSource.GetDomainName());
154       Объявляет — FPCGAttributePropertyOutputSelector OutputTarget = Params.OutputAttributeName->CopyAndFixSource(&LeafSelector);
155       Вызывает OutputTarget.SetAttributeName(ExtractedProperty.PropertiesNames[0])
156       Вызывает PropertyAccessorsAndSelectors.Emplace(MoveTemp(Accessor), MoveTemp(OutputTarget))
159   Иначе
162     Записывает в Accessor значение PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(TArray<const FProperty*>(PropertyChain), /*bUseGenericAccessor=*/false)
163     Если (!Accessor)
165       Записывает в Accessor значение PCGAttributeAccessorHelpers::CreatePropertyChainAccessor(MoveTemp(PropertyChain), /*bUseGenericAccessor=*/true)
168     Если (!Accessor)
170       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(InputSource, Params.Context)
171       Переходит к следующей итерации — continue;
174     Объявляет — const FPCGAttributePropertyInputSelector LeafSelector = FPCGAttributePropertySelector::CreateAttributeSelector<FPCGAttributePropertyInputSelector>(PropertyNames.Last(), InputSource.GetDomainName());
175     Вызывает PropertyAccessorsAndSelectors.Emplace(MoveTemp(Accessor), Params.OutputAttributeName->CopyAndFixSource(&LeafSelector))
178   Если (PropertyAccessorsAndSelectors.IsEmpty())
180     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("NoPropertiesFound", "No properties found to extract."))
181     Переходит к следующей итерации — continue;
184   Объявляет — UPCGData* OutputData = Input.Data->DuplicateData(Params.Context);
185   Если (!OutputData)
187     Переходит к следующей итерации — continue;
190   Объявляет — TArray<PCGMetadataEntryKey> EntryKeys;
192   Объявляет — FPCGMetadataDomain* Domain = OutputData->MutableMetadata()->GetMetadataDomainFromSelector(PropertyAccessorsAndSelectors[0].Get<1>());
193   Если (!Domain)
195     Вызывает PCGLog::Metadata::LogInvalidMetadataDomain(PropertyAccessorsAndSelectors[0].Get<1>())
196     Переходит к следующей итерации — continue;
199   Если (Params.bDeleteSourceAttribute)
202     Если (FPCGMetadataDomain* InputDomain = OutputData->MutableMetadata()->GetMetadataDomainFromSelector(InputSource))
204       Вызывает InputDomain->DeleteAttribute(InputSource.GetAttributeName())
208   Перебор — for (const auto& [PropertyAccessor, OutputTarget] : PropertyAccessorsAndSelectors)
210     Объявляет — FPCGMetadataAttributeDesc OutputDesc = PropertyAccessor->GetUnderlyingDesc();
211     Записывает в OutputDesc.Name значение OutputTarget.GetAttributeName()
214     Если (Domain->HasAttribute(OutputDesc.Name))
216       Вызывает Domain->DeleteAttribute(OutputDesc.Name)
219     Объявляет — PCGAttributeAccessorHelpers::FPCGCreateAccessorWithAttributeCreationParams CreationParams = { .InData = OutputData, .InSelector = &OutputTarget, .InExpectedDesc = OutputDesc };
226     Объявляет — TUniquePtr<IPCGAttributeAccessor> AttributeAccessor = PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(CreationParams);
227     Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> AccessorKeys = PCGAttributeAccessorHelpers::CreateKeys(OutputData, OutputTarget);
229     Если (!AttributeAccessor || !AccessorKeys)
231       Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(OutputTarget)
232       Выходит из ближайшего цикла или switch — break;
235     Если (!PropertyAccessor->CopyTo(*Keys, *AttributeAccessor, *AccessorKeys, /*InputIndex=*/StartIndex, /*OutputIndex=*/0, /*Count=*/Count, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
237       Вызывает PCGLog::LogWarningOnGraph(FText::Format(LOCTEXT("FailCopy", "Failed to copy attribute {0}."), OutputTarget.GetDisplayText()))
241   Объявляет — FPCGTaggedData& Output = Outputs.Add_GetRef(Input);
242   Записывает в Output.Data значение OutputData
243   Записывает в Output.Pin значение Params.OutputLabel
245   Если (Params.OnSuccessExtractionCallback.IsSet())
247     Вызывает Params.OnSuccessExtractionCallback(Input)
```

<a id="sym-565552"></a>

## PCGExtractMemberFromStruct::ExtractMemberFromStruct::__anone94723850102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 92 · function

```
PCGExtractMemberFromStruct::ExtractMemberFromStruct::__anone94723850102(const FString& Item)
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Возвращает FName{Item}
```

<a id="sym-565553"></a>

## PCGExtractMemberFromStruct::ExtractMemberFromStruct::__anone94723850202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 102 · function

```
PCGExtractMemberFromStruct::ExtractMemberFromStruct::__anone94723850202(const FProperty* Property)
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — []
102 Возвращает Property && Property->IsA<FArrayProperty>()
```

<a id="sym-565554"></a>

## PCGExtractMemberFromStruct::ExtractMemberFromStruct::__anone94723850302

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 122 · function

```
bool PCGExtractMemberFromStruct::ExtractMemberFromStruct::__anone94723850302(const FProperty* InProperty, int32)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Возвращает InProperty && InProperty->HasAnyPropertyFlags(CPF_BlueprintVisible)
```

<a id="sym-565555"></a>

## UPCGExtractMemberFromStructSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 253 · function

```
FName UPCGExtractMemberFromStructSettings::GetDefaultNodeName() const
```

AST · строки 253–256

```
255 Возвращает FName(TEXT("ExtractMemberFromStruct"))
```

<a id="sym-565556"></a>

## UPCGExtractMemberFromStructSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 258 · function

```
FText UPCGExtractMemberFromStructSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Extract Member From Struct". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает LOCTEXT("NodeTitle", "Extract Member From Struct")
```

<a id="sym-565557"></a>

## UPCGExtractMemberFromStructSettings::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 263 · function

```
FText UPCGExtractMemberFromStructSettings::GetNodeTooltipText() const
```

AST · строки 263–266

```
265 Возвращает LOCTEXT("NodeTooltip", "Extract a member (or all members) from a struct attribute into a new attribute on the input data. Support any domain.")
```

<a id="sym-565558"></a>

## UPCGExtractMemberFromStructSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 269 · function

```
FString UPCGExtractMemberFromStructSettings::GetAdditionalTitleInformation() const
```

AST · строки 269–272

```
271 Возвращает FString::Printf(TEXT("%s -> %s"), *InputSource.ToString(), *OutputAttributeName.ToString())
```

<a id="sym-565559"></a>

## UPCGExtractMemberFromStructSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 274 · function

```
FPCGElementPtr UPCGExtractMemberFromStructSettings::CreateElement() const
```

AST · строки 274–277

```
276 Возвращает MakeShared<FPCGExtractMemberFromStructElement>()
```

<a id="sym-565560"></a>

## UPCGExtractMemberFromStructSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 279 · function

```
TArray<FPCGPinProperties> UPCGExtractMemberFromStructSettings::InputPinProperties() const
```

AST · строки 279–284

```
281 Объявляет — TArray<FPCGPinProperties> Properties;
282 Вызывает Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any).SetRequiredPin()
283 Возвращает Properties
```

<a id="sym-565561"></a>

## UPCGExtractMemberFromStructSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 286 · function

```
TArray<FPCGPinProperties> UPCGExtractMemberFromStructSettings::OutputPinProperties() const
```

AST · строки 286–291

```
288 Объявляет — TArray<FPCGPinProperties> Properties;
289 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
290 Возвращает Properties
```

<a id="sym-565562"></a>

## FPCGExtractMemberFromStructElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGExtractMemberFromStruct.cpp, строка 293 · function

```
bool FPCGExtractMemberFromStructElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 293–314

```
295 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGExtractMemberFromStructElement::Execute)
297 Вызывает check(Context)
299 Объявляет — const UPCGExtractMemberFromStructSettings* Settings = Context->GetInputSettings<UPCGExtractMemberFromStructSettings>();
300 Вызывает check(Settings)
302 Объявляет — PCGExtractMemberFromStruct::FExtractMemberFromStructParams Params = { .Context = Context, .InputSource = &Settings->InputSource, .bExtractAll = Settings->bExtractAll, .OutputAttributeName = &Settings->OutputAttributeName, .bDeleteSourceAttribute = Settings->bDeleteSourceAttribute };
311 Вызывает PCGExtractMemberFromStruct::ExtractMemberFromStruct(Params)
313 Возвращает true
```

<a id="sym-565563"></a>

## UPCGHashAttributeSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGHashAttribute.cpp, строка 11 · function

```
FPCGAttributePropertyInputSelector UPCGHashAttributeSettings::GetInputSource(uint32 Index) const
```

AST · строки 11–15

```
13 Вызывает ensure(Index == 0)
14 Возвращает InputSource1
```

<a id="sym-565564"></a>

## UPCGHashAttributeSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGHashAttribute.cpp, строка 17 · function

```
FPCGElementPtr UPCGHashAttributeSettings::CreateElement() const
```

AST · строки 17–20

```
19 Возвращает MakeShared<FPCGHashAttributeElement>()
```

<a id="sym-565565"></a>

## FPCGHashAttributeElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGHashAttribute.cpp, строка 22 · function

```
bool FPCGHashAttributeElement::DoOperation(PCGMetadataOps::FOperationData & InOperationData) const
```

AST · строки 22–33

```
24 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGHashAttributeElement::Execute)
26 Возвращает PCGMetadataAttribute::CallbackWithRightType(InOperationData.MostComplexInputType, [this, &InOperationData]<typename AttributeType>(AttributeType) -> bool { return DoUnaryOp<AttributeType>(InOperationData, [](const AttributeType& Value) -> int32 { return static_cast<int32>(PCG::Private::MetadataTraits<AttributeType>::Hash(Value)); }); })
```

<a id="sym-565566"></a>

## FPCGHashAttributeElement::DoOperation::__anoned1d5cb10102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGHashAttribute.cpp, строка 29 · function

```
int32 FPCGHashAttributeElement::DoOperation::__anoned1d5cb10102(const AttributeType& Value)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Возвращает static_cast<int32>(PCG::Private::MetadataTraits<AttributeType>::Hash(Value))
```

<a id="sym-565567"></a>

## PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 19 · function

```
FName PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(const int32 Index)
```

AST · строки 19–24

```
21 Объявляет — static const TStaticArray<FName, 3> InputDefaultValuePropertyNames = {TEXT("DefaultValue1"), TEXT("DefaultValue2"), TEXT("DefaultValue3"),};
22 Объявляет — const bool bValidIndex = Index > INDEX_NONE && Index < InputDefaultValuePropertyNames.Num();
23 Возвращает ensure(bValidIndex) ? InputDefaultValuePropertyNames[Index] : NAME_None
```

<a id="sym-565568"></a>

## PCGMetadataArrayOperation::FindIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 27 · function

```
int32 PCGMetadataArrayOperation::FindIndex(const FProperty * Property,const void * DataPtr,int32 Count,const void * ValueToFind)
```

AST · строки 27–62

```
32 Объявляет — const size_t ElementSize = Property->GetElementSize();
33 Объявляет — const uint8* ArrayBytes = static_cast<const uint8*>(DataPtr);
35 Если (Property->HasAllPropertyFlags(CPF_HasGetValueTypeHash))
37   Объявляет — const int32 ValueHash = Property->GetValueTypeHash(ValueToFind);
39   Цикл — for (int32 i = 0; i < Count; ++i)
41     Объявляет — const void* ArrayValue = ArrayBytes + i * ElementSize;
42     Объявляет — const int32 ArrayValueHash = Property->GetValueTypeHash(ArrayValue);
43     Если (ArrayValueHash == ValueHash && Property->Identical(ValueToFind, ArrayValue))
45       Возвращает i
49 Иначе
51   Цикл — for (int32 i = 0; i < Count; ++i)
53     Объявляет — const void* ArrayValue = ArrayBytes + i * ElementSize;
54     Если (Property->Identical(ValueToFind, ArrayValue))
56       Возвращает i
61 Возвращает INDEX_NONE
```

<a id="sym-565569"></a>

## PCGMetadataArrayOperation::FValueExtractionResult::FValueExtractionResult

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 66 · function

```
PCGMetadataArrayOperation::FValueExtractionResult::FValueExtractionResult(FPCGAttributeProperty && InProperty)
```

AST · строки 66–70

```
67 Инициализирует — : Property(MoveTemp(InProperty)) , Buffer() , Helper(Property.GetProperty(), &Buffer)
70 Пустое тело функции.
```

<a id="sym-565570"></a>

## PCGMetadataArrayOperation::FValueExtractionResult::FValueExtractionResult

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 73 · prototype

```
PCGMetadataArrayOperation::FValueExtractionResult::FValueExtractionResult(const FValueExtractionResult &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-565571"></a>

## PCGMetadataArrayOperation::FValueExtractionResult::operator =

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 74 · prototype

```
FValueExtractionResult & PCGMetadataArrayOperation::FValueExtractionResult::operator =(const FValueExtractionResult &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-565572"></a>

## PCGMetadataArrayOperation::FValueExtractionResult::FValueExtractionResult

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 77 · function

```
PCGMetadataArrayOperation::FValueExtractionResult::FValueExtractionResult(FValueExtractionResult && Other)
```

AST · строки 77–83

```
78 Инициализирует — : Property(MoveTemp(Other.Property)) , Buffer() , Helper(Property.GetProperty(), &Buffer)
82 Вызывает Helper.MoveAssign(&Other.Buffer)
```

<a id="sym-565573"></a>

## PCGMetadataArrayOperation::FValueExtractionResult::operator =

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 85 · function

```
FValueExtractionResult & PCGMetadataArrayOperation::FValueExtractionResult::operator =(FValueExtractionResult && Other)
```

Границы Ctags · строки 85–93

```
87 Вызывает Helper.EmptyValues()
88 Записывает в Property значение MoveTemp(Other.Property)
89 Записывает в Helper значение FScriptArrayHelper(Property.GetProperty(), &Buffer)
90 Вызывает Helper.MoveAssign(&Other.Buffer)
92 Возвращает *this
```

<a id="sym-565574"></a>

## PCGMetadataArrayOperation::FArrayExtractionResult::FArrayExtractionResult

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 102 · prototype

```
PCGMetadataArrayOperation::FArrayExtractionResult::FArrayExtractionResult()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-565575"></a>

## PCGMetadataArrayOperation::FArrayExtractionResult::FArrayExtractionResult

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 105 · prototype

```
PCGMetadataArrayOperation::FArrayExtractionResult::FArrayExtractionResult(const FArrayExtractionResult &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-565576"></a>

## PCGMetadataArrayOperation::FArrayExtractionResult::operator =

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 106 · prototype

```
FArrayExtractionResult & PCGMetadataArrayOperation::FArrayExtractionResult::operator =(const FArrayExtractionResult &)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-565577"></a>

## PCGMetadataArrayOperation::FArrayExtractionResult::FArrayExtractionResult

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 107 · prototype

```
PCGMetadataArrayOperation::FArrayExtractionResult::FArrayExtractionResult(FArrayExtractionResult && Other)
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-565578"></a>

## PCGMetadataArrayOperation::FArrayExtractionResult::operator =

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 108 · prototype

```
FArrayExtractionResult & PCGMetadataArrayOperation::FArrayExtractionResult::operator =(FArrayExtractionResult && Other)
```

Явное объявление · строки 108–108

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-565579"></a>

## PCGMetadataArrayOperation::ExtractValues

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 114 · function

```
TOptional<FValueExtractionResult> PCGMetadataArrayOperation::ExtractValues(FPCGMetadataArrayOperationIterState & IterState,int32 PinIndex,const FPCGMetadataAttributeDesc & WantedDesc)
```

AST · строки 114–138

```
116 Объявляет — const FPCGMetadataAttributeDesc WantedDescSingleValue = WantedDesc.ConvertToSingleValue();
118 Объявляет — FPCGAttributeProperty Property(WantedDescSingleValue);
119 Если (!Property.IsValid())
121   Объявляет — const FName PinName = IterState.Settings ? IterState.Settings->GetInputPinName(PinIndex) : "Unknown";
122   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidInputType", "Property on pin {0} is of unsupported type {1}."), FText::FromName(PinName), WantedDesc.GetTypeText()))
123   Возвращает {}
126 Объявляет — const int32 Count = IterState.NumberOfElementsToProcess;
128 Объявляет — FValueExtractionResult Result{MoveTemp(Property)};
129 Вызывает Result.Helper.AddValues(Count)
131 Если (!IterState.InputAccessors[PinIndex]->GetRange(PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesByValue>{}, Result.Helper.GetElementPtr(0)}, WantedDescSingleValue, Count, /*Index=*/0, *IterState.InputKeys[PinIndex], EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
133   Вызывает PCGLog::Metadata::LogFailToGetAttributeError(IterState.InputSources[PinIndex])
134   Возвращает {}
137 Возвращает TOptional<FValueExtractionResult>{MoveTemp(Result)}
```

<a id="sym-565580"></a>

## PCGMetadataArrayOperation::ExtractArray

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 140 · function

```
TOptional<FArrayExtractionResult> PCGMetadataArrayOperation::ExtractArray(FPCGMetadataArrayOperationIterState & IterState,int32 PinIndex=0)
```

AST · строки 140–169

```
142 Если (!IterState.WorkingType.IsArray())
144   Возвращает {}
147 Объявляет — FArrayExtractionResult Result{};
148 Вызывает Result.ArrayValues.SetNumUninitialized(IterState.NumberOfElementsToProcess)
149 Если (!IterState.InputAccessors[PinIndex]->GetUnderlyingDesc().IsSameType(IterState.WorkingType))
152   Вызывает Result.Buffers.SetNum(IterState.NumberOfElementsToProcess)
155 Объявляет — PCG::Private::FOutValuesAsArray OutValuesAsArray = { .OutValues = Result.ArrayValues, .Buffers = Result.Buffers, .UnderlyingDesc = &IterState.WorkingType };
162 Если (!IterState.InputAccessors[PinIndex]->GetRange(PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsArray>{}, MoveTemp(OutValuesAsArray)}, IterState.WorkingType, IterState.NumberOfElementsToProcess, /*Index=*/0, *IterState.InputKeys[PinIndex], EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
164   Вызывает PCGLog::Metadata::LogFailToGetAttributeError(IterState.InputSources[PinIndex])
165   Возвращает {}
168 Возвращает Result
```

<a id="sym-565581"></a>

## PCGMetadataArrayOperation::WriteResult

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 171 · function

```
void PCGMetadataArrayOperation::WriteResult(FPCGMetadataArrayOperationIterState & IterState,TArrayView<TTuple<const void *,int32>> InValues)
```

Передаёт управление IterState.OutputAccessor->SetRange с аргументами PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, InValues, &IterState.WorkingType}, IterState.OutputType, IterState.NumberOfElementsToProcess, /*Index=*/0, *IterState.OutputKeys, EPCGAttributeAccessorFlags::StrictType. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает IterState.OutputAccessor->SetRange(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, InValues, &IterState.WorkingType}, IterState.OutputType, IterState.NumberOfElementsToProcess, /*Index=*/0, *IterState.OutputKeys, EPCGAttributeAccessorFlags::StrictType)
```

<a id="sym-565582"></a>

## PCGMetadataArrayOperation::FindOrContains

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 176 · function

```
bool PCGMetadataArrayOperation::FindOrContains(FPCGMetadataArrayOperationIterState & IterState,bool bContains)
```

AST · строки 176–232

```
179 Объявляет — TOptional<FValueExtractionResult> ExtractedValues = ExtractValues(IterState, 1, IterState.InputAccessors[0]->GetUnderlyingDesc());
180 Если (!ExtractedValues)
182   Возвращает true
185 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
186 Если (!ExtractedArray)
188   Возвращает true
193 Объявляет — const FProperty* InnerProperty = ExtractedValues->Property.GetProperty()->Inner;
194 Вызывает check(InnerProperty)
196 Объявляет — TArray<int32> Indices;
197 Объявляет — TArray<bool> Contains;
199 Если (bContains)
201   Вызывает Contains.SetNumUninitialized(IterState.NumberOfElementsToProcess)
203 Иначе
205   Вызывает Indices.SetNumUninitialized(IterState.NumberOfElementsToProcess)
208 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
210   Объявляет — const auto& [DataPtr, ArrayNum] = ExtractedArray->ArrayValues[i];
211   Объявляет — const int32 FoundIndex = FindIndex(InnerProperty, DataPtr, ArrayNum, ExtractedValues->Helper.GetElementPtr(i));
212   Если (bContains)
214     Записывает в Contains[i] значение FoundIndex != INDEX_NONE
216   Иначе
218     Записывает в Indices[i] значение FoundIndex
222 Если (bContains)
224   Вызывает IterState.OutputAccessor->SetRange<bool>(Contains, /*Index=*/0, *IterState.OutputKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
226 Иначе
228   Вызывает IterState.OutputAccessor->SetRange<int32>(Indices, /*Index=*/0, *IterState.OutputKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
231 Возвращает true
```

<a id="sym-565583"></a>

## PCGMetadataArrayOperation::Length

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 234 · function

```
bool PCGMetadataArrayOperation::Length(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 234–252

```
236 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
237 Если (!ExtractedArray)
239   Возвращает true
242 Объявляет — TArray<int32> Length;
243 Вызывает Length.SetNumUninitialized(IterState.NumberOfElementsToProcess)
245 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
247   Записывает в Length[i] значение ExtractedArray->ArrayValues[i].Get<1>()
250 Вызывает IterState.OutputAccessor->SetRange<int32>(Length, /*Index=*/0, *IterState.OutputKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
251 Возвращает true
```

<a id="sym-565584"></a>

## PCGMetadataArrayOperation::ConvertToArray

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 254 · function

```
bool PCGMetadataArrayOperation::ConvertToArray(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 254–274

```
256 Объявляет — TOptional<FValueExtractionResult> ExtractedValues = ExtractValues(IterState, 0, IterState.InputAccessors[0]->GetUnderlyingDesc());
257 Если (!ExtractedValues)
259   Возвращает true
262 Объявляет — TArray<TTuple<const void*, int32>> ArrayValues;
263 Вызывает ArrayValues.SetNumUninitialized(IterState.NumberOfElementsToProcess)
265 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
267   Объявляет — auto& [DataPtr, ArrayNum] = ArrayValues[i];
268   Записывает в DataPtr значение ExtractedValues->Helper.GetElementPtr(i)
269   Записывает в ArrayNum значение DataPtr ? 1 : 0
272 Вызывает WriteResult(IterState, ArrayValues)
273 Возвращает true
```

<a id="sym-565585"></a>

## PCGMetadataArrayOperation::Flatten

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 276 · function

```
bool PCGMetadataArrayOperation::Flatten(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 276–292

```
278 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
279 Если (!ExtractedArray)
281   Возвращает true
284 Объявляет — int32 CurrentIndex = 0;
285 Перебор — for (const auto& [DataPtr, ArrayNum] : ExtractedArray->ArrayValues)
287   Вызывает IterState.OutputAccessor->SetRange(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, DataPtr, ArrayNum}, IterState.OutputType, ArrayNum, /*Index=*/CurrentIndex, *IterState.OutputKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
288   Обновляет CurrentIndex операцией += с ArrayNum
291 Возвращает true
```

<a id="sym-565586"></a>

## PCGMetadataArrayOperation::MakeArray

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 294 · function

```
bool PCGMetadataArrayOperation::MakeArray(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 294–311

```
296 Объявляет — TOptional<FValueExtractionResult> ExtractedValues = ExtractValues(IterState, 0, IterState.InputAccessors[0]->GetUnderlyingDesc());
297 Если (!ExtractedValues)
299   Возвращает true
302 Объявляет — TTuple<const void*, int32> ArrayTuple = {ExtractedValues->Helper.GetElementPtr(), ExtractedValues->Helper.Num()};
307 Вызывает IterState.OutputAccessor->SetRange( PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesAsArray>{}, MakeArrayView(&ArrayTuple, 1), &IterState.WorkingType}, IterState.OutputType, /*Count=*/1, /*Index=*/0, *IterState.OutputKeys, EPCGAttributeAccessorFlags::StrictType)
310 Возвращает true
```

<a id="sym-565587"></a>

## PCGMetadataArrayOperation::Insert

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 313 · function

```
bool PCGMetadataArrayOperation::Insert(FPCGMetadataArrayOperationIterState & IterState,TOptional<int32> ForcedIndex={})
```

Границы Ctags · строки 313–393

```
316 Объявляет — TArray<int32> Indices;
317 Если (!ForcedIndex)
319   Вызывает Indices.SetNumUninitialized(IterState.NumberOfElementsToProcess)
321   Если (!IterState.InputAccessors[2]->GetRange<int32>(Indices, /*Index=*/0, *IterState.InputKeys[2], EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
323     Вызывает PCGLog::Metadata::LogFailToGetAttributeError(IterState.InputSources[2])
324     Возвращает true
328 Объявляет — TOptional<FValueExtractionResult> ExtractedValues = ExtractValues(IterState, 1, IterState.InputAccessors[0]->GetUnderlyingDesc());
329 Если (!ExtractedValues)
331   Возвращает true
335 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
336 Если (!ExtractedArray)
338   Возвращает true
341 Объявляет — const FPCGAttributeProperty OutProperty(IterState.OutputAccessor->GetUnderlyingDesc());
342 Если (!OutProperty.IsValid())
344   Вызывает PCGLog::LogErrorOnGraph(FText::Format(InvalidOutputTypeError, IterState.OutputAccessor->GetUnderlyingDesc().GetTypeText()))
345   Возвращает true
348 Объявляет — const FArrayProperty* ArrayProperty = OutProperty.GetProperty();
349 Объявляет — const FArrayProperty* InnerArrayProperty = CastFieldChecked<FArrayProperty>(ArrayProperty->Inner);
351 Вызывает check(ArrayProperty && InnerArrayProperty && InnerArrayProperty->Inner)
353 Объявляет — const int32 ElementSize = InnerArrayProperty->Inner->GetElementSize();
356 Объявляет — FScriptArray OutBuffer;
357 Объявляет — FScriptArrayHelper OutHelper(ArrayProperty, &OutBuffer);
359 Вызывает OutHelper.EmptyAndAddValues(IterState.NumberOfElementsToProcess)
361 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
363   Объявляет — const int32 OriginalIndex = ForcedIndex ? *ForcedIndex : Indices[i];
364   Объявляет — int32 Index = OriginalIndex;
365   Объявляет — auto& [DataPtr, ArrayNum] = ExtractedArray->ArrayValues[i];
366   Если (Index < 0)
368     Записывает в Index значение ArrayNum + Index + 1
371   Если (Index < 0 || Index > ArrayNum)
373     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidInsertIndex", "Tried to insert at index {0} in array of size {1} at element {2}."), OriginalIndex, ArrayNum, i))
375   Иначе
377     Объявляет — FScriptArrayHelper OutInnerHelper(InnerArrayProperty, OutHelper.GetElementPtr(i));
378     Вызывает OutInnerHelper.AddValues(ArrayNum + 1)
380     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(), DataPtr, Index)
382     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(Index), ExtractedValues->Helper.GetElementPtr(i), 1)
384     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(Index+1), static_cast<const uint8*>(DataPtr) + ElementSize * Index, ArrayNum - Index)
386     Записывает в DataPtr значение OutInnerHelper.GetElementPtr()
387     Операция — ArrayNum++
391 Вызывает WriteResult(IterState, ExtractedArray->ArrayValues)
392 Возвращает true
```

<a id="sym-565588"></a>

## PCGMetadataArrayOperation::ReplaceAtIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 395 · function

```
bool PCGMetadataArrayOperation::ReplaceAtIndex(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 395–470

```
398 Объявляет — TArray<int32> Indices;
399 Вызывает Indices.SetNumUninitialized(IterState.NumberOfElementsToProcess)
401 Если (!IterState.InputAccessors[2]->GetRange<int32>(Indices, /*Index=*/0, *IterState.InputKeys[2], EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
403   Вызывает PCGLog::Metadata::LogFailToGetAttributeError(IterState.InputSources[2])
404   Возвращает true
407 Объявляет — TOptional<FValueExtractionResult> ExtractedValues = ExtractValues(IterState, 1, IterState.InputAccessors[0]->GetUnderlyingDesc());
408 Если (!ExtractedValues)
410   Возвращает true
414 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
415 Если (!ExtractedArray)
417   Возвращает true
420 Объявляет — const FPCGAttributeProperty OutProperty(IterState.WorkingType);
421 Если (!OutProperty.IsValid())
423   Вызывает PCGLog::LogErrorOnGraph(FText::Format(InvalidOutputTypeError, IterState.OutputAccessor->GetUnderlyingDesc().GetTypeText()))
424   Возвращает true
427 Объявляет — const FArrayProperty* ArrayProperty = OutProperty.GetProperty();
428 Объявляет — const FArrayProperty* InnerArrayProperty = CastFieldChecked<FArrayProperty>(ArrayProperty->Inner);
430 Вызывает check(ArrayProperty && InnerArrayProperty && InnerArrayProperty->Inner)
432 Объявляет — FScriptArray OutBuffer;
433 Объявляет — FScriptArrayHelper OutHelper(ArrayProperty, &OutBuffer);
435 Объявляет — const int32 ElementSize = InnerArrayProperty->Inner->GetElementSize();
437 Вызывает OutHelper.EmptyAndAddValues(IterState.NumberOfElementsToProcess)
439 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
441   Объявляет — const int32 OriginalIndex = Indices[i];
442   Объявляет — int32 Index = OriginalIndex;
443   Объявляет — auto& [DataPtr, ArrayNum] = ExtractedArray->ArrayValues[i];
444   Если (Index < 0)
446     Записывает в Index значение ArrayNum + Index
449   Если (Index < 0 || Index >= ArrayNum)
451     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidReplaceAtIndex", "Tried to replace at index {0} in array of size {1} at element {2}."), OriginalIndex, ArrayNum, i))
453   Иначе
455     Объявляет — FScriptArrayHelper OutInnerHelper(InnerArrayProperty, OutHelper.GetElementPtr(i));
456     Вызывает OutInnerHelper.AddValues(ArrayNum)
458     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(), DataPtr, Index)
460     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(Index), ExtractedValues->Helper.GetElementPtr(i), 1)
462     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(Index+1), static_cast<const uint8*>(DataPtr) + ElementSize * (Index + 1), ArrayNum - Index - 1)
464     Записывает в DataPtr значение OutInnerHelper.GetElementPtr()
468 Вызывает WriteResult(IterState, ExtractedArray->ArrayValues)
469 Возвращает true
```

<a id="sym-565589"></a>

## PCGMetadataArrayOperation::RemoveAt

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 472 · function

```
bool PCGMetadataArrayOperation::RemoveAt(FPCGMetadataArrayOperationIterState & IterState,TOptional<int32> ForcedIndex={})
```

Границы Ctags · строки 472–552

```
475 Объявляет — TArray<int32> Indices;
476 Если (!ForcedIndex)
478   Вызывает Indices.SetNumUninitialized(IterState.NumberOfElementsToProcess)
480   Если (!IterState.InputAccessors[1]->GetRange<int32>(Indices, /*Index=*/0, *IterState.InputKeys[1], EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
482     Вызывает PCGLog::Metadata::LogFailToGetAttributeError(IterState.InputSources[1])
483     Возвращает true
488 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
489 Если (!ExtractedArray)
491   Возвращает true
494 Объявляет — const FPCGAttributeProperty OutProperty(IterState.OutputAccessor->GetUnderlyingDesc());
495 Если (!OutProperty.IsValid())
497   Вызывает PCGLog::LogErrorOnGraph(FText::Format(InvalidOutputTypeError, IterState.OutputAccessor->GetUnderlyingDesc().GetTypeText()))
498   Возвращает true
501 Объявляет — const FArrayProperty* ArrayProperty = OutProperty.GetProperty();
502 Объявляет — const FArrayProperty* InnerArrayProperty = CastFieldChecked<FArrayProperty>(ArrayProperty->Inner);
504 Вызывает check(ArrayProperty && InnerArrayProperty && InnerArrayProperty->Inner)
506 Объявляет — const int32 ElementSize = InnerArrayProperty->Inner->GetElementSize();
509 Объявляет — FScriptArray OutBuffer;
510 Объявляет — FScriptArrayHelper OutHelper(ArrayProperty, &OutBuffer);
512 Если (!ForcedIndex || *ForcedIndex != -1)
514   Вызывает OutHelper.EmptyAndAddValues(IterState.NumberOfElementsToProcess)
517 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
519   Объявляет — const int32 OriginalIndex = ForcedIndex ? *ForcedIndex : Indices[i];
520   Объявляет — int32 Index = OriginalIndex;
521   Объявляет — auto& [DataPtr, ArrayNum] = ExtractedArray->ArrayValues[i];
523   Если (Index < 0)
525     Записывает в Index значение ArrayNum + Index
528   Если (Index < 0 || Index >= ArrayNum)
530     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidRemoveAtIndex", "Tried to remove at index {0} in array of size {1} at element {2}."), OriginalIndex, ArrayNum, i))
532   Иначе
532     Если (Index == (ArrayNum - 1))
534       Операция — --ArrayNum
536     Иначе
538       Объявляет — FScriptArrayHelper OutInnerHelper(InnerArrayProperty, OutHelper.GetElementPtr(i));
539       Вызывает OutInnerHelper.AddValues(ArrayNum - 1)
541       Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(), DataPtr, Index)
543       Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(Index), static_cast<const uint8*>(DataPtr) + ElementSize * (Index+1), ArrayNum - Index - 1)
545       Записывает в DataPtr значение OutInnerHelper.GetElementPtr()
546       Операция — --ArrayNum
550 Вызывает WriteResult(IterState, ExtractedArray->ArrayValues)
551 Возвращает true
```

<a id="sym-565590"></a>

## PCGMetadataArrayOperation::AddUnique

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 554 · function

```
bool PCGMetadataArrayOperation::AddUnique(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 554–608

```
556 Объявляет — TOptional<FValueExtractionResult> ExtractedValues = ExtractValues(IterState, 1, IterState.InputAccessors[0]->GetUnderlyingDesc());
557 Если (!ExtractedValues)
559   Возвращает true
563 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
564 Если (!ExtractedArray)
566   Возвращает true
569 Объявляет — const FPCGAttributeProperty OutProperty(IterState.OutputAccessor->GetUnderlyingDesc());
570 Если (!OutProperty.IsValid())
572   Вызывает PCGLog::LogErrorOnGraph(FText::Format(InvalidOutputTypeError, IterState.OutputAccessor->GetUnderlyingDesc().GetTypeText()))
573   Возвращает true
576 Объявляет — const FArrayProperty* ArrayProperty = OutProperty.GetProperty();
577 Объявляет — const FArrayProperty* InnerArrayProperty = CastFieldChecked<FArrayProperty>(ArrayProperty->Inner);
579 Вызывает check(ArrayProperty && InnerArrayProperty)
582 Объявляет — FScriptArray OutBuffer;
583 Объявляет — FScriptArrayHelper OutHelper(ArrayProperty, &OutBuffer);
585 Вызывает OutHelper.EmptyAndAddValues(IterState.NumberOfElementsToProcess)
587 Объявляет — const FProperty* InnerProperty = InnerArrayProperty->Inner;
588 Вызывает check(InnerProperty)
590 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
592   Объявляет — auto& [DataPtr, ArrayNum] = ExtractedArray->ArrayValues[i];
594   Если (FindIndex(InnerProperty, DataPtr, ArrayNum, ExtractedValues->Helper.GetElementPtr(i)) == INDEX_NONE)
596     Объявляет — FScriptArrayHelper OutInnerHelper(InnerArrayProperty, OutHelper.GetElementPtr(i));
597     Вызывает OutInnerHelper.AddValues(ArrayNum + 1)
599     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(), DataPtr, ArrayNum)
600     Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(ArrayNum), ExtractedValues->Helper.GetElementPtr(i), 1)
601     Записывает в DataPtr значение OutInnerHelper.GetElementPtr()
602     Операция — ArrayNum++
606 Вызывает WriteResult(IterState, ExtractedArray->ArrayValues)
607 Возвращает true
```

<a id="sym-565591"></a>

## PCGMetadataArrayOperation::Append

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 610 · function

```
bool PCGMetadataArrayOperation::Append(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 610–662

```
612 Объявляет — TOptional<FArrayExtractionResult> ExtractedWorkingArray = ExtractArray(IterState);
613 Если (!ExtractedWorkingArray)
615   Возвращает true
618 Объявляет — TOptional<FArrayExtractionResult> ExtractedArrayToAppend = ExtractArray(IterState, /*PinIndex=*/1);
619 Если (!ExtractedArrayToAppend)
621   Возвращает true
624 Объявляет — const FPCGAttributeProperty OutProperty(IterState.OutputAccessor->GetUnderlyingDesc());
625 Если (!OutProperty.IsValid())
627   Вызывает PCGLog::LogErrorOnGraph(FText::Format(InvalidOutputTypeError, IterState.OutputAccessor->GetUnderlyingDesc().GetTypeText()))
628   Возвращает true
631 Объявляет — const FArrayProperty* ArrayProperty = OutProperty.GetProperty();
632 Объявляет — const FArrayProperty* InnerArrayProperty = CastFieldChecked<FArrayProperty>(ArrayProperty->Inner);
634 Вызывает check(ArrayProperty && InnerArrayProperty)
636 Объявляет — FScriptArray OutBuffer;
637 Объявляет — FScriptArrayHelper OutHelper(ArrayProperty, &OutBuffer);
639 Вызывает OutHelper.EmptyAndAddValues(IterState.NumberOfElementsToProcess)
641 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
643   Объявляет — auto& [DataPtr1, ArrayNum1] = ExtractedWorkingArray->ArrayValues[i];
644   Объявляет — const auto& [DataPtr2, ArrayNum2] = ExtractedArrayToAppend->ArrayValues[i];
646   Если (!DataPtr2 || ArrayNum2 == 0)
648     Переходит к следующей итерации — continue;
651   Объявляет — FScriptArrayHelper OutInnerHelper(InnerArrayProperty, OutHelper.GetElementPtr(i));
652   Вызывает OutInnerHelper.AddValues(ArrayNum1 + ArrayNum2)
654   Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(), DataPtr1, ArrayNum1)
655   Вызывает PCG::Private::CopyArray(InnerArrayProperty, OutInnerHelper.GetElementPtr(ArrayNum1), DataPtr2, ArrayNum2)
656   Записывает в DataPtr1 значение OutInnerHelper.GetElementPtr()
657   Обновляет ArrayNum1 операцией += с ArrayNum2
660 Вызывает WriteResult(IterState, ExtractedWorkingArray->ArrayValues)
661 Возвращает true
```

<a id="sym-565592"></a>

## PCGMetadataArrayOperation::Get

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 664 · function

```
bool PCGMetadataArrayOperation::Get(FPCGMetadataArrayOperationIterState & IterState)
```

AST · строки 664–722

```
667 Объявляет — TArray<int32> Indices;
668 Вызывает Indices.SetNumUninitialized(IterState.NumberOfElementsToProcess)
670 Если (!IterState.InputAccessors[1]->GetRange<int32>(Indices, /*Index=*/0, *IterState.InputKeys[1], EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible))
672   Вызывает PCGLog::Metadata::LogFailToGetAttributeError(IterState.InputSources[1])
673   Возвращает true
676 Объявляет — TOptional<FArrayExtractionResult> ExtractedArray = ExtractArray(IterState);
677 Если (!ExtractedArray)
679   Возвращает true
682 Объявляет — const FPCGAttributeProperty OutProperty(IterState.OutputAccessor->GetUnderlyingDesc());
683 Если (!OutProperty.IsValid())
685   Вызывает PCGLog::LogErrorOnGraph(FText::Format(InvalidOutputTypeError, IterState.OutputAccessor->GetUnderlyingDesc().GetTypeText()))
686   Возвращает true
689 Объявляет — const FArrayProperty* ArrayProperty = OutProperty.GetProperty();
690 Объявляет — const FProperty* InnerProperty = ArrayProperty->Inner;
692 Вызывает check(ArrayProperty && InnerProperty)
694 Объявляет — const int32 ElementSize = InnerProperty->GetElementSize();
697 Объявляет — FScriptArray OutBuffer;
698 Объявляет — FScriptArrayHelper Helper(OutProperty.GetProperty(), &OutBuffer);
699 Вызывает Helper.AddValues(IterState.NumberOfElementsToProcess)
701 Цикл — for (int32 i = 0; i < IterState.NumberOfElementsToProcess; ++i)
703   Объявляет — int32 Index = Indices[i];
704   Объявляет — const auto& [DataPtr, ArrayNum] = ExtractedArray->ArrayValues[i];
705   Если (Index < 0)
707     Записывает в Index значение ArrayNum + Index
710   Если (Index < 0 || Index >= ArrayNum)
712     Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidGetIndex", "Try to get index {0} on array of size {1} at element {2}."), Indices[i], ArrayNum, i))
714   Иначе
716     Вызывает OutProperty.GetProperty()->Inner->CopyCompleteValue(Helper.GetElementPtr(i), static_cast<const uint8*>(DataPtr) + ElementSize * Index)
720 Вызывает IterState.OutputAccessor->SetRange(PCG::Private::FInValues{TInPlaceType<PCG::Private::FInValuesByValue>{}, OutBuffer.GetData(), OutBuffer.Num()}, IterState.OutputAccessor->GetUnderlyingDesc(), IterState.NumberOfElementsToProcess, /*Index=*/0, *IterState.OutputKeys, EPCGAttributeAccessorFlags::AllowBroadcastAndConstructible)
721 Возвращает true
```

<a id="sym-565593"></a>

## UPCGMetadataArrayOperationSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 726 · function

```
FName UPCGMetadataArrayOperationSettings::GetDefaultNodeName() const
```

AST · строки 726–729

```
728 Возвращает "MetadataArrayOperation"
```

<a id="sym-565594"></a>

## UPCGMetadataArrayOperationSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 731 · function

```
FText UPCGMetadataArrayOperationSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Metadata Array Operation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–734

```
733 Возвращает LOCTEXT("NodeTitle", "Metadata Array Operation")
```

<a id="sym-565595"></a>

## UPCGMetadataArrayOperationSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 736 · function

```
EPCGChangeType UPCGMetadataArrayOperationSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 736–746

```
738 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
740 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGMetadataArrayOperationSettings, Operation))
742   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
745 Возвращает ChangeType
```

<a id="sym-565596"></a>

## UPCGMetadataArrayOperationSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 748 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataArrayOperationSettings::GetPreconfiguredInfo() const
```

AST · строки 748–751

```
750 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGMetadataArrayOperation>()
```

<a id="sym-565597"></a>

## UPCGMetadataArrayOperationSettings::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 754 · function

```
bool UPCGMetadataArrayOperationSettings::IsPinDefaultValueEnabled(const FName PinLabel) const
```

AST · строки 754–757

```
756 Возвращает DefaultValuesAreEnabled() && GetInputPinIndex(PinLabel) != INDEX_NONE && PCGMetadataHelpers::MetadataTypeSupportsDefaultValues(GetPinDefaultValueType(PinLabel))
```

<a id="sym-565598"></a>

## UPCGMetadataArrayOperationSettings::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 759 · function

```
bool UPCGMetadataArrayOperationSettings::IsPinDefaultValueActivated(const FName PinLabel) const
```

AST · строки 759–776

```
761 Если (!IsPinDefaultValueEnabled(PinLabel))
763   Возвращает false
766 Объявляет — const uint32 PinIndex = GetInputPinIndex(PinLabel);
767 Если (PinIndex != static_cast<uint32>(INDEX_NONE))
769   Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(PinIndex);
770   Возвращает DefaultValues.IsPropertyActivated(PropertyName)
772 Иначе
774   Возвращает false
```

<a id="sym-565599"></a>

## UPCGMetadataArrayOperationSettings::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 778 · function

```
EPCGMetadataTypes UPCGMetadataArrayOperationSettings::GetPinDefaultValueType(const FName PinLabel) const
```

AST · строки 778–794

```
780 Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
781 Если (PropertyName != NAME_None)
783   Если (DefaultValues.FindProperty(PropertyName))
785     Возвращает DefaultValues.GetCurrentPropertyType(PropertyName)
787   Иначе
789     Возвращает GetPinInitialDefaultValueType(PinLabel)
793 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-565600"></a>

## UPCGMetadataArrayOperationSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 797 · function

```
bool UPCGMetadataArrayOperationSettings::IsPinDefaultValueMetadataTypeValid(const FName PinLabel,EPCGMetadataTypes DataType) const
```

AST · строки 797–802

```
799 Объявляет — FPCGMetadataAttributeDesc Desc;
800 Записывает в Desc.ValueType значение DataType
801 Возвращает IsValidType(GetInputPinIndex(PinLabel), Desc, Desc)
```

<a id="sym-565601"></a>

## UPCGMetadataArrayOperationSettings::ResetDefaultValues

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 804 · function

```
void UPCGMetadataArrayOperationSettings::ResetDefaultValues()
```

AST · строки 804–808

```
806 Вызывает DefaultValues.Reset()
807 Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Settings | EPCGChangeType::Edge)
```

<a id="sym-565602"></a>

## UPCGMetadataArrayOperationSettings::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 810 · function

```
FString UPCGMetadataArrayOperationSettings::GetPinDefaultValueAsString(const FName PinLabel) const
```

AST · строки 810–829

```
812 Если (ensure(IsPinDefaultValueActivated(PinLabel)))
814   Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
815   Если (PropertyName != NAME_None)
817     Если (DefaultValues.FindProperty(PropertyName))
819       Возвращает DefaultValues.GetPropertyValueAsString(PropertyName)
821     Иначе
823       Возвращает GetPinInitialDefaultValueString(PinLabel)
828 Возвращает FString()
```

<a id="sym-565603"></a>

## UPCGMetadataArrayOperationSettings::ResetDefaultValue

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 831 · function

```
void UPCGMetadataArrayOperationSettings::ResetDefaultValue(const FName PinLabel)
```

AST · строки 831–841

```
833 Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
834 Если (PropertyName != NAME_None && DefaultValues.FindProperty(PropertyName))
836   Вызывает Modify()
837   Объявляет — const EPCGMetadataTypes CurrentType = DefaultValues.GetCurrentPropertyType(PropertyName);
838   Вызывает DefaultValues.RemoveProperty(PropertyName)
839   Вызывает DefaultValues.CreateNewProperty(PropertyName, CurrentType)
```

<a id="sym-565604"></a>

## UPCGMetadataArrayOperationSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 844 · function

```
EPCGMetadataTypes UPCGMetadataArrayOperationSettings::GetPinInitialDefaultValueType(const FName PinLabel) const
```

AST · строки 844–879

```
846 Если (PinLabel == PCGPinConstants::DefaultInputLabel)
848   Если (Operation == EPCGMetadataArrayOperation::ConvertToArray)
850     Возвращает EPCGMetadataTypes::Double
853 Если (PinLabel == PCGMetadataSettingsBaseConstants::DoubleInputSecondLabel)
855   Если (Operation == EPCGMetadataArrayOperation::Get)
857     Возвращает EPCGMetadataTypes::Integer32
859   Иначе
859     Если (Operation == EPCGMetadataArrayOperation::Append)
862       Возвращает EPCGMetadataTypes::Unknown
864     Иначе
866       Возвращает EPCGMetadataTypes::Double
869 Иначе
869   Если (PinLabel == PCGMetadataArrayOperationConstants::IndexPinLabel)
871     Возвращает EPCGMetadataTypes::Integer32
873   Иначе
873     Если (PinLabel == PCGMetadataArrayOperationConstants::ValuePinLabel)
875       Возвращает EPCGMetadataTypes::Double
878 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-565605"></a>

## UPCGMetadataArrayOperationSettings::SetPinDefaultValue

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 882 · function

```
void UPCGMetadataArrayOperationSettings::SetPinDefaultValue(const FName PinLabel,const FString & DefaultValue,const bool bCreateIfNeeded)
```

AST · строки 882–900

```
884 Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
885 Если (PropertyName != NAME_None)
887   Вызывает Modify()
889   Если (!DefaultValues.FindProperty(PropertyName) && bCreateIfNeeded)
891     Объявляет — const EPCGMetadataTypes Type = GetPinInitialDefaultValueType(PinLabel);
892     Вызывает DefaultValues.CreateNewProperty(PropertyName, Type)
895   Если (DefaultValues.SetPropertyValueFromString(PropertyName, DefaultValue))
897     Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Settings)
```

<a id="sym-565606"></a>

## UPCGMetadataArrayOperationSettings::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 902 · function

```
void UPCGMetadataArrayOperationSettings::ConvertPinDefaultValueMetadataType(const FName PinLabel,const EPCGMetadataTypes DataType)
```

AST · строки 902–914

```
904 Если (ensure(IsPinDefaultValueActivated(PinLabel)))
906   Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
907   Если (PropertyName != NAME_None && IsPinDefaultValueMetadataTypeValid(PinLabel, DataType))
909     Вызывает Modify()
910     Вызывает DefaultValues.ConvertPropertyType(PropertyName, DataType)
911     Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge | EPCGChangeType::Settings)
```

<a id="sym-565607"></a>

## UPCGMetadataArrayOperationSettings::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 916 · function

```
void UPCGMetadataArrayOperationSettings::SetPinDefaultValueIsActivated(const FName PinLabel,const bool bIsActivated,const bool bDirtySettings)
```

AST · строки 916–935

```
918 Если (ensure(IsPinDefaultValueEnabled(PinLabel)))
920   Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
921   Если (DefaultValues.IsPropertyActivated(PropertyName) != bIsActivated)
923     Если (bDirtySettings)
925       Вызывает Modify()
928     Вызывает DefaultValues.SetPropertyActivated(PropertyName, bIsActivated)
929     Если (bDirtySettings)
931       Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge | EPCGChangeType::Settings)
```

<a id="sym-565608"></a>

## UPCGMetadataArrayOperationSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 938 · function

```
FString UPCGMetadataArrayOperationSettings::GetAdditionalTitleInformation() const
```

AST · строки 938–948

```
940 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataArrayOperation>())
942   Возвращает EnumPtr->GetDisplayNameTextByValue(static_cast<int64>(Operation)).ToString()
944 Иначе
946   Возвращает {}
```

<a id="sym-565609"></a>

## UPCGMetadataArrayOperationSettings::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 950 · function

```
bool UPCGMetadataArrayOperationSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

AST · строки 950–954

```
953 Возвращает InPin && (InPin->IsConnected() || !IsPinDefaultValueEnabled(InPin->Properties.Label) || !IsPinDefaultValueActivated(InPin->Properties.Label))
```

<a id="sym-565610"></a>

## UPCGMetadataArrayOperationSettings::GetInputPinIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 956 · function

```
int32 UPCGMetadataArrayOperationSettings::GetInputPinIndex(FName InPinLabel) const
```

AST · строки 956–967

```
958 Цикл — for (int32 i = 0; i < GetNumOperands(); ++i)
960   Если (InPinLabel == GetInputPinName(i))
962     Возвращает i
966 Возвращает INDEX_NONE
```

<a id="sym-565611"></a>

## UPCGMetadataArrayOperationSettings::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 969 · function

```
const UPCGParamData * UPCGMetadataArrayOperationSettings::CreateDefaultValueParamData(FPCGContext * Context,FName PinLabel) const
```

AST · строки 969–986

```
971 Объявляет — const FName PropertyName = PCGMetadataArrayOperation::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
973 Объявляет — const UPCGParamData* Data = DefaultValues.CreateParamData(Context, PropertyName);
976 Если (!Data)
978   Объявляет — const TObjectPtr<UPCGParamData> NewParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
979   Если (CreateInitialDefaultValueAttribute(PinLabel, NewParamData->Metadata))
981     Записывает в Data значение NewParamData
985 Возвращает Data
```

<a id="sym-565612"></a>

## UPCGMetadataArrayOperationSettings::SupportsSingleEntryDomains

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 988 · function

```
bool UPCGMetadataArrayOperationSettings::SupportsSingleEntryDomains(int32 NumberOfElementsToProcess) const
```

AST · строки 988–1005

```
990 Если (Operation == EPCGMetadataArrayOperation::Flatten)
993   Возвращает false
995 Иначе
995   Если (Operation == EPCGMetadataArrayOperation::MakeArray)
998     Возвращает true
1000   Иначе
1003     Возвращает NumberOfElementsToProcess <= 1
```

<a id="sym-565613"></a>

## UPCGMetadataArrayOperationSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1007 · function

```
void UPCGMetadataArrayOperationSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

AST · строки 1007–1016

```
1009 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataArrayOperation>())
1011   Если (EnumPtr->IsValidEnumValue(PreconfigureInfo.PreconfiguredIndex))
1013     Записывает в Operation значение EPCGMetadataArrayOperation(PreconfigureInfo.PreconfiguredIndex)
```

<a id="sym-565614"></a>

## UPCGMetadataArrayOperationSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1018 · function

```
TArray<FPCGPinProperties> UPCGMetadataArrayOperationSettings::InputPinProperties() const
```

AST · строки 1018–1027

```
1020 Объявляет — TArray<FPCGPinProperties> Result;
1021 Цикл — for (int32 i = 0; i < GetNumOperands(); ++i)
1023   Вызывает Result.Emplace_GetRef(GetInputPinName(i), EPCGDataType::Any).SetRequiredPin()
1026 Возвращает Result
```

<a id="sym-565615"></a>

## UPCGMetadataArrayOperationSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1029 · function

```
TArray<FPCGPinProperties> UPCGMetadataArrayOperationSettings::OutputPinProperties() const
```

AST · строки 1029–1034

```
1031 Объявляет — TArray<FPCGPinProperties> Result;
1032 Вызывает Result.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
1033 Возвращает Result
```

<a id="sym-565616"></a>

## UPCGMetadataArrayOperationSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1036 · function

```
FPCGElementPtr UPCGMetadataArrayOperationSettings::CreateElement() const
```

AST · строки 1036–1039

```
1038 Возвращает MakeShared<FPCGMetadataArrayOperationElement>()
```

<a id="sym-565617"></a>

## UPCGMetadataArrayOperationSettings::GetInputPinName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1041 · function

```
FName UPCGMetadataArrayOperationSettings::GetInputPinName(int32 PinIndex) const
```

AST · строки 1041–1061

```
1043 Объявляет — const int32 NumOperands = GetNumOperands();
1044 Если (PinIndex == 0)
1046   Возвращает NumOperands == 1 ? PCGPinConstants::DefaultInputLabel : PCGMetadataSettingsBaseConstants::DoubleInputFirstLabel
1048 Иначе
1048   Если (PinIndex == 1)
1050     Возвращает NumOperands == 3 ? PCGMetadataArrayOperationConstants::ValuePinLabel : PCGMetadataSettingsBaseConstants::DoubleInputSecondLabel
1052   Иначе
1052     Если (PinIndex == 2)
1054       Возвращает NumOperands == 3 ? PCGMetadataArrayOperationConstants::IndexPinLabel : PCGMetadataSettingsBaseConstants::DoubleInputThirdLabel
1056     Иначе
1058       Вызывает checkNoEntry()
1059       Возвращает NAME_None
```

<a id="sym-565618"></a>

## UPCGMetadataArrayOperationSettings::IsValidType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1063 · function

```
bool UPCGMetadataArrayOperationSettings::IsValidType(int32 PinIndex,const FPCGMetadataAttributeDesc & AttributePinType,const FPCGMetadataAttributeDesc & WorkingType) const
```

AST · строки 1063–1105

```
1065 Если (PinIndex == 0)
1067   Если (Operation == EPCGMetadataArrayOperation::ConvertToArray || Operation == EPCGMetadataArrayOperation::MakeArray)
1069     Возвращает AttributePinType.IsSingleValue()
1071   Иначе
1073     Возвращает AttributePinType.IsArray()
1076 Иначе
1076   Если (PinIndex == 1)
1078     Если (Operation == EPCGMetadataArrayOperation::Get || Operation == EPCGMetadataArrayOperation::RemoveAtIndex)
1080       Возвращает PCG::Private::IsBroadcastableOrConstructible(AttributePinType, PCG::Private::GetDefaultAttributeDesc<int32>())
1082     Иначе
1082       Если (Operation == EPCGMetadataArrayOperation::Append)
1084         Возвращает AttributePinType.IsArray() && PCG::Private::IsBroadcastableOrConstructible(AttributePinType, WorkingType)
1086       Иначе
1088         Возвращает AttributePinType.IsSingleValue() && PCG::Private::IsBroadcastableOrConstructible(AttributePinType, WorkingType.ConvertToSingleValue())
1091   Иначе
1091     Если (PinIndex == 2)
1093       Если (Operation == EPCGMetadataArrayOperation::Insert || Operation == EPCGMetadataArrayOperation::ReplaceAtIndex)
1095         Возвращает PCG::Private::IsBroadcastableOrConstructible(AttributePinType, PCG::Private::GetDefaultAttributeDesc<int32>())
1097       Иначе
1100         Вызывает checkNoEntry()
1104 Возвращает false
```

<a id="sym-565619"></a>

## UPCGMetadataArrayOperationSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1107 · function

```
FPCGMetadataAttributeDesc UPCGMetadataArrayOperationSettings::GetOutputType(const FPCGMetadataAttributeDesc & WorkingType) const
```

AST · строки 1107–1130

```
1109 Если (Operation == EPCGMetadataArrayOperation::Length || Operation == EPCGMetadataArrayOperation::Find)
1111   Возвращает PCG::Private::GetDefaultAttributeDesc<int32>()
1113 Иначе
1113   Если (Operation == EPCGMetadataArrayOperation::Contains)
1115     Возвращает PCG::Private::GetDefaultAttributeDesc<bool>()
1118 Если (Operation == EPCGMetadataArrayOperation::Get || Operation == EPCGMetadataArrayOperation::Flatten)
1120   Возвращает WorkingType.ConvertToSingleValue()
1122 Иначе
1122   Если (Operation == EPCGMetadataArrayOperation::ConvertToArray || Operation == EPCGMetadataArrayOperation::MakeArray)
1124     Возвращает WorkingType.ConvertToArray()
1126   Иначе
1128     Возвращает WorkingType
```

<a id="sym-565620"></a>

## UPCGMetadataArrayOperationSettings::GetNumOperands

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1132 · function

```
int32 UPCGMetadataArrayOperationSettings::GetNumOperands() const
```

AST · строки 1132–1146

```
1134 Если (Operation > EPCGMetadataArrayOperation::ThreeInputs)
1136   Возвращает 3
1138 Иначе
1138   Если (Operation > EPCGMetadataArrayOperation::TwoInputs)
1140     Возвращает 2
1142   Иначе
1144     Возвращает 1
```

<a id="sym-565621"></a>

## UPCGMetadataArrayOperationSettings::ValidateInputData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1148 · function

```
bool UPCGMetadataArrayOperationSettings::ValidateInputData(int32 PinIndex,const UPCGData * InData) const
```

AST · строки 1148–1167

```
1150 Если (!InData)
1152   Вызывает PCGLog::InputOutput::LogInvalidInputDataError()
1153   Возвращает false
1157 Если (Operation == EPCGMetadataArrayOperation::Flatten || Operation == EPCGMetadataArrayOperation::MakeArray)
1159   Если (!InData->IsA<UPCGParamData>() && !InData->IsA<UPCGBasePointData>())
1161     Вызывает PCGLog::LogErrorOnGraph(LOCTEXT("InvalidDataType", "Flatten/MakeArray only work for AttributeSet/Points"))
1162     Возвращает false
1166 Возвращает true
```

<a id="sym-565622"></a>

## UPCGMetadataArrayOperationSettings::IsInputSource2Visible

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1170 · function

```
bool UPCGMetadataArrayOperationSettings::IsInputSource2Visible() const
```

AST · строки 1170–1173

```
1172 Возвращает GetNumOperands() >= 2
```

<a id="sym-565623"></a>

## UPCGMetadataArrayOperationSettings::IsInputSource3Visible

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1175 · function

```
bool UPCGMetadataArrayOperationSettings::IsInputSource3Visible() const
```

AST · строки 1175–1178

```
1177 Возвращает GetNumOperands() >= 3
```

<a id="sym-565624"></a>

## FPCGMetadataArrayOperationElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1181 · function

```
bool FPCGMetadataArrayOperationElement::PrepareDataInternal(FPCGContext * Context) const
```

AST · строки 1181–1423

```
1183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataArrayOperationElement::PrepareDataInternal)
1185 Объявляет — FPCGMetadataArrayOperationElement::ContextType* TimeSlicedContext = static_cast<FPCGMetadataArrayOperationElement::ContextType*>(Context);
1186 Вызывает check(TimeSlicedContext)
1188 Объявляет — const UPCGMetadataArrayOperationSettings* Settings = Context->GetInputSettings<UPCGMetadataArrayOperationSettings>();
1189 Вызывает check(Settings)
1191 Объявляет — const uint32 OperandNum = Settings->GetNumOperands();
1193 Вызывает check(OperandNum > 0)
1195 Объявляет — int32 OperandInputNumMax = 0;
1198 Объявляет — EPCGTimeSliceInitResult ExecStateInitResult = TimeSlicedContext->InitializePerExecutionState([this, Settings, OperandNum, &OperandInputNumMax](ContextType* Context, ExecStateType& OutState) -> EPCGTimeSliceInitResult { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataArrayOperationElement::PrepareDataInternal::InitializePerExecutionState); FPCGMetadataArrayOperationElement::ContextType* TimeSlicedContext = static_cast<FPCGMetadataArrayOperationElement::ContextType*>(Context); OutState.DefaultValueOverriddenPins.AddZeroed(OperandNum); OutState.OperandPinData.SetNum(OperandNum); for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex) { const FName CurrentPinLabel = Settings->GetInputPinName(OperandPinIndex); const bool bIsInputConnected = Context->Node && Context->Node->IsInputPinConnected(CurrentPinLabel); TArray<FPCGTaggedData>& CurrentPinInputData = OutState.OperandPinData[OperandPinIndex]; CurrentPinInputData = Context->InputData.GetInputsByPin(CurrentPinLabel); const int32 CurrentInputNum = CurrentPinInputData.Num(); // For the current input, no input (0) could be default value and we support N:1 and 1:N if (CurrentInputNum > 1 && OperandInputNumMax > 1 && CurrentInputNum != OperandInputNumMax) { PCGE_LOG(Error, GraphAndLog, LOCTEXT("MismatchedOperandDataCount", "Number of data elements provided on inputs must be 1:N, N:1, or N:N.")); return EPCGTimeSliceInitResult::AbortExecution; } OperandInputNumMax = FMath::Max(OperandInputNumMax, FMath::Max(1, CurrentInputNum)); if (Settings->DefaultValuesAreEnabled() && !bIsInputConnected && CurrentPinInputData.IsEmpty() && Settings->IsPinDefaultValueActivated(CurrentPinLabel)) { FPCGTaggedData& DefaultData = CurrentPinInputData.Emplace_GetRef(); DefaultData.Pin = CurrentPinLabel; // @todo_pcg: Future optimizations/refactors - cache the param data on the settings, or use accessors on the default value struct, etc. // Create from the Default Value Container if it exists DefaultData.Data = Settings->CreateDefaultValueParamData(Context, CurrentPinLabel); // Couldn't create a default value
				if (!DefaultData.Data)
				{
					PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("CantCreateDefaultValue", "Pin '{0}' supports default value but we could not create it."), FText::FromName(CurrentPinLabel)));
					return EPCGTimeSliceInitResult::AbortExecution;
				}
				else
				{
					// Need to make sure the param data is properly tracked by the context to prevent garbage collection
					TimeSlicedContext->TrackObject(DefaultData.Data);

					UPCGMetadata* DefaultParamMetadata = CastChecked<UPCGParamData>(DefaultData.Data)->Metadata;
					if (DefaultParamMetadata->GetLocalItemCount() == 0)
					{
						DefaultParamMetadata->AddEntry();
					}

					OutState.DefaultValueOverriddenPins[OperandPinIndex] = true;
				}
			}
			
			if (CurrentPinInputData.IsEmpty())
			{
				// If we have no data, there is no operation
				PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("MissingInputDataForPin", "No data provided on pin '{0}'."), FText::FromName(CurrentPinLabel)));
				return EPCGTimeSliceInitResult::NoOperation;
			}
			else if (CurrentPinInputData.Num() != 1 && CurrentPinInputData.Num() != OperandInputNumMax)
			{
				PCGE_LOG(Error, GraphAndLog,
					FText::Format(LOCTEXT("MismatchedDataCountForPin", "Number of data elements ({0}) provided on pin '{1}' doesn't match number of expected elements ({2}). Only 1 input or {2} are supported."), CurrentPinInputData.Num(), FText::FromName(CurrentPinLabel), OperandInputNumMax)); return EPCGTimeSliceInitResult::AbortExecution; } if (!Algo::AllOf(CurrentPinInputData, [Settings, OperandPinIndex](const FPCGTaggedData& Data) { return Settings->ValidateInputData(OperandPinIndex, Data.Data); })) { return EPCGTimeSliceInitResult::AbortExecution; } } return EPCGTimeSliceInitResult::Success; });
1278 Если (ExecStateInitResult == EPCGTimeSliceInitResult::AbortExecution)
1280   Возвращает true
1282 Иначе
1282   Если (ExecStateInitResult == EPCGTimeSliceInitResult::NoOperation)
1285     Если (!TimeSlicedContext->GetPerExecutionState().OperandPinData.IsEmpty())
1287       Записывает в Context->OutputData.TaggedData значение TimeSlicedContext->GetPerExecutionState().OperandPinData[0]
1290     Возвращает true
1294 Вызывает TimeSlicedContext->InitializePerIterationStates(OperandInputNumMax, [this, Context, OperandNum, Settings](IterStateType& OutState, const ExecStateType& ExecState, const uint32 IterationIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::PrepareDataInternal::InitializePerIterationStates); FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context); TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData; // Gathering all the inputs metadata TArray<const UPCGMetadata*> SourceMetadata; TArray<const FPCGMetadataAttributeBase*> SourceAttribute; TArray<FPCGTaggedData> InputTaggedData; SourceMetadata.SetNum(OperandNum); SourceAttribute.SetNum(OperandNum); InputTaggedData.SetNum(OperandNum); const uint32 PrimaryPinIndex = 0; // Iterate over the inputs and validate for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex) { const TArray<FPCGTaggedData>& CurrentPinInputData = ExecState.OperandPinData[OperandPinIndex]; // The operand inputs must either be N:1 or N:N or 1:N InputTaggedData[OperandPinIndex] = CurrentPinInputData.Num() == 1 ? CurrentPinInputData[0] : CurrentPinInputData[IterationIndex]; SourceMetadata[OperandPinIndex] = InputTaggedData[OperandPinIndex].Data->ConstMetadata(); if (!SourceMetadata[OperandPinIndex]) { PCGLog::Metadata::LogInvalidMetadata(Context); return EPCGTimeSliceInitResult::AbortExecution; } } OutState.InputAccessors.SetNum(OperandNum); OutState.InputKeys.SetNum(OperandNum); OutState.InputSources.SetNum(OperandNum); OutState.WorkingType = FPCGMetadataAttributeDesc{}; const FPCGTaggedData& PrimaryPinData = InputTaggedData[PrimaryPinIndex]; if (!CreateAndValidateAccessors(Settings, ExecState, OutState, PrimaryPinIndex, PrimaryPinData.Data, Settings->InputSource1)) { return EPCGTimeSliceInitResult::AbortExecution; } OutState.WorkingType = OutState.InputAccessors[PrimaryPinIndex]->GetUnderlyingDesc(); OutState.NumberOfElementsToProcess = OutState.InputKeys[PrimaryPinIndex]->GetNum(); if (OutState.NumberOfElementsToProcess == 0) { PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoElementsInForwardedInput", "No elements in data from forwarded pin '{0}'."), FText::FromName(PrimaryPinData.Pin))); return EPCGTimeSliceInitResult::NoOperation; } // Create the accessors and validate them for each of the other operands for (uint32 Index = 0; Index < OperandNum; ++Index) { if (Index == PrimaryPinIndex) { continue; } const FPCGAttributePropertyInputSelector& Selector = Index == 1 ? Settings->InputSource2 : Settings->InputSource3; if (!CreateAndValidateAccessors(Settings, ExecState, OutState, Index, InputTaggedData[Index].Data, Selector)) { return EPCGTimeSliceInitResult::AbortExecution; } const int32 ElementNum = OutState.InputKeys[Index]->GetNum(); // Verify that the number of elements makes sense if (ElementNum == 0 || OutState.NumberOfElementsToProcess % ElementNum != 0) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("MismatchInNumberOfElements", "Mismatch between the number of elements from pin '{0}' ({1}) and from pin '{2}' ({3})."), FText::FromName(PrimaryPinData.Pin), OutState.NumberOfElementsToProcess, FText::FromName(InputTaggedData[Index].Pin), ElementNum)); return EPCGTimeSliceInitResult::AbortExecution; } } UPCGData* OutputData = CreateOutputData(Settings, InputTaggedData[PrimaryPinIndex].Data, PrimaryPinIndex, OutState, Context); if (!OutputData) { return EPCGTimeSliceInitResult::AbortExecution; } Outputs.Add_GetRef(InputTaggedData[PrimaryPinIndex]).Data = OutputData; const FPCGAttributePropertyOutputSelector OutputTarget = Settings->OutputTarget.CopyAndFixSource(&OutState.InputSources[PrimaryPinIndex]); OutState.OutputType = Settings->GetOutputType(OutState.WorkingType); // If the output target is an attribute, make sure to delete it before, as this is what it is done in PCG Metadata Op Element Base const FPCGMetadataDomainID DomainID = OutputData->GetMetadataDomainIDFromSelector(OutputTarget); if (OutputTarget.IsBasicAttribute()) { const FName AttributeName = OutputTarget.GetAttributeName(); FPCGMetadataDomain* Domain = OutputData->MutableMetadata()->GetMetadataDomain(DomainID); if (Domain && Domain->HasAttribute(OutputTarget.GetAttributeName())) { Domain->DeleteAttribute(AttributeName); } } PCGAttributeAccessorHelpers::FPCGCreateAccessorWithAttributeCreationParams Params = { .InData = OutputData, .InSelector = &OutputTarget, .InMatchingAccessor = OutState.OutputType.IsSameType(OutState.WorkingType) ? OutState.InputAccessors[PrimaryPinIndex].Get() : nullptr, .InExpectedDesc = OutState.OutputType }; OutState.OutputAccessor = PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(Params); OutState.OutputKeys = PCGAttributeAccessorHelpers::CreateKeys(OutputData, OutputTarget); if (!OutState.OutputAccessor || !OutState.OutputKeys) { PCGLog::Metadata::LogFailToCreateAccessorError(OutputTarget, Context); return EPCGTimeSliceInitResult::AbortExecution; } if (OutState.OutputAccessor->IsAttribute() && !OutputData->ConstMetadata()->MetadataDomainSupportsMultiEntries(DomainID) && !Settings->SupportsSingleEntryDomains(OutState.NumberOfElementsToProcess)) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("OutputAccessorIsNotSupportingMultiEntries", "Output attribute '{0}' is on a domain that doesn't support multi entries, but we try to process multiple elements ({1}) or to flatten. It's invalid."), OutputTarget.GetDisplayText(), OutState.NumberOfElementsToProcess)); return EPCGTimeSliceInitResult::AbortExecution; } OutState.Settings = Settings; return EPCGTimeSliceInitResult::Success; })
1422 Возвращает true
```

<a id="sym-565625"></a>

## FPCGMetadataArrayOperationElement::PrepareDataInternal::__anon9d2d3aea0102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1199 · function

```
EPCGTimeSliceInitResult FPCGMetadataArrayOperationElement::PrepareDataInternal::__anon9d2d3aea0102(ContextType* Context, ExecStateType& OutState)
```

Лямбда AST · строки 1199–1276

```
1198 Захват лямбды — [this, Settings, OperandNum, &OperandInputNumMax]
1200 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataArrayOperationElement::PrepareDataInternal::InitializePerExecutionState)
1201 Объявляет — FPCGMetadataArrayOperationElement::ContextType* TimeSlicedContext = static_cast<FPCGMetadataArrayOperationElement::ContextType*>(Context);
1202 Вызывает OutState.DefaultValueOverriddenPins.AddZeroed(OperandNum)
1203 Вызывает OutState.OperandPinData.SetNum(OperandNum)
1205 Цикл — for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex)
1207   Объявляет — const FName CurrentPinLabel = Settings->GetInputPinName(OperandPinIndex);
1208   Объявляет — const bool bIsInputConnected = Context->Node && Context->Node->IsInputPinConnected(CurrentPinLabel);
1209   Объявляет — TArray<FPCGTaggedData>& CurrentPinInputData = OutState.OperandPinData[OperandPinIndex];
1210   Записывает в CurrentPinInputData значение Context->InputData.GetInputsByPin(CurrentPinLabel)
1212   Объявляет — const int32 CurrentInputNum = CurrentPinInputData.Num();
1215   Если (CurrentInputNum > 1 && OperandInputNumMax > 1 && CurrentInputNum != OperandInputNumMax)
1217     Вызывает PCGE_LOG(Error, GraphAndLog, LOCTEXT("MismatchedOperandDataCount", "Number of data elements provided on inputs must be 1:N, N:1, or N:N."))
1218     Возвращает EPCGTimeSliceInitResult::AbortExecution
1221   Записывает в OperandInputNumMax значение FMath::Max(OperandInputNumMax, FMath::Max(1, CurrentInputNum))
1223   Если (Settings->DefaultValuesAreEnabled() && !bIsInputConnected && CurrentPinInputData.IsEmpty() && Settings->IsPinDefaultValueActivated(CurrentPinLabel))
1225     Объявляет — FPCGTaggedData& DefaultData = CurrentPinInputData.Emplace_GetRef();
1226     Записывает в DefaultData.Pin значение CurrentPinLabel
1230     Записывает в DefaultData.Data значение Settings->CreateDefaultValueParamData(Context, CurrentPinLabel)
1233     Если (!DefaultData.Data)
1235       Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("CantCreateDefaultValue", "Pin '{0}' supports default value but we could not create it."), FText::FromName(CurrentPinLabel)))
1236       Возвращает EPCGTimeSliceInitResult::AbortExecution
1238     Иначе
1241       Вызывает TimeSlicedContext->TrackObject(DefaultData.Data)
1243       Объявляет — UPCGMetadata* DefaultParamMetadata = CastChecked<UPCGParamData>(DefaultData.Data)->Metadata;
1244       Если (DefaultParamMetadata->GetLocalItemCount() == 0)
1246         Вызывает DefaultParamMetadata->AddEntry()
1249       Записывает в OutState.DefaultValueOverriddenPins[OperandPinIndex] значение true
1253   Если (CurrentPinInputData.IsEmpty())
1256     Вызывает PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("MissingInputDataForPin", "No data provided on pin '{0}'."), FText::FromName(CurrentPinLabel)))
1257     Возвращает EPCGTimeSliceInitResult::NoOperation
1259   Иначе
1259     Если (CurrentPinInputData.Num() != 1 && CurrentPinInputData.Num() != OperandInputNumMax)
1261       Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("MismatchedDataCountForPin", "Number of data elements ({0}) provided on pin '{1}' doesn't match number of expected elements ({2}). Only 1 input or {2} are supported."), CurrentPinInputData.Num(), FText::FromName(CurrentPinLabel), OperandInputNumMax))
1266       Возвращает EPCGTimeSliceInitResult::AbortExecution
1269   Если (!Algo::AllOf(CurrentPinInputData, [Settings, OperandPinIndex](const FPCGTaggedData& Data) { return Settings->ValidateInputData(OperandPinIndex, Data.Data); }))
1271     Возвращает EPCGTimeSliceInitResult::AbortExecution
1275 Возвращает EPCGTimeSliceInitResult::Success
```

<a id="sym-565626"></a>

## FPCGMetadataArrayOperationElement::PrepareDataInternal::__anon9d2d3aea0102::__anon9d2d3aea0202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1269 · function

```
FPCGMetadataArrayOperationElement::PrepareDataInternal::__anon9d2d3aea0102::__anon9d2d3aea0202(const FPCGTaggedData& Data)
```

Лямбда AST · строки 1269–1269

```
1269 Захват лямбды — [Settings, OperandPinIndex]
1269 Возвращает Settings->ValidateInputData(OperandPinIndex, Data.Data)
```

<a id="sym-565627"></a>

## FPCGMetadataArrayOperationElement::PrepareDataInternal::__anon9d2d3aea0302

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1295 · function

```
FPCGMetadataArrayOperationElement::PrepareDataInternal::__anon9d2d3aea0302(IterStateType& OutState, const ExecStateType& ExecState, const uint32 IterationIndex)
```

Лямбда AST · строки 1295–1420

```
1294 Захват лямбды — [this, Context, OperandNum, Settings]
1296 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::PrepareDataInternal::InitializePerIterationStates)
1297 Объявляет — FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context);
1298 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
1301 Объявляет — TArray<const UPCGMetadata*> SourceMetadata;
1302 Объявляет — TArray<const FPCGMetadataAttributeBase*> SourceAttribute;
1303 Объявляет — TArray<FPCGTaggedData> InputTaggedData;
1304 Вызывает SourceMetadata.SetNum(OperandNum)
1305 Вызывает SourceAttribute.SetNum(OperandNum)
1306 Вызывает InputTaggedData.SetNum(OperandNum)
1308 Объявляет — const uint32 PrimaryPinIndex = 0;
1311 Цикл — for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex)
1313   Объявляет — const TArray<FPCGTaggedData>& CurrentPinInputData = ExecState.OperandPinData[OperandPinIndex];
1316   Записывает в InputTaggedData[OperandPinIndex] значение CurrentPinInputData.Num() == 1 ? CurrentPinInputData[0] : CurrentPinInputData[IterationIndex]
1318   Записывает в SourceMetadata[OperandPinIndex] значение InputTaggedData[OperandPinIndex].Data->ConstMetadata()
1319   Если (!SourceMetadata[OperandPinIndex])
1321     Вызывает PCGLog::Metadata::LogInvalidMetadata(Context)
1322     Возвращает EPCGTimeSliceInitResult::AbortExecution
1326 Вызывает OutState.InputAccessors.SetNum(OperandNum)
1327 Вызывает OutState.InputKeys.SetNum(OperandNum)
1328 Вызывает OutState.InputSources.SetNum(OperandNum)
1329 Записывает в OutState.WorkingType значение FPCGMetadataAttributeDesc{}
1331 Объявляет — const FPCGTaggedData& PrimaryPinData = InputTaggedData[PrimaryPinIndex];
1332 Если (!CreateAndValidateAccessors(Settings, ExecState, OutState, PrimaryPinIndex, PrimaryPinData.Data, Settings->InputSource1))
1334   Возвращает EPCGTimeSliceInitResult::AbortExecution
1337 Записывает в OutState.WorkingType значение OutState.InputAccessors[PrimaryPinIndex]->GetUnderlyingDesc()
1339 Записывает в OutState.NumberOfElementsToProcess значение OutState.InputKeys[PrimaryPinIndex]->GetNum()
1340 Если (OutState.NumberOfElementsToProcess == 0)
1342   Вызывает PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoElementsInForwardedInput", "No elements in data from forwarded pin '{0}'."), FText::FromName(PrimaryPinData.Pin)))
1343   Возвращает EPCGTimeSliceInitResult::NoOperation
1347 Цикл — for (uint32 Index = 0; Index < OperandNum; ++Index)
1349   Если (Index == PrimaryPinIndex)
1351     Переходит к следующей итерации — continue;
1354   Объявляет — const FPCGAttributePropertyInputSelector& Selector = Index == 1 ? Settings->InputSource2 : Settings->InputSource3;
1355   Если (!CreateAndValidateAccessors(Settings, ExecState, OutState, Index, InputTaggedData[Index].Data, Selector))
1357     Возвращает EPCGTimeSliceInitResult::AbortExecution
1360   Объявляет — const int32 ElementNum = OutState.InputKeys[Index]->GetNum();
1363   Если (ElementNum == 0 || OutState.NumberOfElementsToProcess % ElementNum != 0)
1365     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("MismatchInNumberOfElements", "Mismatch between the number of elements from pin '{0}' ({1}) and from pin '{2}' ({3})."), FText::FromName(PrimaryPinData.Pin), OutState.NumberOfElementsToProcess, FText::FromName(InputTaggedData[Index].Pin), ElementNum))
1366     Возвращает EPCGTimeSliceInitResult::AbortExecution
1370 Объявляет — UPCGData* OutputData = CreateOutputData(Settings, InputTaggedData[PrimaryPinIndex].Data, PrimaryPinIndex, OutState, Context);
1371 Если (!OutputData)
1373   Возвращает EPCGTimeSliceInitResult::AbortExecution
1376 Записывает в Outputs.Add_GetRef(InputTaggedData[PrimaryPinIndex]).Data значение OutputData
1378 Объявляет — const FPCGAttributePropertyOutputSelector OutputTarget = Settings->OutputTarget.CopyAndFixSource(&OutState.InputSources[PrimaryPinIndex]);
1379 Записывает в OutState.OutputType значение Settings->GetOutputType(OutState.WorkingType)
1382 Объявляет — const FPCGMetadataDomainID DomainID = OutputData->GetMetadataDomainIDFromSelector(OutputTarget);
1383 Если (OutputTarget.IsBasicAttribute())
1385   Объявляет — const FName AttributeName = OutputTarget.GetAttributeName();
1386   Объявляет — FPCGMetadataDomain* Domain = OutputData->MutableMetadata()->GetMetadataDomain(DomainID);
1387   Если (Domain && Domain->HasAttribute(OutputTarget.GetAttributeName()))
1389     Вызывает Domain->DeleteAttribute(AttributeName)
1393 Объявляет — PCGAttributeAccessorHelpers::FPCGCreateAccessorWithAttributeCreationParams Params = { .InData = OutputData, .InSelector = &OutputTarget, .InMatchingAccessor = OutState.OutputType.IsSameType(OutState.WorkingType) ? OutState.InputAccessors[PrimaryPinIndex].Get() : nullptr, .InExpectedDesc = OutState.OutputType };
1401 Записывает в OutState.OutputAccessor значение PCGAttributeAccessorHelpers::CreateAccessorWithAttributeCreation(Params)
1402 Записывает в OutState.OutputKeys значение PCGAttributeAccessorHelpers::CreateKeys(OutputData, OutputTarget)
1403 Если (!OutState.OutputAccessor || !OutState.OutputKeys)
1405   Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(OutputTarget, Context)
1406   Возвращает EPCGTimeSliceInitResult::AbortExecution
1409 Если (OutState.OutputAccessor->IsAttribute() && !OutputData->ConstMetadata()->MetadataDomainSupportsMultiEntries(DomainID) && !Settings->SupportsSingleEntryDomains(OutState.NumberOfElementsToProcess))
1413   Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("OutputAccessorIsNotSupportingMultiEntries", "Output attribute '{0}' is on a domain that doesn't support multi entries, but we try to process multiple elements ({1}) or to flatten. It's invalid."), OutputTarget.GetDisplayText(), OutState.NumberOfElementsToProcess))
1414   Возвращает EPCGTimeSliceInitResult::AbortExecution
1417 Записывает в OutState.Settings значение Settings
1419 Возвращает EPCGTimeSliceInitResult::Success
```

<a id="sym-565628"></a>

## FPCGMetadataArrayOperationElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1425 · function

```
bool FPCGMetadataArrayOperationElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 1425–1502

```
1427 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::Execute)
1428 Объявляет — ContextType* TimeSlicedContext = static_cast<ContextType*>(Context);
1429 Вызывает check(TimeSlicedContext)
1431 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
1433 Объявляет — const UPCGMetadataArrayOperationSettings* Settings = Context->GetInputSettings<UPCGMetadataArrayOperationSettings>();
1434 Вызывает check(Settings)
1437 Если (!TimeSlicedContext->DataIsPreparedForExecution())
1439   Возвращает true
1442 Возвращает ExecuteSlice(TimeSlicedContext, [this, &Outputs, Settings](ContextType* Context, const ExecStateType& ExecState, IterStateType& IterState, const uint32 IterationIndex) -> bool { // No operation, so skip the iteration. if (Context->GetIterationStateResult(IterationIndex) == EPCGTimeSliceInitResult::NoOperation) { return true; } bool bIsDone = true; switch (Settings->Operation) { case EPCGMetadataArrayOperation::ConvertToArray: bIsDone = PCGMetadataArrayOperation::ConvertToArray(IterState); break; case EPCGMetadataArrayOperation::Flatten: bIsDone = PCGMetadataArrayOperation::Flatten(IterState); break; case EPCGMetadataArrayOperation::MakeArray: bIsDone = PCGMetadataArrayOperation::MakeArray(IterState); break; case EPCGMetadataArrayOperation::Length: bIsDone = PCGMetadataArrayOperation::Length(IterState); break; case EPCGMetadataArrayOperation::Insert: bIsDone = PCGMetadataArrayOperation::Insert(IterState); break; case EPCGMetadataArrayOperation::Add: bIsDone = PCGMetadataArrayOperation::Insert(IterState, -1); break; case EPCGMetadataArrayOperation::AddUnique: bIsDone = PCGMetadataArrayOperation::AddUnique(IterState); break; case EPCGMetadataArrayOperation::Get: bIsDone = PCGMetadataArrayOperation::Get(IterState); break; case EPCGMetadataArrayOperation::Append: bIsDone = PCGMetadataArrayOperation::Append(IterState); break; case EPCGMetadataArrayOperation::Find: bIsDone = PCGMetadataArrayOperation::FindOrContains(IterState, /*bContains=*/false); break; case EPCGMetadataArrayOperation::Contains: bIsDone = PCGMetadataArrayOperation::FindOrContains(IterState, /*bContains=*/true); break; case EPCGMetadataArrayOperation::ReplaceAtIndex: bIsDone = PCGMetadataArrayOperation::ReplaceAtIndex(IterState); break; case EPCGMetadataArrayOperation::Pop: bIsDone = PCGMetadataArrayOperation::RemoveAt(IterState, -1); break; case EPCGMetadataArrayOperation::RemoveAtIndex: bIsDone = PCGMetadataArrayOperation::RemoveAt(IterState); break; default: break; } return bIsDone; })
```

<a id="sym-565629"></a>

## FPCGMetadataArrayOperationElement::ExecuteInternal::__anon9d2d3aea0402

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1443 · function

```
bool FPCGMetadataArrayOperationElement::ExecuteInternal::__anon9d2d3aea0402(ContextType* Context, const ExecStateType& ExecState, IterStateType& IterState, const uint32 IterationIndex)
```

Лямбда AST · строки 1443–1501

```
1442 Захват лямбды — [this, &Outputs, Settings]
1445 Если (Context->GetIterationStateResult(IterationIndex) == EPCGTimeSliceInitResult::NoOperation)
1447   Возвращает true
1450 Объявляет — bool bIsDone = true;
1452 Выбор ветви — switch (Settings->Operation)
1454   Ветка EPCGMetadataArrayOperation::ConvertToArray
1455     Записывает в bIsDone значение PCGMetadataArrayOperation::ConvertToArray(IterState)
1456     Выходит из ближайшего цикла или switch — break;
1457   Ветка EPCGMetadataArrayOperation::Flatten
1458     Записывает в bIsDone значение PCGMetadataArrayOperation::Flatten(IterState)
1459     Выходит из ближайшего цикла или switch — break;
1460   Ветка EPCGMetadataArrayOperation::MakeArray
1461     Записывает в bIsDone значение PCGMetadataArrayOperation::MakeArray(IterState)
1462     Выходит из ближайшего цикла или switch — break;
1463   Ветка EPCGMetadataArrayOperation::Length
1464     Записывает в bIsDone значение PCGMetadataArrayOperation::Length(IterState)
1465     Выходит из ближайшего цикла или switch — break;
1466   Ветка EPCGMetadataArrayOperation::Insert
1467     Записывает в bIsDone значение PCGMetadataArrayOperation::Insert(IterState)
1468     Выходит из ближайшего цикла или switch — break;
1469   Ветка EPCGMetadataArrayOperation::Add
1470     Записывает в bIsDone значение PCGMetadataArrayOperation::Insert(IterState, -1)
1471     Выходит из ближайшего цикла или switch — break;
1472   Ветка EPCGMetadataArrayOperation::AddUnique
1473     Записывает в bIsDone значение PCGMetadataArrayOperation::AddUnique(IterState)
1474     Выходит из ближайшего цикла или switch — break;
1475   Ветка EPCGMetadataArrayOperation::Get
1476     Записывает в bIsDone значение PCGMetadataArrayOperation::Get(IterState)
1477     Выходит из ближайшего цикла или switch — break;
1478   Ветка EPCGMetadataArrayOperation::Append
1479     Записывает в bIsDone значение PCGMetadataArrayOperation::Append(IterState)
1480     Выходит из ближайшего цикла или switch — break;
1481   Ветка EPCGMetadataArrayOperation::Find
1482     Записывает в bIsDone значение PCGMetadataArrayOperation::FindOrContains(IterState, /*bContains=*/false)
1483     Выходит из ближайшего цикла или switch — break;
1484   Ветка EPCGMetadataArrayOperation::Contains
1485     Записывает в bIsDone значение PCGMetadataArrayOperation::FindOrContains(IterState, /*bContains=*/true)
1486     Выходит из ближайшего цикла или switch — break;
1487   Ветка EPCGMetadataArrayOperation::ReplaceAtIndex
1488     Записывает в bIsDone значение PCGMetadataArrayOperation::ReplaceAtIndex(IterState)
1489     Выходит из ближайшего цикла или switch — break;
1490   Ветка EPCGMetadataArrayOperation::Pop
1491     Записывает в bIsDone значение PCGMetadataArrayOperation::RemoveAt(IterState, -1)
1492     Выходит из ближайшего цикла или switch — break;
1493   Ветка EPCGMetadataArrayOperation::RemoveAtIndex
1494     Записывает в bIsDone значение PCGMetadataArrayOperation::RemoveAt(IterState)
1495     Выходит из ближайшего цикла или switch — break;
1496   Ветка default
1497     Выходит из ближайшего цикла или switch — break;
1500 Возвращает bIsDone
```

<a id="sym-565630"></a>

## FPCGMetadataArrayOperationElement::CreateAndValidateAccessors

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1504 · function

```
bool FPCGMetadataArrayOperationElement::CreateAndValidateAccessors(const UPCGMetadataArrayOperationSettings * Settings,const FPCGMetadataArrayOperationExecState & ExecState,FPCGMetadataArrayOperationIterState & OutState,int32 Index,const UPCGData * InputData,const FPCGAttributePropertyInputSelector & InputSelector) const
```

AST · строки 1504–1529

```
1506 Объявляет — static const FPCGAttributePropertyInputSelector EmptySelector{};
1507 Записывает в OutState.InputSources[Index] значение (!ExecState.DefaultValueOverriddenPins[Index] ? InputSelector : EmptySelector).CopyAndFixLast(InputData)
1509 Записывает в OutState.InputAccessors[Index] значение PCGAttributeAccessorHelpers::CreateConstAccessor(InputData, OutState.InputSources[Index])
1510 Записывает в OutState.InputKeys[Index] значение PCGAttributeAccessorHelpers::CreateConstKeys(InputData, OutState.InputSources[Index])
1512 Если (!OutState.InputAccessors[Index] || !OutState.InputKeys[Index])
1514   Вызывает PCGLog::Metadata::LogFailToCreateAccessorError(OutState.InputSources[Index])
1515   Возвращает false
1518 Если (!Settings->IsValidType(Index, OutState.InputAccessors[Index]->GetUnderlyingDesc(), OutState.WorkingType))
1520   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("InvalidType", "Attribute {0} on pin {1} is of type {2} which is not convertible to the required type {3}."), OutState.InputSources[Index].GetDisplayText(), FText::FromName(Settings->GetInputPinName(Index)), OutState.InputAccessors[Index]->GetUnderlyingDesc().GetTypeText(), OutState.WorkingType.GetTypeText()))
1525   Возвращает false
1528 Возвращает true
```

<a id="sym-565631"></a>

## FPCGMetadataArrayOperationElement::CreateOutputData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.cpp, строка 1531 · function

```
UPCGData * FPCGMetadataArrayOperationElement::CreateOutputData(const UPCGMetadataArrayOperationSettings * Settings,const UPCGData * InData,const int32 InputPinIndex,FPCGMetadataArrayOperationIterState & OutState,FPCGContext * InContext) const
```

AST · строки 1531–1674

```
1533 Объявляет — const FPCGAttributePropertyInputSelector& InputSource = OutState.InputSources[InputPinIndex];
1535 Если (Settings->Operation == EPCGMetadataArrayOperation::Flatten)
1538   Объявляет — UPCGData* OutputData = nullptr;
1540   Объявляет — TArray<PCGMetadataEntryKey> DuplicatedEntries;
1541   Объявляет — TArray<TTuple<const void*, int32>> ArrayValues;
1542   Вызывает ArrayValues.SetNumUninitialized(OutState.NumberOfElementsToProcess)
1545   Если (!OutState.InputAccessors[InputPinIndex]->GetRangeVirtual(PCG::Private::FOutValues{TInPlaceType<PCG::Private::FOutValuesAsArray>{}, ArrayValues}, OutState.NumberOfElementsToProcess, /*Index=*/0, *OutState.InputKeys[InputPinIndex]))
1547     Вызывает PCGLog::Metadata::LogFailToGetAttributeError(InputSource, InContext)
1548     Возвращает nullptr
1551   Объявляет — int32 Sum = 0;
1552   Перебор — for (const auto& [DataPtr, ArrayNum] : ArrayValues)
1554     Обновляет Sum операцией += с ArrayNum
1557   Вызывает DuplicatedEntries.Reserve(Sum)
1559   Если (const UPCGParamData* ParamData = Cast<UPCGParamData>(InData))
1561     Объявляет — UPCGParamData* OutputParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
1563     Вызывает OutputParamData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Data)->InitializeAsCopy(ParamData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Data))
1565     Объявляет — FPCGMetadataDomainInitializeParams Params{ParamData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Elements)};
1566     Записывает в Params.FilteredAttributes значение {InputSource.GetName()}
1568     Объявляет — FPCGMetadataDomain* OutDomain = OutputParamData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Elements);
1569     Вызывает OutDomain->AddAttributes(Params)
1571     Объявляет — TArray<PCGMetadataEntryKey> OutKeys;
1572     Вызывает OutKeys.Reserve(Sum)
1573     Цикл — for (int32 i = 0; i < ArrayValues.Num(); ++i)
1575       Цикл — for (int32 j = 0; j < ArrayValues[i].Get<1>(); ++j)
1577         Вызывает DuplicatedEntries.Add(i)
1578         Вызывает OutKeys.Add(PCGInvalidEntryKey)
1582     Записывает в OutKeys значение OutDomain->AddEntries(OutKeys)
1583     Вызывает OutDomain->SetAttributes(DuplicatedEntries, ParamData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Elements), OutKeys, InContext)
1585     Записывает в OutputData значение OutputParamData
1587   Иначе
1587     Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData))
1589       Объявляет — UPCGBasePointData* OutputPointData = FPCGContext::NewPointData_AnyThread(InContext);
1590       Объявляет — FPCGInitializeFromDataParams Params{PointData};
1591       Записывает в Params.bInheritSpatialData значение false
1593       Вызывает OutputPointData->InitializeFromDataWithParams(Params)
1596       Вызывает OutputPointData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Elements)->DeleteAttribute(InputSource.GetName())
1598       Вызывает OutputPointData->SetNumPoints(Sum)
1600       Объявляет — TArray<int32> ReadPointIndices;
1601       Объявляет — TArray<int32> WritePointIndices;
1602       Объявляет — int32 CurrentIndex = 0;
1603       Цикл — for (int32 i = 0; i < ArrayValues.Num(); ++i)
1605         Объявляет — const int32 ArrayNum = ArrayValues[i].Get<1>();
1606         Вызывает ReadPointIndices.SetNumUninitialized(ArrayNum, EAllowShrinking::No)
1607         Вызывает WritePointIndices.SetNumUninitialized(ArrayNum, EAllowShrinking::No)
1608         Цикл — for (int32 j = 0; j < ArrayNum; ++j)
1610           Записывает в ReadPointIndices[j] значение i
1611           Записывает в WritePointIndices[j] значение CurrentIndex++
1614         Вызывает PointData->CopyPointsTo(OutputPointData, ReadPointIndices, WritePointIndices)
1617       Записывает в OutputData значение OutputPointData
1619     Иначе
1621       Вызывает checkNoEntry()
1624   Возвращает OutputData
1626 Иначе
1626   Если (Settings->Operation == EPCGMetadataArrayOperation::MakeArray)
1628     Объявляет — UPCGData* OutputData = nullptr;
1630     Если (const UPCGParamData* ParamData = Cast<UPCGParamData>(InData))
1632       Объявляет — UPCGParamData* OutputParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(InContext);
1634       Вызывает OutputParamData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Data)->InitializeAsCopy(ParamData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Data))
1636       Объявляет — FPCGMetadataDomainInitializeParams Params{ParamData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Elements)};
1637       Записывает в Params.FilteredAttributes значение {InputSource.GetName()}
1639       Объявляет — FPCGMetadataDomain* OutDomain = OutputParamData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Elements);
1640       Вызывает OutDomain->AddAttributes(Params)
1642       Объявляет — PCGMetadataEntryKey OutKey = OutDomain->AddEntry();
1643       Вызывает OutDomain->SetAttributes(PCGFirstEntryKey, ParamData->ConstMetadata()->GetConstMetadataDomain(PCGMetadataDomainID::Elements), OutKey)
1645       Записывает в OutputData значение OutputParamData
1647     Иначе
1647       Если (const UPCGBasePointData* PointData = Cast<UPCGBasePointData>(InData))
1649         Объявляет — UPCGBasePointData* OutputPointData = FPCGContext::NewPointData_AnyThread(InContext);
1650         Объявляет — FPCGInitializeFromDataParams Params{PointData};
1651         Записывает в Params.bInheritSpatialData значение false
1653         Вызывает OutputPointData->InitializeFromDataWithParams(Params)
1656         Вызывает OutputPointData->MutableMetadata()->GetMetadataDomain(PCGMetadataDomainID::Elements)->DeleteAttribute(InputSource.GetName())
1658         Вызывает OutputPointData->SetNumPoints(1)
1659         Вызывает OutputPointData->SetPointsFrom(PointData, {0})
1661         Записывает в OutputData значение OutputPointData
1663       Иначе
1665         Вызывает checkNoEntry()
1668     Возвращает OutputData
1670   Иначе
1672     Возвращает InData->DuplicateData(InContext)
```

<a id="sym-565632"></a>

## UPCGMetadataArrayOperationSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 74 · prototype

```
FName UPCGMetadataArrayOperationSettings::GetDefaultNodeName() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565593)

<a id="sym-565633"></a>

## UPCGMetadataArrayOperationSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 75 · prototype

```
FText UPCGMetadataArrayOperationSettings::GetDefaultNodeTitle() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565594)

<a id="sym-565634"></a>

## UPCGMetadataArrayOperationSettings::GetType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 76 · function

```
EPCGSettingsType UPCGMetadataArrayOperationSettings::GetType() const
```

AST · строки 76–76

```
76 Возвращает EPCGSettingsType::Metadata
```

<a id="sym-565635"></a>

## UPCGMetadataArrayOperationSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 77 · prototype

```
EPCGChangeType UPCGMetadataArrayOperationSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565595)

<a id="sym-565636"></a>

## UPCGMetadataArrayOperationSettings::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 78 · function

```
bool UPCGMetadataArrayOperationSettings::HasFlippedTitleLines() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-565637"></a>

## UPCGMetadataArrayOperationSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 79 · prototype

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataArrayOperationSettings::GetPreconfiguredInfo() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565596)

<a id="sym-565638"></a>

## UPCGMetadataArrayOperationSettings::OnlyExposePreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 80 · function

```
bool UPCGMetadataArrayOperationSettings::OnlyExposePreconfiguredSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-565639"></a>

## UPCGMetadataArrayOperationSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 82 · prototype

```
void UPCGMetadataArrayOperationSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfigureInfo)
```

[Разбор связанной реализации](symbols-0566.md#sym-565613)

<a id="sym-565640"></a>

## UPCGMetadataArrayOperationSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 83 · prototype

```
FString UPCGMetadataArrayOperationSettings::GetAdditionalTitleInformation() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565608)

<a id="sym-565641"></a>

## UPCGMetadataArrayOperationSettings::CanCullTaskIfUnwired

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 85 · function

```
bool UPCGMetadataArrayOperationSettings::CanCullTaskIfUnwired() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-565642"></a>

## UPCGMetadataArrayOperationSettings::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 86 · prototype

```
bool UPCGMetadataArrayOperationSettings::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565609)

<a id="sym-565643"></a>

## UPCGMetadataArrayOperationSettings::HasDynamicPins

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 88 · function

```
bool UPCGMetadataArrayOperationSettings::HasDynamicPins() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-565644"></a>

## UPCGMetadataArrayOperationSettings::DefaultValuesAreEnabled

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 91 · function

```
bool UPCGMetadataArrayOperationSettings::DefaultValuesAreEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-565645"></a>

## UPCGMetadataArrayOperationSettings::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 92 · prototype

```
bool UPCGMetadataArrayOperationSettings::IsPinDefaultValueEnabled(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565597)

<a id="sym-565646"></a>

## UPCGMetadataArrayOperationSettings::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 93 · prototype

```
bool UPCGMetadataArrayOperationSettings::IsPinDefaultValueActivated(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565598)

<a id="sym-565647"></a>

## UPCGMetadataArrayOperationSettings::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 94 · prototype

```
EPCGMetadataTypes UPCGMetadataArrayOperationSettings::GetPinDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565599)

<a id="sym-565648"></a>

## UPCGMetadataArrayOperationSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 96 · prototype

```
bool UPCGMetadataArrayOperationSettings::IsPinDefaultValueMetadataTypeValid(FName PinLabel,EPCGMetadataTypes DataType) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565600)

<a id="sym-565649"></a>

## UPCGMetadataArrayOperationSettings::SetPinDefaultValue

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 97 · prototype

```
void UPCGMetadataArrayOperationSettings::SetPinDefaultValue(FName PinLabel,const FString & DefaultValue,bool bCreateIfNeeded=false)
```

[Разбор связанной реализации](symbols-0566.md#sym-565605)

<a id="sym-565650"></a>

## UPCGMetadataArrayOperationSettings::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 98 · prototype

```
void UPCGMetadataArrayOperationSettings::ConvertPinDefaultValueMetadataType(FName PinLabel,EPCGMetadataTypes DataType)
```

[Разбор связанной реализации](symbols-0566.md#sym-565606)

<a id="sym-565651"></a>

## UPCGMetadataArrayOperationSettings::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 99 · prototype

```
void UPCGMetadataArrayOperationSettings::SetPinDefaultValueIsActivated(FName PinLabel,bool bIsActivated,bool bDirtySettings=true)
```

[Разбор связанной реализации](symbols-0566.md#sym-565607)

<a id="sym-565652"></a>

## UPCGMetadataArrayOperationSettings::ResetDefaultValues

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 100 · prototype

```
void UPCGMetadataArrayOperationSettings::ResetDefaultValues()
```

[Разбор связанной реализации](symbols-0566.md#sym-565601)

<a id="sym-565653"></a>

## UPCGMetadataArrayOperationSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 101 · function

```
FString UPCGMetadataArrayOperationSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

AST · строки 101–101

```
101 Возвращает PCG::Private::MetadataTraits<double>::ZeroValueString()
```

<a id="sym-565654"></a>

## UPCGMetadataArrayOperationSettings::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 102 · prototype

```
FString UPCGMetadataArrayOperationSettings::GetPinDefaultValueAsString(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565602)

<a id="sym-565655"></a>

## UPCGMetadataArrayOperationSettings::ResetDefaultValue

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 103 · prototype

```
void UPCGMetadataArrayOperationSettings::ResetDefaultValue(FName PinLabel)
```

[Разбор связанной реализации](symbols-0566.md#sym-565603)

<a id="sym-565656"></a>

## UPCGMetadataArrayOperationSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 107 · prototype

```
EPCGMetadataTypes UPCGMetadataArrayOperationSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565604)

<a id="sym-565657"></a>

## UPCGMetadataArrayOperationSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 111 · prototype

```
TArray<FPCGPinProperties> UPCGMetadataArrayOperationSettings::InputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565614)

<a id="sym-565658"></a>

## UPCGMetadataArrayOperationSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 112 · prototype

```
TArray<FPCGPinProperties> UPCGMetadataArrayOperationSettings::OutputPinProperties() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565615)

<a id="sym-565659"></a>

## UPCGMetadataArrayOperationSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 113 · prototype

```
FPCGElementPtr UPCGMetadataArrayOperationSettings::CreateElement() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565616)

<a id="sym-565660"></a>

## UPCGMetadataArrayOperationSettings::IsValidType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 116 · prototype

```
bool UPCGMetadataArrayOperationSettings::IsValidType(int32 PinIndex,const FPCGMetadataAttributeDesc & AttributePinType,const FPCGMetadataAttributeDesc & WorkingType) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565618)

<a id="sym-565661"></a>

## UPCGMetadataArrayOperationSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 117 · prototype

```
FPCGMetadataAttributeDesc UPCGMetadataArrayOperationSettings::GetOutputType(const FPCGMetadataAttributeDesc & WorkingType) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565619)

<a id="sym-565662"></a>

## UPCGMetadataArrayOperationSettings::ValidateInputData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 118 · prototype

```
bool UPCGMetadataArrayOperationSettings::ValidateInputData(int32 PinIndex,const UPCGData * InData) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565621)

<a id="sym-565663"></a>

## UPCGMetadataArrayOperationSettings::GetInputPinIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 121 · prototype

```
int32 UPCGMetadataArrayOperationSettings::GetInputPinIndex(FName InPinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565610)

Комментарий исходника

```
Return the index of the given input pin label. INDEX_NONE if not found
```

<a id="sym-565664"></a>

## UPCGMetadataArrayOperationSettings::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 124 · prototype

```
const UPCGParamData * UPCGMetadataArrayOperationSettings::CreateDefaultValueParamData(FPCGContext * Context,FName PinLabel) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565611)

Комментарий исходника

```
Creates a Param Data with the inline constant default value properties inserted as metadata.
```

<a id="sym-565665"></a>

## UPCGMetadataArrayOperationSettings::SupportsSingleEntryDomains

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 127 · prototype

```
bool UPCGMetadataArrayOperationSettings::SupportsSingleEntryDomains(int32 NumberOfElementsToProcess) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565612)

Комментарий исходника

```
For single entry domains like the data domain, not all operations are possible.
```

<a id="sym-565666"></a>

## UPCGMetadataArrayOperationSettings::GetInputPinName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 130 · prototype

```
FName UPCGMetadataArrayOperationSettings::GetInputPinName(int32 PinIndex) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565617)

<a id="sym-565667"></a>

## UPCGMetadataArrayOperationSettings::GetNumOperands

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 133 · prototype

```
int32 UPCGMetadataArrayOperationSettings::GetNumOperands() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565620)

<a id="sym-565668"></a>

## UPCGMetadataArrayOperationSettings::IsInputSource2Visible

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 137 · prototype

```
bool UPCGMetadataArrayOperationSettings::IsInputSource2Visible() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565622)

<a id="sym-565669"></a>

## UPCGMetadataArrayOperationSettings::IsInputSource3Visible

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 140 · prototype

```
bool UPCGMetadataArrayOperationSettings::IsInputSource3Visible() const
```

[Разбор связанной реализации](symbols-0566.md#sym-565623)

<a id="sym-565670"></a>

## FPCGMetadataArrayOperationElement::PrepareDataInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 190 · prototype

```
bool FPCGMetadataArrayOperationElement::PrepareDataInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565624)

<a id="sym-565671"></a>

## FPCGMetadataArrayOperationElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 191 · prototype

```
bool FPCGMetadataArrayOperationElement::ExecuteInternal(FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565628)

<a id="sym-565672"></a>

## FPCGMetadataArrayOperationElement::ExecutionLoopMode

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 192 · function

```
EPCGElementExecutionLoopMode FPCGMetadataArrayOperationElement::ExecutionLoopMode(const UPCGSettings * Settings) const
```

AST · строки 192–192

```
192 Возвращает EPCGElementExecutionLoopMode::SinglePrimaryPin
```

<a id="sym-565673"></a>

## FPCGMetadataArrayOperationElement::SupportsBasePointDataInputs

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 193 · function

```
bool FPCGMetadataArrayOperationElement::SupportsBasePointDataInputs(FPCGContext * InContext) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 193–193

```
193 Возвращает true
```

<a id="sym-565674"></a>

## FPCGMetadataArrayOperationElement::CreateAndValidateAccessors

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 195 · prototype

```
bool FPCGMetadataArrayOperationElement::CreateAndValidateAccessors(const UPCGMetadataArrayOperationSettings * Settings,const FPCGMetadataArrayOperationExecState & ExecState,FPCGMetadataArrayOperationIterState & OutState,int32 Index,const UPCGData * InputData,const FPCGAttributePropertyInputSelector & InputSelector) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565630)

<a id="sym-565675"></a>

## FPCGMetadataArrayOperationElement::CreateOutputData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataArrayOperation.h, строка 196 · prototype

```
UPCGData * FPCGMetadataArrayOperationElement::CreateOutputData(const UPCGMetadataArrayOperationSettings * Settings,const UPCGData * InData,const int32 InputPinIndex,FPCGMetadataArrayOperationIterState & OutState,FPCGContext * InContext) const
```

[Разбор связанной реализации](symbols-0566.md#sym-565631)

<a id="sym-565676"></a>

## PCGMetadataBitwiseSettings::UnaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 11 · function

```
int64 PCGMetadataBitwiseSettings::UnaryOp(const int64 & Value)
```

AST · строки 11–15

```
14 Возвращает ~Value
```

<a id="sym-565677"></a>

## PCGMetadataBitwiseSettings::BinaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 17 · function

```
int64 PCGMetadataBitwiseSettings::BinaryOp(const int64 & Value1,const int64 & Value2,EPCGMetadataBitwiseOperation Operation)
```

AST · строки 17–34

```
19 Выбор ветви — switch (Operation)
21   Ветка EPCGMetadataBitwiseOperation::And
22     Возвращает (Value1 & Value2)
23   Ветка EPCGMetadataBitwiseOperation::Or
24     Возвращает (Value1 | Value2)
25   Ветка EPCGMetadataBitwiseOperation::Xor
26     Возвращает (Value1 ^ Value2)
27   Ветка EPCGMetadataBitwiseOperation::ShiftLeft
28     Возвращает Value1 << Value2
29   Ветка EPCGMetadataBitwiseOperation::ShiftRight
30     Возвращает Value1 >> Value2
31   Ветка default
32     Возвращает 0
```

<a id="sym-565678"></a>

## UPCGMetadataBitwiseSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 37 · function

```
void UPCGMetadataBitwiseSettings::PostLoad()
```

AST · строки 37–54

```
39 Вызывает Super::PostLoad()
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (Input1AttributeName_DEPRECATED != NAME_None)
44     Вызывает InputSource1.SetAttributeName(Input1AttributeName_DEPRECATED)
45     Записывает в Input1AttributeName_DEPRECATED значение NAME_None
48   Если (Input2AttributeName_DEPRECATED != NAME_None)
50     Вызывает InputSource2.SetAttributeName(Input2AttributeName_DEPRECATED)
51     Записывает в Input2AttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565679"></a>

## UPCGMetadataBitwiseSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 56 · function

```
FName UPCGMetadataBitwiseSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 56–70

```
58 Объявляет — const bool bIsShiftOp = Operation == EPCGMetadataBitwiseOperation::ShiftLeft || Operation == EPCGMetadataBitwiseOperation::ShiftRight;
61 Выбор ветви — switch (Index)
63   Ветка 0
64     Возвращает (Operation == EPCGMetadataBitwiseOperation::Not || bIsShiftOp) ? PCGPinConstants::DefaultInputLabel : PCGMetadataSettingsBaseConstants::DoubleInputFirstLabel
65   Ветка 1
66     Возвращает bIsShiftOp ? PCGMetadataBitwiseConstants::ShiftInputLabel : PCGMetadataSettingsBaseConstants::DoubleInputSecondLabel
67   Ветка default
68     Возвращает NAME_None
```

<a id="sym-565680"></a>

## UPCGMetadataBitwiseSettings::GetOperandNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 72 · function

```
uint32 UPCGMetadataBitwiseSettings::GetOperandNum() const
```

AST · строки 72–75

```
74 Возвращает (Operation == EPCGMetadataBitwiseOperation::Not) ? 1 : 2
```

<a id="sym-565681"></a>

## UPCGMetadataBitwiseSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 77 · function

```
bool UPCGMetadataBitwiseSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 77–81

```
79 Записывает в bHasSpecialRequirement значение false
80 Возвращает PCG::Private::IsOfTypes<int32, int64>(TypeId)
```

<a id="sym-565682"></a>

## UPCGMetadataBitwiseSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 83 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataBitwiseSettings::GetInputSource(uint32 Index) const
```

AST · строки 83–94

```
85 Выбор ветви — switch (Index)
87   Ветка 0
88     Возвращает InputSource1
89   Ветка 1
90     Возвращает InputSource2
91   Ветка default
92     Возвращает FPCGAttributePropertyInputSelector()
```

<a id="sym-565683"></a>

## UPCGMetadataBitwiseSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 96 · function

```
FString UPCGMetadataBitwiseSettings::GetAdditionalTitleInformation() const
```

AST · строки 96–106

```
98 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataBitwiseOperation>())
100   Возвращает FText::Format(NSLOCTEXT("PCGMetadataBitwiseSettings", "BitwiseOperation", "Bitwise: {0}"), EnumPtr->GetDisplayNameTextByValue(static_cast<int64>(Operation))).ToString()
102 Иначе
104   Возвращает FString()
```

<a id="sym-565684"></a>

## UPCGMetadataBitwiseSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 109 · function

```
FName UPCGMetadataBitwiseSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "AttributeBitwiseOp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает TEXT("AttributeBitwiseOp")
```

<a id="sym-565685"></a>

## UPCGMetadataBitwiseSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 114 · function

```
FText UPCGMetadataBitwiseSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataBitwiseSettings", "NodeTitle", "Attribute Bitwise Op". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает NSLOCTEXT("PCGMetadataBitwiseSettings", "NodeTitle", "Attribute Bitwise Op")
```

<a id="sym-565686"></a>

## UPCGMetadataBitwiseSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 119 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataBitwiseSettings::GetPreconfiguredInfo() const
```

AST · строки 119–122

```
121 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGMetadataBitwiseOperation>()
```

<a id="sym-565687"></a>

## UPCGMetadataBitwiseSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 125 · function

```
void UPCGMetadataBitwiseSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

AST · строки 125–134

```
127 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataBitwiseOperation>())
129   Если (EnumPtr->IsValidEnumValue(PreconfiguredInfo.PreconfiguredIndex))
131     Записывает в Operation значение EPCGMetadataBitwiseOperation(PreconfiguredInfo.PreconfiguredIndex)
```

<a id="sym-565688"></a>

## UPCGMetadataBitwiseSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 136 · function

```
FPCGElementPtr UPCGMetadataBitwiseSettings::CreateElement() const
```

AST · строки 136–139

```
138 Возвращает MakeShared<FPCGMetadataBitwiseElement>()
```

<a id="sym-565689"></a>

## UPCGMetadataBitwiseSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 141 · function

```
uint16 UPCGMetadataBitwiseSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 141–144

```
143 Возвращает (uint16)EPCGMetadataTypes::Integer64
```

<a id="sym-565690"></a>

## FPCGMetadataBitwiseElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 146 · function

```
bool FPCGMetadataBitwiseElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 146–160

```
148 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataBitwiseElement::Execute)
150 Объявляет — const UPCGMetadataBitwiseSettings* Settings = CastChecked<UPCGMetadataBitwiseSettings>(OperationData.Settings);
152 Если (Settings->Operation == EPCGMetadataBitwiseOperation::Not)
154   Возвращает DoUnaryOp<int64>(OperationData, [](const int64& Value) -> int64 { return PCGMetadataBitwiseSettings::UnaryOp(Value); })
156 Иначе
158   Возвращает DoBinaryOp<int64, int64>(OperationData, [Operation = Settings->Operation](const int64& Value1, const int64& Value2) -> int64 { return PCGMetadataBitwiseSettings::BinaryOp(Value1, Value2, Operation); })
```

<a id="sym-565691"></a>

## FPCGMetadataBitwiseElement::DoOperation::__anona04b71da0102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 154 · function

```
int64 FPCGMetadataBitwiseElement::DoOperation::__anona04b71da0102(const int64& Value)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — []
154 Возвращает PCGMetadataBitwiseSettings::UnaryOp(Value)
```

<a id="sym-565692"></a>

## FPCGMetadataBitwiseElement::DoOperation::__anona04b71da0202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBitwiseOpElement.cpp, строка 158 · function

```
int64 FPCGMetadataBitwiseElement::DoOperation::__anona04b71da0202(const int64& Value1, const int64& Value2)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [Operation = Settings->Operation]
158 Возвращает PCGMetadataBitwiseSettings::BinaryOp(Value1, Value2, Operation)
```

<a id="sym-565693"></a>

## PCGMetadataBooleanSettings::UnaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 11 · function

```
bool PCGMetadataBooleanSettings::UnaryOp(const bool & Value)
```

Возвращает результат применения оператора ! к Value.

AST · строки 11–15

```
14 Возвращает !Value
```

<a id="sym-565694"></a>

## PCGMetadataBooleanSettings::BinaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 17 · function

```
bool PCGMetadataBooleanSettings::BinaryOp(const bool & Value1,const bool & Value2,EPCGMetadataBooleanOperation Operation)
```

AST · строки 17–40

```
19 Выбор ветви — switch (Operation)
21   Ветка EPCGMetadataBooleanOperation::And
22     Возвращает (Value1 && Value2)
23   Ветка EPCGMetadataBooleanOperation::Or
24     Возвращает (Value1 || Value2)
25   Ветка EPCGMetadataBooleanOperation::Xor
26     Возвращает (Value1 != Value2)
27   Ветка EPCGMetadataBooleanOperation::Nand
28     Возвращает !(Value1 && Value2)
29   Ветка EPCGMetadataBooleanOperation::Nor
30     Возвращает !(Value1 || Value2)
31   Ветка EPCGMetadataBooleanOperation::Xnor
32     Возвращает (Value1 == Value2)
33   Ветка EPCGMetadataBooleanOperation::Imply
34     Возвращает !Value1 || Value2
35   Ветка EPCGMetadataBooleanOperation::Nimply
36     Возвращает Value1 && !Value2
37   Ветка default
38     Возвращает false
```

<a id="sym-565695"></a>

## UPCGMetadataBooleanSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 43 · function

```
void UPCGMetadataBooleanSettings::PostLoad()
```

AST · строки 43–60

```
45 Вызывает Super::PostLoad()
47 Ветка препроцессора — #if WITH_EDITOR
48   Если (Input1AttributeName_DEPRECATED != NAME_None)
50     Вызывает InputSource1.SetAttributeName(Input1AttributeName_DEPRECATED)
51     Записывает в Input1AttributeName_DEPRECATED значение NAME_None
54   Если (Input2AttributeName_DEPRECATED != NAME_None)
56     Вызывает InputSource2.SetAttributeName(Input2AttributeName_DEPRECATED)
57     Записывает в Input2AttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565696"></a>

## UPCGMetadataBooleanSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 62 · function

```
FName UPCGMetadataBooleanSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 62–73

```
64 Выбор ветви — switch (Index)
66   Ветка 0
67     Возвращает (Operation == EPCGMetadataBooleanOperation::Not) ? PCGPinConstants::DefaultInputLabel : PCGMetadataSettingsBaseConstants::DoubleInputFirstLabel
68   Ветка 1
69     Возвращает PCGMetadataSettingsBaseConstants::DoubleInputSecondLabel
70   Ветка default
71     Возвращает NAME_None
```

<a id="sym-565697"></a>

## UPCGMetadataBooleanSettings::GetOperandNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 75 · function

```
uint32 UPCGMetadataBooleanSettings::GetOperandNum() const
```

AST · строки 75–78

```
77 Возвращает (Operation == EPCGMetadataBooleanOperation::Not) ? 1 : 2
```

<a id="sym-565698"></a>

## UPCGMetadataBooleanSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 80 · function

```
bool UPCGMetadataBooleanSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 80–84

```
82 Записывает в bHasSpecialRequirement значение false
83 Возвращает PCG::Private::IsBroadcastableOrConstructible(TypeId, PCG::Private::MetadataTypes<bool>::Id)
```

<a id="sym-565699"></a>

## UPCGMetadataBooleanSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 86 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataBooleanSettings::GetInputSource(uint32 Index) const
```

AST · строки 86–97

```
88 Выбор ветви — switch (Index)
90   Ветка 0
91     Возвращает InputSource1
92   Ветка 1
93     Возвращает InputSource2
94   Ветка default
95     Возвращает FPCGAttributePropertyInputSelector()
```

<a id="sym-565700"></a>

## UPCGMetadataBooleanSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 99 · function

```
uint16 UPCGMetadataBooleanSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 99–102

```
101 Возвращает (uint16)EPCGMetadataTypes::Boolean
```

<a id="sym-565701"></a>

## UPCGMetadataBooleanSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 104 · function

```
FString UPCGMetadataBooleanSettings::GetAdditionalTitleInformation() const
```

AST · строки 104–114

```
106 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataBooleanOperation>())
108   Возвращает FText::Format(NSLOCTEXT("PCGMetadataBooleanSettings", "BooleanOperation", "Boolean: {0}"), EnumPtr->GetDisplayNameTextByValue(static_cast<int64>(Operation))).ToString()
110 Иначе
112   Возвращает FString()
```

<a id="sym-565702"></a>

## UPCGMetadataBooleanSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 117 · function

```
FName UPCGMetadataBooleanSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "AttributeBooleanOp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает TEXT("AttributeBooleanOp")
```

<a id="sym-565703"></a>

## UPCGMetadataBooleanSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 122 · function

```
FText UPCGMetadataBooleanSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataBooleanSettings", "NodeTitle", "Attribute Boolean Op". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает NSLOCTEXT("PCGMetadataBooleanSettings", "NodeTitle", "Attribute Boolean Op")
```

<a id="sym-565704"></a>

## UPCGMetadataBooleanSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 127 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataBooleanSettings::GetPreconfiguredInfo() const
```

AST · строки 127–130

```
129 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGMetadataBooleanOperation>()
```

<a id="sym-565705"></a>

## UPCGMetadataBooleanSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 133 · function

```
void UPCGMetadataBooleanSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

AST · строки 133–142

```
135 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataBooleanOperation>())
137   Если (EnumPtr->IsValidEnumValue(PreconfiguredInfo.PreconfiguredIndex))
139     Записывает в Operation значение EPCGMetadataBooleanOperation(PreconfiguredInfo.PreconfiguredIndex)
```

<a id="sym-565706"></a>

## UPCGMetadataBooleanSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 144 · function

```
FPCGElementPtr UPCGMetadataBooleanSettings::CreateElement() const
```

AST · строки 144–147

```
146 Возвращает MakeShared<FPCGMetadataBooleanElement>()
```

<a id="sym-565707"></a>

## FPCGMetadataBooleanElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 149 · function

```
bool FPCGMetadataBooleanElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 149–163

```
151 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataBooleanElement::Execute)
153 Объявляет — const UPCGMetadataBooleanSettings* Settings = CastChecked<UPCGMetadataBooleanSettings>(OperationData.Settings);
155 Если (Settings->Operation == EPCGMetadataBooleanOperation::Not)
157   Возвращает DoUnaryOp<bool>(OperationData, [](const bool& Value) -> bool { return PCGMetadataBooleanSettings::UnaryOp(Value); })
159 Иначе
161   Возвращает DoBinaryOp<bool, bool>(OperationData, [Operation = Settings->Operation](const bool& Value1, const bool& Value2) -> bool { return PCGMetadataBooleanSettings::BinaryOp(Value1, Value2, Operation); })
```

<a id="sym-565708"></a>

## FPCGMetadataBooleanElement::DoOperation::__anon39062e430102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 157 · function

```
bool FPCGMetadataBooleanElement::DoOperation::__anon39062e430102(const bool& Value)
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — []
157 Возвращает PCGMetadataBooleanSettings::UnaryOp(Value)
```

<a id="sym-565709"></a>

## FPCGMetadataBooleanElement::DoOperation::__anon39062e430202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBooleanOpElement.cpp, строка 161 · function

```
bool FPCGMetadataBooleanElement::DoOperation::__anon39062e430202(const bool& Value1, const bool& Value2)
```

Лямбда AST · строки 161–161

```
161 Захват лямбды — [Operation = Settings->Operation]
161 Возвращает PCGMetadataBooleanSettings::BinaryOp(Value1, Value2, Operation)
```

<a id="sym-565710"></a>

## PCGMetadataBreakTransformSettings::GetTranslation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 11 · function

```
FVector PCGMetadataBreakTransformSettings::GetTranslation(const FTransform & Transform)
```

Возвращает результат Transform.GetTranslation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает Transform.GetTranslation()
```

<a id="sym-565711"></a>

## PCGMetadataBreakTransformSettings::GetScale

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 16 · function

```
FVector PCGMetadataBreakTransformSettings::GetScale(const FTransform & Transform)
```

Возвращает результат Transform.GetScale3D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает Transform.GetScale3D()
```

<a id="sym-565712"></a>

## PCGMetadataBreakTransformSettings::GetRotation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 21 · function

```
FQuat PCGMetadataBreakTransformSettings::GetRotation(const FTransform & Transform)
```

Возвращает результат Transform.GetRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает Transform.GetRotation()
```

<a id="sym-565713"></a>

## UPCGMetadataBreakTransformSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 27 · function

```
void UPCGMetadataBreakTransformSettings::PostLoad()
```

AST · строки 27–38

```
29 Вызывает Super::PostLoad()
31 Ветка препроцессора — #if WITH_EDITOR
32   Если (InputAttributeName_DEPRECATED != NAME_None)
34     Вызывает InputSource.SetAttributeName(InputAttributeName_DEPRECATED)
35     Записывает в InputAttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565714"></a>

## UPCGMetadataBreakTransformSettings::CanEditChange

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 41 · function

```
bool UPCGMetadataBreakTransformSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 41–57

```
43 Если (!InProperty || !UPCGSettings::CanEditChange(InProperty))
45   Возвращает false
48 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGMetadataBreakTransformSettings, InputSource))
50   Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
52     Возвращает Node->IsInputPinConnected(PCGPinConstants::DefaultInputLabel)
56 Возвращает false
```

<a id="sym-565715"></a>

## UPCGMetadataBreakTransformSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 60 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataBreakTransformSettings::GetInputSource(uint32 Index) const
```

AST · строки 60–63

```
62 Возвращает InputSource
```

<a id="sym-565716"></a>

## UPCGMetadataBreakTransformSettings::GetOutputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 65 · function

```
FName UPCGMetadataBreakTransformSettings::GetOutputPinLabel(uint32 Index) const
```

AST · строки 65–78

```
67 Выбор ветви — switch (Index)
69   Ветка 0
70     Возвращает PCGMetadataTransformConstants::Translation
71   Ветка 1
72     Возвращает PCGMetadataTransformConstants::Rotation
73   Ветка 2
74     Возвращает PCGMetadataTransformConstants::Scale
75   Ветка default
76     Возвращает NAME_None
```

<a id="sym-565717"></a>

## UPCGMetadataBreakTransformSettings::GetResultNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 80 · function

```
uint32 UPCGMetadataBreakTransformSettings::GetResultNum() const
```

AST · строки 80–83

```
82 Возвращает 3
```

<a id="sym-565718"></a>

## UPCGMetadataBreakTransformSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 85 · function

```
bool UPCGMetadataBreakTransformSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 85–89

```
87 Записывает в bHasSpecialRequirement значение false
88 Возвращает PCG::Private::IsOfTypes<FTransform>(TypeId)
```

<a id="sym-565719"></a>

## UPCGMetadataBreakTransformSettings::HasDifferentOutputTypes

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 91 · function

```
bool UPCGMetadataBreakTransformSettings::HasDifferentOutputTypes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-565720"></a>

## UPCGMetadataBreakTransformSettings::GetAllOutputTypes

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 96 · function

```
TArray<uint16> UPCGMetadataBreakTransformSettings::GetAllOutputTypes() const
```

AST · строки 96–99

```
98 Возвращает { (uint16)EPCGMetadataTypes::Vector, (uint16)EPCGMetadataTypes::Quaternion, (uint16)EPCGMetadataTypes::Vector }
```

<a id="sym-565721"></a>

## UPCGMetadataBreakTransformSettings::GetOutputAttributeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 101 · function

```
FName UPCGMetadataBreakTransformSettings::GetOutputAttributeName(FName BaseName,uint32 Index) const
```

AST · строки 101–111

```
103 Если (BaseName != NAME_None)
105   Возвращает FName(BaseName.ToString() + "." + GetOutputPinLabel(Index).ToString())
107 Иначе
109   Возвращает NAME_None
```

<a id="sym-565722"></a>

## UPCGMetadataBreakTransformSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 114 · function

```
FName UPCGMetadataBreakTransformSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "BreakTransformAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает TEXT("BreakTransformAttribute")
```

<a id="sym-565723"></a>

## UPCGMetadataBreakTransformSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 119 · function

```
FText UPCGMetadataBreakTransformSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataBreakTransformSettings", "NodeTitle", "Break Transform Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает NSLOCTEXT("PCGMetadataBreakTransformSettings", "NodeTitle", "Break Transform Attribute")
```

<a id="sym-565724"></a>

## UPCGMetadataBreakTransformSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 125 · function

```
FPCGElementPtr UPCGMetadataBreakTransformSettings::CreateElement() const
```

AST · строки 125–128

```
127 Возвращает MakeShared<FPCGMetadataBreakTransformElement>()
```

<a id="sym-565725"></a>

## FPCGMetadataBreakTransformElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakTransform.cpp, строка 130 · function

```
bool FPCGMetadataBreakTransformElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 130–141

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataBreakTransformElement::Execute)
134 Объявляет — const UPCGMetadataBreakTransformSettings* Settings = static_cast<const UPCGMetadataBreakTransformSettings*>(OperationData.Settings);
135 Вызывает check(Settings)
137 Возвращает DoUnaryOp<FTransform>(OperationData, PCGMetadataBreakTransformSettings::GetTranslation, PCGMetadataBreakTransformSettings::GetRotation, PCGMetadataBreakTransformSettings::GetScale)
```

<a id="sym-565726"></a>

## PCGMetadataBreakVectorSettings::GetFirstIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 12 · function

```
double PCGMetadataBreakVectorSettings::GetFirstIndex(const InType & Value)
```

AST · строки 12–15

```
14 Возвращает Value.X
```

<a id="sym-565727"></a>

## PCGMetadataBreakVectorSettings::GetFirstIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 18 · function

```
double PCGMetadataBreakVectorSettings::GetFirstIndex(const FRotator & Value)
```

AST · строки 18–21

```
20 Возвращает Value.Roll
```

<a id="sym-565728"></a>

## PCGMetadataBreakVectorSettings::GetSecondIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 24 · function

```
double PCGMetadataBreakVectorSettings::GetSecondIndex(const InType & Value)
```

AST · строки 24–27

```
26 Возвращает Value.Y
```

<a id="sym-565729"></a>

## PCGMetadataBreakVectorSettings::GetSecondIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 30 · function

```
double PCGMetadataBreakVectorSettings::GetSecondIndex(const FRotator & Value)
```

AST · строки 30–33

```
32 Возвращает Value.Pitch
```

<a id="sym-565730"></a>

## PCGMetadataBreakVectorSettings::GetThirdIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 36 · function

```
double PCGMetadataBreakVectorSettings::GetThirdIndex(const InType & Value)
```

AST · строки 36–39

```
38 Возвращает Value.Z
```

<a id="sym-565731"></a>

## PCGMetadataBreakVectorSettings::GetThirdIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 42 · function

```
double PCGMetadataBreakVectorSettings::GetThirdIndex(const FRotator & Value)
```

AST · строки 42–45

```
44 Возвращает Value.Yaw
```

<a id="sym-565732"></a>

## PCGMetadataBreakVectorSettings::GetThirdIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 48 · function

```
double PCGMetadataBreakVectorSettings::GetThirdIndex(const FVector2D & Value)
```

AST · строки 48–51

```
50 Возвращает 0.0
```

<a id="sym-565733"></a>

## PCGMetadataBreakVectorSettings::GetFourthIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 54 · function

```
double PCGMetadataBreakVectorSettings::GetFourthIndex(const InType & Value)
```

AST · строки 54–57

```
56 Возвращает 0.0
```

<a id="sym-565734"></a>

## PCGMetadataBreakVectorSettings::GetFourthIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 60 · function

```
double PCGMetadataBreakVectorSettings::GetFourthIndex(const FVector4 & Value)
```

AST · строки 60–63

```
62 Возвращает Value.W
```

<a id="sym-565735"></a>

## PCGMetadataBreakVectorSettings::IsValidType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 65 · function

```
bool PCGMetadataBreakVectorSettings::IsValidType(uint16 TypeId)
```

AST · строки 65–68

```
67 Возвращает PCG::Private::IsOfTypes<FVector2D, FVector, FVector4, FRotator>(TypeId)
```

<a id="sym-565736"></a>

## PCGMetadataBreakVectorSettings::IsValidType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 71 · function

```
bool PCGMetadataBreakVectorSettings::IsValidType()
```

Возвращает результат IsValidType с аргументами PCG::Private::MetadataTypes<T>::Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает IsValidType(PCG::Private::MetadataTypes<T>::Id)
```

<a id="sym-565737"></a>

## UPCGMetadataBreakVectorSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 77 · function

```
void UPCGMetadataBreakVectorSettings::PostLoad()
```

AST · строки 77–88

```
79 Вызывает Super::PostLoad()
81 Ветка препроцессора — #if WITH_EDITOR
82   Если (InputAttributeName_DEPRECATED != NAME_None)
84     Вызывает InputSource.SetAttributeName(InputAttributeName_DEPRECATED)
85     Записывает в InputAttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565738"></a>

## UPCGMetadataBreakVectorSettings::CanEditChange

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 91 · function

```
bool UPCGMetadataBreakVectorSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 91–107

```
93 Если (!InProperty || !UPCGSettings::CanEditChange(InProperty))
95   Возвращает false
98 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGMetadataBreakVectorSettings, InputSource))
100   Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
102     Возвращает Node->IsInputPinConnected(PCGPinConstants::DefaultInputLabel)
106 Возвращает false
```

<a id="sym-565739"></a>

## UPCGMetadataBreakVectorSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 110 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataBreakVectorSettings::GetInputSource(uint32 Index) const
```

AST · строки 110–113

```
112 Возвращает InputSource
```

<a id="sym-565740"></a>

## UPCGMetadataBreakVectorSettings::GetOutputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 115 · function

```
FName UPCGMetadataBreakVectorSettings::GetOutputPinLabel(uint32 Index) const
```

AST · строки 115–128

```
117 Выбор ветви — switch (Index)
119   Ветка 0
120     Возвращает PCGMetadataBreakVectorConstants::XLabel
121   Ветка 1
122     Возвращает PCGMetadataBreakVectorConstants::YLabel
123   Ветка 2
124     Возвращает PCGMetadataBreakVectorConstants::ZLabel
125   Ветка default
126     Возвращает PCGMetadataBreakVectorConstants::WLabel
```

<a id="sym-565741"></a>

## UPCGMetadataBreakVectorSettings::GetResultNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 130 · function

```
uint32 UPCGMetadataBreakVectorSettings::GetResultNum() const
```

AST · строки 130–133

```
132 Возвращает 4
```

<a id="sym-565742"></a>

## UPCGMetadataBreakVectorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 135 · function

```
bool UPCGMetadataBreakVectorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 135–139

```
137 Записывает в bHasSpecialRequirement значение false
138 Возвращает PCGMetadataBreakVectorSettings::IsValidType(TypeId)
```

<a id="sym-565743"></a>

## UPCGMetadataBreakVectorSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 141 · function

```
uint16 UPCGMetadataBreakVectorSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 141–144

```
143 Возвращает (uint16)EPCGMetadataTypes::Double
```

<a id="sym-565744"></a>

## UPCGMetadataBreakVectorSettings::GetOutputAttributeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 146 · function

```
FName UPCGMetadataBreakVectorSettings::GetOutputAttributeName(FName BaseName,uint32 Index) const
```

AST · строки 146–164

```
148 Если (BaseName == NAME_None)
150   Возвращает NAME_None
153 Выбор ветви — switch (Index)
155   Ветка 0
156     Возвращает FName(BaseName.ToString() + "." + PCGMetadataBreakVectorConstants::XLabel.ToString())
157   Ветка 1
158     Возвращает FName(BaseName.ToString() + "." + PCGMetadataBreakVectorConstants::YLabel.ToString())
159   Ветка 2
160     Возвращает FName(BaseName.ToString() + "." + PCGMetadataBreakVectorConstants::ZLabel.ToString())
161   Ветка default
162     Возвращает FName(BaseName.ToString() + "." + PCGMetadataBreakVectorConstants::WLabel.ToString())
```

<a id="sym-565745"></a>

## UPCGMetadataBreakVectorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 167 · function

```
FName UPCGMetadataBreakVectorSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "BreakVectorAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает TEXT("BreakVectorAttribute")
```

<a id="sym-565746"></a>

## UPCGMetadataBreakVectorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 172 · function

```
FText UPCGMetadataBreakVectorSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataBreakVectorSettings", "NodeTitle", "Break Vector Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает NSLOCTEXT("PCGMetadataBreakVectorSettings", "NodeTitle", "Break Vector Attribute")
```

<a id="sym-565747"></a>

## UPCGMetadataBreakVectorSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 178 · function

```
FPCGElementPtr UPCGMetadataBreakVectorSettings::CreateElement() const
```

AST · строки 178–181

```
180 Возвращает MakeShared<FPCGMetadataBreakVectorElement>()
```

<a id="sym-565748"></a>

## FPCGMetadataBreakVectorElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataBreakVector.cpp, строка 183 · function

```
bool FPCGMetadataBreakVectorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 183–208

```
185 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataBreakVectorElement::Execute)
187 Объявляет — const UPCGMetadataBreakVectorSettings* Settings = static_cast<const UPCGMetadataBreakVectorSettings*>(OperationData.Settings);
188 Вызывает check(Settings)
190 Объявляет — auto BreakFunc = [this, &OperationData]<typename AttributeType>(AttributeType) -> bool { if constexpr (!PCGMetadataBreakVectorSettings::IsValidType<AttributeType>()) { ensure(false); return true; } else { return DoUnaryOp<AttributeType>(OperationData, PCGMetadataBreakVectorSettings::GetFirstIndex<AttributeType>, PCGMetadataBreakVectorSettings::GetSecondIndex<AttributeType>, PCGMetadataBreakVectorSettings::GetThirdIndex<AttributeType>, PCGMetadataBreakVectorSettings::GetFourthIndex<AttributeType>); } };
207 Возвращает PCGMetadataAttribute::CallbackWithRightType(OperationData.MostComplexInputType, BreakFunc)
```

<a id="sym-565749"></a>

## PCGMetadataCompareSettings::ApplyCompare

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 13 · function

```
bool PCGMetadataCompareSettings::ApplyCompare(const T & Input1,const T & Input2,EPCGMetadataCompareOperation Operation,double Tolerance=UE_DOUBLE_SMALL_NUMBER)
```

AST · строки 13–58

```
15 Если (Operation == EPCGMetadataCompareOperation::Equal)
17   Если (PCG::Private::MetadataTraits<T>::IsFloatingPoint)
19     Возвращает PCG::Private::MetadataTraits<T>::Equal(Input1, Input2, Tolerance)
21   Иначе
23     Возвращает PCG::Private::MetadataTraits<T>::Equal(Input1, Input2)
26 Иначе
26   Если (Operation == EPCGMetadataCompareOperation::NotEqual)
28     Если (PCG::Private::MetadataTraits<T>::IsFloatingPoint)
30       Возвращает !PCG::Private::MetadataTraits<T>::Equal(Input1, Input2, Tolerance)
32     Иначе
34       Возвращает !PCG::Private::MetadataTraits<T>::Equal(Input1, Input2)
38 Если (PCG::Private::MetadataTraits<T>::CanCompare)
40   Выбор ветви — switch (Operation)
42     Ветка EPCGMetadataCompareOperation::Greater
43       Возвращает PCG::Private::MetadataTraits<T>::Greater(Input1, Input2)
44     Ветка EPCGMetadataCompareOperation::GreaterOrEqual
45       Возвращает PCG::Private::MetadataTraits<T>::GreaterOrEqual(Input1, Input2)
46     Ветка EPCGMetadataCompareOperation::Less
47       Возвращает PCG::Private::MetadataTraits<T>::Less(Input1, Input2)
48     Ветка EPCGMetadataCompareOperation::LessOrEqual
49       Возвращает PCG::Private::MetadataTraits<T>::LessOrEqual(Input1, Input2)
50     Ветка default
51       Возвращает false
54 Иначе
56   Возвращает false
```

<a id="sym-565750"></a>

## UPCGMetadataCompareSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 61 · function

```
void UPCGMetadataCompareSettings::PostLoad()
```

AST · строки 61–78

```
63 Вызывает Super::PostLoad()
65 Ветка препроцессора — #if WITH_EDITOR
66   Если (Input1AttributeName_DEPRECATED != NAME_None)
68     Вызывает InputSource1.SetAttributeName(Input1AttributeName_DEPRECATED)
69     Записывает в Input1AttributeName_DEPRECATED значение NAME_None
72   Если (Input2AttributeName_DEPRECATED != NAME_None)
74     Вызывает InputSource2.SetAttributeName(Input2AttributeName_DEPRECATED)
75     Записывает в Input2AttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565751"></a>

## UPCGMetadataCompareSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 80 · function

```
FName UPCGMetadataCompareSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 80–91

```
82 Выбор ветви — switch (Index)
84   Ветка 0
85     Возвращает PCGMetadataSettingsBaseConstants::DoubleInputFirstLabel
86   Ветка 1
87     Возвращает PCGMetadataSettingsBaseConstants::DoubleInputSecondLabel
88   Ветка default
89     Возвращает NAME_None
```

<a id="sym-565752"></a>

## UPCGMetadataCompareSettings::GetOperandNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 93 · function

```
uint32 UPCGMetadataCompareSettings::GetOperandNum() const
```

AST · строки 93–96

```
95 Возвращает 2
```

<a id="sym-565753"></a>

## UPCGMetadataCompareSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 98 · function

```
bool UPCGMetadataCompareSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 98–114

```
100 Записывает в bHasSpecialRequirement значение false
101 Если (Operation == EPCGMetadataCompareOperation::Equal || Operation == EPCGMetadataCompareOperation::NotEqual)
103   Возвращает PCG::Private::IsPCGType(TypeId)
105 Иначе
107   Объявляет — auto IsValid = [](auto Dummy) -> bool { return PCG::Private::MetadataTraits<decltype(Dummy)>::CanCompare; };
112   Возвращает PCGMetadataAttribute::CallbackWithRightType(TypeId, IsValid)
```

<a id="sym-565754"></a>

## UPCGMetadataCompareSettings::IsSupportedInputType::__anon06104c0a0102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 108 · function

```
bool UPCGMetadataCompareSettings::IsSupportedInputType::__anon06104c0a0102(auto Dummy)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — []
109 Возвращает PCG::Private::MetadataTraits<decltype(Dummy)>::CanCompare
```

<a id="sym-565755"></a>

## UPCGMetadataCompareSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 116 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataCompareSettings::GetInputSource(uint32 Index) const
```

AST · строки 116–127

```
118 Выбор ветви — switch (Index)
120   Ветка 0
121     Возвращает InputSource1
122   Ветка 1
123     Возвращает InputSource2
124   Ветка default
125     Возвращает FPCGAttributePropertyInputSelector()
```

<a id="sym-565756"></a>

## UPCGMetadataCompareSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 129 · function

```
uint16 UPCGMetadataCompareSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 129–132

```
131 Возвращает (uint16)EPCGMetadataTypes::Boolean
```

<a id="sym-565757"></a>

## UPCGMetadataCompareSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 134 · function

```
FString UPCGMetadataCompareSettings::GetAdditionalTitleInformation() const
```

AST · строки 134–144

```
136 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataCompareOperation>())
138   Возвращает FText::Format(NSLOCTEXT("PCGMetadataCompareSettings", "CompareWithOperation", "Compare: {0}"), EnumPtr->GetDisplayNameTextByValue(static_cast<int64>(Operation))).ToString()
140 Иначе
142   Возвращает FString()
```

<a id="sym-565758"></a>

## UPCGMetadataCompareSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 147 · function

```
FName UPCGMetadataCompareSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "AttributeCompareOp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает TEXT("AttributeCompareOp")
```

<a id="sym-565759"></a>

## UPCGMetadataCompareSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 152 · function

```
FText UPCGMetadataCompareSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataCompareSettings", "NodeTitle", "Attribute Compare Op". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает NSLOCTEXT("PCGMetadataCompareSettings", "NodeTitle", "Attribute Compare Op")
```

<a id="sym-565760"></a>

## UPCGMetadataCompareSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 157 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataCompareSettings::GetPreconfiguredInfo() const
```

AST · строки 157–160

```
159 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGMetadataCompareOperation>()
```

<a id="sym-565761"></a>

## UPCGMetadataCompareSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 163 · function

```
void UPCGMetadataCompareSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

AST · строки 163–172

```
165 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataCompareOperation>())
167   Если (EnumPtr->IsValidEnumValue(PreconfiguredInfo.PreconfiguredIndex))
169     Записывает в Operation значение EPCGMetadataCompareOperation(PreconfiguredInfo.PreconfiguredIndex)
```

<a id="sym-565762"></a>

## UPCGMetadataCompareSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 174 · function

```
FPCGElementPtr UPCGMetadataCompareSettings::CreateElement() const
```

AST · строки 174–177

```
176 Возвращает MakeShared<FPCGMetadataCompareElement>()
```

<a id="sym-565763"></a>

## FPCGMetadataCompareElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 179 · function

```
bool FPCGMetadataCompareElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 179–194

```
181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataCompareElement::Execute)
183 Объявляет — const UPCGMetadataCompareSettings* Settings = CastChecked<UPCGMetadataCompareSettings>(OperationData.Settings);
185 Объявляет — auto CompareFunc = [this, Operation = Settings->Operation, Tolerance = Settings->Tolerance, &OperationData]<typename AttributeType>(AttributeType) -> bool { return DoBinaryOp<AttributeType, AttributeType>(OperationData, [Operation, Tolerance](const AttributeType& Value1, const AttributeType& Value2) -> bool { return PCGMetadataCompareSettings::ApplyCompare(Value1, Value2, Operation, Tolerance); }); };
193 Возвращает PCGMetadataAttribute::CallbackWithRightType(OperationData.MostComplexInputType, CompareFunc)
```

<a id="sym-565764"></a>

## FPCGMetadataCompareElement::DoOperation::__anon06104c0a0202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataCompareOpElement.cpp, строка 188 · function

```
bool FPCGMetadataCompareElement::DoOperation::__anon06104c0a0202(const AttributeType& Value1, const AttributeType& Value2)
```

Лямбда AST · строки 188–190

```
188 Захват лямбды — [Operation, Tolerance]
189 Возвращает PCGMetadataCompareSettings::ApplyCompare(Value1, Value2, Operation, Tolerance)
```

<a id="sym-565765"></a>

## PCGMetadataElementCommon::DuplicateTaggedData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataElementCommon.cpp, строка 10 · function

```
void PCGMetadataElementCommon::DuplicateTaggedData(const FPCGTaggedData & InTaggedData,FPCGTaggedData & OutTaggedData,UPCGMetadata * & OutMetadata)
```

Передаёт управление DuplicateTaggedData с аргументами nullptr, InTaggedData, OutTaggedData, OutMetadata. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает DuplicateTaggedData(nullptr, InTaggedData, OutTaggedData, OutMetadata)
```

<a id="sym-565766"></a>

## PCGMetadataElementCommon::DuplicateTaggedData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataElementCommon.cpp, строка 15 · function

```
void PCGMetadataElementCommon::DuplicateTaggedData(FPCGContext * InContext,const FPCGTaggedData & InTaggedData,FPCGTaggedData & OutTaggedData,UPCGMetadata * & OutMetadata)
```

AST · строки 15–25

```
17 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataElementCommon::DuplicateTaggedData)
18 Если (InTaggedData.Data)
20   Объявляет — UPCGData* NewData = InTaggedData.Data->DuplicateData(InContext);
21   Вызывает check(NewData)
22   Записывает в OutTaggedData.Data значение NewData
23   Записывает в OutMetadata значение NewData->MutableMetadata()
```

<a id="sym-565767"></a>

## PCGMetadataElementCommon::CopyEntryToValueKeyMap

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataElementCommon.cpp, строка 27 · function

```
void PCGMetadataElementCommon::CopyEntryToValueKeyMap(const UPCGMetadata * MetadataToCopy,const FPCGMetadataAttributeBase * AttributeToCopy,FPCGMetadataAttributeBase * OutAttribute)
```

AST · строки 27–43

```
29 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PCGMetadataElementCommon::CopyEntryToValueKeyMap)
31 Если (!OutAttribute)
33   Вызывает UE_LOGF(LogPCG, Error, "Failed to create output attribute")
34   Завершает вызов без значения
37 Объявляет — const PCGMetadataEntryKey EntryKeyCount = MetadataToCopy->GetItemCountForChild();
38 Цикл — for (PCGMetadataEntryKey EntryKey = 0; EntryKey < EntryKeyCount; ++EntryKey)
40   Объявляет — const PCGMetadataValueKey ValueKey = AttributeToCopy->GetValueKey(EntryKey);
41   Вызывает OutAttribute->SetValueFromValueKey(EntryKey, ValueKey)
```

<a id="sym-565768"></a>

## PCGMetadataElementCommon::CopyFromAccessorToAccessor

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataElementCommon.cpp, строка 45 · function

```
bool PCGMetadataElementCommon::CopyFromAccessorToAccessor(FCopyFromAccessorToAccessorParams & Params)
```

AST · строки 45–82

```
47 Вызывает check(Params.InAccessor && Params.OutAccessor && Params.InKeys && Params.OutKeys)
49 Объявляет — int32 Count = 0;
50 Выбор ветви — switch (Params.IterationCount)
52   Ветка FCopyFromAccessorToAccessorParams::EIterationCount::In
53     Записывает в Count значение Params.InKeys->GetNum()
54     Выходит из ближайшего цикла или switch — break;
55   Ветка FCopyFromAccessorToAccessorParams::EIterationCount::Out
56     Записывает в Count значение Params.OutKeys->GetNum()
57     Выходит из ближайшего цикла или switch — break;
58   Ветка FCopyFromAccessorToAccessorParams::EIterationCount::Min
59     Записывает в Count значение FMath::Min(Params.InKeys->GetNum(), Params.OutKeys->GetNum())
60     Выходит из ближайшего цикла или switch — break;
61   Ветка FCopyFromAccessorToAccessorParams::EIterationCount::Max
62     Записывает в Count значение FMath::Max(Params.InKeys->GetNum(), Params.OutKeys->GetNum())
63     Выходит из ближайшего цикла или switch — break;
64   Ветка default
65     Вызывает checkNoEntry()
66     Возвращает false
69 Объявляет — const int32 NumberOfIterations = (Count + Params.ChunkSize - 1) / Params.ChunkSize;
71 Цикл — for (int32 i = 0; i < NumberOfIterations; ++i)
73   Объявляет — const int32 StartIndex = i * Params.ChunkSize;
74   Объявляет — const int32 Range = FMath::Min(Count - StartIndex, Params.ChunkSize);
75   Если (!Params.InAccessor->CopyTo(*Params.InKeys, *Params.OutAccessor, *Params.OutKeys, StartIndex, Range, Params.Flags))
77     Возвращает false
81 Возвращает true
```

<a id="sym-565769"></a>

## PCGMetadataMakeRotator::Helpers::GetAxisAlignedVector

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 18 · function

```
FVector PCGMetadataMakeRotator::Helpers::GetAxisAlignedVector(const FName PinLabel)
```

AST · строки 18–36

```
20 Если (PinLabel == PCGMetadataMakeRotatorConstants::XLabel || PinLabel == PCGMetadataMakeRotatorConstants::ForwardLabel)
22   Возвращает FVector::ForwardVector
24 Иначе
24   Если (PinLabel == PCGMetadataMakeRotatorConstants::YLabel || PinLabel == PCGMetadataMakeRotatorConstants::RightLabel)
26     Возвращает FVector::RightVector
28   Иначе
28     Если (PinLabel == PCGMetadataMakeRotatorConstants::ZLabel || PinLabel == PCGMetadataMakeRotatorConstants::UpLabel)
30       Возвращает FVector::UpVector
32     Иначе
34       Возвращает FVector::ZeroVector
```

<a id="sym-565770"></a>

## PCGMetadataMakeRotator::Helpers::GetAxisAlignedVectorString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 38 · function

```
FString PCGMetadataMakeRotator::Helpers::GetAxisAlignedVectorString(const FName PinLabel)
```

AST · строки 38–41

```
40 Возвращает PCG::Private::MetadataTraits<FVector>::ToString(GetAxisAlignedVector(PinLabel))
```

<a id="sym-565771"></a>

## UPCGMetadataMakeRotatorSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 44 · function

```
FName UPCGMetadataMakeRotatorSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 44–73

```
46 Выбор ветви — switch (Operation)
48   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromX
49     Возвращает PCGMetadataMakeRotatorConstants::XLabel
50   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromY
51     Возвращает PCGMetadataMakeRotatorConstants::YLabel
52   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZ
53     Возвращает PCGMetadataMakeRotatorConstants::ZLabel
54   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXY
55     Возвращает (Index == 0 ? PCGMetadataMakeRotatorConstants::XLabel : PCGMetadataMakeRotatorConstants::YLabel)
56   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYX
57     Возвращает (Index == 1 ? PCGMetadataMakeRotatorConstants::XLabel : PCGMetadataMakeRotatorConstants::YLabel)
58   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXZ
59     Возвращает (Index == 0 ? PCGMetadataMakeRotatorConstants::XLabel : PCGMetadataMakeRotatorConstants::ZLabel)
60   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZX
61     Возвращает (Index == 1 ? PCGMetadataMakeRotatorConstants::XLabel : PCGMetadataMakeRotatorConstants::ZLabel)
62   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYZ
63     Возвращает (Index == 0 ? PCGMetadataMakeRotatorConstants::YLabel : PCGMetadataMakeRotatorConstants::ZLabel)
64   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZY
65     Возвращает (Index == 1 ? PCGMetadataMakeRotatorConstants::YLabel : PCGMetadataMakeRotatorConstants::ZLabel)
66   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAxes
67     Возвращает (Index == 0 ? PCGMetadataMakeRotatorConstants::ForwardLabel : (Index == 1 ? PCGMetadataMakeRotatorConstants::RightLabel : PCGMetadataMakeRotatorConstants::UpLabel))
68   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAngles
69     Возвращает (Index == 0 ? PCGMetadataMakeRotatorConstants::RollLabel : (Index == 1 ? PCGMetadataMakeRotatorConstants::PitchLabel : PCGMetadataMakeRotatorConstants::YawLabel))
70   Ветка default
71     Возвращает NAME_None
```

<a id="sym-565772"></a>

## UPCGMetadataMakeRotatorSettings::GetOperandNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 75 · function

```
uint32 UPCGMetadataMakeRotatorSettings::GetOperandNum() const
```

AST · строки 75–95

```
77 Выбор ветви — switch (Operation)
79   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromX
80   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromY
81   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZ
82     Возвращает 1
83   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXY
84   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYX
85   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXZ
86   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZX
87   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYZ
88   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZY
89     Возвращает 2
90   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAxes
91   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAngles
92   Ветка default
93     Возвращает 3
```

<a id="sym-565773"></a>

## UPCGMetadataMakeRotatorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 97 · function

```
bool UPCGMetadataMakeRotatorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 97–108

```
99 Записывает в bHasSpecialRequirement значение false
100 Если (Operation == EPCGMetadataMakeRotatorOp::MakeRotFromAngles)
102   Возвращает PCG::Private::IsOfTypes<float, double, int32, int64>(TypeId)
104 Иначе
106   Возвращает PCG::Private::IsOfTypes<FVector, FVector2D, float, double, int32, int64>(TypeId)
```

<a id="sym-565774"></a>

## UPCGMetadataMakeRotatorSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 110 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataMakeRotatorSettings::GetInputSource(uint32 Index) const
```

AST · строки 110–123

```
112 Выбор ветви — switch (Index)
114   Ветка 0
115     Возвращает InputSource1
116   Ветка 1
117     Возвращает InputSource2
118   Ветка 2
119     Возвращает InputSource3
120   Ветка default
121     Возвращает FPCGAttributePropertyInputSelector()
```

<a id="sym-565775"></a>

## UPCGMetadataMakeRotatorSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 125 · function

```
uint16 UPCGMetadataMakeRotatorSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 125–128

```
127 Возвращает (uint16)EPCGMetadataTypes::Rotator
```

<a id="sym-565776"></a>

## UPCGMetadataMakeRotatorSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 131 · function

```
void UPCGMetadataMakeRotatorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 131–140

```
133 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
135 Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(UPCGMetadataMakeRotatorSettings, Operation))
138   Вызывает ResetDefaultValues()
```

<a id="sym-565777"></a>

## UPCGMetadataMakeRotatorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 142 · function

```
FName UPCGMetadataMakeRotatorSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "MakeRotatorAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает TEXT("MakeRotatorAttribute")
```

<a id="sym-565778"></a>

## UPCGMetadataMakeRotatorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 147 · function

```
FText UPCGMetadataMakeRotatorSettings::GetDefaultNodeTitle() const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Make Rotator Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает LOCTEXT("NodeTitle", "Make Rotator Attribute")
```

<a id="sym-565779"></a>

## UPCGMetadataMakeRotatorSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 152 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataMakeRotatorSettings::GetPreconfiguredInfo() const
```

AST · строки 152–155

```
154 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGMetadataMakeRotatorOp>()
```

<a id="sym-565780"></a>

## UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 157 · function

```
void UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST · строки 157–191

```
159 Вызывает Super::ApplyDeprecationBeforeUpdatePins(InOutNode, InputPins, OutputPins)
162 Если (InOutNode && Operation == EPCGMetadataMakeRotatorOp::MakeRotFromAngles && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGInlineConstantDefaultValues)
167   Объявляет — TArray<FName> PinLabels;
168   Вызывает PinLabels.Reserve(InputPins.Num())
171   Вызывает Algo::TransformIf(InputPins, PinLabels, /*Predicate=*/[](const UPCGPin* Pin) { return !Pin->IsConnected(); }, /*Trans=*/[](const UPCGPin* Pin) { return Pin->Properties.Label; })
182   Перебор — for (const FName Label : PinLabels)
184     Если (IsPinDefaultValueEnabled(Label))
186       Вызывает SetPinDefaultValueIsActivated(Label, /*bIsActivated=*/true, /*bDirtySettings=*/false)
187       Вызывает ConvertPinDefaultValueMetadataType(Label, EPCGMetadataTypes::Double)
```

<a id="sym-565781"></a>

## UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins::__anon0d4a08c30102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 173 · function

```
UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins::__anon0d4a08c30102(const UPCGPin* Pin)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — []
174 Возвращает !Pin->IsConnected()
```

<a id="sym-565782"></a>

## UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins::__anon0d4a08c30202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 177 · function

```
UPCGMetadataMakeRotatorSettings::ApplyDeprecationBeforeUpdatePins::__anon0d4a08c30202(const UPCGPin* Pin)
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Возвращает Pin->Properties.Label
```

<a id="sym-565783"></a>

## UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 193 · function

```
FString UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueString(FName PinLabel) const
```

AST · строки 193–214

```
195 Выбор ветви — switch (Operation)
197   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAxes
198   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromX
199   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromY
200   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZ
201   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXY
202   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYX
203   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXZ
204   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZX
205   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYZ
206   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZY
207     Возвращает PCGMetadataMakeRotator::Helpers::GetAxisAlignedVectorString(PinLabel)
208   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAngles
209     Возвращает PCG::Private::MetadataTraits<double>::ZeroValueString()
210   Ветка default
211     Вызывает checkNoEntry()
212     Возвращает FString()
```

<a id="sym-565784"></a>

## UPCGMetadataMakeRotatorSettings::CreateInitialDefaultValueAttribute

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 217 · function

```
bool UPCGMetadataMakeRotatorSettings::CreateInitialDefaultValueAttribute(const FName PinLabel,UPCGMetadata * OutMetadata) const
```

AST · строки 217–228

```
219 Если (Operation != EPCGMetadataMakeRotatorOp::MakeRotFromAngles)
221   Объявляет — const FVector Value = PCGMetadataMakeRotator::Helpers::GetAxisAlignedVector(PinLabel);
222   Возвращает nullptr != OutMetadata->CreateAttribute(NAME_None, Value, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false)
224 Иначе
226   Возвращает Super::CreateInitialDefaultValueAttribute(PinLabel, OutMetadata)
```

<a id="sym-565785"></a>

## UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 230 · function

```
EPCGMetadataTypes UPCGMetadataMakeRotatorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 230–251

```
232 Выбор ветви — switch (Operation)
234   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAxes
235   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromX
236   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromY
237   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZ
238   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXY
239   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYX
240   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXZ
241   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZX
242   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYZ
243   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZY
244     Возвращает EPCGMetadataTypes::Vector
245   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAngles
246     Возвращает EPCGMetadataTypes::Double
247   Ветка default
248     Вызывает checkNoEntry()
249     Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-565786"></a>

## UPCGMetadataMakeRotatorSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 253 · function

```
void UPCGMetadataMakeRotatorSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

AST · строки 253–262

```
255 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataMakeRotatorOp>())
257   Если (EnumPtr->IsValidEnumValue(PreconfiguredInfo.PreconfiguredIndex))
259     Записывает в Operation значение EPCGMetadataMakeRotatorOp(PreconfiguredInfo.PreconfiguredIndex)
```

<a id="sym-565787"></a>

## UPCGMetadataMakeRotatorSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 264 · function

```
FPCGElementPtr UPCGMetadataMakeRotatorSettings::CreateElement() const
```

AST · строки 264–267

```
266 Возвращает MakeShared<FPCGMetadataMakeRotatorElement>()
```

<a id="sym-565788"></a>

## FPCGMetadataMakeRotatorElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 269 · function

```
bool FPCGMetadataMakeRotatorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 269–309

```
271 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMakeRotatorElement::Execute)
273 Объявляет — const UPCGMetadataMakeRotatorSettings* Settings = CastChecked<UPCGMetadataMakeRotatorSettings>(OperationData.Settings);
275 Выбор ветви — switch (Settings->Operation)
277   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromX
278     Возвращает DoUnaryOp<FVector>(OperationData, [](const FVector& X) -> FRotator { return FRotationMatrix::MakeFromX(X).Rotator(); })
279   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromY
280     Возвращает DoUnaryOp<FVector>(OperationData, [](const FVector& Y) -> FRotator { return FRotationMatrix::MakeFromY(Y).Rotator(); })
281   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZ
282     Возвращает DoUnaryOp<FVector>(OperationData, [](const FVector& Z) -> FRotator { return FRotationMatrix::MakeFromZ(Z).Rotator(); })
283   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXY
284     Возвращает DoBinaryOp<FVector, FVector>(OperationData, [](const FVector& X, const FVector& Y) -> FRotator { return FRotationMatrix::MakeFromXY(X, Y).Rotator(); })
285   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYX
286     Возвращает DoBinaryOp<FVector, FVector>(OperationData, [](const FVector& Y, const FVector& X) -> FRotator { return FRotationMatrix::MakeFromYX(Y, X).Rotator(); })
287   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromXZ
288     Возвращает DoBinaryOp<FVector, FVector>(OperationData, [](const FVector& X, const FVector& Z) -> FRotator { return FRotationMatrix::MakeFromXZ(X, Z).Rotator(); })
289   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZX
290     Возвращает DoBinaryOp<FVector, FVector>(OperationData, [](const FVector& Z, const FVector& X) -> FRotator { return FRotationMatrix::MakeFromZX(Z, X).Rotator(); })
291   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromYZ
292     Возвращает DoBinaryOp<FVector, FVector>(OperationData, [](const FVector& Y, const FVector& Z) -> FRotator { return FRotationMatrix::MakeFromYZ(Y, Z).Rotator(); })
293   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromZY
294     Возвращает DoBinaryOp<FVector, FVector>(OperationData, [](const FVector& Z, const FVector& Y) -> FRotator { return FRotationMatrix::MakeFromZY(Z, Y).Rotator(); })
295   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAxes
296     Возвращает DoTernaryOp<FVector, FVector, FVector>(OperationData, [](const FVector& X, const FVector& Y, const FVector& Z) -> FRotator { return FMatrix(X.GetSafeNormal(), Y.GetSafeNormal(), Z.GetSafeNormal(), FVector::ZeroVector).Rotator(); })
300   Ветка EPCGMetadataMakeRotatorOp::MakeRotFromAngles
301     Возвращает DoTernaryOp<double, double, double>(OperationData, [](const double& Roll, const double& Pitch, const double& Yaw) -> FRotator { return FRotator{ Pitch, Yaw, Roll }; })
305   Ветка default
306     Вызывает ensure(false)
307     Возвращает true
```

<a id="sym-565789"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30302

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 278 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30302(const FVector& X)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — []
278 Возвращает FRotationMatrix::MakeFromX(X).Rotator()
```

<a id="sym-565790"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30402

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 280 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30402(const FVector& Y)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — []
280 Возвращает FRotationMatrix::MakeFromY(Y).Rotator()
```

<a id="sym-565791"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30502

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 282 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30502(const FVector& Z)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — []
282 Возвращает FRotationMatrix::MakeFromZ(Z).Rotator()
```

<a id="sym-565792"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30602

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 284 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30602(const FVector& X, const FVector& Y)
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — []
284 Возвращает FRotationMatrix::MakeFromXY(X, Y).Rotator()
```

<a id="sym-565793"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30702

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 286 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30702(const FVector& Y, const FVector& X)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — []
286 Возвращает FRotationMatrix::MakeFromYX(Y, X).Rotator()
```

<a id="sym-565794"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30802

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 288 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30802(const FVector& X, const FVector& Z)
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — []
288 Возвращает FRotationMatrix::MakeFromXZ(X, Z).Rotator()
```

<a id="sym-565795"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30902

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 290 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30902(const FVector& Z, const FVector& X)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — []
290 Возвращает FRotationMatrix::MakeFromZX(Z, X).Rotator()
```

<a id="sym-565796"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30a02

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 292 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30a02(const FVector& Y, const FVector& Z)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — []
292 Возвращает FRotationMatrix::MakeFromYZ(Y, Z).Rotator()
```

<a id="sym-565797"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30b02

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 294 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30b02(const FVector& Z, const FVector& Y)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает FRotationMatrix::MakeFromZY(Z, Y).Rotator()
```

<a id="sym-565798"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30c02

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 297 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30c02(const FVector& X, const FVector& Y, const FVector& Z)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает FMatrix(X.GetSafeNormal(), Y.GetSafeNormal(), Z.GetSafeNormal(), FVector::ZeroVector).Rotator()
```

<a id="sym-565799"></a>

## FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30d02

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeRotator.cpp, строка 302 · function

```
FRotator FPCGMetadataMakeRotatorElement::DoOperation::__anon0d4a08c30d02(const double& Roll, const double& Pitch, const double& Yaw)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — []
303 Возвращает FRotator{ Pitch, Yaw, Roll }
```

<a id="sym-565800"></a>

## PCGMetadataMakeTransformSettings::MakeTransform

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 16 · function

```
FTransform PCGMetadataMakeTransformSettings::MakeTransform(const VectorType & Translation,const FQuat & Rotation,const VectorType & Scale)
```

AST · строки 16–19

```
18 Возвращает FTransform(Rotation, FVector(Translation), FVector(Scale))
```

<a id="sym-565801"></a>

## PCGMetadataMakeTransformSettings::MakeTransform

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 22 · function

```
FTransform PCGMetadataMakeTransformSettings::MakeTransform(const FVector & Translation,const FQuat & Rotation,const FVector & Scale)
```

Возвращает результат FTransform с аргументами Rotation, Translation, Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает FTransform(Rotation, Translation, Scale)
```

<a id="sym-565802"></a>

## PCGMetadataMakeTransformSettings::MakeTransform

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 28 · function

```
FTransform PCGMetadataMakeTransformSettings::MakeTransform(const FVector2D & Translation,const FQuat & Rotation,const FVector2D & Scale)
```

AST · строки 28–31

```
30 Возвращает FTransform(Rotation, FVector(Translation, 0.0), FVector(Scale, 1.0))
```

<a id="sym-565803"></a>

## UPCGMetadataMakeTransformSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 34 · function

```
void UPCGMetadataMakeTransformSettings::PostLoad()
```

AST · строки 34–57

```
36 Вызывает Super::PostLoad()
38 Ветка препроцессора — #if WITH_EDITOR
39   Если (Input1AttributeName_DEPRECATED != NAME_None)
41     Вызывает InputSource1.SetAttributeName(Input1AttributeName_DEPRECATED)
42     Записывает в Input1AttributeName_DEPRECATED значение NAME_None
45   Если (Input2AttributeName_DEPRECATED != NAME_None)
47     Вызывает InputSource2.SetAttributeName(Input2AttributeName_DEPRECATED)
48     Записывает в Input2AttributeName_DEPRECATED значение NAME_None
51   Если (Input3AttributeName_DEPRECATED != NAME_None)
53     Вызывает InputSource3.SetAttributeName(Input3AttributeName_DEPRECATED)
54     Записывает в Input3AttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565804"></a>

## UPCGMetadataMakeTransformSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 59 · function

```
FName UPCGMetadataMakeTransformSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 59–72

```
61 Выбор ветви — switch (Index)
63   Ветка 0
64     Возвращает PCGMetadataTransformConstants::Translation
65   Ветка 1
66     Возвращает PCGMetadataTransformConstants::Rotation
67   Ветка 2
68     Возвращает PCGMetadataTransformConstants::Scale
69   Ветка default
70     Возвращает NAME_None
```

<a id="sym-565805"></a>

## UPCGMetadataMakeTransformSettings::GetOperandNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 74 · function

```
uint32 UPCGMetadataMakeTransformSettings::GetOperandNum() const
```

AST · строки 74–77

```
76 Возвращает 3
```

<a id="sym-565806"></a>

## UPCGMetadataMakeTransformSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 79 · function

```
bool UPCGMetadataMakeTransformSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 79–91

```
81 Если (InputIndex == 1)
83   Записывает в bHasSpecialRequirement значение true
84   Возвращает PCG::Private::IsOfTypes<FRotator, FQuat>(TypeId)
86 Иначе
88   Записывает в bHasSpecialRequirement значение false
89   Возвращает PCG::Private::IsOfTypes<FVector2D, FVector, FVector4, int32, int64, float , double>(TypeId)
```

<a id="sym-565807"></a>

## UPCGMetadataMakeTransformSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 93 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataMakeTransformSettings::GetInputSource(uint32 Index) const
```

AST · строки 93–106

```
95 Выбор ветви — switch (Index)
97   Ветка 0
98     Возвращает InputSource1
99   Ветка 1
100     Возвращает InputSource2
101   Ветка 2
102     Возвращает InputSource3
103   Ветка default
104     Возвращает FPCGAttributePropertyInputSelector()
```

<a id="sym-565808"></a>

## UPCGMetadataMakeTransformSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 108 · function

```
uint16 UPCGMetadataMakeTransformSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 108–111

```
110 Возвращает (uint16)EPCGMetadataTypes::Transform
```

<a id="sym-565809"></a>

## UPCGMetadataMakeTransformSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 114 · function

```
FName UPCGMetadataMakeTransformSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "MakeTransformAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает TEXT("MakeTransformAttribute")
```

<a id="sym-565810"></a>

## UPCGMetadataMakeTransformSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 119 · function

```
FText UPCGMetadataMakeTransformSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataMakeTransformSettings", "NodeTitle", "Make Transform Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает NSLOCTEXT("PCGMetadataMakeTransformSettings", "NodeTitle", "Make Transform Attribute")
```

<a id="sym-565811"></a>

## UPCGMetadataMakeTransformSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 124 · function

```
void UPCGMetadataMakeTransformSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST · строки 124–140

```
126 Вызывает Super::ApplyDeprecationBeforeUpdatePins(InOutNode, InputPins, OutputPins)
129 Если (this != GetClass()->GetDefaultObject() && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGInlineConstantDefaultValues)
132   Перебор — for (const UPCGPin* Pin : InputPins)
134     Если (IsPinDefaultValueEnabled(Pin->Properties.Label) && !Pin->IsConnected())
136       Вызывает SetPinDefaultValueIsActivated(Pin->Properties.Label, /*bIsActivated=*/true, /*bDirtySettings=*/false)
```

<a id="sym-565812"></a>

## UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 142 · function

```
FString UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueString(const FName PinLabel) const
```

AST · строки 142–163

```
144 Если (PinLabel == PCGMetadataTransformConstants::Translation)
147   Возвращает PCG::Private::MetadataTraits<FVector>::ZeroValueString()
149 Иначе
149   Если (PinLabel == PCGMetadataTransformConstants::Rotation)
152     Возвращает PCG::Private::MetadataTraits<FRotator>::ZeroValueString()
154   Иначе
154     Если (PinLabel == PCGMetadataTransformConstants::Scale)
157       Возвращает FVector::OneVector.ToString()
159     Иначе
161       Возвращает FString()
```

<a id="sym-565813"></a>

## UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 166 · function

```
EPCGMetadataTypes UPCGMetadataMakeTransformSettings::GetPinInitialDefaultValueType(const FName PinLabel) const
```

AST · строки 166–181

```
168 Если (PinLabel == PCGMetadataTransformConstants::Translation || PinLabel == PCGMetadataTransformConstants::Scale)
171   Возвращает EPCGMetadataTypes::Vector
173 Иначе
173   Если (PinLabel == PCGMetadataTransformConstants::Rotation)
175     Возвращает EPCGMetadataTypes::Rotator
177   Иначе
179     Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-565814"></a>

## UPCGMetadataMakeTransformSettings::CreateInitialDefaultValueAttribute

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 183 · function

```
bool UPCGMetadataMakeTransformSettings::CreateInitialDefaultValueAttribute(const FName PinLabel,UPCGMetadata * OutMetadata) const
```

AST · строки 183–193

```
185 Если (PinLabel == PCGMetadataTransformConstants::Scale)
187   Возвращает nullptr != OutMetadata->CreateAttribute(NAME_None, FVector::OneVector, /*bAllowsInterpolation=*/true, /*bOverrideParent=*/false)
189 Иначе
191   Возвращает Super::CreateInitialDefaultValueAttribute(PinLabel, OutMetadata)
```

<a id="sym-565815"></a>

## UPCGMetadataMakeTransformSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 195 · function

```
FPCGElementPtr UPCGMetadataMakeTransformSettings::CreateElement() const
```

AST · строки 195–198

```
197 Возвращает MakeShared<FPCGMetadataMakeTransformElement>()
```

<a id="sym-565816"></a>

## FPCGMetadataMakeTransformElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeTransform.cpp, строка 200 · function

```
bool FPCGMetadataMakeTransformElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 200–224

```
202 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMakeTransformElement::Execute)
204 Объявляет — const UPCGMetadataMakeTransformSettings* Settings = CastChecked<UPCGMetadataMakeTransformSettings>(OperationData.Settings);
206 Объявляет — auto TransformFunc = [this, &OperationData]<typename AttributeType>(AttributeType) -> bool { if constexpr (PCG::Private::IsOfTypes<AttributeType, FVector2D, FVector, FVector4>()) { return DoTernaryOp<AttributeType, FQuat, AttributeType>(OperationData, PCGMetadataMakeTransformSettings::MakeTransform<AttributeType>); } else if constexpr (PCG::Private::IsOfTypes<AttributeType, int32, int64, float, double>()) { return DoTernaryOp<FVector, FQuat, FVector>(OperationData, PCGMetadataMakeTransformSettings::MakeTransform<FVector>); } else { ensure(false); return true; } };
223 Возвращает PCGMetadataAttribute::CallbackWithRightType(OperationData.MostComplexInputType, TransformFunc)
```

<a id="sym-565817"></a>

## PCGMetadataMakeVectorSettings::MakeVector2

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 14 · function

```
FVector2D PCGMetadataMakeVectorSettings::MakeVector2(const double & X,const double & Y)
```

Возвращает результат FVector2D с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FVector2D(X, Y)
```

<a id="sym-565818"></a>

## PCGMetadataMakeVectorSettings::MakeVector3

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 19 · function

```
FVector PCGMetadataMakeVectorSettings::MakeVector3(const double & X,const double & Y,const double & Z)
```

Возвращает результат FVector с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FVector(X, Y, Z)
```

<a id="sym-565819"></a>

## PCGMetadataMakeVectorSettings::MakeVector3Vec2

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 24 · function

```
FVector PCGMetadataMakeVectorSettings::MakeVector3Vec2(const FVector2D & XY,const double & Z)
```

Возвращает результат FVector с аргументами XY, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FVector(XY, Z)
```

<a id="sym-565820"></a>

## PCGMetadataMakeVectorSettings::MakeVector4

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 29 · function

```
FVector4 PCGMetadataMakeVectorSettings::MakeVector4(const double & X,const double & Y,const double & Z,const double & W)
```

Возвращает результат FVector4 с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FVector4(X, Y, Z, W)
```

<a id="sym-565821"></a>

## PCGMetadataMakeVectorSettings::MakeVector4Vec2

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 34 · function

```
FVector4 PCGMetadataMakeVectorSettings::MakeVector4Vec2(const FVector2D & XY,const double & Z,const double W)
```

Возвращает результат FVector4 с аргументами XY.X, XY.Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FVector4(XY.X, XY.Y, Z, W)
```

<a id="sym-565822"></a>

## PCGMetadataMakeVectorSettings::MakeVector4TwoVec2

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 39 · function

```
FVector4 PCGMetadataMakeVectorSettings::MakeVector4TwoVec2(const FVector2D & XY,const FVector2D & ZW)
```

Возвращает результат FVector4 с аргументами XY, ZW. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FVector4(XY, ZW)
```

<a id="sym-565823"></a>

## PCGMetadataMakeVectorSettings::MakeVector4Vec3

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 44 · function

```
FVector4 PCGMetadataMakeVectorSettings::MakeVector4Vec3(const FVector & XYZ,const double & W)
```

Возвращает результат FVector4 с аргументами XYZ, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FVector4(XYZ, W)
```

<a id="sym-565824"></a>

## UPCGMetadataMakeVectorSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 50 · function

```
void UPCGMetadataMakeVectorSettings::PostLoad()
```

AST · строки 50–79

```
52 Вызывает Super::PostLoad()
54 Ветка препроцессора — #if WITH_EDITOR
55   Если (Input1AttributeName_DEPRECATED != NAME_None)
57     Вызывает InputSource1.SetAttributeName(Input1AttributeName_DEPRECATED)
58     Записывает в Input1AttributeName_DEPRECATED значение NAME_None
61   Если (Input2AttributeName_DEPRECATED != NAME_None)
63     Вызывает InputSource2.SetAttributeName(Input2AttributeName_DEPRECATED)
64     Записывает в Input2AttributeName_DEPRECATED значение NAME_None
67   Если (Input3AttributeName_DEPRECATED != NAME_None)
69     Вызывает InputSource3.SetAttributeName(Input3AttributeName_DEPRECATED)
70     Записывает в Input3AttributeName_DEPRECATED значение NAME_None
73   Если (Input4AttributeName_DEPRECATED != NAME_None)
75     Вызывает InputSource4.SetAttributeName(Input4AttributeName_DEPRECATED)
76     Записывает в Input4AttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565825"></a>

## UPCGMetadataMakeVectorSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 82 · function

```
void UPCGMetadataMakeVectorSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 82–93

```
84 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
86 Если (PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(UPCGMetadataMakeVectorSettings, MakeVector3Op) || PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(UPCGMetadataMakeVectorSettings, MakeVector4Op) || PropertyChangedEvent.Property->GetName() == GET_MEMBER_NAME_CHECKED(UPCGMetadataMakeVectorSettings, OutputType))
91   Вызывает ResetDefaultValues()
```

<a id="sym-565826"></a>

## UPCGMetadataMakeVectorSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 96 · function

```
FName UPCGMetadataMakeVectorSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 96–139

```
98 Объявляет — static const FName DefaultNames[4] = { PCGMetadataMakeVectorConstants::XLabel, PCGMetadataMakeVectorConstants::YLabel, PCGMetadataMakeVectorConstants::ZLabel, PCGMetadataMakeVectorConstants::WLabel };
105 Если (OutputType == EPCGMetadataTypes::Vector2)
107   Возвращает DefaultNames[Index]
109 Иначе
109   Если (OutputType == EPCGMetadataTypes::Vector)
111     Если (MakeVector3Op == EPCGMetadataMakeVector3::ThreeValues)
113       Возвращает DefaultNames[Index]
115     Иначе
117       Возвращает Index == 0 ? PCGMetadataMakeVectorConstants::XYLabel : PCGMetadataMakeVectorConstants::ZLabel
120   Иначе
122     Если (MakeVector4Op == EPCGMetadataMakeVector4::FourValues)
124       Возвращает DefaultNames[Index]
126     Иначе
126       Если (MakeVector4Op == EPCGMetadataMakeVector4::Vector2AndTwoValues)
128         Возвращает Index == 0 ? PCGMetadataMakeVectorConstants::XYLabel : (Index == 1 ? PCGMetadataMakeVectorConstants::ZLabel : PCGMetadataMakeVectorConstants::WLabel)
130       Иначе
130         Если (MakeVector4Op == EPCGMetadataMakeVector4::TwoVector2)
132           Возвращает Index == 0 ? PCGMetadataMakeVectorConstants::XYLabel : PCGMetadataMakeVectorConstants::ZWLabel
134         Иначе
136           Возвращает Index == 0 ? PCGMetadataMakeVectorConstants::XYZLabel : PCGMetadataMakeVectorConstants::WLabel
```

<a id="sym-565827"></a>

## UPCGMetadataMakeVectorSettings::GetOperandNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 141 · function

```
uint32 UPCGMetadataMakeVectorSettings::GetOperandNum() const
```

AST · строки 141–159

```
143 Если (OutputType == EPCGMetadataTypes::Vector2 || (OutputType == EPCGMetadataTypes::Vector && MakeVector3Op == EPCGMetadataMakeVector3::Vector2AndValue) || (OutputType == EPCGMetadataTypes::Vector4 && (MakeVector4Op == EPCGMetadataMakeVector4::TwoVector2 || MakeVector4Op == EPCGMetadataMakeVector4::Vector3AndValue)))
148   Возвращает 2
150 Иначе
150   Если (OutputType == EPCGMetadataTypes::Vector || (OutputType == EPCGMetadataTypes::Vector4 && MakeVector4Op == EPCGMetadataMakeVector4::Vector2AndTwoValues))
153     Возвращает 3
155   Иначе
157     Возвращает 4
```

<a id="sym-565828"></a>

## UPCGMetadataMakeVectorSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 161 · function

```
bool UPCGMetadataMakeVectorSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 161–179

```
164 Записывает в bHasSpecialRequirement значение false
165 Объявляет — FName Label = GetInputPinLabel(InputIndex);
167 Если (Label == PCGMetadataMakeVectorConstants::XYZLabel)
169   Возвращает PCG::Private::IsOfTypes<FVector, FVector2D, float, double, int32, int64>(TypeId)
171 Иначе
171   Если (Label == PCGMetadataMakeVectorConstants::XYLabel || Label == PCGMetadataMakeVectorConstants::ZWLabel)
173     Возвращает PCG::Private::IsOfTypes<FVector2D, float, double, int32, int64>(TypeId)
175   Иначе
177     Возвращает PCG::Private::IsOfTypes<float, double, int32, int64>(TypeId)
```

<a id="sym-565829"></a>

## UPCGMetadataMakeVectorSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 181 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataMakeVectorSettings::GetInputSource(uint32 Index) const
```

AST · строки 181–196

```
183 Выбор ветви — switch (Index)
185   Ветка 0
186     Возвращает InputSource1
187   Ветка 1
188     Возвращает InputSource2
189   Ветка 2
190     Возвращает InputSource3
191   Ветка 3
192     Возвращает InputSource4
193   Ветка default
194     Возвращает FPCGAttributePropertyInputSelector()
```

<a id="sym-565830"></a>

## UPCGMetadataMakeVectorSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 198 · function

```
uint16 UPCGMetadataMakeVectorSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 198–201

```
200 Возвращает (uint16)OutputType
```

<a id="sym-565831"></a>

## UPCGMetadataMakeVectorSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 204 · function

```
FName UPCGMetadataMakeVectorSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "MakeVectorAttribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает TEXT("MakeVectorAttribute")
```

<a id="sym-565832"></a>

## UPCGMetadataMakeVectorSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 209 · function

```
FText UPCGMetadataMakeVectorSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataMakeVectorSettings", "NodeTitle", "Make Vector Attribute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает NSLOCTEXT("PCGMetadataMakeVectorSettings", "NodeTitle", "Make Vector Attribute")
```

<a id="sym-565833"></a>

## UPCGMetadataMakeVectorSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 214 · function

```
void UPCGMetadataMakeVectorSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST · строки 214–229

```
216 Вызывает Super::ApplyDeprecationBeforeUpdatePins(InOutNode, InputPins, OutputPins)
219 Если (InOutNode && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGInlineConstantDefaultValues)
221   Перебор — for (const UPCGPin* Pin : InputPins)
223     Если (IsPinDefaultValueEnabled(Pin->Properties.Label) && !Pin->IsConnected())
225       Вызывает SetPinDefaultValueIsActivated(Pin->Properties.Label, /*bIsActivated=*/true, /*bDirtySettings=*/false)
```

<a id="sym-565834"></a>

## UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 231 · function

```
FString UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueString(const FName PinLabel) const
```

AST · строки 231–245

```
233 Если (PinLabel == PCGMetadataMakeVectorConstants::XYZLabel)
235   Возвращает PCG::Private::MetadataTraits<FVector>::ZeroValueString()
237 Иначе
237   Если (PinLabel == PCGMetadataMakeVectorConstants::XYLabel || PinLabel == PCGMetadataMakeVectorConstants::ZWLabel)
239     Возвращает PCG::Private::MetadataTraits<FVector2D>::ZeroValueString()
241   Иначе
243     Возвращает PCG::Private::MetadataTraits<double>::ZeroValueString()
```

<a id="sym-565835"></a>

## UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 248 · function

```
EPCGMetadataTypes UPCGMetadataMakeVectorSettings::GetPinInitialDefaultValueType(FName PinLabel) const
```

AST · строки 248–262

```
250 Если (PinLabel == PCGMetadataMakeVectorConstants::XYZLabel)
252   Возвращает EPCGMetadataTypes::Vector
254 Иначе
254   Если (PinLabel == PCGMetadataMakeVectorConstants::XYLabel || PinLabel == PCGMetadataMakeVectorConstants::ZWLabel)
256     Возвращает EPCGMetadataTypes::Vector2
258   Иначе
260     Возвращает EPCGMetadataTypes::Double
```

<a id="sym-565836"></a>

## UPCGMetadataMakeVectorSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 264 · function

```
FPCGElementPtr UPCGMetadataMakeVectorSettings::CreateElement() const
```

AST · строки 264–267

```
266 Возвращает MakeShared<FPCGMetadataMakeVectorElement>()
```

<a id="sym-565837"></a>

## FPCGMetadataMakeVectorElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMakeVector.cpp, строка 269 · function

```
bool FPCGMetadataMakeVectorElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 269–307

```
271 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMakeVectorElement::Execute)
273 Объявляет — const UPCGMetadataMakeVectorSettings* Settings = CastChecked<UPCGMetadataMakeVectorSettings>(OperationData.Settings);
275 Если (Settings->OutputType == EPCGMetadataTypes::Vector2)
277   Возвращает DoBinaryOp<double, double>(OperationData, PCGMetadataMakeVectorSettings::MakeVector2)
279 Иначе
279   Если (Settings->OutputType == EPCGMetadataTypes::Vector)
281     Если (Settings->MakeVector3Op == EPCGMetadataMakeVector3::ThreeValues)
283       Возвращает DoTernaryOp<double, double, double>(OperationData, PCGMetadataMakeVectorSettings::MakeVector3)
285     Иначе
287       Возвращает DoBinaryOp<FVector2D, double>(OperationData, PCGMetadataMakeVectorSettings::MakeVector3Vec2)
290   Иначе
292     Выбор ветви — switch (Settings->MakeVector4Op)
294       Ветка EPCGMetadataMakeVector4::FourValues
295         Возвращает DoQuaternaryOp<double, double, double, double>(OperationData, PCGMetadataMakeVectorSettings::MakeVector4)
296       Ветка EPCGMetadataMakeVector4::TwoVector2
297         Возвращает DoBinaryOp<FVector2D, FVector2D>(OperationData, PCGMetadataMakeVectorSettings::MakeVector4TwoVec2)
298       Ветка EPCGMetadataMakeVector4::Vector2AndTwoValues
299         Возвращает DoTernaryOp<FVector2D, double, double>(OperationData, PCGMetadataMakeVectorSettings::MakeVector4Vec2)
300       Ветка EPCGMetadataMakeVector4::Vector3AndValue
301         Возвращает DoBinaryOp<FVector, double>(OperationData, PCGMetadataMakeVectorSettings::MakeVector4Vec3)
302       Ветка default
303         Вызывает ensure(false)
304         Возвращает true
```

<a id="sym-565838"></a>

## PCGMetadataMaths::Sign

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 9 · function

```
T PCGMetadataMaths::Sign(const T & Value)
```

AST · строки 9–13

```
11 Объявляет — double Temp(Value);
12 Возвращает Temp > 0.0 ? static_cast<T>(1) : (Temp < 0.0 ? static_cast<T>(-1) : static_cast<T>(0))
```

<a id="sym-565839"></a>

## PCGMetadataMaths::Sign

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 16 · function

```
FVector2D PCGMetadataMaths::Sign(const FVector2D & Value)
```

AST · строки 16–19

```
18 Возвращает FVector2D(Sign(Value.X), Sign(Value.Y))
```

<a id="sym-565840"></a>

## PCGMetadataMaths::Sign

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 22 · function

```
FVector PCGMetadataMaths::Sign(const FVector & Value)
```

AST · строки 22–25

```
24 Возвращает FVector(Sign(Value.X), Sign(Value.Y), Sign(Value.Z))
```

<a id="sym-565841"></a>

## PCGMetadataMaths::Sign

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 28 · function

```
FVector4 PCGMetadataMaths::Sign(const FVector4 & Value)
```

AST · строки 28–31

```
30 Возвращает FVector4(Sign(Value.X), Sign(Value.Y), Sign(Value.Z), Sign(Value.W))
```

<a id="sym-565842"></a>

## PCGMetadataMaths::Frac

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 37 · function

```
T PCGMetadataMaths::Frac(const T & Value)
```

AST · строки 37–40

```
39 Возвращает static_cast<T>(FMath::Frac(static_cast<double>(Value)))
```

<a id="sym-565843"></a>

## PCGMetadataMaths::Frac

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 43 · function

```
FVector2D PCGMetadataMaths::Frac(const FVector2D & Value)
```

AST · строки 43–46

```
45 Возвращает FVector2D(Frac(Value.X), Frac(Value.Y))
```

<a id="sym-565844"></a>

## PCGMetadataMaths::Frac

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 49 · function

```
FVector PCGMetadataMaths::Frac(const FVector & Value)
```

AST · строки 49–52

```
51 Возвращает FVector(Frac(Value.X), Frac(Value.Y), Frac(Value.Z))
```

<a id="sym-565845"></a>

## PCGMetadataMaths::Frac

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 55 · function

```
FVector4 PCGMetadataMaths::Frac(const FVector4 & Value)
```

AST · строки 55–58

```
57 Возвращает FVector4(Frac(Value.X), Frac(Value.Y), Frac(Value.Z), Frac(Value.W))
```

<a id="sym-565846"></a>

## PCGMetadataMaths::Truncate

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 64 · function

```
T PCGMetadataMaths::Truncate(const T & Value)
```

AST · строки 64–67

```
66 Возвращает static_cast<T>(FMath::TruncToDouble(static_cast<double>(Value)))
```

<a id="sym-565847"></a>

## PCGMetadataMaths::Truncate

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 70 · function

```
FVector2D PCGMetadataMaths::Truncate(const FVector2D & Value)
```

AST · строки 70–73

```
72 Возвращает FVector2D(Truncate(Value.X), Truncate(Value.Y))
```

<a id="sym-565848"></a>

## PCGMetadataMaths::Truncate

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 76 · function

```
FVector PCGMetadataMaths::Truncate(const FVector & Value)
```

AST · строки 76–79

```
78 Возвращает FVector(Truncate(Value.X), Truncate(Value.Y), Truncate(Value.Z))
```

<a id="sym-565849"></a>

## PCGMetadataMaths::Truncate

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 82 · function

```
FVector4 PCGMetadataMaths::Truncate(const FVector4 & Value)
```

AST · строки 82–85

```
84 Возвращает FVector4(Truncate(Value.X), Truncate(Value.Y), Truncate(Value.Z), Truncate(Value.W))
```

<a id="sym-565850"></a>

## PCGMetadataMaths::Round

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 91 · function

```
T PCGMetadataMaths::Round(const T & Value)
```

AST · строки 91–94

```
93 Возвращает static_cast<T>(FMath::RoundToDouble(static_cast<double>(Value)))
```

<a id="sym-565851"></a>

## PCGMetadataMaths::Round

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 97 · function

```
FVector2D PCGMetadataMaths::Round(const FVector2D & Value)
```

AST · строки 97–100

```
99 Возвращает FVector2D(Round(Value.X), Round(Value.Y))
```

<a id="sym-565852"></a>

## PCGMetadataMaths::Round

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 103 · function

```
FVector PCGMetadataMaths::Round(const FVector & Value)
```

AST · строки 103–106

```
105 Возвращает FVector(Round(Value.X), Round(Value.Y), Round(Value.Z))
```

<a id="sym-565853"></a>

## PCGMetadataMaths::Round

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 109 · function

```
FVector4 PCGMetadataMaths::Round(const FVector4 & Value)
```

AST · строки 109–112

```
111 Возвращает FVector4(Round(Value.X), Round(Value.Y), Round(Value.Z), Round(Value.W))
```

<a id="sym-565854"></a>

## PCGMetadataMaths::Floor

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 118 · function

```
T PCGMetadataMaths::Floor(const T & Value)
```

AST · строки 118–121

```
120 Возвращает static_cast<T>(FMath::FloorToDouble(static_cast<double>(Value)))
```

<a id="sym-565855"></a>

## PCGMetadataMaths::Floor

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 124 · function

```
FVector2D PCGMetadataMaths::Floor(const FVector2D & Value)
```

AST · строки 124–127

```
126 Возвращает FVector2D(Floor(Value.X), Floor(Value.Y))
```

<a id="sym-565856"></a>

## PCGMetadataMaths::Floor

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 130 · function

```
FVector PCGMetadataMaths::Floor(const FVector & Value)
```

AST · строки 130–133

```
132 Возвращает FVector(Floor(Value.X), Floor(Value.Y), Floor(Value.Z))
```

<a id="sym-565857"></a>

## PCGMetadataMaths::Floor

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 136 · function

```
FVector4 PCGMetadataMaths::Floor(const FVector4 & Value)
```

AST · строки 136–139

```
138 Возвращает FVector4(Floor(Value.X), Floor(Value.Y), Floor(Value.Z), Floor(Value.W))
```

<a id="sym-565858"></a>

## PCGMetadataMaths::Ceil

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 145 · function

```
T PCGMetadataMaths::Ceil(const T & Value)
```

AST · строки 145–148

```
147 Возвращает static_cast<T>(FMath::CeilToDouble(static_cast<double>(Value)))
```

<a id="sym-565859"></a>

## PCGMetadataMaths::Ceil

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 151 · function

```
FVector2D PCGMetadataMaths::Ceil(const FVector2D & Value)
```

AST · строки 151–154

```
153 Возвращает FVector2D(Ceil(Value.X), Ceil(Value.Y))
```

<a id="sym-565860"></a>

## PCGMetadataMaths::Ceil

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 157 · function

```
FVector PCGMetadataMaths::Ceil(const FVector & Value)
```

AST · строки 157–160

```
159 Возвращает FVector(Ceil(Value.X), Ceil(Value.Y), Ceil(Value.Z))
```

<a id="sym-565861"></a>

## PCGMetadataMaths::Ceil

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 163 · function

```
FVector4 PCGMetadataMaths::Ceil(const FVector4 & Value)
```

AST · строки 163–166

```
165 Возвращает FVector4(Ceil(Value.X), Ceil(Value.Y), Ceil(Value.Z), Ceil(Value.W))
```

<a id="sym-565862"></a>

## PCGMetadataMaths::Sqrt

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 172 · function

```
T PCGMetadataMaths::Sqrt(const T & Value)
```

AST · строки 172–175

```
174 Возвращает static_cast<T>(FMath::Sqrt(static_cast<double>(Value)))
```

<a id="sym-565863"></a>

## PCGMetadataMaths::Sqrt

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 178 · function

```
FVector2D PCGMetadataMaths::Sqrt(const FVector2D & Value)
```

AST · строки 178–181

```
180 Возвращает FVector2D(Sqrt(Value.X), Sqrt(Value.Y))
```

<a id="sym-565864"></a>

## PCGMetadataMaths::Sqrt

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 184 · function

```
FVector PCGMetadataMaths::Sqrt(const FVector & Value)
```

AST · строки 184–187

```
186 Возвращает FVector(Sqrt(Value.X), Sqrt(Value.Y), Sqrt(Value.Z))
```

<a id="sym-565865"></a>

## PCGMetadataMaths::Sqrt

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 190 · function

```
FVector4 PCGMetadataMaths::Sqrt(const FVector4 & Value)
```

AST · строки 190–193

```
192 Возвращает FVector4(Sqrt(Value.X), Sqrt(Value.Y), Sqrt(Value.Z), Sqrt(Value.W))
```

<a id="sym-565866"></a>

## PCGMetadataMaths::Abs

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 199 · function

```
T PCGMetadataMaths::Abs(const T & Value)
```

Возвращает результат FMath::Abs с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает FMath::Abs(Value)
```

<a id="sym-565867"></a>

## PCGMetadataMaths::Abs

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 205 · function

```
FVector2D PCGMetadataMaths::Abs(const FVector2D & Value)
```

Возвращает результат Value.GetAbs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает Value.GetAbs()
```

<a id="sym-565868"></a>

## PCGMetadataMaths::Abs

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 211 · function

```
FVector PCGMetadataMaths::Abs(const FVector & Value)
```

Возвращает результат Value.GetAbs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Value.GetAbs()
```

<a id="sym-565869"></a>

## PCGMetadataMaths::Abs

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 217 · function

```
FVector4 PCGMetadataMaths::Abs(const FVector4 & Value)
```

AST · строки 217–220

```
219 Возвращает FVector4(FMath::Abs(Value.X), FMath::Abs(Value.Y), FMath::Abs(Value.Z), FMath::Abs(Value.W))
```

<a id="sym-565870"></a>

## PCGMetadataMaths::Max

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 226 · function

```
T PCGMetadataMaths::Max(const T & Value1,const T & Value2)
```

Возвращает результат FMath::Max с аргументами Value1, Value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает FMath::Max(Value1, Value2)
```

<a id="sym-565871"></a>

## PCGMetadataMaths::Max

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 232 · function

```
FVector2D PCGMetadataMaths::Max(const FVector2D & Value1,const FVector2D & Value2)
```

Возвращает результат FVector2D::Max с аргументами Value1, Value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FVector2D::Max(Value1, Value2)
```

<a id="sym-565872"></a>

## PCGMetadataMaths::Max

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 238 · function

```
FVector PCGMetadataMaths::Max(const FVector & Value1,const FVector & Value2)
```

Возвращает результат FVector::Max с аргументами Value1, Value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает FVector::Max(Value1, Value2)
```

<a id="sym-565873"></a>

## PCGMetadataMaths::Max

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 244 · function

```
FVector4 PCGMetadataMaths::Max(const FVector4 & Value1,const FVector4 & Value2)
```

AST · строки 244–247

```
246 Возвращает FVector4(FMath::Max(Value1.X, Value2.X), FMath::Max(Value1.Y, Value2.Y), FMath::Max(Value1.Z, Value2.Z), FMath::Max(Value1.W, Value2.W))
```

<a id="sym-565874"></a>

## PCGMetadataMaths::Min

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 253 · function

```
T PCGMetadataMaths::Min(const T & Value1,const T & Value2)
```

Возвращает результат FMath::Min с аргументами Value1, Value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает FMath::Min(Value1, Value2)
```

<a id="sym-565875"></a>

## PCGMetadataMaths::Min

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 259 · function

```
FVector2D PCGMetadataMaths::Min(const FVector2D & Value1,const FVector2D & Value2)
```

Возвращает результат FVector2D::Min с аргументами Value1, Value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает FVector2D::Min(Value1, Value2)
```

<a id="sym-565876"></a>

## PCGMetadataMaths::Min

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 265 · function

```
FVector PCGMetadataMaths::Min(const FVector & Value1,const FVector & Value2)
```

Возвращает результат FVector::Min с аргументами Value1, Value2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает FVector::Min(Value1, Value2)
```

<a id="sym-565877"></a>

## PCGMetadataMaths::Min

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 271 · function

```
FVector4 PCGMetadataMaths::Min(const FVector4 & Value1,const FVector4 & Value2)
```

AST · строки 271–274

```
273 Возвращает FVector4(FMath::Min(Value1.X, Value2.X), FMath::Min(Value1.Y, Value2.Y), FMath::Min(Value1.Z, Value2.Z), FMath::Min(Value1.W, Value2.W))
```

<a id="sym-565878"></a>

## PCGMetadataMaths::Pow

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 280 · function

```
T PCGMetadataMaths::Pow(const T & Value,const T & Power)
```

AST · строки 280–283

```
282 Возвращает static_cast<T>(FMath::Pow(static_cast<double>(Value), static_cast<double>(Power)))
```

<a id="sym-565879"></a>

## PCGMetadataMaths::Pow

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 286 · function

```
FVector2D PCGMetadataMaths::Pow(const FVector2D & Value,const FVector2D & Power)
```

AST · строки 286–289

```
288 Возвращает FVector2D(FMath::Pow(Value.X, Power.X), FMath::Pow(Value.Y, Power.Y))
```

<a id="sym-565880"></a>

## PCGMetadataMaths::Pow

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 292 · function

```
FVector PCGMetadataMaths::Pow(const FVector & Value,const FVector & Power)
```

AST · строки 292–295

```
294 Возвращает FVector(FMath::Pow(Value.X, Power.X), FMath::Pow(Value.Y, Power.Y), FMath::Pow(Value.Z, Power.Z))
```

<a id="sym-565881"></a>

## PCGMetadataMaths::Pow

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 298 · function

```
FVector4 PCGMetadataMaths::Pow(const FVector4 & Value,const FVector4 & Power)
```

AST · строки 298–301

```
300 Возвращает FVector4(FMath::Pow(Value.X, Power.X), FMath::Pow(Value.Y, Power.Y), FMath::Pow(Value.Z, Power.Z), FMath::Pow(Value.W, Power.W))
```

<a id="sym-565882"></a>

## PCGMetadataMaths::Clamp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 307 · function

```
T PCGMetadataMaths::Clamp(const T & Value,const T & MinValue,const T & MaxValue)
```

Возвращает результат FMath::Clamp с аргументами Value, MinValue, MaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает FMath::Clamp(Value, MinValue, MaxValue)
```

<a id="sym-565883"></a>

## PCGMetadataMaths::Clamp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 313 · function

```
FVector2D PCGMetadataMaths::Clamp(const FVector2D & Value,const FVector2D & MinValue,const FVector2D & MaxValue)
```

AST · строки 313–316

```
315 Возвращает FVector2D(Clamp(Value.X, MinValue.X, MaxValue.X), Clamp(Value.Y, MinValue.Y, MaxValue.Y))
```

<a id="sym-565884"></a>

## PCGMetadataMaths::Clamp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 319 · function

```
FVector PCGMetadataMaths::Clamp(const FVector & Value,const FVector & MinValue,const FVector & MaxValue)
```

Возвращает результат Value.BoundToBox с аргументами MinValue, MaxValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает Value.BoundToBox(MinValue, MaxValue)
```

<a id="sym-565885"></a>

## PCGMetadataMaths::Clamp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 325 · function

```
FVector4 PCGMetadataMaths::Clamp(const FVector4 & Value,const FVector4 & MinValue,const FVector4 & MaxValue)
```

AST · строки 325–332

```
327 Возвращает FVector4( Clamp(Value.X, MinValue.X, MaxValue.X), Clamp(Value.Y, MinValue.Y, MaxValue.Y), Clamp(Value.Z, MinValue.Z, MaxValue.Z), Clamp(Value.W, MinValue.W, MaxValue.W))
```

<a id="sym-565886"></a>

## PCGMetadataMaths::Lerp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 338 · function

```
T PCGMetadataMaths::Lerp(const T & Value1,const T & Value2,const U & Ratio)
```

AST · строки 338–341

```
340 Возвращает static_cast<T>(FMath::Lerp(Value1, Value2, Ratio))
```

<a id="sym-565887"></a>

## PCGMetadataMaths::Lerp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 344 · function

```
FVector2D PCGMetadataMaths::Lerp(const FVector2D & Value1,const FVector2D & Value2,const U & Ratio)
```

AST · строки 344–349

```
346 Возвращает FVector2D( Lerp(Value1.X, Value2.X, Ratio), Lerp(Value1.Y, Value2.Y, Ratio))
```

<a id="sym-565888"></a>

## PCGMetadataMaths::Lerp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 352 · function

```
FVector2D PCGMetadataMaths::Lerp(const FVector2D & Value1,const FVector2D & Value2,const FVector2D & Ratio)
```

AST · строки 352–357

```
354 Возвращает FVector2D( Lerp(Value1.X, Value2.X, Ratio.X), Lerp(Value1.Y, Value2.Y, Ratio.Y))
```

<a id="sym-565889"></a>

## PCGMetadataMaths::Lerp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 360 · function

```
FVector PCGMetadataMaths::Lerp(const FVector & Value1,const FVector & Value2,const U & Ratio)
```

AST · строки 360–366

```
362 Возвращает FVector( Lerp(Value1.X, Value2.X, Ratio), Lerp(Value1.Y, Value2.Y, Ratio), Lerp(Value1.Z, Value2.Z, Ratio))
```

<a id="sym-565890"></a>

## PCGMetadataMaths::Lerp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 369 · function

```
FVector PCGMetadataMaths::Lerp(const FVector & Value1,const FVector & Value2,const FVector & Ratio)
```

AST · строки 369–375

```
371 Возвращает FVector( Lerp(Value1.X, Value2.X, Ratio.X), Lerp(Value1.Y, Value2.Y, Ratio.Y), Lerp(Value1.Z, Value2.Z, Ratio.Z))
```

<a id="sym-565891"></a>

## PCGMetadataMaths::Lerp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 378 · function

```
FVector4 PCGMetadataMaths::Lerp(const FVector4 & Value1,const FVector4 & Value2,const U & Ratio)
```

AST · строки 378–385

```
380 Возвращает FVector4( Lerp(Value1.X, Value2.X, Ratio), Lerp(Value1.Y, Value2.Y, Ratio), Lerp(Value1.Z, Value2.Z, Ratio), Lerp(Value1.W, Value2.W, Ratio))
```

<a id="sym-565892"></a>

## PCGMetadataMaths::Lerp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 388 · function

```
FVector4 PCGMetadataMaths::Lerp(const FVector4 & Value1,const FVector4 & Value2,const FVector4 & Ratio)
```

AST · строки 388–395

```
390 Возвращает FVector4( Lerp(Value1.X, Value2.X, Ratio.X), Lerp(Value1.Y, Value2.Y, Ratio.Y), Lerp(Value1.Z, Value2.Z, Ratio.Z), Lerp(Value1.W, Value2.W, Ratio.W))
```

<a id="sym-565893"></a>

## PCGMetadataMaths::Modulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 401 · function

```
T PCGMetadataMaths::Modulo(const T & Value1,const T & Value2)
```

AST · строки 401–404

```
403 Возвращает (Value2 != 0) ? (Value1 % Value2) : 0
```

<a id="sym-565894"></a>

## PCGMetadataMaths::Modulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 407 · function

```
float PCGMetadataMaths::Modulo(const float & Value1,const float & Value2)
```

AST · строки 407–410

```
409 Возвращает static_cast<float>(Modulo(FMath::RoundToInt(Value1), FMath::RoundToInt(Value2)))
```

<a id="sym-565895"></a>

## PCGMetadataMaths::Modulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 413 · function

```
double PCGMetadataMaths::Modulo(const double & Value1,const double & Value2)
```

AST · строки 413–416

```
415 Возвращает static_cast<double>(Modulo(FMath::RoundToInt(Value1), FMath::RoundToInt(Value2)))
```

<a id="sym-565896"></a>

## PCGMetadataMaths::Modulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 419 · function

```
FVector2D PCGMetadataMaths::Modulo(const FVector2D & Value1,const FVector2D & Value2)
```

AST · строки 419–424

```
421 Возвращает FVector2D( Modulo(Value1.X, Value2.X), Modulo(Value1.Y, Value2.Y))
```

<a id="sym-565897"></a>

## PCGMetadataMaths::Modulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 427 · function

```
FVector PCGMetadataMaths::Modulo(const FVector & Value1,const FVector & Value2)
```

AST · строки 427–433

```
429 Возвращает FVector( Modulo(Value1.X, Value2.X), Modulo(Value1.Y, Value2.Y), Modulo(Value1.Z, Value2.Z))
```

<a id="sym-565898"></a>

## PCGMetadataMaths::Modulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 436 · function

```
FVector4 PCGMetadataMaths::Modulo(const FVector4 & Value1,const FVector4 & Value2)
```

AST · строки 436–443

```
438 Возвращает FVector4( Modulo(Value1.X, Value2.X), Modulo(Value1.Y, Value2.Y), Modulo(Value1.Z, Value2.Z), Modulo(Value1.W, Value2.W))
```

<a id="sym-565899"></a>

## PCGMetadataMaths::OneMinus

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 449 · function

```
T PCGMetadataMaths::OneMinus(const T & Value)
```

AST · строки 449–452

```
451 Возвращает T{ 1 } - Value
```

<a id="sym-565900"></a>

## PCGMetadataMaths::OneMinus

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 455 · function

```
FVector2D PCGMetadataMaths::OneMinus(const FVector2D & Value)
```

AST · строки 455–458

```
457 Возвращает FVector2D::One() - Value
```

<a id="sym-565901"></a>

## PCGMetadataMaths::OneMinus

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 461 · function

```
FVector PCGMetadataMaths::OneMinus(const FVector & Value)
```

AST · строки 461–464

```
463 Возвращает FVector::One() - Value
```

<a id="sym-565902"></a>

## PCGMetadataMaths::OneMinus

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 467 · function

```
FVector4 PCGMetadataMaths::OneMinus(const FVector4 & Value)
```

AST · строки 467–470

```
469 Возвращает FVector4::One() - Value
```

<a id="sym-565903"></a>

## PCGMetadataMaths::Inc

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 476 · function

```
T PCGMetadataMaths::Inc(const T & Value)
```

AST · строки 476–479

```
478 Возвращает Value + T{1}
```

<a id="sym-565904"></a>

## PCGMetadataMaths::Inc

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 482 · function

```
FVector4 PCGMetadataMaths::Inc(const FVector4 & Value)
```

AST · строки 482–485

```
484 Возвращает Value + FVector4::One()
```

<a id="sym-565905"></a>

## PCGMetadataMaths::Dec

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 488 · function

```
T PCGMetadataMaths::Dec(const T & Value)
```

AST · строки 488–491

```
490 Возвращает Value - T{1}
```

<a id="sym-565906"></a>

## PCGMetadataMaths::Dec

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 494 · function

```
FVector4 PCGMetadataMaths::Dec(const FVector4 & Value)
```

AST · строки 494–497

```
496 Возвращает Value - FVector4::One()
```

<a id="sym-565907"></a>

## PCGMetadataMaths::Negate

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 503 · function

```
T PCGMetadataMaths::Negate(const T & Value)
```

AST · строки 503–506

```
505 Возвращает -Value
```

<a id="sym-565908"></a>

## PCGMetadataMaths::AddModulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 512 · function

```
T PCGMetadataMaths::AddModulo(const T & Value1,const T & Value2,const T & Value3)
```

AST · строки 512–517

```
515 Объявляет — const T Result = Modulo(Value1 + Value2, Value3);
516 Возвращает Result >= 0 ? Result : (Result + Value3)
```

<a id="sym-565909"></a>

## PCGMetadataMaths::AddModulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 520 · function

```
FVector2D PCGMetadataMaths::AddModulo(const FVector2D & Value1,const FVector2D & Value2,const FVector2D & Value3)
```

AST · строки 520–525

```
522 Возвращает FVector2D( AddModulo(Value1.X, Value2.X, Value3.X), AddModulo(Value1.Y, Value2.Y, Value3.X))
```

<a id="sym-565910"></a>

## PCGMetadataMaths::AddModulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 528 · function

```
FVector PCGMetadataMaths::AddModulo(const FVector & Value1,const FVector & Value2,const FVector & Value3)
```

AST · строки 528–534

```
530 Возвращает FVector( AddModulo(Value1.X, Value2.X, Value3.X), AddModulo(Value1.Y, Value2.Y, Value3.Y), AddModulo(Value1.Z, Value2.Z, Value3.Z))
```

<a id="sym-565911"></a>

## PCGMetadataMaths::AddModulo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMaths.inl, строка 537 · function

```
FVector4 PCGMetadataMaths::AddModulo(const FVector4 & Value1,const FVector4 & Value2,const FVector4 & Value3)
```

AST · строки 537–544

```
539 Возвращает FVector4( AddModulo(Value1.X, Value2.X, Value3.X), AddModulo(Value1.Y, Value2.Y, Value3.Y), AddModulo(Value1.Z, Value2.Z, Value3.Z), AddModulo(Value1.W, Value2.W, Value3.W))
```

<a id="sym-565912"></a>

## PCGMetadataMathsSettings::IsUnaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 14 · function

```
bool PCGMetadataMathsSettings::IsUnaryOp(EPCGMetadataMathsOperation Operation)
```

AST · строки 14–17

```
16 Возвращает !!(Operation & EPCGMetadataMathsOperation::UnaryOp)
```

<a id="sym-565913"></a>

## PCGMetadataMathsSettings::IsBinaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 19 · function

```
bool PCGMetadataMathsSettings::IsBinaryOp(EPCGMetadataMathsOperation Operation)
```

AST · строки 19–22

```
21 Возвращает !!(Operation & EPCGMetadataMathsOperation::BinaryOp)
```

<a id="sym-565914"></a>

## PCGMetadataMathsSettings::IsTernaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 24 · function

```
bool PCGMetadataMathsSettings::IsTernaryOp(EPCGMetadataMathsOperation Operation)
```

AST · строки 24–27

```
26 Возвращает !!(Operation & EPCGMetadataMathsOperation::TernaryOp)
```

<a id="sym-565915"></a>

## PCGMetadataMathsSettings::GetFirstPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 29 · function

```
FName PCGMetadataMathsSettings::GetFirstPinLabel(EPCGMetadataMathsOperation Operation)
```

AST · строки 29–48

```
31 Если (PCGMetadataMathsSettings::IsUnaryOp(Operation) || Operation == EPCGMetadataMathsOperation::Clamp || Operation == EPCGMetadataMathsOperation::ClampMin || Operation == EPCGMetadataMathsOperation::ClampMax)
36   Возвращает PCGPinConstants::DefaultInputLabel
39 Если (PCGMetadataMathsSettings::IsBinaryOp(Operation) || Operation == EPCGMetadataMathsOperation::Lerp || Operation == EPCGMetadataMathsOperation::MulAdd || Operation == EPCGMetadataMathsOperation::AddModulo)
44   Возвращает PCGMetadataSettingsBaseConstants::DoubleInputFirstLabel
47 Возвращает NAME_None
```

<a id="sym-565916"></a>

## PCGMetadataMathsSettings::GetSecondPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 50 · function

```
FName PCGMetadataMathsSettings::GetSecondPinLabel(EPCGMetadataMathsOperation Operation)
```

AST · строки 50–68

```
52 Если (Operation == EPCGMetadataMathsOperation::ClampMin || Operation == EPCGMetadataMathsOperation::Clamp)
54   Возвращает PCGMetadataSettingsBaseConstants::ClampMinLabel
57 Если (Operation == EPCGMetadataMathsOperation::ClampMax)
59   Возвращает PCGMetadataSettingsBaseConstants::ClampMaxLabel
62 Если (PCGMetadataMathsSettings::IsBinaryOp(Operation) || PCGMetadataMathsSettings::IsTernaryOp(Operation))
64   Возвращает PCGMetadataSettingsBaseConstants::DoubleInputSecondLabel
67 Возвращает NAME_None
```

<a id="sym-565917"></a>

## PCGMetadataMathsSettings::GetThirdPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 70 · function

```
FName PCGMetadataMathsSettings::GetThirdPinLabel(EPCGMetadataMathsOperation Operation)
```

AST · строки 70–88

```
72 Если (Operation == EPCGMetadataMathsOperation::Clamp)
74   Возвращает PCGMetadataSettingsBaseConstants::ClampMaxLabel
77 Если (Operation == EPCGMetadataMathsOperation::Lerp)
79   Возвращает PCGMetadataSettingsBaseConstants::LerpRatioLabel
82 Если (PCGMetadataMathsSettings::IsTernaryOp(Operation))
84   Возвращает PCGMetadataSettingsBaseConstants::DoubleInputThirdLabel
87 Возвращает NAME_None
```

<a id="sym-565918"></a>

## PCGMetadataMathsSettings::UnaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 91 · function

```
T PCGMetadataMathsSettings::UnaryOp(const T & Value,EPCGMetadataMathsOperation Op)
```

AST · строки 91–122

```
93 Выбор ветви — switch (Op)
95   Ветка EPCGMetadataMathsOperation::Sign
96     Возвращает PCGMetadataMaths::Sign(Value)
97   Ветка EPCGMetadataMathsOperation::Frac
98     Возвращает PCGMetadataMaths::Frac(Value)
99   Ветка EPCGMetadataMathsOperation::Truncate
100     Возвращает PCGMetadataMaths::Truncate(Value)
101   Ветка EPCGMetadataMathsOperation::Round
102     Возвращает PCGMetadataMaths::Round(Value)
103   Ветка EPCGMetadataMathsOperation::Sqrt
104     Возвращает PCGMetadataMaths::Sqrt(Value)
105   Ветка EPCGMetadataMathsOperation::Abs
106     Возвращает PCGMetadataMaths::Abs(Value)
107   Ветка EPCGMetadataMathsOperation::Floor
108     Возвращает PCGMetadataMaths::Floor(Value)
109   Ветка EPCGMetadataMathsOperation::Ceil
110     Возвращает PCGMetadataMaths::Ceil(Value)
111   Ветка EPCGMetadataMathsOperation::OneMinus
112     Возвращает PCGMetadataMaths::OneMinus(Value)
113   Ветка EPCGMetadataMathsOperation::Inc
114     Возвращает PCGMetadataMaths::Inc(Value)
115   Ветка EPCGMetadataMathsOperation::Dec
116     Возвращает PCGMetadataMaths::Dec(Value)
117   Ветка EPCGMetadataMathsOperation::Negate
118     Возвращает PCGMetadataMaths::Negate(Value)
119   Ветка default
120     Возвращает T{}
```

<a id="sym-565919"></a>

## PCGMetadataMathsSettings::BinaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 125 · function

```
T PCGMetadataMathsSettings::BinaryOp(const T & Value1,const T & Value2,EPCGMetadataMathsOperation Op)
```

AST · строки 125–153

```
127 Выбор ветви — switch (Op)
129   Ветка EPCGMetadataMathsOperation::Add
130     Возвращает Value1 + Value2
131   Ветка EPCGMetadataMathsOperation::Subtract
132     Возвращает Value1 - Value2
133   Ветка EPCGMetadataMathsOperation::Multiply
134     Возвращает Value1 * Value2
135   Ветка EPCGMetadataMathsOperation::Divide
137     Объявляет — static const T ZeroValue = PCG::Private::MetadataTraits<T>::ZeroValue();
138     Возвращает !PCG::Private::MetadataTraits<T>::Equal(Value2, ZeroValue) ? (Value1 / Value2) : ZeroValue
140   Ветка EPCGMetadataMathsOperation::Max
141   Ветка EPCGMetadataMathsOperation::ClampMin
142     Возвращает PCGMetadataMaths::Max(Value1, Value2)
143   Ветка EPCGMetadataMathsOperation::Min
144   Ветка EPCGMetadataMathsOperation::ClampMax
145     Возвращает PCGMetadataMaths::Min(Value1, Value2)
146   Ветка EPCGMetadataMathsOperation::Pow
147     Возвращает PCGMetadataMaths::Pow(Value1, Value2)
148   Ветка EPCGMetadataMathsOperation::Modulo
149     Возвращает PCGMetadataMaths::Modulo(Value1, Value2)
150   Ветка default
151     Возвращает T{}
```

<a id="sym-565920"></a>

## PCGMetadataMathsSettings::TernaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 156 · function

```
T PCGMetadataMathsSettings::TernaryOp(const T & Value1,const T & Value2,const T & Value3,EPCGMetadataMathsOperation Op)
```

AST · строки 156–171

```
158 Выбор ветви — switch (Op)
160   Ветка EPCGMetadataMathsOperation::Clamp
161     Возвращает PCGMetadataMaths::Clamp(Value1, Value2, Value3)
162   Ветка EPCGMetadataMathsOperation::Lerp
163     Возвращает PCGMetadataMaths::Lerp(Value1, Value2, Value3)
164   Ветка EPCGMetadataMathsOperation::MulAdd
165     Возвращает Value1 + Value2 * Value3
166   Ветка EPCGMetadataMathsOperation::AddModulo
167     Возвращает PCGMetadataMaths::AddModulo(Value1, Value2, Value3)
168   Ветка default
169     Возвращает T{}
```

<a id="sym-565921"></a>

## PCGMetadataMathsSettings::UnaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 175 · function

```
bool PCGMetadataMathsSettings::UnaryOp(const bool & Value,EPCGMetadataMathsOperation Op)
```

AST · строки 175–178

```
177 Возвращает static_cast<bool>(UnaryOp(static_cast<int32>(Value), Op))
```

<a id="sym-565922"></a>

## PCGMetadataMathsSettings::BinaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 181 · function

```
bool PCGMetadataMathsSettings::BinaryOp(const bool & Value1,const bool & Value2,EPCGMetadataMathsOperation Op)
```

AST · строки 181–184

```
183 Возвращает static_cast<bool>(BinaryOp(static_cast<int32>(Value1), static_cast<int32>(Value2), Op))
```

<a id="sym-565923"></a>

## PCGMetadataMathsSettings::TernaryOp

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 187 · function

```
bool PCGMetadataMathsSettings::TernaryOp(const bool & Value1,const bool & Value2,const bool & Value3,EPCGMetadataMathsOperation Op)
```

AST · строки 187–190

```
189 Возвращает static_cast<bool>(TernaryOp(static_cast<int32>(Value1), static_cast<int32>(Value2), static_cast<int32>(Value3), Op))
```

<a id="sym-565924"></a>

## UPCGMetadataMathsSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 193 · function

```
void UPCGMetadataMathsSettings::PostLoad()
```

AST · строки 193–216

```
195 Вызывает Super::PostLoad()
197 Ветка препроцессора — #if WITH_EDITOR
198   Если (Input1AttributeName_DEPRECATED != NAME_None)
200     Вызывает InputSource1.SetAttributeName(Input1AttributeName_DEPRECATED)
201     Записывает в Input1AttributeName_DEPRECATED значение NAME_None
204   Если (Input2AttributeName_DEPRECATED != NAME_None)
206     Вызывает InputSource2.SetAttributeName(Input2AttributeName_DEPRECATED)
207     Записывает в Input2AttributeName_DEPRECATED значение NAME_None
210   Если (Input3AttributeName_DEPRECATED != NAME_None)
212     Вызывает InputSource3.SetAttributeName(Input3AttributeName_DEPRECATED)
213     Записывает в Input3AttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565925"></a>

## UPCGMetadataMathsSettings::GetInputPinLabel

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 218 · function

```
FName UPCGMetadataMathsSettings::GetInputPinLabel(uint32 Index) const
```

AST · строки 218–231

```
220 Выбор ветви — switch (Index)
222   Ветка 0
223     Возвращает PCGMetadataMathsSettings::GetFirstPinLabel(Operation)
224   Ветка 1
225     Возвращает PCGMetadataMathsSettings::GetSecondPinLabel(Operation)
226   Ветка 2
227     Возвращает PCGMetadataMathsSettings::GetThirdPinLabel(Operation)
228   Ветка default
229     Возвращает NAME_None
```

<a id="sym-565926"></a>

## UPCGMetadataMathsSettings::GetOperandNum

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 233 · function

```
uint32 UPCGMetadataMathsSettings::GetOperandNum() const
```

AST · строки 233–251

```
235 Если (PCGMetadataMathsSettings::IsUnaryOp(Operation))
237   Возвращает 1
240 Если (PCGMetadataMathsSettings::IsBinaryOp(Operation))
242   Возвращает 2
245 Если (PCGMetadataMathsSettings::IsTernaryOp(Operation))
247   Возвращает 3
250 Возвращает 0
```

<a id="sym-565927"></a>

## UPCGMetadataMathsSettings::IsSupportedInputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 254 · function

```
bool UPCGMetadataMathsSettings::IsSupportedInputType(uint16 TypeId,uint32 InputIndex,bool & bHasSpecialRequirement) const
```

AST · строки 254–266

```
256 Записывает в bHasSpecialRequirement значение false
258 Если (Operation == EPCGMetadataMathsOperation::Set)
260   Возвращает PCG::Private::IsPCGType(TypeId)
262 Иначе
264   Возвращает PCG::Private::IsOfTypes<bool, float, double, int32, int64, FVector2D, FVector, FVector4>(TypeId)
```

<a id="sym-565928"></a>

## UPCGMetadataMathsSettings::ShouldForceOutputToInt

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 268 · function

```
bool UPCGMetadataMathsSettings::ShouldForceOutputToInt(uint16 InputTypeId) const
```

AST · строки 268–275

```
270 Возвращает PCG::Private::IsOfTypes<float, double>(InputTypeId) && bForceRoundingOpToInt && (Operation == EPCGMetadataMathsOperation::Round || Operation == EPCGMetadataMathsOperation::Truncate || Operation == EPCGMetadataMathsOperation::Floor || Operation == EPCGMetadataMathsOperation::Ceil)
```

<a id="sym-565929"></a>

## UPCGMetadataMathsSettings::ShouldForceOutputToDouble

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 277 · function

```
bool UPCGMetadataMathsSettings::ShouldForceOutputToDouble(uint16 InputTypeId) const
```

AST · строки 277–284

```
279 Возвращает PCG::Private::IsOfTypes<int32, int64>(InputTypeId) && bForceOpToDouble && (Operation == EPCGMetadataMathsOperation::Divide || Operation == EPCGMetadataMathsOperation::Sqrt || Operation == EPCGMetadataMathsOperation::Pow || Operation == EPCGMetadataMathsOperation::Lerp)
```

<a id="sym-565930"></a>

## UPCGMetadataMathsSettings::GetOutputType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 286 · function

```
uint16 UPCGMetadataMathsSettings::GetOutputType(uint16 InputTypeId) const
```

AST · строки 286–302

```
289 Если (ShouldForceOutputToInt(InputTypeId))
291   Возвращает PCG::Private::MetadataTypes<int64>::Id
294 Иначе
294   Если (ShouldForceOutputToDouble(InputTypeId))
296     Возвращает PCG::Private::MetadataTypes<double>::Id
298   Иначе
300     Возвращает InputTypeId
```

<a id="sym-565931"></a>

## UPCGMetadataMathsSettings::GetInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 304 · function

```
FPCGAttributePropertyInputSelector UPCGMetadataMathsSettings::GetInputSource(uint32 Index) const
```

AST · строки 304–317

```
306 Выбор ветви — switch (Index)
308   Ветка 0
309     Возвращает InputSource1
310   Ветка 1
311     Возвращает InputSource2
312   Ветка 2
313     Возвращает InputSource3
314   Ветка default
315     Возвращает FPCGAttributePropertyInputSelector()
```

<a id="sym-565932"></a>

## UPCGMetadataMathsSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 319 · function

```
FString UPCGMetadataMathsSettings::GetAdditionalTitleInformation() const
```

AST · строки 319–329

```
321 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataMathsOperation>())
323   Возвращает EnumPtr->GetDisplayNameTextByValue(static_cast<int64>(Operation)).ToString()
325 Иначе
327   Возвращает FString()
```

<a id="sym-565933"></a>

## UPCGMetadataMathsSettings::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 332 · function

```
bool UPCGMetadataMathsSettings::IsPinDefaultValueMetadataTypeValid(const FName PinLabel,const EPCGMetadataTypes DataType) const
```

AST · строки 332–335

```
334 Возвращает (Operation == EPCGMetadataMathsOperation::Set) || Super::IsPinDefaultValueMetadataTypeValid(PinLabel, DataType)
```

<a id="sym-565934"></a>

## UPCGMetadataMathsSettings::GetDefaultNodeName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 337 · function

```
FName UPCGMetadataMathsSettings::GetDefaultNodeName() const
```

Возвращает результат TEXT с аргументами "AttributeMathsOp". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает TEXT("AttributeMathsOp")
```

<a id="sym-565935"></a>

## UPCGMetadataMathsSettings::GetDefaultNodeTitle

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 342 · function

```
FText UPCGMetadataMathsSettings::GetDefaultNodeTitle() const
```

Возвращает результат NSLOCTEXT с аргументами "PCGMetadataMathsSettings", "NodeTitle", "Attribute Maths Op". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает NSLOCTEXT("PCGMetadataMathsSettings", "NodeTitle", "Attribute Maths Op")
```

<a id="sym-565936"></a>

## UPCGMetadataMathsSettings::GetPreconfiguredInfo

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 347 · function

```
TArray<FPCGPreConfiguredSettingsInfo> UPCGMetadataMathsSettings::GetPreconfiguredInfo() const
```

AST · строки 347–350

```
349 Возвращает FPCGPreConfiguredSettingsInfo::PopulateFromEnum<EPCGMetadataMathsOperation>({ EPCGMetadataMathsOperation::UnaryOp, EPCGMetadataMathsOperation::BinaryOp, EPCGMetadataMathsOperation::TernaryOp })
```

<a id="sym-565937"></a>

## UPCGMetadataMathsSettings::ApplyPreconfiguredSettings

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 353 · function

```
void UPCGMetadataMathsSettings::ApplyPreconfiguredSettings(const FPCGPreConfiguredSettingsInfo & PreconfiguredInfo)
```

AST · строки 353–362

```
355 Если (const UEnum* EnumPtr = StaticEnum<EPCGMetadataMathsOperation>())
357   Если (EnumPtr->IsValidEnumValue(PreconfiguredInfo.PreconfiguredIndex))
359     Записывает в Operation значение EPCGMetadataMathsOperation(PreconfiguredInfo.PreconfiguredIndex)
```

<a id="sym-565938"></a>

## UPCGMetadataMathsSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 364 · function

```
FPCGElementPtr UPCGMetadataMathsSettings::CreateElement() const
```

AST · строки 364–367

```
366 Возвращает MakeShared<FPCGMetadataMathsElement>()
```

<a id="sym-565939"></a>

## FPCGMetadataMathsElement::DoOperation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 369 · function

```
bool FPCGMetadataMathsElement::DoOperation(PCGMetadataOps::FOperationData & OperationData) const
```

AST · строки 369–435

```
371 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMathsElement::Execute)
373 Объявляет — const UPCGMetadataMathsSettings* Settings = CastChecked<UPCGMetadataMathsSettings>(OperationData.Settings);
375 Объявляет — auto MathFunc = [this, Operation = Settings->Operation, &OperationData]<typename AttributeType>(AttributeType) -> bool { if constexpr (PCG::Private::IsPCGType<AttributeType>()) // Types that wouldn't compile with operations. Only works with Set operation. { if (Operation == EPCGMetadataMathsOperation::Set) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMathsElement::ExecuteInternal::BinaryOp); return DoBinaryOp<AttributeType, AttributeType>(OperationData, [](const AttributeType&, const AttributeType& Value2) -> AttributeType { return Value2; }); } } if constexpr (PCG::Private::IsOfTypes<AttributeType, bool, float, double, int32, int64, FVector2D, FVector, FVector4>()) { if (PCGMetadataMathsSettings::IsUnaryOp(Operation)) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMathsElement::ExecuteInternal::UnaryOp); // For int64 as output of the lambda if the output type is int64, as AttributeType might be different (cf GetOutputType) using OverriddenOutputType = typename std::conditional_t<PCG::Private::IsOfTypes<AttributeType, float, double>(), int64, AttributeType>; if (OperationData.OutputType == PCG::Private::MetadataTypes<int64>::Id) { return DoUnaryOp<AttributeType>(OperationData, [Operation](const AttributeType& Value) -> OverriddenOutputType { return static_cast<OverriddenOutputType>(PCGMetadataMathsSettings::UnaryOp<AttributeType>(Value, Operation)); }); } else { return DoUnaryOp<AttributeType>(OperationData, [Operation](const AttributeType& Value) -> AttributeType { return PCGMetadataMathsSettings::UnaryOp(Value, Operation); }); } } else if (PCGMetadataMathsSettings::IsBinaryOp(Operation)) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMathsElement::ExecuteInternal::BinaryOp); return DoBinaryOp<AttributeType, AttributeType>(OperationData, [Operation](const AttributeType& Value1, const AttributeType& Value2) -> AttributeType { return PCGMetadataMathsSettings::BinaryOp(Value1, Value2, Operation); }); } else if (PCGMetadataMathsSettings::IsTernaryOp(Operation)) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataMathsElement::ExecuteInternal::TernaryOp); return DoTernaryOp<AttributeType, AttributeType, AttributeType>(OperationData, [Operation](const AttributeType& Value1, const AttributeType& Value2, const AttributeType& Value3) -> AttributeType { return PCGMetadataMathsSettings::TernaryOp(Value1, Value2, Value3, Operation); }); } else { ensure(false); return true; } } else // Some other type not supported { ensure(false); return true; } };
427 Если (OperationData.OutputType == PCG::Private::MetadataTypes<double>::Id)
429   Возвращает MathFunc(double{})
431 Иначе
433   Возвращает PCGMetadataAttribute::CallbackWithRightType(OperationData.MostComplexInputType, MathFunc)
```

<a id="sym-565940"></a>

## FPCGMetadataMathsElement::DoOperation::__anon94191f000102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 382 · function

```
AttributeType FPCGMetadataMathsElement::DoOperation::__anon94191f000102(const AttributeType&, const AttributeType& Value2)
```

Лямбда AST · строки 382–382

```
382 Захват лямбды — []
382 Возвращает Value2
```

<a id="sym-565941"></a>

## FPCGMetadataMathsElement::DoOperation::__anon94191f000202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 396 · function

```
OverriddenOutputType FPCGMetadataMathsElement::DoOperation::__anon94191f000202(const AttributeType& Value)
```

Лямбда AST · строки 396–396

```
396 Захват лямбды — [Operation]
396 Возвращает static_cast<OverriddenOutputType>(PCGMetadataMathsSettings::UnaryOp<AttributeType>(Value, Operation))
```

<a id="sym-565942"></a>

## FPCGMetadataMathsElement::DoOperation::__anon94191f000302

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 400 · function

```
AttributeType FPCGMetadataMathsElement::DoOperation::__anon94191f000302(const AttributeType& Value)
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — [Operation]
400 Возвращает PCGMetadataMathsSettings::UnaryOp(Value, Operation)
```

<a id="sym-565943"></a>

## FPCGMetadataMathsElement::DoOperation::__anon94191f000402

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 406 · function

```
AttributeType FPCGMetadataMathsElement::DoOperation::__anon94191f000402(const AttributeType& Value1, const AttributeType& Value2)
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — [Operation]
406 Возвращает PCGMetadataMathsSettings::BinaryOp(Value1, Value2, Operation)
```

<a id="sym-565944"></a>

## FPCGMetadataMathsElement::DoOperation::__anon94191f000502

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataMathsOpElement.cpp, строка 411 · function

```
AttributeType FPCGMetadataMathsElement::DoOperation::__anon94191f000502(const AttributeType& Value1, const AttributeType& Value2, const AttributeType& Value3)
```

Лямбда AST · строки 411–411

```
411 Захват лямбды — [Operation]
411 Возвращает PCGMetadataMathsSettings::TernaryOp(Value1, Value2, Value3, Operation)
```

<a id="sym-565945"></a>

## PCGMetadataBase::Helpers::GetInputSourceName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 39 · function

```
FName PCGMetadataBase::Helpers::GetInputSourceName(const int32 Index)
```

AST · строки 39–44

```
41 Объявляет — static const TStaticArray<FName, UPCGMetadataSettingsBase::MaxNumberOfInputs> InputSourceNames = {TEXT("InputSource1"), TEXT("InputSource2"), TEXT("InputSource3"), TEXT("InputSource4")};
42 Объявляет — const bool bValidIndex = Index > INDEX_NONE && Index < InputSourceNames.Num();
43 Возвращает ensure(bValidIndex) ? InputSourceNames[Index] : NAME_None
```

<a id="sym-565946"></a>

## PCGMetadataBase::Helpers::GetDefaultValuePropertyName

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 46 · function

```
FName PCGMetadataBase::Helpers::GetDefaultValuePropertyName(const int32 Index)
```

AST · строки 46–51

```
48 Объявляет — static const TStaticArray<FName, UPCGMetadataSettingsBase::MaxNumberOfInputs> InputDefaultValuePropertyNames = {TEXT("DefaultValue1"), TEXT("DefaultValue2"), TEXT("DefaultValue3"), TEXT("DefaultValue4")};
49 Объявляет — const bool bValidIndex = Index > INDEX_NONE && Index < InputDefaultValuePropertyNames.Num();
50 Возвращает ensure(bValidIndex) ? InputDefaultValuePropertyNames[Index] : NAME_None
```

<a id="sym-565947"></a>

## UPCGMetadataSettingsBase::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 55 · function

```
void UPCGMetadataSettingsBase::PostLoad()
```

AST · строки 55–66

```
57 Вызывает Super::PostLoad()
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (OutputAttributeName_DEPRECATED != NAME_None)
62     Вызывает OutputTarget.SetAttributeName(OutputAttributeName_DEPRECATED)
63     Записывает в OutputAttributeName_DEPRECATED значение NAME_None
```

<a id="sym-565948"></a>

## UPCGMetadataSettingsBase::GetInputPinType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 68 · function

```
EPCGDataType UPCGMetadataSettingsBase::GetInputPinType(uint32 Index) const
```

AST с фрагментами · строки 68–73

```
70 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetInputPinTypeID(Index);
72 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-565949"></a>

## UPCGMetadataSettingsBase::GetInputPinTypeID

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 75 · function

```
FPCGDataTypeIdentifier UPCGMetadataSettingsBase::GetInputPinTypeID(uint32 Index) const
```

AST · строки 75–87

```
77 Объявляет — const FName PinLabel = GetInputPinLabel(Index);
78 Объявляет — const FPCGDataTypeIdentifier FirstPinTypeUnion = GetTypeUnionIDOfIncidentEdges(PinLabel);
81 Если (FirstPinTypeUnion == EPCGDataType::None && IsPinDefaultValueActivated(PinLabel))
83   Возвращает FPCGDataTypeIdentifier{EPCGDataType::Param}
86 Возвращает FirstPinTypeUnion.IsValid() ? FirstPinTypeUnion : FPCGDataTypeIdentifier{EPCGDataType::Any}
```

<a id="sym-565950"></a>

## UPCGMetadataSettingsBase::GetOutputDataFromPinOptions

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 89 · function

```
TArray<FName> UPCGMetadataSettingsBase::GetOutputDataFromPinOptions() const
```

AST · строки 89–103

```
91 Объявляет — const uint32 OperandNum = GetOperandNum();
93 Объявляет — TArray<FName> AllOptions;
94 Вызывает AllOptions.SetNum(OperandNum + 1)
95 Записывает в AllOptions[0] значение PCGMetadataSettingsBaseConstants::DefaultOutputDataFromPinName
97 Цикл — for (uint32 Index = 0; Index < OperandNum; ++Index)
99   Записывает в AllOptions[Index + 1] значение GetInputPinLabel(Index)
102 Возвращает AllOptions
```

<a id="sym-565951"></a>

## UPCGMetadataSettingsBase::GetInputPinIndex

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 105 · function

```
uint32 UPCGMetadataSettingsBase::GetInputPinIndex(const FName InPinLabel) const
```

AST · строки 105–119

```
107 Если (InPinLabel != PCGMetadataSettingsBaseConstants::DefaultOutputDataFromPinName)
109   Цикл — for (uint32 Index = 0; Index < GetOperandNum(); ++Index)
111     Если (InPinLabel == GetInputPinLabel(Index))
113       Возвращает Index
118 Возвращает static_cast<uint32>(INDEX_NONE)
```

<a id="sym-565952"></a>

## UPCGMetadataSettingsBase::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 121 · function

```
bool UPCGMetadataSettingsBase::IsPinDefaultValueEnabled(const FName PinLabel) const
```

AST · строки 121–124

```
123 Возвращает DefaultValuesAreEnabled() && (GetInputPinIndex(PinLabel) != INDEX_NONE) && PCGMetadataHelpers::MetadataTypeSupportsDefaultValues(GetPinDefaultValueType(PinLabel))
```

<a id="sym-565953"></a>

## UPCGMetadataSettingsBase::IsPinDefaultValueActivated

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 126 · function

```
bool UPCGMetadataSettingsBase::IsPinDefaultValueActivated(const FName PinLabel) const
```

AST · строки 126–143

```
128 Если (!IsPinDefaultValueEnabled(PinLabel))
130   Возвращает false
133 Объявляет — const uint32 PinIndex = GetInputPinIndex(PinLabel);
134 Если (PinIndex != static_cast<uint32>(INDEX_NONE))
136   Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(PinIndex);
137   Возвращает DefaultValues.IsPropertyActivated(PropertyName)
139 Иначе
141   Возвращает false
```

<a id="sym-565954"></a>

## UPCGMetadataSettingsBase::GetInputPinToForward

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 145 · function

```
uint32 UPCGMetadataSettingsBase::GetInputPinToForward() const
```

AST · строки 145–181

```
147 Объявляет — const uint32 OperandNum = GetOperandNum();
148 Объявляет — uint32 InputPinToForward = 0;
151 Если (OperandNum != 1)
157   Объявляет — const uint32 OutputDataFromPinIndex = GetInputPinIndex(OutputDataFromPin);
158   Если (OutputDataFromPinIndex != static_cast<uint32>(INDEX_NONE))
160     Записывает в InputPinToForward значение OutputDataFromPinIndex
162   Иначе
165     Объявляет — PCGSettingsHelpers::FPinTypeScopeHelper PinTypeHelper;
167     Цикл — for (uint32 InputPinIndex = 0; InputPinIndex < OperandNum; ++InputPinIndex)
169       Объявляет — const FPCGDataTypeIdentifier PinType = GetInputPinTypeID(InputPinIndex);
171       Если (!PinType.IsSameType(FPCGDataTypeIdentifier{EPCGDataType::Any}) && (PinType & EPCGDataType::Spatial).IsValid())
173         Записывает в InputPinToForward значение InputPinIndex
174         Выходит из ближайшего цикла или switch — break;
180 Возвращает InputPinToForward
```

<a id="sym-565955"></a>

## UPCGMetadataSettingsBase::CreateDefaultValueParamData

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 183 · function

```
const UPCGParamData * UPCGMetadataSettingsBase::CreateDefaultValueParamData(FPCGContext * Context,const FName PinLabel) const
```

AST · строки 183–200

```
185 Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
187 Объявляет — const UPCGParamData* Data = DefaultValues.CreateParamData(Context, PropertyName);
190 Если (!Data)
192   Объявляет — const TObjectPtr<UPCGParamData> NewParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
193   Если (CreateInitialDefaultValueAttribute(PinLabel, NewParamData->Metadata))
195     Записывает в Data значение NewParamData
199 Возвращает Data
```

<a id="sym-565956"></a>

## UPCGMetadataSettingsBase::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 202 · function

```
FPCGDataTypeIdentifier UPCGMetadataSettingsBase::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

AST · строки 202–214

```
204 Вызывает check(InPin)
205 Объявляет — const uint32 OperandNum = GetOperandNum();
206 Если (!InPin->IsOutputPin() || OperandNum == 0)
209   Возвращает Super::GetCurrentPinTypesID(InPin)
213 Возвращает GetInputPinTypeID(GetInputPinToForward())
```

<a id="sym-565957"></a>

## UPCGMetadataSettingsBase::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 217 · function

```
void UPCGMetadataSettingsBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 217–226

```
219 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
222 Если (GetInputPinIndex(OutputDataFromPin) == static_cast<uint32>(INDEX_NONE))
224   Записывает в OutputDataFromPin значение PCGMetadataSettingsBaseConstants::DefaultOutputDataFromPinName
```

<a id="sym-565958"></a>

## UPCGMetadataSettingsBase::CanEditChange

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 228 · function

```
bool UPCGMetadataSettingsBase::CanEditChange(const FProperty * InProperty) const
```

AST · строки 228–234

```
230 Возвращает InProperty && Super::CanEditChange(InProperty) && CanEditInputSource(InProperty, GetOperandNum()) && ((InProperty->GetFName() != GET_MEMBER_NAME_CHECKED(UPCGMetadataSettingsBase, OutputDataFromPin)) || (GetOperandNum() != 1))
```

<a id="sym-565959"></a>

## UPCGMetadataSettingsBase::GetPinExtraIcon

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 236 · function

```
bool UPCGMetadataSettingsBase::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

AST · строки 236–248

```
239 Если (GetOperandNum() > 1 && InPin && OutputDataFromPin == InPin->Properties.Label)
241   Записывает в OutExtraIcon значение TEXT("Icons.ArrowRight")
242   Возвращает true
244 Иначе
246   Возвращает false
```

<a id="sym-565960"></a>

## UPCGMetadataSettingsBase::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 250 · function

```
FText UPCGMetadataSettingsBase::GetNodeTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Metadata operation between Points/Spatial/AttributeSet data.\n" "Output data will be taken from the first spatial data by default, or first pin if all are attribute sets.\n" "It can be overridden in the settings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–255

```
252 Возвращает LOCTEXT("NodeTooltip", "Metadata operation between Points/Spatial/AttributeSet data.\n" "Output data will be taken from the first spatial data by default, or first pin if all are attribute sets.\n" "It can be overridden in the settings.")
```

<a id="sym-565961"></a>

## UPCGMetadataSettingsBase::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 257 · function

```
void UPCGMetadataSettingsBase::ApplyDeprecation(UPCGNode * InOutNode)
```

AST · строки 257–278

```
259 Если (DataVersion < FPCGCustomVersion::UpdateAttributePropertyInputSelector && OutputTarget.GetSelection() == EPCGAttributePropertySelection::Attribute && OutputTarget.GetAttributeName() == PCGMetadataAttributeConstants::SourceAttributeName)
266   Объявляет — const FPCGAttributePropertyInputSelector& InputSource = GetInputSource(GetInputPinToForward());
267   Если (InputSource.GetSelection() == EPCGAttributePropertySelection::Attribute)
269     Вызывает OutputTarget.SetAttributeName(PCGMetadataAttributeConstants::SourceNameAttributeName)
271   Иначе
273     Вызывает OutputTarget.SetAttributeName(NAME_None)
277 Вызывает Super::ApplyDeprecation(InOutNode)
```

<a id="sym-565962"></a>

## UPCGMetadataSettingsBase::SetPinDefaultValue

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 280 · function

```
void UPCGMetadataSettingsBase::SetPinDefaultValue(const FName PinLabel,const FString & DefaultValue,const bool bCreateIfNeeded)
```

AST · строки 280–298

```
282 Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
283 Если (PropertyName != NAME_None)
285   Вызывает Modify()
287   Если (!DefaultValues.FindProperty(PropertyName) && bCreateIfNeeded)
289     Объявляет — const EPCGMetadataTypes Type = GetPinInitialDefaultValueType(PinLabel);
290     Вызывает DefaultValues.CreateNewProperty(PropertyName, Type)
293   Если (DefaultValues.SetPropertyValueFromString(PropertyName, DefaultValue))
295     Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Settings)
```

<a id="sym-565963"></a>

## UPCGMetadataSettingsBase::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 300 · function

```
void UPCGMetadataSettingsBase::ConvertPinDefaultValueMetadataType(const FName PinLabel,const EPCGMetadataTypes DataType)
```

AST · строки 300–312

```
302 Если (ensure(IsPinDefaultValueActivated(PinLabel)))
304   Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
305   Если (PropertyName != NAME_None && IsPinDefaultValueMetadataTypeValid(PinLabel, DataType))
307     Вызывает Modify()
308     Вызывает DefaultValues.ConvertPropertyType(PropertyName, DataType)
309     Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge | EPCGChangeType::Settings)
```

<a id="sym-565964"></a>

## UPCGMetadataSettingsBase::SetPinDefaultValueIsActivated

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 314 · function

```
void UPCGMetadataSettingsBase::SetPinDefaultValueIsActivated(const FName PinLabel,const bool bIsActivated,const bool bDirtySettings)
```

AST · строки 314–333

```
316 Если (ensure(IsPinDefaultValueEnabled(PinLabel)))
318   Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
319   Если (DefaultValues.IsPropertyActivated(PropertyName) != bIsActivated)
321     Если (bDirtySettings)
323       Вызывает Modify()
326     Вызывает DefaultValues.SetPropertyActivated(PropertyName, bIsActivated)
327     Если (bDirtySettings)
329       Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Edge | EPCGChangeType::Settings)
```

<a id="sym-565965"></a>

## UPCGMetadataSettingsBase::DoesPinSupportPassThrough

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 336 · function

```
bool UPCGMetadataSettingsBase::DoesPinSupportPassThrough(UPCGPin * InPin) const
```

AST · строки 336–339

```
338 Возвращает InPin && !InPin->IsOutputPin() && GetInputPinIndex(InPin->Properties.Label) == GetInputPinToForward()
```

<a id="sym-565966"></a>

## UPCGMetadataSettingsBase::GetPinDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 341 · function

```
EPCGMetadataTypes UPCGMetadataSettingsBase::GetPinDefaultValueType(const FName PinLabel) const
```

AST · строки 341–357

```
343 Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
344 Если (PropertyName != NAME_None)
346   Если (DefaultValues.FindProperty(PropertyName))
348     Возвращает DefaultValues.GetCurrentPropertyType(PropertyName)
350   Иначе
352     Возвращает GetPinInitialDefaultValueType(PinLabel)
356 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-565967"></a>

## UPCGMetadataSettingsBase::IsPinDefaultValueMetadataTypeValid

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 360 · function

```
bool UPCGMetadataSettingsBase::IsPinDefaultValueMetadataTypeValid(const FName PinLabel,EPCGMetadataTypes DataType) const
```

AST · строки 360–364

```
362 Объявляет — bool bHasSpecialRequirement;
363 Возвращает IsSupportedInputType(static_cast<uint16>(DataType), GetInputPinIndex(PinLabel), bHasSpecialRequirement)
```

<a id="sym-565968"></a>

## UPCGMetadataSettingsBase::ResetDefaultValues

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 366 · function

```
void UPCGMetadataSettingsBase::ResetDefaultValues()
```

AST · строки 366–370

```
368 Вызывает DefaultValues.Reset()
369 Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Settings | EPCGChangeType::Edge)
```

<a id="sym-565969"></a>

## UPCGMetadataSettingsBase::GetPinDefaultValueAsString

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 372 · function

```
FString UPCGMetadataSettingsBase::GetPinDefaultValueAsString(const FName PinLabel) const
```

AST · строки 372–391

```
374 Если (ensure(IsPinDefaultValueActivated(PinLabel)))
376   Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
377   Если (PropertyName != NAME_None)
379     Если (DefaultValues.FindProperty(PropertyName))
381       Возвращает DefaultValues.GetPropertyValueAsString(PropertyName)
383     Иначе
385       Возвращает GetPinInitialDefaultValueString(PinLabel)
390 Возвращает FString()
```

<a id="sym-565970"></a>

## UPCGMetadataSettingsBase::ResetDefaultValue

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 393 · function

```
void UPCGMetadataSettingsBase::ResetDefaultValue(const FName PinLabel)
```

AST · строки 393–403

```
395 Объявляет — const FName PropertyName = PCGMetadataBase::Helpers::GetDefaultValuePropertyName(GetInputPinIndex(PinLabel));
396 Если (PropertyName != NAME_None && DefaultValues.FindProperty(PropertyName))
398   Вызывает Modify()
399   Объявляет — const EPCGMetadataTypes CurrentType = DefaultValues.GetCurrentPropertyType(PropertyName);
400   Вызывает DefaultValues.RemoveProperty(PropertyName)
401   Вызывает DefaultValues.CreateNewProperty(PropertyName, CurrentType)
```

<a id="sym-565971"></a>

## UPCGMetadataSettingsBase::GetPinInitialDefaultValueType

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 406 · function

```
EPCGMetadataTypes UPCGMetadataSettingsBase::GetPinInitialDefaultValueType(const FName PinLabel) const
```

AST · строки 406–415

```
409 Ветка препроцессора — #if WITH_EDITOR
410   Вызывает ensure(false)
411   Вызывает PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("GetPinInitialDefaultValueTypeNotOverridden", "GetPinInitialDefaultValueType not overridden by node: {0}"), FText::FromName(GetDefaultNodeName())))
414 Возвращает EPCGMetadataTypes::Unknown
```

<a id="sym-565972"></a>

## UPCGMetadataSettingsBase::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 418 · function

```
bool UPCGMetadataSettingsBase::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

AST · строки 418–422

```
421 Возвращает InPin && (InPin->IsConnected() || !IsPinDefaultValueEnabled(InPin->Properties.Label) || !IsPinDefaultValueActivated(InPin->Properties.Label))
```

<a id="sym-565973"></a>

## UPCGMetadataSettingsBase::InputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 424 · function

```
TArray<FPCGPinProperties> UPCGMetadataSettingsBase::InputPinProperties() const
```

AST · строки 424–476

```
426 Объявляет — TArray<FPCGPinProperties> PinProperties;
428 Цикл — for (uint32 InputPinIndex = 0; InputPinIndex < GetOperandNum(); ++InputPinIndex)
430   Объявляет — const FName PinLabel = GetInputPinLabel(InputPinIndex);
431   Если (PinLabel != NAME_None)
433     Объявляет — FPCGPinProperties& PinProperty = PinProperties.Emplace_GetRef(PinLabel, EPCGDataType::Any);
434     Вызывает PinProperty.SetRequiredPin()
436     Ветка препроцессора — #if WITH_EDITOR
437       Объявляет — TArray<FText> AllTooltips;
438       Объявляет — TArray<FString> SupportedTypes;
440       Цикл — for (uint8 TypeId = 0; TypeId < static_cast<uint8>(EPCGMetadataTypes::Count); ++TypeId)
442         Объявляет — bool DummyBool;
443         Если (IsSupportedInputType(TypeId, InputPinIndex, DummyBool))
445           Вызывает SupportedTypes.Add(PCG::Private::GetTypeName(TypeId))
449       Если (!SupportedTypes.IsEmpty())
451         Вызывает AllTooltips.Add(FText::Format(LOCTEXT("PinTooltipSupportedTypes", "Supported types: {0}"), FText::FromString(FString::Join(SupportedTypes, TEXT(", ")))))
454       Если (GetOperandNum() > 1 && OutputDataFromPin == PinLabel)
456         Вызывает AllTooltips.Add(LOCTEXT("PinTooltipForwardInput", "This input will be forwarded to the output."))
459       Если (DefaultValuesAreEnabled() && IsPinDefaultValueEnabled(PinLabel))
461         Объявляет — EPCGMetadataTypes TypeValue = GetPinDefaultValueType(PinLabel);
462         Объявляет — const UEnum* TypeEnum = StaticEnum<EPCGMetadataTypes>();
463         Объявляет — const FText TypeString = TypeEnum ? TypeEnum->GetDisplayNameTextByValue(static_cast<int64>(TypeValue)) : FText();
464         Вызывает AllTooltips.Add(FText::Format(LOCTEXT("PinTooltipDefaultValue", "Pin is using default value of type: {0}"), TypeString))
467       Если (!AllTooltips.IsEmpty())
469         Записывает в PinProperty.Tooltip значение FText::Join(FText::FromString(TEXT("\n")), AllTooltips)
475 Возвращает PinProperties
```

<a id="sym-565974"></a>

## UPCGMetadataSettingsBase::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 478 · function

```
TArray<FPCGPinProperties> UPCGMetadataSettingsBase::OutputPinProperties() const
```

AST · строки 478–492

```
480 Объявляет — TArray<FPCGPinProperties> PinProperties;
482 Цикл — for (uint32 OutputPinIndex = 0; OutputPinIndex < GetResultNum(); ++OutputPinIndex)
484   Объявляет — const FName PinLabel = GetOutputPinLabel(OutputPinIndex);
485   Если (PinLabel != NAME_None)
487     Вызывает PinProperties.Emplace(PinLabel, EPCGDataType::Any)
491 Возвращает PinProperties
```

<a id="sym-565975"></a>

## UPCGMetadataSettingsBase::CanEditInputSource

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 495 · function

```
bool UPCGMetadataSettingsBase::CanEditInputSource(const FProperty * InProperty,const int32 NumSources) const
```

AST · строки 495–512

```
497 Вызывает check(InProperty && NumSources <= MaxNumberOfInputs)
499 Цикл — for (int32 SourceIndex = 0; SourceIndex < NumSources; ++SourceIndex)
501   Если (InProperty->GetFName() == PCGMetadataBase::Helpers::GetInputSourceName(SourceIndex) || InProperty->GetFName() == TEXT("InputSource"))
504     Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
506       Возвращает !IsPinDefaultValueActivated(GetInputPinLabel(SourceIndex)) || Node->IsInputPinConnected(GetInputPinLabel(SourceIndex))
511 Возвращает true
```

<a id="sym-565976"></a>

## FPCGMetadataElementBase::PassthroughInput

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 515 · function

```
void FPCGMetadataElementBase::PassthroughInput(FPCGContext * Context,TArray<FPCGTaggedData> & Outputs,const int32 Index) const
```

AST · строки 515–552

```
517 Вызывает check(Context)
518 Объявляет — FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context);
520 Объявляет — const UPCGMetadataSettingsBase* Settings = Context->GetInputSettings<UPCGMetadataSettingsBase>();
521 Вызывает check(Settings)
523 Объявляет — const uint32 NumberOfOutputs = Settings->GetResultNum();
524 Объявляет — const uint32 PrimaryPinIndex = Settings->GetInputPinToForward();
527 Если (TimeSlicedContext->GetPerExecutionState().OperandPinData.IsEmpty())
529   Вызывает TimeSlicedContext->GetPerExecutionState().OperandPinData.SetNum(Settings->GetOperandNum())
532 Если (TimeSlicedContext->GetPerExecutionState().OperandPinData[PrimaryPinIndex].IsEmpty())
534   Записывает в TimeSlicedContext->GetPerExecutionState().OperandPinData[PrimaryPinIndex] значение Context->InputData.GetInputsByPin(Settings->GetInputPinLabel(PrimaryPinIndex))
537 Объявляет — const TArray<FPCGTaggedData>& InputsToForward = TimeSlicedContext->GetPerExecutionState().OperandPinData[PrimaryPinIndex];
539 Если (InputsToForward.IsEmpty())
541   Завершает вызов без значения
545 Объявляет — const int32 AdjustedIndex = (Index < InputsToForward.Num()) ? Index : 0;
548 Цикл — for (uint32 I = 0; I < NumberOfOutputs; ++I)
550   Записывает в Outputs.Emplace_GetRef(InputsToForward[AdjustedIndex]).Pin значение Settings->GetOutputPinLabel(I)
```

<a id="sym-565977"></a>

## PCGMetadataOpPrivate::CreateAccessor

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 559 · function

```
void PCGMetadataOpPrivate::CreateAccessor(const FPCGAttributePropertyInputSelector & Selector,const FPCGTaggedData & InputData,PCGMetadataOps::FOperationData & OperationData,const int32 Index)
```

AST · строки 559–566

```
561 Записывает в OperationData.InputSources[Index] значение Selector.CopyAndFixLast(InputData.Data)
562 Объявляет — const FPCGAttributePropertyInputSelector& InputSource = OperationData.InputSources[Index];
564 Записывает в OperationData.InputAccessors[Index] значение PCGAttributeAccessorHelpers::CreateConstAccessor(InputData.Data, InputSource)
565 Записывает в OperationData.InputKeys[Index] значение PCGAttributeAccessorHelpers::CreateConstKeys(InputData.Data, InputSource)
```

<a id="sym-565978"></a>

## PCGMetadataOpPrivate::ValidateAccessor

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 568 · function

```
bool PCGMetadataOpPrivate::ValidateAccessor(const FPCGContext * Context,const UPCGMetadataSettingsBase * Settings,const FPCGTaggedData & InputData,PCGMetadataOps::FOperationData & OperationData,int32 Index)
```

AST · строки 568–614

```
570 Объявляет — const FPCGAttributePropertyInputSelector& InputSource = OperationData.InputSources[Index];
571 Объявляет — const FText InputSourceText = InputSource.GetDisplayText();
573 Если (!OperationData.InputAccessors[Index].IsValid() || !OperationData.InputKeys[Index].IsValid())
575   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("AttributeDoesNotExist", "Attribute/Property '{0}' from pin {1} does not exist"), InputSourceText, FText::FromName(InputData.Pin)))
576   Возвращает false
579 Объявляет — const uint16 AttributeTypeId = OperationData.InputAccessors[Index]->GetUnderlyingType();
582 Объявляет — bool bHasSpecialRequirement = false;
583 Если (!Settings->IsSupportedInputType(AttributeTypeId, Index, bHasSpecialRequirement))
585   Объявляет — const FText AttributeTypeName = PCG::Private::GetTypeNameText(AttributeTypeId);
586   Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("UnsupportedAttributeType", "Attribute/Property '{0}' from pin {1} is not a supported type ('{2}')"), InputSourceText, FText::FromName(InputData.Pin), AttributeTypeName))
590   Возвращает false
593 Если (!bHasSpecialRequirement)
596   Если (OperationData.MostComplexInputType == static_cast<uint16>(EPCGMetadataTypes::Unknown) || PCG::Private::IsMoreComplexType(AttributeTypeId, OperationData.MostComplexInputType))
598     Записывает в OperationData.MostComplexInputType значение AttributeTypeId
600   Иначе
600     Если (OperationData.MostComplexInputType != AttributeTypeId && !PCG::Private::IsBroadcastable(AttributeTypeId, OperationData.MostComplexInputType))
602       Объявляет — const FText AttributeTypeName = PCG::Private::GetTypeNameText(AttributeTypeId);
603       Объявляет — const FText MostComplexTypeName = PCG::Private::GetTypeNameText(OperationData.MostComplexInputType);
604       Вызывает PCGE_LOG_C(Error, GraphAndLog, Context, FText::Format(LOCTEXT("AttributeCannotBeBroadcasted", "Attribute '{0}' (from pin {1}) of type '{2}' cannot be used for operation with type '{3}'"), InputSourceText, FText::FromName(InputData.Pin), AttributeTypeName, MostComplexTypeName))
609       Возвращает false
613 Возвращает true
```

<a id="sym-565979"></a>

## PCGMetadataOpPrivate::ValidateSecondaryInputClassMatches

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 616 · function

```
bool PCGMetadataOpPrivate::ValidateSecondaryInputClassMatches(const FPCGTaggedData & PrimaryInputData,const FPCGTaggedData & SecondaryInputData)
```

AST · строки 616–629

```
619 Объявляет — const UClass* InputPinToForwardClass = (PrimaryInputData.Data ? PrimaryInputData.Data->GetClass() : UPCGParamData::StaticClass());
623 Если (InputPinToForwardClass != SecondaryInputData.Data->GetClass() && !SecondaryInputData.Data->IsA<UPCGParamData>())
625   Возвращает false
628 Возвращает true
```

<a id="sym-565980"></a>

## FPCGMetadataElementBase::PrepareDataInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 632 · function

```
bool FPCGMetadataElementBase::PrepareDataInternal(FPCGContext * Context) const
```

AST · строки 632–1013

```
634 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::PrepareDataInternal)
636 Объявляет — FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context);
637 Вызывает check(TimeSlicedContext)
639 Объявляет — const UPCGMetadataSettingsBase* Settings = Context->GetInputSettings<UPCGMetadataSettingsBase>();
640 Вызывает check(Settings)
642 Объявляет — const uint32 OperandNum = Settings->GetOperandNum();
643 Объявляет — const uint32 ResultNum = Settings->GetResultNum();
645 Вызывает check(OperandNum > 0)
646 Вызывает check(ResultNum <= UPCGMetadataSettingsBase::MaxNumberOfOutputs)
648 Объявляет — const FName PrimaryPinLabel = Settings->GetInputPinLabel(Settings->GetInputPinToForward());
649 Объявляет — const TArray<FPCGTaggedData> PrimaryInputs = Context->InputData.GetInputsByPin(PrimaryPinLabel);
652 Если (!Settings->IsPinDefaultValueActivated(PrimaryPinLabel) && PrimaryInputs.IsEmpty())
654   Возвращает true
657 Объявляет — int32 OperandInputNumMax = 0;
660 Объявляет — EPCGTimeSliceInitResult ExecStateInitResult = TimeSlicedContext->InitializePerExecutionState([this, Settings, &OperandInputNumMax, OperandNum](ContextType* Context, ExecStateType& OutState) -> EPCGTimeSliceInitResult { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::PrepareDataInternal::InitializePerExecutionState); FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context); OutState.DefaultValueOverriddenPins.AddZeroed(OperandNum); OutState.OperandPinData.SetNum(OperandNum); for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex) { const FName CurrentPinLabel = Settings->GetInputPinLabel(OperandPinIndex); const bool bIsInputConnected = Context->Node ? Context->Node->IsInputPinConnected(CurrentPinLabel) : false; TArray<FPCGTaggedData>& CurrentPinInputData = OutState.OperandPinData[OperandPinIndex]; // Override data regardless. CurrentPinInputData = Context->InputData.GetInputsByPin(CurrentPinLabel); const int32 CurrentInputNum = CurrentPinInputData.Num(); // For the current input, no input (0) could be default value and we support N:1 and 1:N if (CurrentInputNum > 1 && OperandInputNumMax > 1 && CurrentInputNum != OperandInputNumMax) { PCGE_LOG(Error, GraphAndLog, LOCTEXT("MismatchedOperandDataCount", "Number of data elements provided on inputs must be 1:N, N:1, or N:N.")); return EPCGTimeSliceInitResult::AbortExecution; } OperandInputNumMax = FMath::Max(OperandInputNumMax, FMath::Max(1, CurrentInputNum)); if (Settings->DefaultValuesAreEnabled() && !bIsInputConnected && CurrentPinInputData.IsEmpty() && Settings->IsPinDefaultValueActivated(CurrentPinLabel)) { FPCGTaggedData& DefaultData = CurrentPinInputData.Emplace_GetRef(); DefaultData.Pin = CurrentPinLabel; // @todo_pcg: Future optimizations/refactors - cache the param data on the settings, or use accessors on the default value struct, etc. // Create from the Default Value Container if it exists DefaultData.Data = Settings->CreateDefaultValueParamData(Context, CurrentPinLabel); // Couldn't create a default value
				if (!DefaultData.Data)
				{
					PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("CantCreateDefaultValue", "Pin '{0}' supports default value but we could not create it."), FText::FromName(CurrentPinLabel)));
					return EPCGTimeSliceInitResult::AbortExecution;
				}
				else
				{
					// Need to make sure the param data is properly tracked by the context to prevent garbage collection
					TimeSlicedContext->TrackObject(DefaultData.Data);

					UPCGMetadata* DefaultParamMetadata = CastChecked<UPCGParamData>(DefaultData.Data)->Metadata;
					if (DefaultParamMetadata->GetLocalItemCount() == 0)
					{
						DefaultParamMetadata->AddEntry();
					}

					OutState.DefaultValueOverriddenPins[OperandPinIndex] = true;
				}
			}

			if (CurrentPinInputData.IsEmpty())
			{
				// If we have no data, there is no operation
				PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("MissingInputDataForPin", "No data provided on pin '{0}'."), FText::FromName(CurrentPinLabel)));
				return EPCGTimeSliceInitResult::NoOperation;
			}
			else if (CurrentPinInputData.Num() != 1 && CurrentPinInputData.Num() != OperandInputNumMax)
			{
				PCGE_LOG(Error, GraphAndLog,
					FText::Format(LOCTEXT("MismatchedDataCountForPin", "Number of data elements ({0}) provided on pin '{1}' doesn't match number of expected elements ({2}). Only 1 input or {2} are supported."), CurrentPinInputData.Num(), FText::FromName(CurrentPinLabel), OperandInputNumMax)); return EPCGTimeSliceInitResult::AbortExecution; } } return EPCGTimeSliceInitResult::Success; });
736 Если (ExecStateInitResult == EPCGTimeSliceInitResult::AbortExecution)
738   Возвращает true
740 Иначе
740   Если (ExecStateInitResult == EPCGTimeSliceInitResult::NoOperation)
744     Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
745     Цикл — for (int IterationIndex = 0; IterationIndex < OperandInputNumMax; ++IterationIndex)
747       Вызывает PassthroughInput(Context, Outputs, IterationIndex)
750     Возвращает true
754 Вызывает TimeSlicedContext->InitializePerIterationStates(OperandInputNumMax, [this, Context, OperandNum, Settings, OperandInputNumMax](IterStateType& OutState, const ExecStateType& ExecState, const uint32 IterationIndex) { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::PrepareDataInternal::InitializePerIterationStates); FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context); TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData; const uint32 NumberOfResults = Settings->GetResultNum(); OutState.Context = Context; // Gathering all the inputs metadata TArray<const UPCGMetadata*> SourceMetadata; TArray<const FPCGMetadataAttributeBase*> SourceAttribute; TArray<FPCGTaggedData> InputTaggedData; SourceMetadata.SetNum(OperandNum); SourceAttribute.SetNum(OperandNum); InputTaggedData.SetNum(OperandNum); // Since we add the output data (in CreateAttribute below) if the operation is valid in the PrepareData, if we ever have a no-op, we have to passthrough the inputs now and not in the Execute. So that the order is respected // in the end. (ie. { Input1(Valid), Input2(No-Op), Input3(Valid) } will have in output { Output1, Input2, Output3 } and not { Output1, Output3, Input2 } if we do the passthrough in the Execute.) auto NoOperation = [this, Context, IterationIndex, &Outputs]() { PassthroughInput(Context, Outputs, IterationIndex); return EPCGTimeSliceInitResult::NoOperation; }; const uint32 PrimaryPinIndex = Settings->GetInputPinToForward(); // Iterate over the inputs and validate for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex) { const TArray<FPCGTaggedData>& CurrentPinInputData = ExecState.OperandPinData[OperandPinIndex]; // The operand inputs must either be N:1 or N:N or 1:N InputTaggedData[OperandPinIndex] = CurrentPinInputData.Num() == 1 ? CurrentPinInputData[0] : CurrentPinInputData[IterationIndex]; // Check if we have any points if (const UPCGBasePointData* PointInput = Cast<const UPCGBasePointData>(InputTaggedData[OperandPinIndex].Data)) { if (PointInput->GetNumPoints() == 0) { const FName CurrentPinLabel = Settings->GetInputPinLabel(OperandPinIndex); // If we have no points, there is no operation PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoPointsForPin", "No points in point data provided on pin {0}"), FText::FromName(CurrentPinLabel))); return NoOperation(); } } SourceMetadata[OperandPinIndex] = InputTaggedData[OperandPinIndex].Data->ConstMetadata(); if (!SourceMetadata[OperandPinIndex]) { const FName CurrentPinLabel = Settings->GetInputPinLabel(OperandPinIndex); // Since this aborts execution, and the user can fix it, it should be a node error PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("InvalidInputDataTypeForPin", "Invalid data provided on pin '{0}', must be of type Spatial or Attribute Set."), FText::FromName(CurrentPinLabel))); return EPCGTimeSliceInitResult::AbortExecution; } } PCGMetadataOps::FOperationData& OperationData = OutState; OperationData.Settings = Settings; OperationData.InputAccessors.SetNum(OperandNum); OperationData.InputKeys.SetNum(OperandNum); OperationData.InputSources.SetNum(OperandNum); OperationData.MostComplexInputType = static_cast<uint16>(EPCGMetadataTypes::Unknown); const FPCGTaggedData& PrimaryPinData = InputTaggedData[PrimaryPinIndex]; // First create an accessor for the input to forward (it's our control data)
		const FPCGAttributePropertyInputSelector PrimarySelector = !ExecState.DefaultValueOverriddenPins[PrimaryPinIndex] ? Settings->GetInputSource(PrimaryPinIndex) : FPCGAttributePropertyInputSelector{};

		PCGMetadataOpPrivate::CreateAccessor(PrimarySelector, PrimaryPinData, OperationData, PrimaryPinIndex);
		if (!PCGMetadataOpPrivate::ValidateAccessor(Context, Settings, PrimaryPinData, OperationData, PrimaryPinIndex))
		{
			return EPCGTimeSliceInitResult::AbortExecution;
		}

		// Update the number of elements to process, it's OK to be 0 if it is an attribute, as we can do a default value operation. OperationData.NumberOfElementsToProcess = OperationData.InputKeys[PrimaryPinIndex]->GetNum(); if (OperationData.NumberOfElementsToProcess == 0 && !OperationData.InputAccessors[PrimaryPinIndex]->IsAttribute()) { PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoElementsInForwardedInput", "No elements in data from forwarded pin '{0}'."), FText::FromName(PrimaryPinData.Pin))); return NoOperation(); } // Create the accessors and validate them for each of the other operands for (uint32 Index = 0; Index < OperandNum; ++Index) { if (Index != PrimaryPinIndex) { // Secondary input class should match the forwarded one if (!PCGMetadataOpPrivate::ValidateSecondaryInputClassMatches(PrimaryPinData, InputTaggedData[Index])) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("InputTypeMismatch", "Data on pin '{0}' is not of the same type than on pin '{1}' and is not an Attribute Set. This is not supported."), FText::FromName(InputTaggedData[Index].Pin), FText::FromName(PrimaryPinData.Pin))); return EPCGTimeSliceInitResult::AbortExecution; } const FPCGAttributePropertyInputSelector Selector = !ExecState.DefaultValueOverriddenPins[Index] ? Settings->GetInputSource(Index) : FPCGAttributePropertyInputSelector{}; PCGMetadataOpPrivate::CreateAccessor(Selector, InputTaggedData[Index], OperationData, Index); if (!PCGMetadataOpPrivate::ValidateAccessor(Context, Settings, InputTaggedData[Index], OperationData, Index)) { return EPCGTimeSliceInitResult::AbortExecution; } const int32 ElementNum = OperationData.InputKeys[Index]->GetNum(); // No elements on secondary pin, early out for no operation, only if it is not an attribute, as we could still do a default value operation if (ElementNum == 0 && !OperationData.InputAccessors[Index]->IsAttribute()) { PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoElementsInInput", "No elements in data from secondary pin '{0}'."), FText::FromName(PrimaryPinData.Pin))); return NoOperation(); } // Verify that the number of elements makes sense if (ElementNum != 0 && OperationData.NumberOfElementsToProcess % ElementNum != 0) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("MismatchInNumberOfElements", "Mismatch between the number of elements from pin '{0}' ({1}) and from pin '{2}' ({3})."), FText::FromName(PrimaryPinData.Pin), OperationData.NumberOfElementsToProcess, FText::FromName(InputTaggedData[Index].Pin), ElementNum)); return EPCGTimeSliceInitResult::AbortExecution; } // If selection is an attribute, get it from the metadata FPCGAttributePropertyInputSelector& InputSource = OperationData.InputSources[Index]; if (InputSource.GetSelection() == EPCGAttributePropertySelection::Attribute) { SourceAttribute[Index] = SourceMetadata[Index]->GetConstAttribute(InputSource.GetName()); } else { SourceAttribute[Index] = nullptr; } } } // At this point, we verified everything, so we can go forward with the computation, depending on the most complex type // So first forward outputs and create the attribute OperationData.OutputAccessors.SetNum(Settings->GetResultNum()); OperationData.OutputKeys.SetNum(Settings->GetResultNum()); const FPCGAttributePropertyOutputSelector OutputTarget = Settings->OutputTarget.CopyAndFixSource(&OperationData.InputSources[PrimaryPinIndex]); // Use implicit capture, since we capture a lot auto CreateAttribute = [&]<typename AttributeType>(uint32 OutputIndex, AttributeType DummyOutValue) -> bool { FPCGTaggedData& OutputTaggedData = Outputs.Add_GetRef(InputTaggedData[PrimaryPinIndex]); OutputTaggedData.Pin = Settings->GetOutputPinLabel(OutputIndex); // In case of property or attribute with extra accessor, we need to validate that the property/attribute can accept the output type. // Verify this before duplicating, because an extra allocation is certainly less costly than duplicating the data. // Do it with a const accessor, since OutputTaggedData.Data is still pointing on the const input data. if (!OutputTarget.IsBasicAttribute()) { const TUniquePtr<const IPCGAttributeAccessor> TempConstAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(OutputTaggedData.Data.Get(), OutputTarget); if (!TempConstAccessor.IsValid()) { PCGLog::Metadata::LogFailToCreateAccessorError(OutputTarget, Context); return false; } if (!PCG::Private::IsBroadcastable(PCG::Private::MetadataTypes<AttributeType>::Id, TempConstAccessor->GetUnderlyingType())) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("AttributeTypeBroadcastFailed_Updated", "Output Attribute/Property '{0}' ({1}) is not compatible with operation output type ({2})."), OutputTarget.GetDisplayText(), PCG::Private::GetTypeNameText(TempConstAccessor->GetUnderlyingType()), PCG::Private::GetTypeNameText<AttributeType>())); return false; } // We have no element to process but we try to write into a property, early out. if (OperationData.NumberOfElementsToProcess == 0 && !TempConstAccessor->IsAttribute()) { PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("NoDefaultValue", "Operation is done on the default value, but output attribute '{0}' does not support default values"), OutputTarget.GetDisplayText()), Context); return false; } } check(InputTaggedData[PrimaryPinIndex].Data); UPCGData* OutputData = InputTaggedData[PrimaryPinIndex].Data->DuplicateData(Context); check(OutputData); OutputTaggedData.Data = OutputData; if (OutputTarget.IsBasicAttribute()) { FPCGMetadataAttributeBase* OutputAttribute = PCGMetadataElementCommon::ClearOrCreateAttribute<AttributeType>(OutputData->MutableMetadata(), OutputTarget); if (!OutputAttribute) { return false; } } OperationData.OutputAccessors[OutputIndex] = PCGAttributeAccessorHelpers::CreateAccessor(OutputData, OutputTarget); if (!OperationData.OutputAccessors[OutputIndex].IsValid()) { return false; } if (OperationData.OutputAccessors[OutputIndex]->IsReadOnly()) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("OutputAccessorIsReadOnly", "Attribute/Property '{0}' is read only."), OutputTarget.GetDisplayText())); return false; } if (OperationData.OutputAccessors[OutputIndex]->IsAttribute() && OperationData.NumberOfElementsToProcess > 1 && !OutputData->ConstMetadata()->MetadataDomainSupportsMultiEntries(OutputData->GetMetadataDomainIDFromSelector(OutputTarget))) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("OutputAccessorIsNotSupportingMultiEntries", "Output attribute '{0}' is on a domain that doesn't support multi entries, but we try to process multiple elements ({1}). It's invalid."), OutputTarget.GetDisplayText(), OperationData.NumberOfElementsToProcess)); return false; } OperationData.OutputKeys[OutputIndex] = PCGAttributeAccessorHelpers::CreateKeys(OutputData, OutputTarget); return OperationData.OutputKeys[OutputIndex].IsValid(); }; auto CreateAllSameAttributes = [NumberOfResults, &CreateAttribute](auto DummyOutValue) -> bool { for (uint32 i = 0; i < NumberOfResults; ++i) { if (!CreateAttribute(i, DummyOutValue)) { return false; } } return true; }; OperationData.OutputType = Settings->GetOutputType(OperationData.MostComplexInputType); bool bCreateAttributeSucceeded = true; if (!Settings->HasDifferentOutputTypes()) { bCreateAttributeSucceeded = PCGMetadataAttribute::CallbackWithRightType(OperationData.OutputType, CreateAllSameAttributes); } else { TArray<uint16> OutputTypes = Settings->GetAllOutputTypes(); check(OutputTypes.Num() == NumberOfResults); for (uint32 i = 0; i < NumberOfResults && bCreateAttributeSucceeded; ++i) { bCreateAttributeSucceeded &= PCGMetadataAttribute::CallbackWithRightType(OutputTypes[i], [&CreateAttribute, i](auto DummyOutValue) -> bool { return CreateAttribute(i, DummyOutValue); }); } } if (!bCreateAttributeSucceeded) { PCGE_LOG(Error, GraphAndLog, LOCTEXT("ErrorCreatingOutputAttributes", "Error while creating output attributes")); return EPCGTimeSliceInitResult::AbortExecution; } OperationData.Settings = Settings; return EPCGTimeSliceInitResult::Success; })
1012 Возвращает true
```

<a id="sym-565981"></a>

## FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0102

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 661 · function

```
EPCGTimeSliceInitResult FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0102(ContextType* Context, ExecStateType& OutState)
```

Лямбда AST · строки 661–734

```
660 Захват лямбды — [this, Settings, &OperandInputNumMax, OperandNum]
662 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::PrepareDataInternal::InitializePerExecutionState)
663 Объявляет — FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context);
664 Вызывает OutState.DefaultValueOverriddenPins.AddZeroed(OperandNum)
665 Вызывает OutState.OperandPinData.SetNum(OperandNum)
667 Цикл — for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex)
669   Объявляет — const FName CurrentPinLabel = Settings->GetInputPinLabel(OperandPinIndex);
670   Объявляет — const bool bIsInputConnected = Context->Node ? Context->Node->IsInputPinConnected(CurrentPinLabel) : false;
671   Объявляет — TArray<FPCGTaggedData>& CurrentPinInputData = OutState.OperandPinData[OperandPinIndex];
673   Записывает в CurrentPinInputData значение Context->InputData.GetInputsByPin(CurrentPinLabel)
675   Объявляет — const int32 CurrentInputNum = CurrentPinInputData.Num();
678   Если (CurrentInputNum > 1 && OperandInputNumMax > 1 && CurrentInputNum != OperandInputNumMax)
680     Вызывает PCGE_LOG(Error, GraphAndLog, LOCTEXT("MismatchedOperandDataCount", "Number of data elements provided on inputs must be 1:N, N:1, or N:N."))
681     Возвращает EPCGTimeSliceInitResult::AbortExecution
684   Записывает в OperandInputNumMax значение FMath::Max(OperandInputNumMax, FMath::Max(1, CurrentInputNum))
686   Если (Settings->DefaultValuesAreEnabled() && !bIsInputConnected && CurrentPinInputData.IsEmpty() && Settings->IsPinDefaultValueActivated(CurrentPinLabel))
688     Объявляет — FPCGTaggedData& DefaultData = CurrentPinInputData.Emplace_GetRef();
689     Записывает в DefaultData.Pin значение CurrentPinLabel
693     Записывает в DefaultData.Data значение Settings->CreateDefaultValueParamData(Context, CurrentPinLabel)
696     Если (!DefaultData.Data)
698       Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("CantCreateDefaultValue", "Pin '{0}' supports default value but we could not create it."), FText::FromName(CurrentPinLabel)))
699       Возвращает EPCGTimeSliceInitResult::AbortExecution
701     Иначе
704       Вызывает TimeSlicedContext->TrackObject(DefaultData.Data)
706       Объявляет — UPCGMetadata* DefaultParamMetadata = CastChecked<UPCGParamData>(DefaultData.Data)->Metadata;
707       Если (DefaultParamMetadata->GetLocalItemCount() == 0)
709         Вызывает DefaultParamMetadata->AddEntry()
712       Записывает в OutState.DefaultValueOverriddenPins[OperandPinIndex] значение true
716   Если (CurrentPinInputData.IsEmpty())
719     Вызывает PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("MissingInputDataForPin", "No data provided on pin '{0}'."), FText::FromName(CurrentPinLabel)))
720     Возвращает EPCGTimeSliceInitResult::NoOperation
722   Иначе
722     Если (CurrentPinInputData.Num() != 1 && CurrentPinInputData.Num() != OperandInputNumMax)
724       Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("MismatchedDataCountForPin", "Number of data elements ({0}) provided on pin '{1}' doesn't match number of expected elements ({2}). Only 1 input or {2} are supported."), CurrentPinInputData.Num(), FText::FromName(CurrentPinLabel), OperandInputNumMax))
729       Возвращает EPCGTimeSliceInitResult::AbortExecution
733 Возвращает EPCGTimeSliceInitResult::Success
```

<a id="sym-565982"></a>

## FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 755 · function

```
FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202(IterStateType& OutState, const ExecStateType& ExecState, const uint32 IterationIndex)
```

Лямбда AST · строки 755–1010

```
754 Захват лямбды — [this, Context, OperandNum, Settings, OperandInputNumMax]
756 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::PrepareDataInternal::InitializePerIterationStates)
757 Объявляет — FPCGMetadataElementBase::ContextType* TimeSlicedContext = static_cast<FPCGMetadataElementBase::ContextType*>(Context);
758 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
759 Объявляет — const uint32 NumberOfResults = Settings->GetResultNum();
761 Записывает в OutState.Context значение Context
764 Объявляет — TArray<const UPCGMetadata*> SourceMetadata;
765 Объявляет — TArray<const FPCGMetadataAttributeBase*> SourceAttribute;
766 Объявляет — TArray<FPCGTaggedData> InputTaggedData;
767 Вызывает SourceMetadata.SetNum(OperandNum)
768 Вызывает SourceAttribute.SetNum(OperandNum)
769 Вызывает InputTaggedData.SetNum(OperandNum)
773 Объявляет — auto NoOperation = [this, Context, IterationIndex, &Outputs]() { PassthroughInput(Context, Outputs, IterationIndex); return EPCGTimeSliceInitResult::NoOperation; };
775 Объявляет — const uint32 PrimaryPinIndex = Settings->GetInputPinToForward();
778 Цикл — for (uint32 OperandPinIndex = 0; OperandPinIndex < OperandNum; ++OperandPinIndex)
780   Объявляет — const TArray<FPCGTaggedData>& CurrentPinInputData = ExecState.OperandPinData[OperandPinIndex];
783   Записывает в InputTaggedData[OperandPinIndex] значение CurrentPinInputData.Num() == 1 ? CurrentPinInputData[0] : CurrentPinInputData[IterationIndex]
786   Если (const UPCGBasePointData* PointInput = Cast<const UPCGBasePointData>(InputTaggedData[OperandPinIndex].Data))
788     Если (PointInput->GetNumPoints() == 0)
790       Объявляет — const FName CurrentPinLabel = Settings->GetInputPinLabel(OperandPinIndex);
792       Вызывает PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoPointsForPin", "No points in point data provided on pin {0}"), FText::FromName(CurrentPinLabel)))
793       Возвращает NoOperation()
797   Записывает в SourceMetadata[OperandPinIndex] значение InputTaggedData[OperandPinIndex].Data->ConstMetadata()
798   Если (!SourceMetadata[OperandPinIndex])
800     Объявляет — const FName CurrentPinLabel = Settings->GetInputPinLabel(OperandPinIndex);
802     Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("InvalidInputDataTypeForPin", "Invalid data provided on pin '{0}', must be of type Spatial or Attribute Set."), FText::FromName(CurrentPinLabel)))
803     Возвращает EPCGTimeSliceInitResult::AbortExecution
807 Объявляет — PCGMetadataOps::FOperationData& OperationData = OutState;
808 Записывает в OperationData.Settings значение Settings
809 Вызывает OperationData.InputAccessors.SetNum(OperandNum)
810 Вызывает OperationData.InputKeys.SetNum(OperandNum)
811 Вызывает OperationData.InputSources.SetNum(OperandNum)
812 Записывает в OperationData.MostComplexInputType значение static_cast<uint16>(EPCGMetadataTypes::Unknown)
814 Объявляет — const FPCGTaggedData& PrimaryPinData = InputTaggedData[PrimaryPinIndex];
817 Объявляет — const FPCGAttributePropertyInputSelector PrimarySelector = !ExecState.DefaultValueOverriddenPins[PrimaryPinIndex] ? Settings->GetInputSource(PrimaryPinIndex) : FPCGAttributePropertyInputSelector{};
819 Вызывает PCGMetadataOpPrivate::CreateAccessor(PrimarySelector, PrimaryPinData, OperationData, PrimaryPinIndex)
820 Если (!PCGMetadataOpPrivate::ValidateAccessor(Context, Settings, PrimaryPinData, OperationData, PrimaryPinIndex))
822   Возвращает EPCGTimeSliceInitResult::AbortExecution
826 Записывает в OperationData.NumberOfElementsToProcess значение OperationData.InputKeys[PrimaryPinIndex]->GetNum()
827 Если (OperationData.NumberOfElementsToProcess == 0 && !OperationData.InputAccessors[PrimaryPinIndex]->IsAttribute())
829   Вызывает PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoElementsInForwardedInput", "No elements in data from forwarded pin '{0}'."), FText::FromName(PrimaryPinData.Pin)))
830   Возвращает NoOperation()
834 Цикл — for (uint32 Index = 0; Index < OperandNum; ++Index)
836   Если (Index != PrimaryPinIndex)
839     Если (!PCGMetadataOpPrivate::ValidateSecondaryInputClassMatches(PrimaryPinData, InputTaggedData[Index]))
841       Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("InputTypeMismatch", "Data on pin '{0}' is not of the same type than on pin '{1}' and is not an Attribute Set. This is not supported."), FText::FromName(InputTaggedData[Index].Pin), FText::FromName(PrimaryPinData.Pin)))
842       Возвращает EPCGTimeSliceInitResult::AbortExecution
845     Объявляет — const FPCGAttributePropertyInputSelector Selector = !ExecState.DefaultValueOverriddenPins[Index] ? Settings->GetInputSource(Index) : FPCGAttributePropertyInputSelector{};
847     Вызывает PCGMetadataOpPrivate::CreateAccessor(Selector, InputTaggedData[Index], OperationData, Index)
848     Если (!PCGMetadataOpPrivate::ValidateAccessor(Context, Settings, InputTaggedData[Index], OperationData, Index))
850       Возвращает EPCGTimeSliceInitResult::AbortExecution
853     Объявляет — const int32 ElementNum = OperationData.InputKeys[Index]->GetNum();
856     Если (ElementNum == 0 && !OperationData.InputAccessors[Index]->IsAttribute())
858       Вызывает PCGE_LOG(Verbose, LogOnly, FText::Format(LOCTEXT("NoElementsInInput", "No elements in data from secondary pin '{0}'."), FText::FromName(PrimaryPinData.Pin)))
859       Возвращает NoOperation()
863     Если (ElementNum != 0 && OperationData.NumberOfElementsToProcess % ElementNum != 0)
865       Вызывает PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("MismatchInNumberOfElements", "Mismatch between the number of elements from pin '{0}' ({1}) and from pin '{2}' ({3})."), FText::FromName(PrimaryPinData.Pin), OperationData.NumberOfElementsToProcess, FText::FromName(InputTaggedData[Index].Pin), ElementNum))
866       Возвращает EPCGTimeSliceInitResult::AbortExecution
870     Объявляет — FPCGAttributePropertyInputSelector& InputSource = OperationData.InputSources[Index];
871     Если (InputSource.GetSelection() == EPCGAttributePropertySelection::Attribute)
873       Записывает в SourceAttribute[Index] значение SourceMetadata[Index]->GetConstAttribute(InputSource.GetName())
875     Иначе
877       Записывает в SourceAttribute[Index] значение nullptr
884 Вызывает OperationData.OutputAccessors.SetNum(Settings->GetResultNum())
885 Вызывает OperationData.OutputKeys.SetNum(Settings->GetResultNum())
887 Объявляет — const FPCGAttributePropertyOutputSelector OutputTarget = Settings->OutputTarget.CopyAndFixSource(&OperationData.InputSources[PrimaryPinIndex]);
890 Объявляет — auto CreateAttribute = [&]<typename AttributeType>(uint32 OutputIndex, AttributeType DummyOutValue) -> bool { FPCGTaggedData& OutputTaggedData = Outputs.Add_GetRef(InputTaggedData[PrimaryPinIndex]); OutputTaggedData.Pin = Settings->GetOutputPinLabel(OutputIndex); // In case of property or attribute with extra accessor, we need to validate that the property/attribute can accept the output type. // Verify this before duplicating, because an extra allocation is certainly less costly than duplicating the data. // Do it with a const accessor, since OutputTaggedData.Data is still pointing on the const input data. if (!OutputTarget.IsBasicAttribute()) { const TUniquePtr<const IPCGAttributeAccessor> TempConstAccessor = PCGAttributeAccessorHelpers::CreateConstAccessor(OutputTaggedData.Data.Get(), OutputTarget); if (!TempConstAccessor.IsValid()) { PCGLog::Metadata::LogFailToCreateAccessorError(OutputTarget, Context); return false; } if (!PCG::Private::IsBroadcastable(PCG::Private::MetadataTypes<AttributeType>::Id, TempConstAccessor->GetUnderlyingType())) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("AttributeTypeBroadcastFailed_Updated", "Output Attribute/Property '{0}' ({1}) is not compatible with operation output type ({2})."), OutputTarget.GetDisplayText(), PCG::Private::GetTypeNameText(TempConstAccessor->GetUnderlyingType()), PCG::Private::GetTypeNameText<AttributeType>())); return false; } // We have no element to process but we try to write into a property, early out. if (OperationData.NumberOfElementsToProcess == 0 && !TempConstAccessor->IsAttribute()) { PCGLog::LogErrorOnGraph(FText::Format(LOCTEXT("NoDefaultValue", "Operation is done on the default value, but output attribute '{0}' does not support default values"), OutputTarget.GetDisplayText()), Context); return false; } } check(InputTaggedData[PrimaryPinIndex].Data); UPCGData* OutputData = InputTaggedData[PrimaryPinIndex].Data->DuplicateData(Context); check(OutputData); OutputTaggedData.Data = OutputData; if (OutputTarget.IsBasicAttribute()) { FPCGMetadataAttributeBase* OutputAttribute = PCGMetadataElementCommon::ClearOrCreateAttribute<AttributeType>(OutputData->MutableMetadata(), OutputTarget); if (!OutputAttribute) { return false; } } OperationData.OutputAccessors[OutputIndex] = PCGAttributeAccessorHelpers::CreateAccessor(OutputData, OutputTarget); if (!OperationData.OutputAccessors[OutputIndex].IsValid()) { return false; } if (OperationData.OutputAccessors[OutputIndex]->IsReadOnly()) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("OutputAccessorIsReadOnly", "Attribute/Property '{0}' is read only."), OutputTarget.GetDisplayText())); return false; } if (OperationData.OutputAccessors[OutputIndex]->IsAttribute() && OperationData.NumberOfElementsToProcess > 1 && !OutputData->ConstMetadata()->MetadataDomainSupportsMultiEntries(OutputData->GetMetadataDomainIDFromSelector(OutputTarget))) { PCGE_LOG(Error, GraphAndLog, FText::Format(LOCTEXT("OutputAccessorIsNotSupportingMultiEntries", "Output attribute '{0}' is on a domain that doesn't support multi entries, but we try to process multiple elements ({1}). It's invalid."), OutputTarget.GetDisplayText(), OperationData.NumberOfElementsToProcess)); return false; } OperationData.OutputKeys[OutputIndex] = PCGAttributeAccessorHelpers::CreateKeys(OutputData, OutputTarget); return OperationData.OutputKeys[OutputIndex].IsValid(); };
966 Объявляет — auto CreateAllSameAttributes = [NumberOfResults, &CreateAttribute](auto DummyOutValue) -> bool { for (uint32 i = 0; i < NumberOfResults; ++i) { if (!CreateAttribute(i, DummyOutValue)) { return false; } } return true; };
979 Записывает в OperationData.OutputType значение Settings->GetOutputType(OperationData.MostComplexInputType)
981 Объявляет — bool bCreateAttributeSucceeded = true;
983 Если (!Settings->HasDifferentOutputTypes())
985   Записывает в bCreateAttributeSucceeded значение PCGMetadataAttribute::CallbackWithRightType(OperationData.OutputType, CreateAllSameAttributes)
987 Иначе
989   Объявляет — TArray<uint16> OutputTypes = Settings->GetAllOutputTypes();
990   Вызывает check(OutputTypes.Num() == NumberOfResults)
992   Цикл — for (uint32 i = 0; i < NumberOfResults && bCreateAttributeSucceeded; ++i)
994     Обновляет bCreateAttributeSucceeded операцией &= с PCGMetadataAttribute::CallbackWithRightType(OutputTypes[i], [&CreateAttribute, i](auto DummyOutValue) -> bool { return CreateAttribute(i, DummyOutValue); })
1001 Если (!bCreateAttributeSucceeded)
1003   Вызывает PCGE_LOG(Error, GraphAndLog, LOCTEXT("ErrorCreatingOutputAttributes", "Error while creating output attributes"))
1004   Возвращает EPCGTimeSliceInitResult::AbortExecution
1007 Записывает в OperationData.Settings значение Settings
1009 Возвращает EPCGTimeSliceInitResult::Success
```

<a id="sym-565983"></a>

## FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202::__anona9ec9abe0302

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 773 · function

```
FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202::__anona9ec9abe0302()
```

Лямбда AST · строки 773–773

```
773 Захват лямбды — [this, Context, IterationIndex, &Outputs]
773 Вызывает PassthroughInput(Context, Outputs, IterationIndex)
773 Возвращает EPCGTimeSliceInitResult::NoOperation
```

<a id="sym-565984"></a>

## FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202::__anona9ec9abe0402

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 967 · function

```
bool FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202::__anona9ec9abe0402(auto DummyOutValue)
```

Лямбда AST · строки 967–977

```
966 Захват лямбды — [NumberOfResults, &CreateAttribute]
968 Цикл — for (uint32 i = 0; i < NumberOfResults; ++i)
970   Если (!CreateAttribute(i, DummyOutValue))
972     Возвращает false
976 Возвращает true
```

<a id="sym-565985"></a>

## FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202::__anona9ec9abe0502

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 995 · function

```
bool FPCGMetadataElementBase::PrepareDataInternal::__anona9ec9abe0202::__anona9ec9abe0502(auto DummyOutValue)
```

Лямбда AST · строки 995–997

```
994 Захват лямбды — [&CreateAttribute, i]
996 Возвращает CreateAttribute(i, DummyOutValue)
```

<a id="sym-565986"></a>

## FPCGMetadataElementBase::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 1015 · function

```
bool FPCGMetadataElementBase::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 1015–1049

```
1017 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataElementBase::Execute)
1018 Объявляет — ContextType* TimeSlicedContext = static_cast<ContextType*>(Context);
1019 Вызывает check(TimeSlicedContext)
1021 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
1024 Если (!TimeSlicedContext->DataIsPreparedForExecution())
1026   Возвращает true
1029 Возвращает ExecuteSlice(TimeSlicedContext, [this, &Outputs](ContextType* Context, const ExecStateType& ExecState, IterStateType& IterState, const uint32 IterationIndex) -> bool { // No operation, so skip the iteration. if (Context->GetIterationStateResult(IterationIndex) == EPCGTimeSliceInitResult::NoOperation) { return true; } const bool bIsDone = DoOperation(IterState); if (bIsDone) { // Make sure the async state is reset, otherwise it means the metadata op is not taking into account time-slicing correctly ensureMsgf(!Context->AsyncState.bStarted, TEXT("Metadata operation has not finish processing the previous data and is starting a new processing.\n" "Make sure that the DoOperation is returning true only when the async processing is done.")); } return bIsDone; })
```

<a id="sym-565987"></a>

## FPCGMetadataElementBase::ExecuteInternal::__anona9ec9abe0602

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataOpElementBase.cpp, строка 1030 · function

```
bool FPCGMetadataElementBase::ExecuteInternal::__anona9ec9abe0602(ContextType* Context, const ExecStateType& ExecState, IterStateType& IterState, const uint32 IterationIndex)
```

Лямбда AST · строки 1030–1048

```
1029 Захват лямбды — [this, &Outputs]
1032 Если (Context->GetIterationStateResult(IterationIndex) == EPCGTimeSliceInitResult::NoOperation)
1034   Возвращает true
1037 Объявляет — const bool bIsDone = DoOperation(IterState);
1039 Если (bIsDone)
1042   Вызывает ensureMsgf(!Context->AsyncState.bStarted, TEXT("Metadata operation has not finish processing the previous data and is starting a new processing.\n" "Make sure that the DoOperation is returning true only when the async processing is done."))
1047 Возвращает bIsDone
```

<a id="sym-565988"></a>

## UPCGMetadataPartitionSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartition.cpp, строка 25 · function

```
TArray<FPCGPinProperties> UPCGMetadataPartitionSettings::OutputPinProperties() const
```

AST · строки 25–31

```
27 Объявляет — TArray<FPCGPinProperties> PinProperties;
28 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
30 Возвращает PinProperties
```

<a id="sym-565989"></a>

## UPCGMetadataPartitionSettings::CreateElement

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartition.cpp, строка 33 · function

```
FPCGElementPtr UPCGMetadataPartitionSettings::CreateElement() const
```

AST · строки 33–36

```
35 Возвращает MakeShared<FPCGMetadataPartitionElement>()
```

<a id="sym-565990"></a>

## UPCGMetadataPartitionSettings::PostLoad

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartition.cpp, строка 38 · function

```
void UPCGMetadataPartitionSettings::PostLoad()
```

AST с фрагментами · строки 38–59

```
40 Вызывает Super::PostLoad()
42 Ветка препроцессора — #if WITH_EDITOR
43   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PartitionAttribute_DEPRECATED != NAME_None)
46   Вызывает PartitionAttributeSelectors.Empty()
47   Вызывает PartitionAttributeSelectors.Emplace_GetRef().SetAttributeName(PartitionAttribute_DEPRECATED)
48   Записывает в PartitionAttribute_DEPRECATED значение NAME_None
51   Если (PartitionAttributeSource_DEPRECATED != FPCGAttributePropertyInputSelector())
53     Вызывает PartitionAttributeSelectors.Empty()
54     Вызывает PartitionAttributeSelectors.Emplace(PartitionAttributeSource_DEPRECATED)
55     Записывает в PartitionAttributeSource_DEPRECATED значение FPCGAttributePropertyInputSelector()
57   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-565991"></a>

## UPCGMetadataPartitionSettings::CreateKernels

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartition.cpp, строка 62 · function

```
void UPCGMetadataPartitionSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,const UPCGNode * InNode,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

AST · строки 62–84

```
64 Если (PartitionAttributeSelectors.IsEmpty())
66   Вызывает ensure(false)
67   Завершает вызов без значения
70 Объявляет — PCGKernelHelpers::FCreateKernelParams CreateParams(InObjectOuter, this, InNode);
72 Объявляет — UPCGMetadataPartitionKernel* PartitionKernel = PCGKernelHelpers::CreateKernel<UPCGMetadataPartitionKernel>(InOutContext, CreateParams, OutKernels, OutEdges);
75 Вызывает CreateParams.NodeOutputPinsToWire.Empty()
77 Объявляет — UPCGCountUniqueAttributeValuesKernel* CountKernel = PCGKernelHelpers::CreateKernel<UPCGCountUniqueAttributeValuesKernel>(InOutContext, CreateParams, OutKernels, OutEdges);
78 Вызывает CountKernel->SetAttributeName(PartitionAttributeSelectors[0].GetAttributeName())
79 Вызывает CountKernel->SetEmitPerDataCounts(true)
80 Вызывает CountKernel->SetMaxNumUniqueValuesSource(EPCGMaxNumUniqueValuesSource::StringKeyValues)
83 Вызывает OutEdges.Emplace(FPCGPinReference(CountKernel, PCGPinConstants::DefaultOutputLabel), FPCGPinReference(PartitionKernel, PCGMetadataPartitionConstants::ElementCountsPinLabel))
```

<a id="sym-565992"></a>

## UPCGMetadataPartitionSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartition.cpp, строка 86 · function

```
void UPCGMetadataPartitionSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

AST с фрагментами · строки 86–96

```
88 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (DataVersion < FPCGCustomVersion::AttributesAndTagsCanContainSpaces)
91 Записывает в bTokenizeOnWhiteSpace значение true
93 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Super::ApplyDeprecation(InOutNode);
```

<a id="sym-565993"></a>

## UPCGMetadataPartitionSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartition.cpp, строка 99 · function

```
FString UPCGMetadataPartitionSettings::GetAdditionalTitleInformation() const
```

AST с фрагментами · строки 99–122

```
101 Ветка препроцессора — #if WITH_EDITOR
102   Если (IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGMetadataPartitionSettings, PartitionAttributeNames)))
104     Возвращает FString()
106   Фрагмент с неоднозначным синтаксисом — else
109 Если (PartitionAttributeSelectors.IsEmpty())
111   Возвращает FString()
114 Объявляет — FString OutString = PartitionAttributeSelectors[0].GetDisplayText().ToString();
115 Цикл — for (int I = 1; I < PartitionAttributeSelectors.Num(); ++I)
117   Обновляет OutString операцией += с ", " + PartitionAttributeSelectors[I].GetDisplayText().ToString()
120 Возвращает OutString
```

<a id="sym-565994"></a>

## FPCGMetadataPartitionElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartition.cpp, строка 124 · function

```
bool FPCGMetadataPartitionElement::ExecuteInternal(FPCGContext * Context) const
```

AST с фрагментами · строки 124–249

```
126 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMetadataPartitionElement::Execute)
127 Вызывает check(Context)
129 Объявляет — const UPCGMetadataPartitionSettings* Settings = Context->GetInputSettings<UPCGMetadataPartitionSettings>();
130 Вызывает check(Settings)
133 Объявляет — TArray<FPCGAttributePropertyInputSelector> OverriddenSelectors;
135 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FString> AttributeNames = Settings->bTokenizeOnWhiteSpace ? PCGHelpers::GetStringArrayFromCommaSeparatedString(Settings->PartitionAttributeNames, Context) : PCGHelpers::GetStringArrayFromCommaSeparatedList(Settings->PartitionAttributeNames);
139 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // If the names are overridden by the user, generate the selectors with them OverriddenSelectors.Reserve(AttributeNames.Num());
143 Перебор — for (const FString& AttributeName : AttributeNames)
145   Вызывает OverriddenSelectors.Emplace_GetRef().Update(AttributeName)
148 Объявляет — const TArray<FPCGAttributePropertyInputSelector>& ActiveSelectors = OverriddenSelectors.IsEmpty() ? Settings->PartitionAttributeSelectors : OverriddenSelectors;
150 Объявляет — TArray<FPCGTaggedData> Inputs = Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel);
151 Объявляет — TArray<FPCGTaggedData>& Outputs = Context->OutputData.TaggedData;
153 Объявляет — TArray<FPCGAttributePropertySelector> PartitionAttributeSources;
154 Вызывает PartitionAttributeSources.SetNum(ActiveSelectors.Num())
156 Если (PartitionAttributeSources.IsEmpty())
158   Записывает в Outputs значение Inputs
159   Возвращает true
162 Объявляет — const bool bAssignIndexPartition = Settings->bAssignIndexPartition;
165 Объявляет — const bool bDoPartition = !bAssignIndexPartition || !Settings->bDoNotPartition;
167 Перебор — for (const FPCGTaggedData& Input : Inputs)
169   Объявляет — const UPCGData* InData = Input.Data;
171   Цикл — for (int32 i = 0; i < PartitionAttributeSources.Num(); ++i)
173     Записывает в PartitionAttributeSources[i] значение static_cast<FPCGAttributePropertySelector>(ActiveSelectors[i].CopyAndFixLast(InData))
176   Если (bDoPartition)
178     Объявляет — TArray<UPCGData*> PartitionDataArray = PCGMetadataPartitionCommon::AttributePartition(InData, PartitionAttributeSources, Context);
180     Цикл — for (int32 i = 0; i < PartitionDataArray.Num(); ++i)
182       Объявляет — UPCGData* PartitionData = PartitionDataArray[i];
184       Вызывает check(PartitionData)
186       Объявляет — FPCGTaggedData& Output = Outputs.Add_GetRef(Input);
187       Записывает в Output.Data значение PartitionData
189       Если (bAssignIndexPartition)
191         Объявляет — UPCGMetadata* Metadata = PartitionData->MutableMetadata();
192         Если (ensure(Metadata))
194           Вызывает Metadata->CreateAttribute<int32>(Settings->PartitionIndexAttributeName, i, /*bAllowInterpolation=*/false, /*bOverrideParent=*/true)
199   Иначе
201     Объявляет — const TArray<TArray<int32>> PartitionDataArray = PCGMetadataPartitionCommon::AttributeGenericPartition(InData, PartitionAttributeSources, Context);
202     Объявляет — FPCGTaggedData& Output = Outputs.Add_GetRef(Input);
204     Если (PartitionDataArray.IsEmpty())
206       Переходит к следующей итерации — continue;
209     Объявляет — UPCGData* OutputData = InData->DuplicateData(Context);
210     Вызывает check(OutputData)
211     Объявляет — UPCGMetadata* Metadata = OutputData->MutableMetadata();
212     Вызывает check(Metadata)
214     Объявляет — FPCGMetadataAttributeBase* AttributePartitionIndex = Metadata->CreateAttribute<int32>(Settings->PartitionIndexAttributeName, 0, /*bAllowInterpolation=*/false, /*bOverrideParent=*/true);
215     Если (!AttributePartitionIndex)
217       Вызывает PCGLog::Metadata::LogFailToCreateAttributeError<int32>(Settings->PartitionIndexAttributeName, Context)
218       Переходит к следующей итерации — continue;
221     Объявляет — const FPCGAttributePropertySelector Selector = FPCGAttributePropertySelector::CreateAttributeSelector(Settings->PartitionIndexAttributeName);
222     Объявляет — TUniquePtr<IPCGAttributeAccessor> Accessor = PCGAttributeAccessorHelpers::CreateAccessor(OutputData, Selector);
223     Объявляет — TUniquePtr<IPCGAttributeAccessorKeys> Keys = PCGAttributeAccessorHelpers::CreateKeys(OutputData, Selector);
226     Если (!ensure(Accessor && Keys))
228       Переходит к следующей итерации — continue;
232     Объявляет — TArray<int32> AllIndexes;
233     Вызывает AllIndexes.SetNumUninitialized(Keys->GetNum())
235     Цикл — for (int32 i = 0; i < PartitionDataArray.Num(); ++i)
237       Перебор — for (int32 j : PartitionDataArray[i])
239         Записывает в AllIndexes[j] значение i
243     Вызывает Accessor->SetRange<int32>(AllIndexes, 0, *Keys)
244     Записывает в Output.Data значение OutputData
248 Возвращает true
```

<a id="sym-565995"></a>

## UPCGMetadataPartitionKernel::IsKernelDataValid

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartitionKernel.cpp, строка 23 · function

```
bool UPCGMetadataPartitionKernel::IsKernelDataValid(const UPCGDataBinding * InDataBinding,FPCGContext * InContext) const
```

AST · строки 23–79

```
25 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGMetadataPartitionKernel::IsKernelDataValid)
27 Если (!Super::IsKernelDataValid(InDataBinding, InContext))
29   Возвращает false
32 Если (InDataBinding)
34   Объявляет — const UPCGMetadataPartitionSettings* MPSettings = CastChecked<UPCGMetadataPartitionSettings>(GetSettings());
35   Объявляет — const FName AttributeName = MPSettings->PartitionAttributeSelectors[0].GetAttributeName();
37   Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputDesc = InDataBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
39   Если (!ensure(InputDesc))
41     Возвращает false
44   Объявляет — FPCGKernelAttributeDesc AttributeDesc;
45   Объявляет — bool bConflictingTypesInData = false;
46   Объявляет — bool bPresentOnAllData = false;
47   Вызывает InputDesc->GetAttributeDesc(AttributeName, AttributeDesc, bConflictingTypesInData, bPresentOnAllData)
49   Если (!bPresentOnAllData)
51     Если (!InputDesc->GetDataDescriptions().IsEmpty())
53       Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("PartitionAttributeMissing", "Partition attribute was not present on all incoming data."), FText::FromName(AttributeName)))
58     Возвращает false
61   Если (bConflictingTypesInData)
63     Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("PartitionAttributeTypeConflict", "Attribute '{0}' encountered with multiple different types in input data."), FText::FromName(AttributeName)))
66     Возвращает false
69   Если (AttributeDesc.GetAttributeKey().GetType() != EPCGKernelAttributeType::StringKey)
71     Вызывает PCG_KERNEL_VALIDATION_ERR(InContext, GetSettings(), FText::Format( LOCTEXT("PartitionAttributeTypeInvalid", "Attribute '{0}' not usable for partitioning, only attributes of type String Key are currently supported."), FText::FromName(AttributeName)))
74     Возвращает false
78 Возвращает true
```

<a id="sym-565996"></a>

## UPCGMetadataPartitionKernel::ComputeOutputBindingDataDesc

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartitionKernel.cpp, строка 81 · function

```
TSharedPtr<const FPCGDataCollectionDesc> UPCGMetadataPartitionKernel::ComputeOutputBindingDataDesc(FName InOutputPinLabel,UPCGDataBinding * InBinding) const
```

AST · строки 81–193

```
83 Вызывает check(InBinding)
85 Объявляет — const UPCGMetadataPartitionSettings* MPSettings = CastChecked<UPCGMetadataPartitionSettings>(GetSettings());
88 Если (!ensure(InOutputPinLabel == PCGPinConstants::DefaultOutputLabel))
90   Возвращает nullptr
93 Объявляет — const FPCGKernelPin InputKernelPin(GetKernelIndex(), PCGPinConstants::DefaultInputLabel, /*bIsInput=*/true);
94 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> InputPinDesc = InBinding->ComputeKernelPinDataDesc(InputKernelPin);
96 Если (!ensure(InputPinDesc))
98   Возвращает nullptr
101 Если (InputPinDesc->GetDataDescriptions().IsEmpty())
103   Вызывает UE_LOGF(LogPCG, Verbose, "UPCGMetadataPartitionKernel: No analysis data found from count kernel.")
104   Возвращает nullptr
107 Объявляет — const TArray<int32> AnalysisDataIndices = InBinding->GetPinInputDataIndices(this, PCGMetadataPartitionConstants::ElementCountsPinLabel);
109 Если (AnalysisDataIndices.Num() != InputPinDesc->GetDataDescriptions().Num())
111   Вызывает UE_LOGF(LogPCG, Error, "UPCGMetadataPartitionKernel: Number of received analysis data items (%d) does not match input data count (%d).", AnalysisDataIndices.Num(), InputPinDesc->GetDataDescriptions().Num())
113   Возвращает nullptr
116 Если (AnalysisDataIndices.IsEmpty())
118   Возвращает nullptr
121 Объявляет — TSharedPtr<FPCGDataCollectionDesc> OutDataDesc = FPCGDataCollectionDesc::MakeShared();
123 Цикл — for (int32 DataIndex = 0; DataIndex < AnalysisDataIndices.Num(); ++DataIndex)
125   Объявляет — const int32 AnalysisDataIndex = AnalysisDataIndices[DataIndex];
127   Вызывает check(InBinding->GetInputDataCollection().TaggedData.IsValidIndex(AnalysisDataIndex))
130   Объявляет — const UPCGParamData* AnalysisResultsData = Cast<UPCGParamData>(InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data);
131   Объявляет — const UPCGMetadata* AnalysisMetadata = AnalysisResultsData ? AnalysisResultsData->ConstMetadata() : nullptr;
133   Объявляет — const FPCGMetadataAttributeBase* AnalysisCountAttributeBase = AnalysisMetadata ? AnalysisMetadata->GetConstAttribute(PCGAttributeAnalysisKernelConstants::ValueCountAttributeName) : nullptr;
135   Объявляет — TArray<uint32> AttributeValueToCount;
137   Если (AnalysisCountAttributeBase && AnalysisCountAttributeBase->GetTypeId() == PCG::Private::MetadataTypes<int32>::Id)
139     Объявляет — const FPCGMetadataAttribute<int32>* CountAttribute = static_cast<const FPCGMetadataAttribute<int32>*>(AnalysisCountAttributeBase);
141     Объявляет — const int32 NumElements = AnalysisMetadata->GetItemCountForChild();
143     Вызывает AttributeValueToCount.Reserve(NumElements)
146     Цикл — for (int64 MetadataKey = 0; MetadataKey < NumElements; ++MetadataKey)
148       Вызывает AttributeValueToCount.Add(CountAttribute->GetValue(MetadataKey))
151   Иначе
153     Вызывает UE_LOGF(LogPCG, Warning, "UPCGMetadataPartitionKernel: No analysis data received.")
155     Если (InBinding->GetInputDataCollection().TaggedData[AnalysisDataIndex].Data->IsA<UPCGProxyForGPUData>())
157       Вызывает UE_LOGF(LogPCG, Error, "Data was not read back.")
160     Возвращает nullptr
163   Объявляет — const int32 PartitionAttributeId = InBinding->GetAttributeId(MPSettings->PartitionAttributeSelectors[0].GetAttributeName(), EPCGKernelAttributeType::StringKey);
165   Цикл — for (int32 Value = 0; Value < AttributeValueToCount.Num(); ++Value)
167     Если (AttributeValueToCount[Value] > 0)
169       Объявляет — FPCGDataDesc& DataDesc = OutDataDesc->GetDataDescriptionsMutable().Emplace_GetRef(EPCGDataType::Point, AttributeValueToCount[Value]);
170       Вызывает DataDesc.GetAttributeDescriptionsMutable().Append(InputPinDesc->GetDataDescriptions()[DataIndex].GetAttributeDescriptions())
171       Вызывает DataDesc.AllocateProperties(InputPinDesc->GetDataDescriptions()[DataIndex].GetAllocatedProperties())
173       Перебор — for (FPCGKernelAttributeDesc& AttributeDesc : DataDesc.GetAttributeDescriptionsMutable())
175         Если (AttributeDesc.GetAttributeId() == PartitionAttributeId)
178           Вызывает AttributeDesc.SetStringKeys(MakeConstArrayView(&Value, 1))
179           Выходит из ближайшего цикла или switch — break;
187 Если (MPSettings->bAssignIndexPartition)
189   Вызывает OutDataDesc->AddAttributeToAllData(FPCGKernelAttributeKey(MPSettings->PartitionIndexAttributeName, EPCGKernelAttributeType::Int), InBinding)
192 Возвращает OutDataDesc
```

<a id="sym-565997"></a>

## UPCGMetadataPartitionKernel::ComputeThreadCount

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartitionKernel.cpp, строка 195 · function

```
int UPCGMetadataPartitionKernel::ComputeThreadCount(const UPCGDataBinding * InBinding) const
```

AST · строки 195–199

```
197 Объявляет — const TSharedPtr<const FPCGDataCollectionDesc> OutputPinDesc = InBinding->GetCachedKernelPinDataDesc(this, PCGPinConstants::DefaultOutputLabel, /*bIsInput=*/false);
198 Возвращает ensure(OutputPinDesc) ? OutputPinDesc->ComputeTotalElementCount() : 0
```

<a id="sym-565998"></a>

## UPCGMetadataPartitionKernel::CreateAdditionalInputDataInterfaces

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartitionKernel.cpp, строка 202 · function

```
void UPCGMetadataPartitionKernel::CreateAdditionalInputDataInterfaces(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<TObjectPtr<UComputeDataInterface>> & OutDataInterfaces) const
```

AST · строки 202–209

```
204 Вызывает Super::CreateAdditionalInputDataInterfaces(InOutContext, InObjectOuter, OutDataInterfaces)
206 Объявляет — TObjectPtr<UPCGMetadataPartitionDataInterface> NodeDI = InOutContext.NewObject_AnyThread<UPCGMetadataPartitionDataInterface>(InObjectOuter);
207 Вызывает NodeDI->SetProducerKernel(this)
208 Вызывает OutDataInterfaces.Add(NodeDI)
```

<a id="sym-565999"></a>

## UPCGMetadataPartitionKernel::GetKernelAttributeKeys

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartitionKernel.cpp, строка 212 · function

```
void UPCGMetadataPartitionKernel::GetKernelAttributeKeys(TArray<FPCGKernelAttributeKey> & OutKeys) const
```

AST · строки 212–232

```
214 Объявляет — const UPCGMetadataPartitionSettings* MPSettings = CastChecked<UPCGMetadataPartitionSettings>(GetSettings());
219 Перебор — for (const FPCGAttributePropertyInputSelector& Selector : MPSettings->PartitionAttributeSelectors)
221   Если (Selector.IsBasicAttribute())
223     Вызывает OutKeys.Add(FPCGKernelAttributeKey(Selector.GetAttributeName(), EPCGKernelAttributeType::StringKey))
228 Если (MPSettings->bAssignIndexPartition)
230   Вызывает OutKeys.AddUnique(FPCGKernelAttributeKey(MPSettings->PartitionIndexAttributeName, EPCGKernelAttributeType::Int))
```

<a id="sym-566000"></a>

## UPCGMetadataPartitionKernel::GetInputPins

Plugins/PCG/Source/PCG/Private/Elements/Metadata/PCGMetadataPartitionKernel.cpp, строка 234 · function

```
void UPCGMetadataPartitionKernel::GetInputPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 234–238

```
236 Вызывает OutPins.Emplace(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point)
237 Вызывает OutPins.Emplace(PCGMetadataPartitionConstants::ElementCountsPinLabel, EPCGDataType::Param)
```

