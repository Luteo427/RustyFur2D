# Записи 1468001–1469000

[По модулям](README.md) · [Предыдущий том](symbols-1468.md) · [Следующий том](symbols-1470.md)

<a id="sym-1468001"></a>

## UE::MovieScene::FEntityLedger::MutateAll::__anone40d66df0202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 544 · function

```
UE::MovieScene::FEntityLedger::MutateAll::__anone40d66df0202(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 544–559

```
543 Захват лямбды — [&Filter, &Mutation, Linker]
545 Объявляет — const FComponentMask& ExistingType = Linker->EntityManager.GetEntityType(EntityID);
546 Если (Filter.Match(ExistingType))
548   Объявляет — FComponentMask NewType = ExistingType;
549   Вызывает Mutation.CreateMutation(&Linker->EntityManager, &NewType)
551   Если (!NewType.CompareSetBits(ExistingType))
553     Вызывает Linker->EntityManager.ChangeEntityType(EntityID, NewType)
555     Объявляет — FEntityInfo EntityInfo = Linker->EntityManager.GetEntity(EntityID);
556     Вызывает Mutation.InitializeEntities(EntityInfo.Data.AsRange(), NewType)
```

<a id="sym-1468002"></a>

## UE::MovieScene::IsValidUint16

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 69 · function

```
bool UE::MovieScene::IsValidUint16(int32 Test)
```

AST · строки 69–72

```
71 Возвращает (Test & 0xFFFF0000) == 0
```

<a id="sym-1468003"></a>

## UE::MovieScene::FEntityInitializer::AddEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 76 · function

```
void UE::MovieScene::FEntityInitializer::AddEntity(FEntityAllocation * Allocation,int32 ActualOffsetWithinAllocation,FMovieSceneEntityID EntityID)
```

AST · строки 76–84

```
78 Вызывает check( IsValidUint16(ActualOffsetWithinAllocation) )
79 Вызывает check(ActualOffsetWithinAllocation == Allocation->Size)
82 Записывает в Allocation->EntityIDs[ActualOffsetWithinAllocation] значение EntityID
83 Операция — ++Allocation->Size
```

<a id="sym-1468004"></a>

## UE::MovieScene::FEntityInitializer::MoveEntryIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 86 · function

```
void UE::MovieScene::FEntityInitializer::MoveEntryIndex(FEntityAllocation * Allocation,int32 InCurrentOffset,int32 InNewOffset)
```

AST · строки 86–91

```
88 Вызывает check( IsValidUint16(InCurrentOffset) && IsValidUint16(InNewOffset) && InNewOffset < Allocation->Size )
90 Записывает в Allocation->EntityIDs[InNewOffset] значение Allocation->EntityIDs[InCurrentOffset]
```

<a id="sym-1468005"></a>

## UE::MovieScene::FEntityInitializer::MigrateAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 93 · function

```
void UE::MovieScene::FEntityInitializer::MigrateAllocation(FEntityAllocation * DestAllocation,FEntityAllocation * SrcAllocation,const FComponentRegistry * InComponentRegistry)
```

AST · строки 93–131

```
95 Вызывает check(DestAllocation->Capacity - DestAllocation->Size >= SrcAllocation->Size)
97 Объявляет — const int32 NumEntities = SrcAllocation->Size;
98 Объявляет — const int32 DstStartOffset = DestAllocation->Size;
100 Обновляет DestAllocation->Size операцией += с SrcAllocation->Size
103 Вызывает FMemory::Memcpy(DestAllocation->EntityIDs + DstStartOffset, SrcAllocation->EntityIDs, sizeof(FMovieSceneEntityID)*NumEntities)
105 Объявляет — TArrayView<const FComponentHeader> DstHeaders = DestAllocation->GetComponentHeaders();
106 Объявляет — TArrayView<const FComponentHeader> SrcHeaders = SrcAllocation->GetComponentHeaders();
108 Вызывает check(DstHeaders.Num() == SrcHeaders.Num())
110 Цикл — for (int32 HeaderIndex = 0; HeaderIndex < DstHeaders.Num(); ++HeaderIndex)
112   Объявляет — const FComponentHeader* SrcHeader = &SrcHeaders[HeaderIndex];
113   Объявляет — const FComponentHeader* DstHeader = &DstHeaders[HeaderIndex];
115   Вызывает check(DstHeader->ComponentType == SrcHeader->ComponentType)
116   Если (!SrcHeader->IsTag())
118     Объявляет — const FComponentTypeInfo& ComponentTypeInfo = InComponentRegistry->GetComponentTypeChecked(SrcHeader->ComponentType);
120     Объявляет — void* DstValue = DstHeader->GetValuePtr(DstStartOffset);
121     Объявляет — void* SrcValue = SrcHeader->GetValuePtr(0);
123     Вызывает ComponentTypeInfo.RelocateConstructItems(DstValue, SrcValue, NumEntities)
126     Записывает в SrcHeader->Components значение nullptr
130 Записывает в SrcAllocation->Size значение 0
```

<a id="sym-1468006"></a>

## UE::MovieScene::FEntityInitializer::SetEntryIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 133 · function

```
void UE::MovieScene::FEntityInitializer::SetEntryIndex(FEntityAllocation * Allocation,int32 InEntityOffset,FMovieSceneEntityID EntityID)
```

AST · строки 133–138

```
135 Вызывает check( IsValidUint16(InEntityOffset) && InEntityOffset < Allocation->Size && EntityID )
137 Записывает в Allocation->EntityIDs[InEntityOffset] значение EntityID
```

<a id="sym-1468007"></a>

## UE::MovieScene::FEntityInitializer::FreeEntryIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 140 · function

```
void UE::MovieScene::FEntityInitializer::FreeEntryIndex(FEntityAllocation * Allocation,int32 EntityIndex)
```

AST · строки 140–147

```
142 Вызывает check( IsValidUint16(EntityIndex) )
145 Записывает в Allocation->EntityIDs[EntityIndex] значение FMovieSceneEntityID::Invalid()
146 Операция — --Allocation->Size
```

<a id="sym-1468008"></a>

## UE::MovieScene::FEntityInitializer::Initialize

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 165 · function

```
FEntityAllocation * UE::MovieScene::FEntityInitializer::Initialize(const FEntityManager & EntityManager,const FComponentMask & EntityComponentMask,const FEntityAllocationInitializationInfo & InitInfo)
```

AST с фрагментами · строки 165–279

```
167 Объявляет — const FEntityAllocationWriteContext WriteContext(EntityManager);
168 Вызывает check(IsValidUint16(InitInfo.NumComponents))
171 Объявляет — const SIZE_T RawStructSize = sizeof(FEntityAllocation);
172 Объявляет — const SIZE_T TotalAllocationSize = RawStructSize + alignof(FComponentHeader) + InitInfo.SizeofComponentHeaders + alignof(FMovieSceneEntityID) + InitInfo.SizeofEntityIDs;
177 Объявляет — uint8* const AllocationStart = (uint8*)FMemory::Malloc(TotalAllocationSize);
178 Объявляет — FEntityAllocation* const Allocation = new (AllocationStart) FEntityAllocation();
181 Записывает в Allocation->UniqueID значение InitInfo.AllocationID
182 Записывает в Allocation->NumComponents значение InitInfo.NumComponents
183 Записывает в Allocation->Size значение 0
184 Записывает в Allocation->Capacity значение InitInfo.InitialCapacity
185 Записывает в Allocation->MaxCapacity значение InitInfo.MaxCapacity
186 Записывает в Allocation->SerialNumber значение WriteContext.GetSystemSerial()
191 Объявляет — uint8* RawComponentHeadersPtr = AllocationStart + sizeof(FEntityAllocation);
192 Записывает в Allocation->ComponentHeaders значение reinterpret_cast<FComponentHeader*>(Align(RawComponentHeadersPtr, alignof(FComponentHeader)))
195 Объявляет — uint8* RawEntityIDsPtr = reinterpret_cast<uint8*>(Allocation->ComponentHeaders) + InitInfo.SizeofComponentHeaders;
196 Записывает в Allocation->EntityIDs значение reinterpret_cast<FMovieSceneEntityID*>(Align(RawEntityIDsPtr, alignof(FMovieSceneEntityID)))
199 Вызывает check((InitInfo.SizeofComponentData > 0 && InitInfo.MigrateComponentDataFrom == nullptr) || (InitInfo.SizeofComponentData == 0 && InitInfo.MigrateComponentDataFrom != nullptr))
201 Если (InitInfo.MigrateComponentDataFrom != nullptr)
203   Записывает в Allocation->ComponentData значение InitInfo.MigrateComponentDataFrom->ComponentData
206   Записывает в InitInfo.MigrateComponentDataFrom->ComponentData значение nullptr
207   Перебор — for (FComponentHeader& ComponentHeader : InitInfo.MigrateComponentDataFrom->GetComponentHeaders())
209     Записывает в ComponentHeader.Components значение nullptr
212 Иначе
212   Если (InitInfo.SizeofComponentData > 0)
214     Объявляет — uint8* const ComponentDataPtrStart = (uint8*)FMemory::Malloc(InitInfo.SizeofComponentData);
215     Записывает в Allocation->ComponentData значение ComponentDataPtrStart
220 Объявляет — uint8* ComponentDataPtr = Allocation->ComponentData;
221 Объявляет — FComponentHeader* Header = Allocation->ComponentHeaders;
223 Цикл — for (FComponentMaskIterator It = EntityComponentMask.Iterate(); It; ++It, ++Header)
225   Объявляет — FComponentTypeID ComponentTypeID = FComponentTypeID::FromBitIndex(It.GetIndex());
226   Объявляет — const FComponentTypeInfo& TypeInfo = EntityManager.GetComponents()->GetComponentTypeChecked(ComponentTypeID);
228   Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
229     Если (GRichComponentDebugging)
231       Вызывает TypeInfo.DebugInfo->InitializeComponentHeader(Header)
232       Записывает в Header->Size значение &Allocation->Size
234     Фрагмент с неоднозначным синтаксисом — else
237   Операция — UE_AUTORTFM_OPEN { new (Header) FComponentHeader(); }
242   Вложенное определение — UE_AUTORTFM_ONABORT(Header)
245   Операция — ;
248   Записывает в Header->ComponentType значение ComponentTypeID
249   Записывает в Header->Sizeof значение TypeInfo.Sizeof
250   Вызывает Header->PostWriteComponents(WriteContext)
251   Если (TypeInfo.IsTag())
253     Записывает в Header->Components значение nullptr
255   Иначе
258     Объявляет — uint8 Alignment = FMath::Max<uint8>(PLATFORM_CACHE_LINE_SIZE, TypeInfo.Alignment);
259     Записывает в ComponentDataPtr значение Align(ComponentDataPtr, Alignment)
261     Вызывает Header->ScheduledAccessCount.exchange(0, std::memory_order_relaxed)
262     Записывает в Header->Components значение reinterpret_cast<uint8*>(ComponentDataPtr)
264     Вызывает check(IsAligned(Header->Components, TypeInfo.Alignment))
266     Обновляет ComponentDataPtr операцией += с TypeInfo.Sizeof * InitInfo.InitialCapacity
268     Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
269       Если (GRichComponentDebugging)
271         Вызывает TypeInfo.DebugInfo->InitializeDebugComponentData(*Header, InitInfo.InitialCapacity)
278 Возвращает Allocation
```

<a id="sym-1468009"></a>

## UE::MovieScene::FEntityInitializer::Duplicate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 281 · function

```
void UE::MovieScene::FEntityInitializer::Duplicate(FEntityAllocation * Dest,const FEntityAllocation * Source)
```

AST · строки 281–285

```
283 Записывает в Dest->Size значение Source->Size
284 Вызывает FMemory::Memcpy(Dest->EntityIDs, Source->EntityIDs, sizeof(FMovieSceneEntityID)*Source->Size)
```

<a id="sym-1468010"></a>

## UE::MovieScene::FEntityInitializer::TearDown

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 287 · function

```
void UE::MovieScene::FEntityInitializer::TearDown(FEntityAllocation * Allocation)
```

AST · строки 287–295

```
289 Вызывает check(Allocation != nullptr)
290 Если (Allocation->ComponentData != nullptr)
292   Вызывает FMemory::Free(Allocation->ComponentData)
294 Вызывает FMemory::Free(Allocation)
```

<a id="sym-1468011"></a>

## UE::MovieScene::FFreeEntityOperation::MarkAllocationForFree

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 299 · function

```
void UE::MovieScene::FFreeEntityOperation::MarkAllocationForFree(int32 AllocationIndex)
```

Передаёт управление AllocationsToDestroy.Add с аргументами AllocationIndex. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает AllocationsToDestroy.Add(AllocationIndex)
```

<a id="sym-1468012"></a>

## UE::MovieScene::FFreeEntityOperation::MarkEntityForFree

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 304 · function

```
void UE::MovieScene::FFreeEntityOperation::MarkEntityForFree(FMovieSceneEntityID EntityID)
```

Передаёт управление LooseEntitiesToDestroy.Add с аргументами EntityID. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает LooseEntitiesToDestroy.Add(EntityID)
```

<a id="sym-1468013"></a>

## UE::MovieScene::FFreeEntityOperation::Commit

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 309 · function

```
FFreeEntityOperation::FCommitData UE::MovieScene::FFreeEntityOperation::Commit() const
```

AST · строки 309–400

```
311 Объявляет — FFreeEntityOperation::FCommitData CommitData;
313 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
315 Объявляет — TArray<FMovieSceneEntityID, TInlineAllocator<16>> EntitiesScratch;
317 Объявляет — auto MarkChildrenForFree = [this, &EntitiesScratch, &CommitData, BuiltInComponents](FMovieSceneEntityID Entity) { for (auto ChildIt = this->EntityManager->ParentToChild.CreateKeyIterator(Entity); ChildIt; ++ChildIt) { EntitiesScratch.Add(ChildIt.Value()); } while (EntitiesScratch.Num() != 0) { const int32 StartNum = EntitiesScratch.Num(); for (int32 MarkIndex = 0; MarkIndex < StartNum; ++MarkIndex) { FMovieSceneEntityID MarkedEntity = EntitiesScratch[MarkIndex]; FEntityManager::FEntityLocation Location = EntityManager->EntityLocations[MarkedEntity.AsIndex()]; if (Location.IsValid()) { ensureAlwaysMsgf(EntityManager->EntityAllocationMasks[Location.GetAllocationIndex()].Contains(BuiltInComponents->Tags.NeedsUnlink), TEXT("Attempting to free an entity that has not been unlinked - this might result in stale references")); FAllocationMask& Mask = CommitData.AllocationsToEntities.FindOrAdd(Location.GetAllocationIndex()); if (!Mask.bDestroyAllocation) { const int32 BitIndex = Location.GetEntryIndexWithinAllocation(); Mask.Mask.PadToNum(BitIndex + 1, false); Mask.Mask[BitIndex] = true; } } else { CommitData.EmptyEntities.Add(MarkedEntity); } // Mark all children for (auto ChildIt = EntityManager->ParentToChild.CreateKeyIterator(MarkedEntity); ChildIt; ++ChildIt) { EntitiesScratch.Add(ChildIt.Value()); } } // Remove current iteration EntitiesScratch.RemoveAtSwap(0, StartNum, EAllowShrinking::No); } };
365 Перебор — for (int32 AllocationIndex : AllocationsToDestroy)
367   Объявляет — FEntityAllocation* Allocation = EntityManager->EntityAllocations[AllocationIndex];
369   Записывает в CommitData.AllocationsToEntities.Add(AllocationIndex).bDestroyAllocation значение true
371   Перебор — for (FMovieSceneEntityID Entity : Allocation->GetEntityIDs())
373     Вызывает MarkChildrenForFree(Entity)
377 Перебор — for (FMovieSceneEntityID Entity : LooseEntitiesToDestroy)
379   Объявляет — FEntityManager::FEntityLocation Location = EntityManager->EntityLocations[Entity.AsIndex()];
380   Если (Location.IsValid())
382     Объявляет — FAllocationMask& Mask = CommitData.AllocationsToEntities.FindOrAdd(Location.GetAllocationIndex());
383     Если (!Mask.bDestroyAllocation)
385       Объявляет — const int32 BitIndex = Location.GetEntryIndexWithinAllocation();
387       Вызывает Mask.Mask.PadToNum(BitIndex + 1, false)
388       Записывает в Mask.Mask[BitIndex] значение true
391   Иначе
393     Вызывает CommitData.EmptyEntities.Add(Entity)
396   Вызывает MarkChildrenForFree(Entity)
399 Возвращает CommitData
```

<a id="sym-1468014"></a>

## UE::MovieScene::FFreeEntityOperation::Commit::__anon5e90c4e70102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 318 · function

```
UE::MovieScene::FFreeEntityOperation::Commit::__anon5e90c4e70102(FMovieSceneEntityID Entity)
```

Лямбда AST · строки 318–361

```
317 Захват лямбды — [this, &EntitiesScratch, &CommitData, BuiltInComponents]
319 Цикл — for (auto ChildIt = this->EntityManager->ParentToChild.CreateKeyIterator(Entity); ChildIt; ++ChildIt)
321   Вызывает EntitiesScratch.Add(ChildIt.Value())
324 Цикл с условием — while (EntitiesScratch.Num() != 0)
326   Объявляет — const int32 StartNum = EntitiesScratch.Num();
328   Цикл — for (int32 MarkIndex = 0; MarkIndex < StartNum; ++MarkIndex)
330     Объявляет — FMovieSceneEntityID MarkedEntity = EntitiesScratch[MarkIndex];
332     Объявляет — FEntityManager::FEntityLocation Location = EntityManager->EntityLocations[MarkedEntity.AsIndex()];
333     Если (Location.IsValid())
335       Вызывает ensureAlwaysMsgf(EntityManager->EntityAllocationMasks[Location.GetAllocationIndex()].Contains(BuiltInComponents->Tags.NeedsUnlink), TEXT("Attempting to free an entity that has not been unlinked - this might result in stale references"))
337       Объявляет — FAllocationMask& Mask = CommitData.AllocationsToEntities.FindOrAdd(Location.GetAllocationIndex());
338       Если (!Mask.bDestroyAllocation)
340         Объявляет — const int32 BitIndex = Location.GetEntryIndexWithinAllocation();
342         Вызывает Mask.Mask.PadToNum(BitIndex + 1, false)
343         Записывает в Mask.Mask[BitIndex] значение true
346     Иначе
348       Вызывает CommitData.EmptyEntities.Add(MarkedEntity)
352     Цикл — for (auto ChildIt = EntityManager->ParentToChild.CreateKeyIterator(MarkedEntity); ChildIt; ++ChildIt)
354       Вызывает EntitiesScratch.Add(ChildIt.Value())
359   Вызывает EntitiesScratch.RemoveAtSwap(0, StartNum, EAllowShrinking::No)
```

<a id="sym-1468015"></a>

## UE::MovieScene::FEntityManager::FEntityManager

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 402 · function

```
UE::MovieScene::FEntityManager::FEntityManager()
```

AST · строки 402–425

```
404 Записывает в IterationCount значение 0
405 Записывает в NextAllocationID значение 0
406 Записывает в CurrentHandleGeneration значение 0
407 Записывает в bHandleGenerationStale значение false
408 Записывает в GatherThread значение ENamedThreads::AnyThread
409 Записывает в DispatchThread значение ENamedThreads::AnyThread
410 Записывает в ManagerDebugName значение TEXT("UE::MovieScene::FEntityManager")
411 Записывает в LockdownState значение ELockdownState::Unlocked
412 Записывает в SystemSerialNumber значение 1
413 Записывает в StructureMutationSystemSerialNumber значение 0
414 Записывает в ThreadingModel значение EEntityThreadingModel::NoThreading
416 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
417   Если (!GRichComponentDebuggingInitialized)
419     Записывает в GRichComponentDebugging значение FPlatformMisc::IsDebuggerPresent()
420     Записывает в GRichComponentDebuggingInitialized значение true
423   Записывает в RichComponentDebuggingPtr значение &GRichComponentDebugging
```

<a id="sym-1468016"></a>

## UE::MovieScene::FEntityManager::~FEntityManager

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 427 · function

```
UE::MovieScene::FEntityManager::~FEntityManager()
```

AST · строки 427–434

```
430 Перебор — for (FEntityAllocation* Allocation : EntityAllocations)
432   Вызывает DestroyAllocation(Allocation)
```

<a id="sym-1468017"></a>

## UE::MovieScene::FEntityManager::DestroyAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 436 · function

```
void UE::MovieScene::FEntityManager::DestroyAllocation(FEntityAllocation * Allocation,bool bDestructComponentData)
```

AST · строки 436–455

```
438 Вызывает CheckCanChangeStructure()
440 Если (Allocation->Num() > 0 && bDestructComponentData)
442   Перебор — for (const FComponentHeader& Header : Allocation->GetComponentHeaders())
444     Если (Header.HasData())
446       Вызывает check(Header.Components != nullptr)
447       Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(Header.ComponentType);
448       Вызывает ComponentTypeInfo.DestructItems(Header.Components, Allocation->Num())
453 Вызывает Allocation->~FEntityAllocation()
454 Вызывает FEntityInitializer::TearDown(Allocation)
```

<a id="sym-1468018"></a>

## UE::MovieScene::FEntityManager::Destroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 457 · function

```
void UE::MovieScene::FEntityManager::Destroy()
```

AST · строки 457–475

```
459 Вызывает CheckCanChangeStructure()
461 Записывает в bHandleGenerationStale значение true
462 Вызывает EntityGenerationMap.Reset()
464 Перебор — for (FEntityAllocation* Allocation : EntityAllocations)
466   Вызывает DestroyAllocation(Allocation)
468 Вызывает EntityLocations.Reset()
469 Вызывает AllocationsWithCapacity.Reset()
470 Вызывает EntityAllocationMasks.Reset()
471 Вызывает EntityAllocations.Reset()
472 Вызывает ParentToChild.Reset()
474 Вызывает OnStructureChanged()
```

<a id="sym-1468019"></a>

## UE::MovieScene::FEntityManager::AllocateEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 477 · function

```
FMovieSceneEntityID UE::MovieScene::FEntityManager::AllocateEntity()
```

AST · строки 477–484

```
479 Вызывает CheckCanChangeStructure()
481 Объявляет — const int32 NewEntityIndex = EntityLocations.Add(FEntityLocation());
483 Возвращает FMovieSceneEntityID::FromIndex(NewEntityIndex)
```

<a id="sym-1468020"></a>

## UE::MovieScene::FEntityManager::AllocateEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 486 · function

```
FEntityInfo UE::MovieScene::FEntityManager::AllocateEntity(const FComponentMask & EntityComponentMask)
```

AST · строки 486–514

```
488 Если (EntityComponentMask.Find(true) == INDEX_NONE)
490   Объявляет — FMovieSceneEntityID NewEntityID = AllocateEntity();
491   Возвращает FEntityInfo{ FEntityDataLocation{ nullptr, INDEX_NONE }, NewEntityID }
494 Вызывает checkf(LockdownState == ELockdownState::Unlocked, TEXT("Structural changes to the entity manager are not permitted while it is locked down"))
496 Вызывает CheckCanChangeStructure()
498 Объявляет — const int32 NewEntityIndex = EntityLocations.Add(FEntityLocation{});
499 Объявляет — FMovieSceneEntityID NewEntityID = FMovieSceneEntityID::FromIndex(NewEntityIndex);
501 Объявляет — int32 AllocationIndex = GetOrCreateAllocationWithSlack(EntityComponentMask);
502 Объявляет — int32 EntryIndexWithinAllocation = AddEntityToAllocation(AllocationIndex, NewEntityID);
504 Вызывает EntityLocations[NewEntityIndex].Set(AllocationIndex, EntryIndexWithinAllocation)
506 Объявляет — FEntityInfo NewEntity = { FEntityDataLocation { EntityAllocations[AllocationIndex], EntryIndexWithinAllocation }, NewEntityID };
511 Вызывает OnStructureChanged()
513 Возвращает NewEntity
```

<a id="sym-1468021"></a>

## UE::MovieScene::FEntityManager::AllocateContiguousEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 516 · function

```
FEntityDataLocation UE::MovieScene::FEntityManager::AllocateContiguousEntities(const FComponentMask & EntityComponentMask,int32 * InOutNum)
```

AST · строки 516–550

```
518 Вызывает check(InOutNum && *InOutNum >= 1)
520 Вызывает CheckCanChangeStructure()
522 Объявляет — const int32 AllocationIndex = GetOrCreateAllocationWithSlack(EntityComponentMask, InOutNum);
523 Объявляет — const int32 NumAllocated = *InOutNum;
525 Объявляет — const int32 FirstEntityIndex = EntityLocations.Add(FEntityLocation{});
526 Объявляет — FMovieSceneEntityID FirstEntityID = FMovieSceneEntityID::FromIndex(FirstEntityIndex);
528 Объявляет — int32 FirstComponentOffset = AddEntityToAllocation(AllocationIndex, FirstEntityID);
529 Вызывает EntityLocations[FirstEntityIndex].Set(AllocationIndex, FirstComponentOffset)
531 Цикл — for (int32 Index = 1; Index < NumAllocated; ++Index)
533   Объявляет — const int32 NewEntityIndex = EntityLocations.Add(FEntityLocation{});
534   Объявляет — FMovieSceneEntityID NewEntityID = FMovieSceneEntityID::FromIndex(NewEntityIndex);
536   Объявляет — int32 EntryIndexWithinAllocation = AddEntityToAllocation(AllocationIndex, NewEntityID);
537   Вызывает EntityLocations[NewEntityIndex].Set(AllocationIndex, EntryIndexWithinAllocation)
540 Объявляет — FEntityDataLocation DataLocation = { EntityAllocations[AllocationIndex], FirstComponentOffset };
545 Вызывает CheckInvariants()
547 Вызывает OnStructureChanged()
549 Возвращает DataLocation
```

<a id="sym-1468022"></a>

## UE::MovieScene::FEntityManager::GetEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 552 · function

```
FEntityInfo UE::MovieScene::FEntityManager::GetEntity(FMovieSceneEntityID EntityID) const
```

AST · строки 552–564

```
554 Объявляет — const int32 Index = EntityID.AsIndex();
555 Вызывает check(EntityLocations.IsValidIndex(Index))
557 Объявляет — FEntityLocation Location = EntityLocations[Index];
558 Если (Location.IsValid())
560   Возвращает FEntityInfo { FEntityDataLocation{ EntityAllocations[Location.GetAllocationIndex()], Location.GetEntryIndexWithinAllocation() }, EntityID }
563 Возвращает FEntityInfo { FEntityDataLocation{ nullptr, INDEX_NONE }, EntityID }
```

<a id="sym-1468023"></a>

## UE::MovieScene::FEntityManager::GetEntityHandle

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 566 · function

```
FEntityHandle UE::MovieScene::FEntityManager::GetEntityHandle(FMovieSceneEntityID EntityID)
```

AST · строки 566–585

```
568 Если (!EntityID)
570   Возвращает FEntityHandle{}
573 Вызывает checkSlow(EntityLocations.IsValidIndex(EntityID.AsIndex()))
576 Объявляет — const uint32* ExistingGeneration = EntityGenerationMap.Find(EntityID);
577 Если (ExistingGeneration)
579   Возвращает FEntityHandle(EntityID, *ExistingGeneration)
582 Объявляет — const uint32 NewHandleGeneration = GetHandleGeneration();
583 Вызывает EntityGenerationMap.Add(EntityID, NewHandleGeneration)
584 Возвращает FEntityHandle(EntityID, NewHandleGeneration)
```

<a id="sym-1468024"></a>

## UE::MovieScene::FEntityManager::IsHandleValid

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 587 · function

```
bool UE::MovieScene::FEntityManager::IsHandleValid(FEntityHandle InEntityHandle) const
```

AST · строки 587–596

```
589 Если (!InEntityHandle.ID)
591   Возвращает false
594 Объявляет — const uint32* Generation = EntityGenerationMap.Find(InEntityHandle.ID);
595 Возвращает Generation && *Generation == InEntityHandle.HandleGeneration
```

<a id="sym-1468025"></a>

## UE::MovieScene::FEntityManager::ComputeThreadingModel

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 598 · function

```
EEntityThreadingModel UE::MovieScene::FEntityManager::ComputeThreadingModel() const
```

AST · строки 598–607

```
600 Объявляет — const bool bCanThread = FPlatformProcess::SupportsMultithreading();
602 Объявляет — const bool bShouldThread = bCanThread && (EntityAllocations.Num() >= GThreadedEvaluationAllocationThreshold || EntityLocations.Num() >= GThreadedEvaluationEntityThreshold);
606 Возвращает bShouldThread ? EEntityThreadingModel::TaskGraph : EEntityThreadingModel::NoThreading
```

<a id="sym-1468026"></a>

## UE::MovieScene::FEntityManager::GetThreadingModel

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 609 · function

```
EEntityThreadingModel UE::MovieScene::FEntityManager::GetThreadingModel() const
```

AST · строки 609–612

```
611 Возвращает ThreadingModel
```

<a id="sym-1468027"></a>

## UE::MovieScene::FEntityManager::UpdateThreadingModel

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 614 · function

```
void UE::MovieScene::FEntityManager::UpdateThreadingModel()
```

AST · строки 614–617

```
616 Записывает в ThreadingModel значение ComputeThreadingModel()
```

<a id="sym-1468028"></a>

## UE::MovieScene::FEntityManager::GetAccumulatedMask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 619 · function

```
const FComponentMask & UE::MovieScene::FEntityManager::GetAccumulatedMask() const
```

Границы Ctags · строки 619–634

```
621 Объявляет — FEntityManager* This = const_cast<FEntityManager*>(this);
623 Если (This->bAccumulatedMaskStale == true)
625   Вызывает This->AccumulatedMask.Reset()
626   Перебор — for (const FComponentMask& Mask : EntityAllocationMasks)
628     Вызывает This->AccumulatedMask.CombineWithBitwiseOR(Mask, EBitwiseOperatorFlags::MaxSize)
630   Записывает в This->bAccumulatedMaskStale значение false
633 Возвращает AccumulatedMask
```

<a id="sym-1468029"></a>

## UE::MovieScene::FEntityManager::FreeEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 636 · function

```
void UE::MovieScene::FEntityManager::FreeEntity(FMovieSceneEntityID EntityID)
```

AST · строки 636–646

```
638 Вызывает check(EntityLocations.IsValidIndex(EntityID.AsIndex()))
640 Вызывает CheckCanChangeStructure()
642 Объявляет — FFreeEntityOperation Operation(this);
643 Вызывает Operation.MarkEntityForFree(EntityID)
645 Вызывает FreeEntities(Operation)
```

<a id="sym-1468030"></a>

## UE::MovieScene::FEntityManager::FreeEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 648 · function

```
int32 UE::MovieScene::FEntityManager::FreeEntities(const FEntityComponentFilter & Filter,TSet<FMovieSceneEntityID> * OutFreedEntities)
```

AST · строки 648–666

```
650 Вызывает CheckCanChangeStructure()
652 Вызывает check(Filter.IsValid())
654 Объявляет — FFreeEntityOperation Operation(this);
656 Цикл — for (auto AllocationIt = EntityAllocationMasks.CreateIterator(); AllocationIt; ++AllocationIt)
658   Объявляет — const int32 AllocationIndex = AllocationIt.GetIndex();
659   Если (Filter.Match(EntityAllocationMasks[AllocationIndex]))
661     Вызывает Operation.MarkAllocationForFree(AllocationIndex)
665 Возвращает FreeEntities(Operation, OutFreedEntities)
```

<a id="sym-1468031"></a>

## UE::MovieScene::FEntityManager::FreeEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 668 · function

```
int32 UE::MovieScene::FEntityManager::FreeEntities(const FFreeEntityOperation & Operation,TSet<FMovieSceneEntityID> * OutFreedEntities)
```

AST · строки 668–818

```
670 Вызывает CheckCanChangeStructure()
671 Если (Operation.LooseEntitiesToDestroy.Num() == 0 && Operation.AllocationsToDestroy.Num() == 0)
673   Возвращает 0
676 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
678 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
679 Объявляет — FFreeEntityOperation::FCommitData Committed = Operation.Commit();
681 Объявляет — auto ReleaseEntity = [this, OutFreedEntities](FMovieSceneEntityID EntityID) { const int32 Index = EntityID.AsIndex(); FEntityLocation Location = EntityLocations[Index]; if (Location.GetParentID()) { ParentToChild.Remove(Location.GetParentID(), EntityID); } ParentToChild.Remove(EntityID); EntityGenerationMap.Remove(EntityID); EntityLocations.RemoveAt(Index); if (OutFreedEntities) { OutFreedEntities->Add(EntityID); } };
701 Объявляет — const int32 StartingHandleCount = EntityGenerationMap.Num();
703 Объявляет — int32 NumFreed = Committed.EmptyEntities.Num();
706 Перебор — for (FMovieSceneEntityID EntityID : Committed.EmptyEntities)
708   Вызывает ReleaseEntity(EntityID)
713 Объявляет — TBitArray<> ReversedSetBits;
714 Перебор — for (const TTuple<int32, FFreeEntityOperation::FAllocationMask>& Pair : Committed.AllocationsToEntities)
716   Объявляет — const int32 AllocationIndex = Pair.Key;
717   Объявляет — FEntityAllocation* Allocation = EntityAllocations[AllocationIndex];
719   Объявляет — TArrayView<const FMovieSceneEntityID> EntityIDs = Allocation->GetEntityIDs();
721   Объявляет — const int32 Num = Allocation->Num();
722   Объявляет — const int32 NumToFree = Pair.Value.bDestroyAllocation ? Num : Pair.Value.Mask.CountSetBits();
724   Вызывает ensureMsgf(Allocation->HasComponent(BuiltInComponents->Tags.NeedsUnlink), TEXT("Attempting to free an entity that has not been unlinked - this might result in stale references"))
726   Обновляет NumFreed операцией += с NumToFree
729   Если (NumToFree == Num)
731     Перебор — for (FMovieSceneEntityID Entity : EntityIDs)
733       Вызывает ReleaseEntity(Entity)
736     Вызывает DestroyAllocation(Allocation)
738     Вызывает EntityAllocations.RemoveAt(AllocationIndex)
739     Вызывает EntityAllocationMasks.RemoveAt(AllocationIndex)
741     Записывает в AllocationsWithCapacity[AllocationIndex] значение false
742     Переходит к следующей итерации — continue;
745   Объявляет — const bool bHadCapacity = Allocation->Num() != Allocation->GetMaxCapacity();
746   Объявляет — int32 LastEntityIndex = Num - 1;
749   Вызывает Allocation->PostModifyStructure(WriteContext)
752   Объявляет — const int32 MaskSize = Pair.Value.Mask.Num();
753   Вызывает ReversedSetBits.Init(false, MaskSize+1)
754   Цикл — for (TConstSetBitIterator<> SetBit(Pair.Value.Mask); SetBit; ++SetBit)
756     Объявляет — const int32 ReversedIndex = MaskSize - SetBit.GetIndex();
757     Записывает в ReversedSetBits[ReversedIndex] значение true
761   Цикл — for (TConstSetBitIterator<> SetBit(ReversedSetBits); SetBit; ++SetBit)
763     Объявляет — const int32 EntityOffset = MaskSize - SetBit.GetIndex();
764     Объявляет — FMovieSceneEntityID Entity = EntityIDs[EntityOffset];
767     Перебор — for (FComponentHeader& Header : Allocation->GetComponentHeaders())
769       Если (!Header.IsTag())
771         Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(Header.ComponentType);
773         Объявляет — void* Value = Header.GetValuePtr(EntityOffset);
774         Вызывает ComponentTypeInfo.DestructItems(Value, 1)
776         Если (LastEntityIndex != EntityOffset)
778           Объявляет — void* SwapSource = Header.GetValuePtr(LastEntityIndex);
779           Вызывает ComponentTypeInfo.RelocateConstructItems(Value, SwapSource, 1)
785     Если (LastEntityIndex != EntityOffset)
787       Вызывает FEntityInitializer::MoveEntryIndex(Allocation, LastEntityIndex, EntityOffset)
790       Объявляет — FMovieSceneEntityID SwappedEntityID = Allocation->GetEntityIDs()[EntityOffset];
791       Вызывает EntityLocations[SwappedEntityID.AsIndex()].Set(AllocationIndex, EntityOffset)
795     Вызывает FEntityInitializer::FreeEntryIndex(Allocation, LastEntityIndex)
797     Вызывает ReleaseEntity(Entity)
799     Операция — --LastEntityIndex
802   Если (!bHadCapacity)
804     Записывает в AllocationsWithCapacity[AllocationIndex] значение true
808 Если (StartingHandleCount != EntityGenerationMap.Num())
810   Записывает в bHandleGenerationStale значение true
813 Вызывает CheckInvariants()
815 Вызывает OnStructureChanged()
817 Возвращает NumFreed
```

<a id="sym-1468032"></a>

## UE::MovieScene::FEntityManager::FreeEntities::__anon5e90c4e70202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 682 · function

```
UE::MovieScene::FEntityManager::FreeEntities::__anon5e90c4e70202(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 682–699

```
681 Захват лямбды — [this, OutFreedEntities]
683 Объявляет — const int32 Index = EntityID.AsIndex();
685 Объявляет — FEntityLocation Location = EntityLocations[Index];
686 Если (Location.GetParentID())
688   Вызывает ParentToChild.Remove(Location.GetParentID(), EntityID)
690 Вызывает ParentToChild.Remove(EntityID)
692 Вызывает EntityGenerationMap.Remove(EntityID)
693 Вызывает EntityLocations.RemoveAt(Index)
695 Если (OutFreedEntities)
697   Вызывает OutFreedEntities->Add(EntityID)
```

<a id="sym-1468033"></a>

## UE::MovieScene::FEntityManager::Compact

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 820 · function

```
void UE::MovieScene::FEntityManager::Compact()
```

AST · строки 820–925

```
823 Цикл — for (int32 AllocationIndex = 0; AllocationIndex < EntityAllocations.GetMaxIndex(); ++AllocationIndex)
825   Если (!EntityAllocations.IsAllocated(AllocationIndex))
827     Переходит к следующей итерации — continue;
830   Объявляет — int32 CombineWithIndex = INDEX_NONE;
831   Объявляет — int32 RequiredSlack = EntityAllocations[AllocationIndex]->Num();
834   Цикл — for (TConstSetBitIterator<> It(AllocationsWithCapacity); It && It.GetIndex() < AllocationIndex; ++It)
836     Объявляет — const int32 PotentialCombinationIndex = It.GetIndex();
837     Если (EntityAllocationMasks[PotentialCombinationIndex].CompareSetBits(EntityAllocationMasks[AllocationIndex]) == true)
839       Объявляет — FEntityAllocation* CombineWithAllocation = EntityAllocations[PotentialCombinationIndex];
840       Если (CombineWithAllocation->GetMaxCapacity() - CombineWithAllocation->Num() >= RequiredSlack)
842         Записывает в CombineWithIndex значение PotentialCombinationIndex
843         Выходит из ближайшего цикла или switch — break;
848   Если (CombineWithIndex != INDEX_NONE)
852     Вызывает CombineAllocations(CombineWithIndex, AllocationIndex)
858 Объявляет — int32 AllocationReadIndex = 0;
859 Объявляет — int32 AllocationWriteIndex = 0;
861 Объявляет — TMap<int32, int32> OldToNewIndex;
862 Цикл — for (; AllocationReadIndex < EntityAllocations.GetMaxIndex(); ++AllocationReadIndex)
864   Если (!EntityAllocations.IsAllocated(AllocationReadIndex))
866     Переходит к следующей итерации — continue;
869   Объявляет — FEntityAllocation* Allocation = EntityAllocations[AllocationReadIndex];
870   Если (Allocation->Num() == 0)
872     Вызывает DestroyAllocation(Allocation)
874     Записывает в AllocationsWithCapacity[AllocationReadIndex] значение false
875     Переходит к следующей итерации — continue;
878   Если (AllocationReadIndex != AllocationWriteIndex)
880     Вызывает EntityAllocations.Insert(AllocationWriteIndex, Allocation)
881     Вызывает EntityAllocations.RemoveAt(AllocationReadIndex)
883     Вызывает EntityAllocationMasks.Insert(AllocationWriteIndex, EntityAllocationMasks[AllocationReadIndex])
884     Вызывает EntityAllocationMasks.RemoveAt(AllocationReadIndex)
886     Записывает в AllocationsWithCapacity[AllocationWriteIndex] значение AllocationsWithCapacity[AllocationReadIndex]
887     Записывает в AllocationsWithCapacity[AllocationReadIndex] значение false
889     Вызывает OldToNewIndex.Add(AllocationReadIndex, AllocationWriteIndex)
892   Операция — ++AllocationWriteIndex
895 Если (OldToNewIndex.Num() > 0)
897   Перебор — for (FEntityLocation& TypeInfo : EntityLocations)
899     Если (TypeInfo.IsValid())
901       Если (const int32* NewIndex = OldToNewIndex.Find(TypeInfo.GetAllocationIndex()))
903         Вызывает TypeInfo.Set(*NewIndex, TypeInfo.GetEntryIndexWithinAllocation())
909 Если (AllocationWriteIndex != AllocationReadIndex)
911   Вызывает EntityAllocations.Shrink()
912   Вызывает EntityAllocationMasks.Shrink()
915   Вызывает AllocationsWithCapacity.RemoveAt(AllocationWriteIndex, AllocationsWithCapacity.Num() - AllocationWriteIndex - 1)
916   Объявляет — TBitArray<> Temp = AllocationsWithCapacity;
917   Вызывает Swap(AllocationsWithCapacity, Temp)
920 Вызывает EntityLocations.Shrink()
922 Вызывает CheckInvariants()
924 Вызывает OnStructureChanged()
```

<a id="sym-1468034"></a>

## UE::MovieScene::FEntityManager::ReplaceEntityID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 927 · function

```
void UE::MovieScene::FEntityManager::ReplaceEntityID(FMovieSceneEntityID & InOutEntity,FMovieSceneEntityID NewEntityID)
```

AST · строки 927–975

```
929 Если (!NewEntityID)
931   Если (InOutEntity)
933     Вызывает FreeEntity(InOutEntity)
934     Записывает в InOutEntity значение FMovieSceneEntityID()
937 Иначе
940   Если (InOutEntity)
942     Вызывает check(EntityLocations.IsValidIndex(InOutEntity.AsIndex()))
944     Если (ComponentRegistry->GetPreservationMask().Find(true) != INDEX_NONE)
946       Вызывает CombineComponents(NewEntityID, InOutEntity, &ComponentRegistry->GetPreservationMask())
949     Объявляет — FEntityLocation NewLocation = EntityLocations[NewEntityID.AsIndex()];
950     Объявляет — FEntityLocation OldLocation = EntityLocations[InOutEntity.AsIndex()];
952     Если (NewLocation.IsValid())
954       Вызывает FEntityInitializer::SetEntryIndex(EntityAllocations[NewLocation.GetAllocationIndex()], NewLocation.GetEntryIndexWithinAllocation(), InOutEntity)
956     Записывает в EntityLocations[InOutEntity.AsIndex()] значение NewLocation
958     Если (OldLocation.IsValid())
960       Вызывает RemoveEntityFromAllocation(OldLocation.GetAllocationIndex(), OldLocation.GetEntryIndexWithinAllocation())
963     Вызывает EntityLocations.RemoveAt(NewEntityID.AsIndex())
965   Иначе
968     Записывает в InOutEntity значение NewEntityID
972 Вызывает CheckInvariants()
974 Вызывает OnStructureChanged()
```

<a id="sym-1468035"></a>

## UE::MovieScene::FEntityManager::DuplicateEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 977 · function

```
FMovieSceneEntityID UE::MovieScene::FEntityManager::DuplicateEntity(FMovieSceneEntityID InOther)
```

AST · строки 977–1007

```
979 Если (!InOther)
981   Возвращает FMovieSceneEntityID::Invalid()
984 Вызывает check(EntityLocations.IsValidIndex(InOther.AsIndex()))
986 Объявляет — const FEntityLocation SourceEntry = EntityLocations[InOther.AsIndex()];
987 Если (!SourceEntry.IsValid())
989   Возвращает AllocateEntity()
992 Объявляет — const int32 NewEntityIndex = EntityLocations.Add(FEntityLocation{});
993 Объявляет — FMovieSceneEntityID NewEntityID = FMovieSceneEntityID::FromIndex(NewEntityIndex);
995 Объявляет — const int32 DestAllocationIndex = GetOrCreateAllocationWithSlack(EntityAllocationMasks[SourceEntry.GetAllocationIndex()]);
996 Объявляет — const int32 DestEntryIndexWithinAllocation = AddEntityToAllocation(DestAllocationIndex, NewEntityID);
998 Вызывает EntityLocations[NewEntityIndex].Set(DestAllocationIndex, DestEntryIndexWithinAllocation)
1000 Вызывает CopyComponents(DestAllocationIndex, DestEntryIndexWithinAllocation, SourceEntry.GetAllocationIndex(), SourceEntry.GetEntryIndexWithinAllocation())
1002 Вызывает CheckInvariants()
1004 Вызывает OnStructureChanged()
1006 Возвращает NewEntityID
```

<a id="sym-1468036"></a>

## UE::MovieScene::FEntityManager::OverwriteEntityWithDuplicate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1010 · function

```
void UE::MovieScene::FEntityManager::OverwriteEntityWithDuplicate(FMovieSceneEntityID & InOutEntity,FMovieSceneEntityID InEntityToDuplicate)
```

AST · строки 1010–1024

```
1012 Объявляет — FMovieSceneEntityID NewEntityID;
1014 Если (InEntityToDuplicate)
1016   Записывает в NewEntityID значение DuplicateEntity(InEntityToDuplicate)
1019 Вызывает ReplaceEntityID(InOutEntity, NewEntityID)
1021 Вызывает CheckInvariants()
1023 Вызывает OnStructureChanged()
```

<a id="sym-1468037"></a>

## UE::MovieScene::FEntityManager::Iterate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1027 · function

```
FEntityAllocationIteratorProxy UE::MovieScene::FEntityManager::Iterate(const FEntityComponentFilter * InFilter) const
```

AST · строки 1027–1031

```
1029 Вызывает check(InFilter)
1030 Возвращает FEntityAllocationIteratorProxy(this, InFilter)
```

<a id="sym-1468038"></a>

## UE::MovieScene::FEntityManager::Contains

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1033 · function

```
bool UE::MovieScene::FEntityManager::Contains(const FEntityComponentFilter & InFilter) const
```

AST · строки 1033–1037

```
1035 Объявляет — FEntityAllocationIteratorProxy It = Iterate(&InFilter);
1036 Возвращает It.begin() != It.end()
```

<a id="sym-1468039"></a>

## UE::MovieScene::FEntityManager::AccumulateMask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1039 · function

```
void UE::MovieScene::FEntityManager::AccumulateMask(const FEntityComponentFilter & InFilter,FComponentMask & OutMask) const
```

AST · строки 1039–1048

```
1041 Перебор — for (const FComponentMask& Mask : EntityAllocationMasks)
1043   Если (InFilter.Match(Mask))
1045     Вызывает OutMask.CombineWithBitwiseOR(Mask, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1468040"></a>

## UE::MovieScene::FEntityManager::EnterIteration

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1050 · function

```
void UE::MovieScene::FEntityManager::EnterIteration() const
```

Передаёт управление IterationCount.Increment с аргументами ThreadingModel. Сам вызов записан как отдельная инструкция.

AST · строки 1050–1053

```
1052 Вызывает IterationCount.Increment(ThreadingModel)
```

<a id="sym-1468041"></a>

## UE::MovieScene::FEntityManager::ExitIteration

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1055 · function

```
void UE::MovieScene::FEntityManager::ExitIteration() const
```

AST · строки 1055–1059

```
1057 Вызывает checkSlow(IterationCount.Load(ThreadingModel) > 0)
1058 Вызывает IterationCount.Decrement(ThreadingModel)
```

<a id="sym-1468042"></a>

## UE::MovieScene::FEntityManager::CreateEntityAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1061 · function

```
FEntityAllocation * UE::MovieScene::FEntityManager::CreateEntityAllocation(const FComponentMask & EntityComponentMask,uint16 InitialCapacity,uint16 MaxCapacity,FEntityAllocation * MigrateComponentDataFrom)
```

AST · строки 1061–1102

```
1063 Вызывает CheckCanChangeStructure()
1065 Вызывает check(!(EntityComponentMask.Contains(FBuiltInComponentTypes::Get()->Tags.NeedsLink) && EntityComponentMask.Contains(FBuiltInComponentTypes::Get()->Tags.NeedsUnlink)))
1066 Вызывает check(InitialCapacity <= MaxCapacity && MaxCapacity < MAX_uint16)
1068 Объявляет — const int32 NumComponents = EntityComponentMask.NumComponents();
1070 Вызывает check(EntityComponentMask.Num() < TNumericLimits<uint16>::Max())
1071 Вызывает check(NumComponents > 0 && NumComponents < TNumericLimits<uint16>::Max())
1073 Объявляет — const SIZE_T SizeofComponentHeaders = NumComponents*sizeof(FComponentHeader);
1074 Объявляет — SIZE_T ComponentDataSize = PLATFORM_CACHE_LINE_SIZE;
1075 Цикл — for (FComponentMaskIterator It = EntityComponentMask.Iterate(); It; ++It)
1077   Объявляет — const FComponentTypeInfo& TypeInfo = ComponentRegistry->GetComponentTypeChecked(FComponentTypeID::FromBitIndex(It.GetIndex()));
1078   Если (!TypeInfo.IsTag())
1080     Объявляет — uint8 Alignment = FMath::Max<uint8>(PLATFORM_CACHE_LINE_SIZE, TypeInfo.Alignment);
1081     Обновляет ComponentDataSize операцией += с Alignment + TypeInfo.Sizeof*InitialCapacity
1085 Объявляет — const SIZE_T SizeofEntityIDs = InitialCapacity*sizeof(FMovieSceneEntityID);
1088 Объявляет — FEntityInitializer::FEntityAllocationInitializationInfo InitInfo;
1089 Записывает в InitInfo.AllocationID значение NextAllocationID
1090 Записывает в InitInfo.NumComponents значение NumComponents
1091 Записывает в InitInfo.InitialCapacity значение InitialCapacity
1092 Записывает в InitInfo.MaxCapacity значение MaxCapacity
1093 Записывает в InitInfo.SizeofComponentHeaders значение SizeofComponentHeaders
1094 Записывает в InitInfo.SizeofEntityIDs значение SizeofEntityIDs
1095 Записывает в InitInfo.SizeofComponentData значение (MigrateComponentDataFrom == nullptr) ? ComponentDataSize : 0
1096 Записывает в InitInfo.MigrateComponentDataFrom значение MigrateComponentDataFrom
1097 Объявляет — FEntityAllocation* Structure = FEntityInitializer::Initialize(*this, EntityComponentMask, InitInfo);
1099 Операция — ++NextAllocationID
1101 Возвращает Structure
```

<a id="sym-1468043"></a>

## UE::MovieScene::FEntityManager::CreateEntityAllocationEntry

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1104 · function

```
int32 UE::MovieScene::FEntityManager::CreateEntityAllocationEntry(const FComponentMask & EntityComponentMask,uint16 InitialCapacity,uint16 MaxCapacity)
```

AST · строки 1104–1122

```
1106 Вызывает CheckCanChangeStructure()
1108 Вызывает check(EntityAllocations.Num() < TNumericLimits<uint16>::Max())
1109 Вызывает check(EntityAllocationMasks.Num() < TNumericLimits<uint16>::Max())
1111 Объявляет — FEntityAllocation* NewAllocation = CreateEntityAllocation(EntityComponentMask, InitialCapacity, MaxCapacity);
1113 Объявляет — const int32 MaskIndex = EntityAllocationMasks.Add(EntityComponentMask);
1114 Объявляет — const int32 AllocationIndex = EntityAllocations.Add(NewAllocation);
1116 Вызывает check(MaskIndex == AllocationIndex)
1118 Вызывает AllocationsWithCapacity.PadToNum(MaskIndex+1, false)
1119 Записывает в AllocationsWithCapacity[MaskIndex] значение true
1121 Возвращает AllocationIndex
```

<a id="sym-1468044"></a>

## UE::MovieScene::FEntityManager::GetOrCreateAllocationWithSlack

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1124 · function

```
int32 UE::MovieScene::FEntityManager::GetOrCreateAllocationWithSlack(const FComponentMask & EntityComponentMask,int32 * InOutDesiredSlack)
```

AST · строки 1124–1141

```
1126 Вызывает check(!InOutDesiredSlack || IsValidUint16(*InOutDesiredSlack))
1128 Цикл — for (TConstSetBitIterator<> It(AllocationsWithCapacity); It; ++It)
1130   Объявляет — const int32 AllocationIndex = It.GetIndex();
1131   Если (EntityAllocationMasks[AllocationIndex].CompareSetBits(EntityComponentMask) == true)
1133     Если (InOutDesiredSlack)
1135       Записывает в *InOutDesiredSlack значение ReserveAllocation(AllocationIndex, *InOutDesiredSlack)
1137     Возвращает AllocationIndex
1140 Возвращает CreateAllocationWithSlack(EntityComponentMask, InOutDesiredSlack)
```

<a id="sym-1468045"></a>

## UE::MovieScene::FEntityManager::CreateAllocationWithSlack

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1143 · function

```
int32 UE::MovieScene::FEntityManager::CreateAllocationWithSlack(const FComponentMask & EntityComponentMask,int32 * InOutDesiredSlack)
```

AST · строки 1143–1154

```
1145 Объявляет — static const uint16 MaxCapacity = 64;
1147 Объявляет — uint16 DefaultCapacity = 4;
1148 Если (InOutDesiredSlack)
1150   Записывает в *InOutDesiredSlack значение FMath::Min((uint16)*InOutDesiredSlack, MaxCapacity)
1151   Записывает в DefaultCapacity значение *InOutDesiredSlack
1153 Возвращает CreateEntityAllocationEntry(EntityComponentMask, DefaultCapacity, MaxCapacity)
```

<a id="sym-1468046"></a>

## UE::MovieScene::FEntityManager::AddComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1156 · function

```
void UE::MovieScene::FEntityManager::AddComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentType)
```

AST · строки 1156–1196

```
1158 Вызывает check(EntityLocations.IsValidIndex(EntityID.AsIndex()))
1160 Вызывает CheckCanChangeStructure()
1162 Объявляет — FComponentMask NewEntityComponentMask;
1163 Вызывает NewEntityComponentMask.Set(ComponentType)
1165 Объявляет — FEntityLocation& Location = EntityLocations[EntityID.AsIndex()];
1166 Если (Location.IsValid())
1168   Объявляет — const FComponentMask& ExistingMask = EntityAllocationMasks[Location.GetAllocationIndex()];
1170   Если (ExistingMask.Contains(ComponentType))
1173     Завершает вызов без значения
1176   Вызывает NewEntityComponentMask.CombineWithBitwiseOR(EntityAllocationMasks[Location.GetAllocationIndex()], EBitwiseOperatorFlags::MaxSize)
1179 Объявляет — int32 NewAllocationIndex = GetOrCreateAllocationWithSlack(NewEntityComponentMask);
1181 Объявляет — int32 NewEntityIndex;
1182 Если (!Location.IsValid())
1184   Записывает в NewEntityIndex значение AddEntityToAllocation(NewAllocationIndex, EntityID)
1186 Иначе
1188   Записывает в NewEntityIndex значение MigrateEntity(NewAllocationIndex, Location.GetAllocationIndex(), Location.GetEntryIndexWithinAllocation())
1191 Вызывает Location.Set(NewAllocationIndex, NewEntityIndex)
1193 Вызывает CheckInvariants()
1195 Вызывает OnStructureChanged()
```

<a id="sym-1468047"></a>

## UE::MovieScene::FEntityManager::AddComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1198 · function

```
void UE::MovieScene::FEntityManager::AddComponents(FMovieSceneEntityID EntityID,const FComponentMask & ComponentMask)
```

AST · строки 1198–1239

```
1200 Если (ComponentMask.Find(true) == INDEX_NONE)
1202   Завершает вызов без значения
1205 Вызывает CheckCanChangeStructure()
1207 Объявляет — FComponentMask NewEntityComponentMask = ComponentMask;
1209 Объявляет — FEntityLocation& Location = EntityLocations[EntityID.AsIndex()];
1210 Если (Location.IsValid())
1212   Объявляет — const FComponentMask& ExistingMask = EntityAllocationMasks[Location.GetAllocationIndex()];
1213   Вызывает NewEntityComponentMask.CombineWithBitwiseOR(ExistingMask, EBitwiseOperatorFlags::MaxSize)
1215   Если (NewEntityComponentMask.CompareSetBits(ExistingMask))
1218     Завершает вызов без значения
1222 Объявляет — int32 NewAllocationIndex = GetOrCreateAllocationWithSlack(NewEntityComponentMask);
1224 Объявляет — int32 NewEntityIndex;
1225 Если (!Location.IsValid())
1227   Записывает в NewEntityIndex значение AddEntityToAllocation(NewAllocationIndex, EntityID)
1229 Иначе
1231   Записывает в NewEntityIndex значение MigrateEntity(NewAllocationIndex, Location.GetAllocationIndex(), Location.GetEntryIndexWithinAllocation())
1234 Вызывает Location.Set(NewAllocationIndex, NewEntityIndex)
1236 Вызывает CheckInvariants()
1238 Вызывает OnStructureChanged()
```

<a id="sym-1468048"></a>

## UE::MovieScene::FEntityManager::AddComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1241 · function

```
void UE::MovieScene::FEntityManager::AddComponent(FMovieSceneEntityID ThisEntityID,FComponentTypeID ComponentTypeID,EEntityRecursion Recursion)
```

AST · строки 1241–1254

```
1243 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::This))
1245   Вызывает AddComponent(ThisEntityID, ComponentTypeID)
1247 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::Children))
1249   Вызывает IterateChildren_ParentFirst(ThisEntityID, [this, ComponentTypeID](FMovieSceneEntityID EntityID) { this->AddComponent(EntityID, ComponentTypeID); })
```

<a id="sym-1468049"></a>

## UE::MovieScene::FEntityManager::AddComponent::__anon5e90c4e70302

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1250 · function

```
UE::MovieScene::FEntityManager::AddComponent::__anon5e90c4e70302(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 1250–1252

```
1249 Захват лямбды — [this, ComponentTypeID]
1251 Вызывает this->AddComponent(EntityID, ComponentTypeID)
```

<a id="sym-1468050"></a>

## UE::MovieScene::FEntityManager::AddComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1256 · function

```
void UE::MovieScene::FEntityManager::AddComponents(FMovieSceneEntityID ThisEntityID,const FComponentMask & EntityComponentMask,EEntityRecursion Recursion)
```

AST · строки 1256–1269

```
1258 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::This))
1260   Вызывает AddComponents(ThisEntityID, EntityComponentMask)
1262 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::Children))
1264   Вызывает IterateChildren_ParentFirst(ThisEntityID, [this, &EntityComponentMask](FMovieSceneEntityID EntityID) { this->AddComponents(EntityID, EntityComponentMask); })
```

<a id="sym-1468051"></a>

## UE::MovieScene::FEntityManager::AddComponents::__anon5e90c4e70402

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1265 · function

```
UE::MovieScene::FEntityManager::AddComponents::__anon5e90c4e70402(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 1265–1267

```
1264 Захват лямбды — [this, &EntityComponentMask]
1266 Вызывает this->AddComponents(EntityID, EntityComponentMask)
```

<a id="sym-1468052"></a>

## UE::MovieScene::FEntityManager::HasComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1271 · function

```
bool UE::MovieScene::FEntityManager::HasComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentType) const
```

AST · строки 1271–1275

```
1273 Объявляет — FEntityLocation Location = EntityLocations[EntityID.AsIndex()];
1274 Возвращает Location.IsValid() && EntityAllocationMasks[Location.GetAllocationIndex()].Contains(ComponentType)
```

<a id="sym-1468053"></a>

## UE::MovieScene::FEntityManager::GetEntityType

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1277 · function

```
const FComponentMask & UE::MovieScene::FEntityManager::GetEntityType(FMovieSceneEntityID EntityID) const
```

Границы Ctags · строки 1277–1281

```
1279 Объявляет — FEntityLocation Location = EntityLocations[EntityID.AsIndex()];
1280 Возвращает Location.IsValid() ? EntityAllocationMasks[Location.GetAllocationIndex()] : GEntityManagerEmptyMask
```

<a id="sym-1468054"></a>

## UE::MovieScene::FEntityManager::ChangeEntityType

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1283 · function

```
void UE::MovieScene::FEntityManager::ChangeEntityType(FMovieSceneEntityID EntityID,const FComponentMask & InNewMask)
```

AST · строки 1283–1329

```
1285 Вызывает CheckCanChangeStructure()
1287 Объявляет — const bool bNewTypeIsEmpty = (InNewMask.Find(true) == INDEX_NONE);
1289 Объявляет — FEntityLocation& Location = EntityLocations[EntityID.AsIndex()];
1290 Если (Location.IsValid())
1292   Объявляет — const FComponentMask& ExistingMask = EntityAllocationMasks[Location.GetAllocationIndex()];
1293   Если (ExistingMask.CompareSetBits(InNewMask))
1296     Завершает вызов без значения
1299   Если (bNewTypeIsEmpty)
1302     Вызывает RemoveEntityFromAllocation(Location.GetAllocationIndex(), Location.GetEntryIndexWithinAllocation())
1303     Вызывает Location.Reset()
1304     Завершает вызов без значения
1307 Иначе
1307   Если (bNewTypeIsEmpty)
1309     Завершает вызов без значения
1312 Объявляет — int32 NewAllocationIndex = GetOrCreateAllocationWithSlack(InNewMask);
1314 Объявляет — int32 NewEntityIndex;
1315 Если (!Location.IsValid())
1317   Записывает в NewEntityIndex значение AddEntityToAllocation(NewAllocationIndex, EntityID)
1319 Иначе
1321   Записывает в NewEntityIndex значение MigrateEntity(NewAllocationIndex, Location.GetAllocationIndex(), Location.GetEntryIndexWithinAllocation())
1324 Вызывает Location.Set(NewAllocationIndex, NewEntityIndex)
1326 Вызывает CheckInvariants()
1328 Вызывает OnStructureChanged()
```

<a id="sym-1468055"></a>

## UE::MovieScene::FEntityManager::RemoveComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1331 · function

```
void UE::MovieScene::FEntityManager::RemoveComponent(FMovieSceneEntityID EntityID,FComponentTypeID ComponentType)
```

AST · строки 1331–1376

```
1333 Вызывает CheckCanChangeStructure()
1335 Объявляет — FEntityLocation& Location = EntityLocations[EntityID.AsIndex()];
1336 Если (!Location.IsValid())
1338   Завершает вызов без значения
1340 Иначе
1340   Если (!EntityAllocationMasks[Location.GetAllocationIndex()].Contains(ComponentType))
1342     Завершает вызов без значения
1345 Объявляет — bool bNewEntityHasComponents = false;
1346 Объявляет — FComponentMask NewEntityComponentMask;
1348 Объявляет — FEntityAllocation* Allocation = EntityAllocations[Location.GetAllocationIndex()];
1349 Перебор — for (const FComponentHeader& Header : Allocation->GetComponentHeaders())
1352   Если (Header.ComponentType != ComponentType)
1354     Вызывает NewEntityComponentMask.Set(Header.ComponentType)
1355     Записывает в bNewEntityHasComponents значение true
1359 Объявляет — FEntityLocation OldLocation = Location;
1360 Если (!bNewEntityHasComponents)
1362   Вызывает Location.Reset()
1363   Вызывает RemoveEntityFromAllocation(OldLocation.GetAllocationIndex(), OldLocation.GetEntryIndexWithinAllocation())
1365 Иначе
1367   Объявляет — int32 AllocationIndex = GetOrCreateAllocationWithSlack(MoveTemp(NewEntityComponentMask));
1368   Объявляет — int32 EntityIndex = MigrateEntity(AllocationIndex, OldLocation.GetAllocationIndex(), OldLocation.GetEntryIndexWithinAllocation());
1370   Вызывает Location.Set(AllocationIndex, EntityIndex)
1373 Вызывает CheckInvariants()
1375 Вызывает OnStructureChanged()
```

<a id="sym-1468056"></a>

## UE::MovieScene::FEntityManager::RemoveComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1378 · function

```
void UE::MovieScene::FEntityManager::RemoveComponents(FMovieSceneEntityID EntityID,const FComponentMask & EntitiesToRemove)
```

AST · строки 1378–1426

```
1380 Вызывает CheckCanChangeStructure()
1382 Если (EntitiesToRemove.Find(true) == INDEX_NONE)
1384   Завершает вызов без значения
1387 Объявляет — FEntityLocation& Location = EntityLocations[EntityID.AsIndex()];
1388 Если (!Location.IsValid())
1390   Завершает вызов без значения
1393 Объявляет — const FComponentMask& CurrentMask = EntityAllocationMasks[Location.GetAllocationIndex()];
1396 Объявляет — FComponentMask NewEntityComponentMask(true, CurrentMask.Num());
1398 Вызывает NewEntityComponentMask.CombineWithBitwiseXOR(EntitiesToRemove, EBitwiseOperatorFlags::MaintainSize)
1400 Вызывает NewEntityComponentMask.CombineWithBitwiseAND(CurrentMask, EBitwiseOperatorFlags::MaintainSize)
1402 Если (EntityAllocationMasks[Location.GetAllocationIndex()].CompareSetBits(NewEntityComponentMask))
1404   Завершает вызов без значения
1407 Объявляет — const bool bNewEntityHasComponents = NewEntityComponentMask.Find(true) != INDEX_NONE;
1409 Объявляет — FEntityLocation OldLocation = Location;
1410 Если (!bNewEntityHasComponents)
1412   Вызывает Location.Reset()
1413   Вызывает RemoveEntityFromAllocation(OldLocation.GetAllocationIndex(), OldLocation.GetEntryIndexWithinAllocation())
1415 Иначе
1417   Объявляет — int32 AllocationIndex = GetOrCreateAllocationWithSlack(MoveTemp(NewEntityComponentMask));
1418   Объявляет — int32 EntityIndex = MigrateEntity(AllocationIndex, OldLocation.GetAllocationIndex(), OldLocation.GetEntryIndexWithinAllocation());
1420   Вызывает Location.Set(AllocationIndex, EntityIndex)
1423 Вызывает CheckInvariants()
1425 Вызывает OnStructureChanged()
```

<a id="sym-1468057"></a>

## UE::MovieScene::FEntityManager::RemoveComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1428 · function

```
void UE::MovieScene::FEntityManager::RemoveComponent(FMovieSceneEntityID ThisEntityID,FComponentTypeID ComponentTypeID,EEntityRecursion Recursion)
```

AST · строки 1428–1441

```
1430 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::This))
1432   Вызывает RemoveComponent(ThisEntityID, ComponentTypeID)
1434 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::Children))
1436   Вызывает IterateChildren_ParentFirst(ThisEntityID, [this, ComponentTypeID](FMovieSceneEntityID EntityID) { this->RemoveComponent(EntityID, ComponentTypeID); })
```

<a id="sym-1468058"></a>

## UE::MovieScene::FEntityManager::RemoveComponent::__anon5e90c4e70502

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1437 · function

```
UE::MovieScene::FEntityManager::RemoveComponent::__anon5e90c4e70502(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 1437–1439

```
1436 Захват лямбды — [this, ComponentTypeID]
1438 Вызывает this->RemoveComponent(EntityID, ComponentTypeID)
```

<a id="sym-1468059"></a>

## UE::MovieScene::FEntityManager::RemoveComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1443 · function

```
void UE::MovieScene::FEntityManager::RemoveComponents(FMovieSceneEntityID ThisEntityID,const FComponentMask & EntitiesToRemove,EEntityRecursion Recursion)
```

AST · строки 1443–1456

```
1445 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::This))
1447   Вызывает RemoveComponents(ThisEntityID, EntitiesToRemove)
1449 Если (EnumHasAnyFlags(Recursion, EEntityRecursion::Children))
1451   Вызывает IterateChildren_ParentFirst(ThisEntityID, [this, &EntitiesToRemove](FMovieSceneEntityID EntityID) { this->RemoveComponents(EntityID, EntitiesToRemove); })
```

<a id="sym-1468060"></a>

## UE::MovieScene::FEntityManager::RemoveComponents::__anon5e90c4e70602

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1452 · function

```
UE::MovieScene::FEntityManager::RemoveComponents::__anon5e90c4e70602(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 1452–1454

```
1451 Захват лямбды — [this, &EntitiesToRemove]
1453 Вызывает this->RemoveComponents(EntityID, EntitiesToRemove)
```

<a id="sym-1468061"></a>

## UE::MovieScene::FEntityManager::CopyComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1458 · function

```
bool UE::MovieScene::FEntityManager::CopyComponent(FMovieSceneEntityID SrcEntityID,FMovieSceneEntityID DstEntityID,FComponentTypeID ComponentTypeID)
```

AST · строки 1458–1524

```
1460 Вызывает CheckCanChangeStructure()
1462 Объявляет — FEntityLocation SrcLocation = EntityLocations[SrcEntityID.AsIndex()];
1463 Если (!SrcLocation.IsValid())
1465   Возвращает false
1467 Иначе
1467   Если (!EntityAllocationMasks[SrcLocation.GetAllocationIndex()].Contains(ComponentTypeID))
1469     Возвращает false
1472 Объявляет — FEntityLocation DstLocation = EntityLocations[DstEntityID.AsIndex()];
1474 Объявляет — bool bDidChangeStructure = false;
1475 Если (!HasComponent(DstEntityID, ComponentTypeID))
1477   Объявляет — FComponentMask NewEntityComponentMask;
1478   Если (DstLocation.IsValid())
1480     Записывает в NewEntityComponentMask значение EntityAllocationMasks[DstLocation.GetAllocationIndex()]
1482   Вызывает NewEntityComponentMask.Set(ComponentTypeID)
1485   Объявляет — const int32 NewAllocationIndex = GetOrCreateAllocationWithSlack(NewEntityComponentMask);
1487   Объявляет — int32 NewEntityIndex;
1488   Если (!DstLocation.IsValid())
1490     Записывает в NewEntityIndex значение AddEntityToAllocation(NewAllocationIndex, DstEntityID)
1492   Иначе
1494     Записывает в NewEntityIndex значение MigrateEntity(NewAllocationIndex, DstLocation.GetAllocationIndex(), DstLocation.GetEntryIndexWithinAllocation())
1497   Вызывает DstLocation.Set(NewAllocationIndex, NewEntityIndex)
1498   Записывает в EntityLocations[DstEntityID.AsIndex()] значение DstLocation
1500   Записывает в bDidChangeStructure значение true
1503 Объявляет — FComponentHeader& SrcHeader = EntityAllocations[SrcLocation.GetAllocationIndex()]->GetComponentHeaderChecked(ComponentTypeID);
1504 Объявляет — FComponentHeader& DstHeader = EntityAllocations[DstLocation.GetAllocationIndex()]->GetComponentHeaderChecked(ComponentTypeID);
1507 Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(ComponentTypeID);
1509 Объявляет — void* DstValue = DstHeader.GetValuePtr(DstLocation.GetEntryIndexWithinAllocation());
1510 Объявляет — const void* SrcValue = SrcHeader.GetValuePtr(SrcLocation.GetEntryIndexWithinAllocation());
1512 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
1514 Вызывает ComponentTypeInfo.CopyItems(DstValue, SrcValue, 1)
1515 Вызывает DstHeader.PostWriteComponents(WriteContext)
1517 Если (bDidChangeStructure)
1519   Вызывает CheckInvariants()
1520   Вызывает OnStructureChanged()
1523 Возвращает true
```

<a id="sym-1468062"></a>

## UE::MovieScene::FEntityManager::CopyComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1526 · function

```
void UE::MovieScene::FEntityManager::CopyComponents(FMovieSceneEntityID SrcEntityID,FMovieSceneEntityID DstEntityID,const FComponentMask & ComponentsToCopy)
```

AST · строки 1526–1584

```
1528 Вызывает CheckCanChangeStructure()
1530 Объявляет — FEntityLocation SrcLocation = EntityLocations[SrcEntityID.AsIndex()];
1531 Объявляет — FEntityLocation DstLocation = EntityLocations[DstEntityID.AsIndex()];
1533 Если (!SrcLocation.IsValid())
1535   Завершает вызов без значения
1538 Объявляет — bool bDidChangeStructure = false;
1540 Объявляет — FComponentMask ComponentsOnSource = FComponentMask::BitwiseAND(ComponentsToCopy, EntityAllocationMasks[SrcLocation.GetAllocationIndex()], EBitwiseOperatorFlags::MinSize);
1541 Если (ComponentsOnSource.Find(true) == INDEX_NONE)
1543   Завершает вызов без значения
1546 Если (!DstLocation.IsValid())
1548   Объявляет — const int32 NewAllocationIndex = GetOrCreateAllocationWithSlack(ComponentsOnSource);
1549   Объявляет — const int32 NewEntityIndex = AddEntityToAllocation(NewAllocationIndex, DstEntityID);
1551   Вызывает DstLocation.Set(NewAllocationIndex, NewEntityIndex)
1552   Записывает в EntityLocations[DstEntityID.AsIndex()] значение DstLocation
1554   Записывает в bDidChangeStructure значение true
1556 Иначе
1558   Объявляет — FComponentMask ExistingType = EntityAllocationMasks[DstLocation.GetAllocationIndex()];
1559   Объявляет — FComponentMask NewEntityType = FComponentMask::BitwiseOR(ExistingType, ComponentsOnSource, EBitwiseOperatorFlags::MaxSize);
1560   Если (!NewEntityType.CompareSetBits(ExistingType))
1562     Объявляет — const int32 NewAllocationIndex = GetOrCreateAllocationWithSlack(NewEntityType);
1563     Объявляет — const int32 NewEntityIndex = MigrateEntity(NewAllocationIndex, DstLocation.GetAllocationIndex(), DstLocation.GetEntryIndexWithinAllocation());
1565     Вызывает DstLocation.Set(NewAllocationIndex, NewEntityIndex)
1566     Записывает в EntityLocations[DstEntityID.AsIndex()] значение DstLocation
1568     Записывает в bDidChangeStructure значение true
1572 Вызывает CopyComponents( DstLocation.GetAllocationIndex(), DstLocation.GetEntryIndexWithinAllocation(), SrcLocation.GetAllocationIndex(), SrcLocation.GetEntryIndexWithinAllocation(), &ComponentsOnSource)
1579 Если (bDidChangeStructure)
1581   Вызывает CheckInvariants()
1582   Вызывает OnStructureChanged()
```

<a id="sym-1468063"></a>

## UE::MovieScene::FEntityManager::FilterComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1586 · function

```
void UE::MovieScene::FEntityManager::FilterComponents(FMovieSceneEntityID EntityID,const FComponentMask & EntitiesToKeep)
```

AST · строки 1586–1621

```
1588 Вызывает CheckCanChangeStructure()
1590 Объявляет — FEntityLocation& Location = EntityLocations[EntityID.AsIndex()];
1591 Если (!Location.IsValid())
1593   Завершает вызов без значения
1596 Объявляет — FComponentMask NewEntityComponentMask = FComponentMask::BitwiseAND(EntityAllocationMasks[Location.GetAllocationIndex()], EntitiesToKeep, EBitwiseOperatorFlags::MaxSize);
1597 Если (EntityAllocationMasks[Location.GetAllocationIndex()].CompareSetBits(NewEntityComponentMask))
1599   Завершает вызов без значения
1602 Объявляет — const bool bNewEntityHasComponents = NewEntityComponentMask.Find(true) != INDEX_NONE;
1604 Объявляет — FEntityLocation OldLocation = Location;
1605 Если (!bNewEntityHasComponents)
1607   Вызывает Location.Reset()
1608   Вызывает RemoveEntityFromAllocation(OldLocation.GetAllocationIndex(), OldLocation.GetEntryIndexWithinAllocation())
1610 Иначе
1612   Объявляет — int32 AllocationIndex = GetOrCreateAllocationWithSlack(MoveTemp(NewEntityComponentMask));
1613   Объявляет — int32 EntityIndex = MigrateEntity(AllocationIndex, OldLocation.GetAllocationIndex(), OldLocation.GetEntryIndexWithinAllocation());
1615   Вызывает Location.Set(AllocationIndex, EntityIndex)
1618 Вызывает CheckInvariants()
1620 Вызывает OnStructureChanged()
```

<a id="sym-1468064"></a>

## UE::MovieScene::FEntityManager::CombineComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1623 · function

```
void UE::MovieScene::FEntityManager::CombineComponents(FMovieSceneEntityID DestinationEntityID,FMovieSceneEntityID SourceEntityID,const FComponentMask * OptionalMask)
```

AST · строки 1623–1673

```
1625 Вызывает CheckCanChangeStructure()
1627 Объявляет — FEntityLocation SourceLocation = EntityLocations[SourceEntityID.AsIndex()];
1628 Объявляет — FEntityLocation DestinationLocation = EntityLocations[DestinationEntityID.AsIndex()];
1630 Если (!SourceLocation.IsValid())
1632   Завершает вызов без значения
1635 Объявляет — const int32 OldAllocationIndex = DestinationLocation.IsValid() ? DestinationLocation.GetAllocationIndex() : INDEX_NONE;
1637 Объявляет — FComponentMask NewEntityComponentMask = EntityAllocationMasks[SourceLocation.GetAllocationIndex()];
1638 Если (OptionalMask)
1640   Вызывает NewEntityComponentMask.CombineWithBitwiseAND(*OptionalMask, EBitwiseOperatorFlags::MaxSize)
1643 Если (OldAllocationIndex != INDEX_NONE)
1645   Вызывает NewEntityComponentMask.CombineWithBitwiseOR(EntityAllocationMasks[OldAllocationIndex], EBitwiseOperatorFlags::MaxSize)
1647   Объявляет — int32 NewEntityIndex = DestinationLocation.GetEntryIndexWithinAllocation();
1648   Объявляет — int32 NewAllocationIndex = OldAllocationIndex;
1650   Если (!NewEntityComponentMask.CompareSetBits(EntityAllocationMasks[OldAllocationIndex]))
1652     Записывает в NewAllocationIndex значение GetOrCreateAllocationWithSlack(NewEntityComponentMask)
1653     Записывает в NewEntityIndex значение MigrateEntity(NewAllocationIndex, OldAllocationIndex, DestinationLocation.GetEntryIndexWithinAllocation())
1655     Вызывает EntityLocations[DestinationEntityID.AsIndex()].Set(NewAllocationIndex, NewEntityIndex)
1658   Вызывает CopyComponents(NewAllocationIndex, NewEntityIndex, SourceLocation.GetAllocationIndex(), SourceLocation.GetEntryIndexWithinAllocation(), OptionalMask)
1660 Иначе
1662   Объявляет — const int32 NewAllocationIndex = GetOrCreateAllocationWithSlack(NewEntityComponentMask);
1663   Объявляет — int32 NewEntityIndex = AddEntityToAllocation(NewAllocationIndex, DestinationEntityID);
1665   Вызывает CopyComponents(NewAllocationIndex, NewEntityIndex, SourceLocation.GetAllocationIndex(), SourceLocation.GetEntryIndexWithinAllocation())
1667   Вызывает EntityLocations[DestinationEntityID.AsIndex()].Set(NewAllocationIndex, NewEntityIndex)
1670 Вызывает CheckInvariants()
1672 Вызывает OnStructureChanged()
```

<a id="sym-1468065"></a>

## UE::MovieScene::FEntityManager::MutateAll

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1675 · function

```
int32 UE::MovieScene::FEntityManager::MutateAll(const FEntityComponentFilter & Filter,const IMovieSceneEntityMutation & Mutation,EMutuallyInclusiveComponentType MutualTypes)
```

AST · строки 1675–1755

```
1677 Вызывает CheckCanChangeStructure()
1679 Объявляет — FMutualComponentInitializers MutualInitializers;
1680 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
1682 Объявляет — int32 TotalNumMutations = 0;
1684 Цикл — for (int32 AllocationIndex = 0; AllocationIndex < EntityAllocationMasks.GetMaxIndex(); ++AllocationIndex)
1686   Если (!EntityAllocationMasks.IsAllocated(AllocationIndex) || !Filter.Match(EntityAllocationMasks[AllocationIndex]))
1688     Переходит к следующей итерации — continue;
1692   Объявляет — FComponentMask NewAllocationType = EntityAllocationMasks[AllocationIndex];
1693   Вызывает Mutation.CreateMutation(this, &NewAllocationType)
1696   Вызывает MutualInitializers.Reset()
1697   Вызывает ComponentRegistry->Factories.ComputeMutuallyInclusiveComponents(MutualTypes, NewAllocationType, MutualInitializers)
1699   Объявляет — FEntityAllocation* SourceAllocation = EntityAllocations[AllocationIndex];
1702   Если (NewAllocationType.CompareSetBits(EntityAllocationMasks[AllocationIndex]))
1704     Вызывает Mutation.InitializeUnmodifiedAllocation(SourceAllocation, NewAllocationType)
1705     Переходит к следующей итерации — continue;
1710   Объявляет — FEntityAllocation* NewAllocation = MigrateAllocation(AllocationIndex, NewAllocationType);
1711   Обновляет TotalNumMutations операцией += с NewAllocation->Num()
1713   Объявляет — FComponentMask OldAllocationType = EntityAllocationMasks[AllocationIndex];
1714   Записывает в EntityAllocationMasks[AllocationIndex] значение NewAllocationType
1715   Записывает в EntityAllocations[AllocationIndex] значение NewAllocation
1717   Объявляет — FEntityAllocationMutexGuard LockGuard(NewAllocation, EComponentHeaderLockMode::LockFree);
1720   Цикл — for (FComponentMaskIterator Component = NewAllocationType.Iterate(); Component; ++Component)
1722     Объявляет — FComponentTypeID ComponentTypeID = FComponentTypeID::FromBitIndex(Component.GetIndex());
1723     Если (OldAllocationType.Contains(ComponentTypeID))
1725       Переходит к следующей итерации — continue;
1728     Объявляет — const FComponentHeader& ComponentHeader = NewAllocation->GetComponentHeaderChecked(ComponentTypeID);
1729     Если (!ComponentHeader.IsTag())
1731       Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(ComponentTypeID);
1733       Объявляет — void* Components = ComponentHeader.GetValuePtr(0);
1734       Вызывает ComponentTypeInfo.ConstructItems(Components, NewAllocation->Num())
1739   Вызывает MutualInitializers.Execute(FEntityRange{ NewAllocation, 0, NewAllocation->Num() }, WriteContext)
1742   Вызывает Mutation.InitializeAllocation(NewAllocation, NewAllocationType)
1745   Вызывает DestroyAllocation(SourceAllocation)
1748 Если (TotalNumMutations != 0)
1750   Вызывает CheckInvariants()
1751   Вызывает OnStructureChanged()
1754 Возвращает TotalNumMutations
```

<a id="sym-1468066"></a>

## UE::MovieScene::FEntityManager::MutateConditional

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1757 · function

```
int32 UE::MovieScene::FEntityManager::MutateConditional(const FEntityComponentFilter & Filter,const IMovieSceneConditionalEntityMutation & Mutation,EMutuallyInclusiveComponentType MutualTypes)
```

AST · строки 1757–1903

```
1759 Вызывает CheckCanChangeStructure()
1761 Операция — struct FConditionalMutationState { FComponentMask NewType; TBitArray<> MarkedEntities; FMutualComponentInitializers MutualInitializers; }
1767 Объявляет — TMap<int32, FConditionalMutationState> AllocationMutations;
1769 Объявляет — FMutualComponentInitializers MutualInitializersScratch;
1770 Цикл — for (int32 AllocationIndex = 0; AllocationIndex < EntityAllocationMasks.GetMaxIndex(); ++AllocationIndex)
1772   Если (EntityAllocationMasks.IsAllocated(AllocationIndex) && Filter.Match(EntityAllocationMasks[AllocationIndex]))
1774     Объявляет — FEntityAllocation* SourceAllocation = EntityAllocations[AllocationIndex];
1776     Объявляет — TBitArray<> MarkedEntities;
1777     Вызывает Mutation.MarkAllocation(SourceAllocation, MarkedEntities)
1779     Если (MarkedEntities.Num() == 0)
1781       Переходит к следующей итерации — continue;
1784     Объявляет — const int32 NumIrrelevantBits = MarkedEntities.Num() - SourceAllocation->Num();
1785     Если (NumIrrelevantBits > 1)
1787       Вызывает MarkedEntities.RemoveAt(SourceAllocation->Num(), NumIrrelevantBits)
1790     Объявляет — FComponentMask NewMutation = EntityAllocationMasks[AllocationIndex];
1791     Вызывает Mutation.CreateMutation(this, &NewMutation)
1794     Вызывает MutualInitializersScratch.Reset()
1795     Вызывает ComponentRegistry->Factories.ComputeMutuallyInclusiveComponents(MutualTypes, NewMutation, MutualInitializersScratch)
1797     Если (!NewMutation.CompareSetBits(EntityAllocationMasks[AllocationIndex]))
1799       Вызывает AllocationMutations.Add(AllocationIndex, FConditionalMutationState{ MoveTemp(NewMutation), MoveTemp(MarkedEntities), MoveTemp(MutualInitializersScratch) })
1808 Если (AllocationMutations.Num() == 0)
1810   Возвращает 0
1813 Объявляет — int32 TotalNumMutations = 0;
1815 Объявляет — FMutualComponentInitializers MutualInitializers;
1816 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
1818 Перебор — for (TTuple<int32, FConditionalMutationState>& Pair : AllocationMutations)
1820   Объявляет — const int32 SourceAllocationIndex = Pair.Key;
1821   Объявляет — FEntityAllocation* SourceAllocation = EntityAllocations[SourceAllocationIndex];
1823   Объявляет — const int32 NumEntities = Pair.Value.MarkedEntities.CountSetBits();
1824   Объявляет — const bool bAllEntitiesMarked = NumEntities == SourceAllocation->Num();
1826   Обновляет TotalNumMutations операцией += с NumEntities
1828   Объявляет — const FComponentMask& DesiredType = Pair.Value.NewType;
1829   Если (bAllEntitiesMarked)
1833     Объявляет — FEntityAllocation* NewAllocation = MigrateAllocation(SourceAllocationIndex, DesiredType);
1836     Цикл — for (FComponentMaskIterator Component = DesiredType.Iterate(); Component; ++Component)
1838       Объявляет — FComponentTypeID ComponentTypeID = FComponentTypeID::FromBitIndex(Component.GetIndex());
1839       Если (EntityAllocationMasks[SourceAllocationIndex].Contains(ComponentTypeID))
1841         Переходит к следующей итерации — continue;
1844       Объявляет — const FComponentHeader& ComponentHeader = NewAllocation->GetComponentHeaderChecked(ComponentTypeID);
1845       Если (!ComponentHeader.IsTag())
1847         Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(ComponentTypeID);
1849         Объявляет — void* Components = ComponentHeader.GetValuePtr(0);
1850         Вызывает ComponentTypeInfo.ConstructItems(Components, NewAllocation->Num())
1854     Записывает в EntityAllocationMasks[SourceAllocationIndex] значение DesiredType
1855     Записывает в EntityAllocations[SourceAllocationIndex] значение NewAllocation
1857     Объявляет — FEntityRange Range { NewAllocation, 0, NewAllocation->Num() };
1860     Вызывает Pair.Value.MutualInitializers.Execute(Range, WriteContext)
1862     Вызывает Mutation.InitializeEntities(Range, DesiredType)
1864     Вызывает DestroyAllocation(SourceAllocation)
1866   Иначе
1868     Объявляет — int32 DesiredSlack = NumEntities;
1869     Объявляет — const int32 NewAllocationIndex = CreateAllocationWithSlack(DesiredType, &DesiredSlack);
1871     Объявляет — const FEntityAllocation* DestAllocation = EntityAllocations[NewAllocationIndex];
1872     Объявляет — FEntityRange Range { DestAllocation, DestAllocation->Num(), NumEntities };
1874     Объявляет — const FMovieSceneEntityID* EntityIDs = SourceAllocation->GetRawEntityIDs();
1878     Цикл — for (TBitArray<>::FConstReverseIterator It(Pair.Value.MarkedEntities); It; ++It)
1880       Если (It.GetValue())
1882         Объявляет — FEntityLocation& Location = EntityLocations[EntityIDs[It.GetIndex()].AsIndex()];
1884         Объявляет — int32 NewEntityIndex = MigrateEntity(NewAllocationIndex, Location.GetAllocationIndex(), Location.GetEntryIndexWithinAllocation());
1885         Вызывает Location.Set(NewAllocationIndex, NewEntityIndex)
1889     Вызывает check(Range.ComponentStartOffset + Range.Num == Range.Allocation->Num())
1892     Вызывает Pair.Value.MutualInitializers.Execute(Range, WriteContext)
1894     Вызывает Mutation.InitializeEntities(Range, DesiredType)
1898 Вызывает CheckInvariants()
1900 Вызывает OnStructureChanged()
1902 Возвращает TotalNumMutations
```

<a id="sym-1468067"></a>

## UE::MovieScene::FEntityManager::TouchEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1905 · function

```
void UE::MovieScene::FEntityManager::TouchEntity(FMovieSceneEntityID EntityID)
```

AST · строки 1905–1923

```
1907 Объявляет — FEntityLocation Location = EntityLocations[EntityID.AsIndex()];
1908 Если (Location.IsValid())
1910   Объявляет — FEntityAllocation* Allocation = GetAllocation(Location.GetAllocationIndex());
1911   Вызывает check(Allocation)
1913   Объявляет — FEntityAllocationWriteContext WriteContext(*this);
1915   Перебор — for (FComponentHeader& Header : Allocation->GetComponentHeaders())
1917     Если (!Header.IsTag())
1919       Вызывает Header.PostWriteComponents(WriteContext)
```

<a id="sym-1468068"></a>

## UE::MovieScene::FEntityManager::AddChild

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1925 · function

```
void UE::MovieScene::FEntityManager::AddChild(FMovieSceneEntityID ParentID,FMovieSceneEntityID ChildID)
```

AST · строки 1925–1935

```
1927 Объявляет — FEntityLocation& Location = EntityLocations[ChildID.AsIndex()];
1928 Если (Location.GetParentID())
1930   Вызывает ParentToChild.Remove(Location.GetParentID(), ChildID)
1933 Вызывает ParentToChild.Add(ParentID, ChildID)
1934 Вызывает Location.SetParentID(ParentID)
```

<a id="sym-1468069"></a>

## UE::MovieScene::FEntityManager::GetImmediateChildren

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1937 · function

```
void UE::MovieScene::FEntityManager::GetImmediateChildren(FMovieSceneEntityID ParentID,TArray<FMovieSceneEntityID> & OutChildren) const
```

AST · строки 1937–1943

```
1939 Цикл — for (auto ChildIt = ParentToChild.CreateConstKeyIterator(ParentID); ChildIt; ++ChildIt)
1941   Вызывает OutChildren.Add(ChildIt.Value())
```

<a id="sym-1468070"></a>

## UE::MovieScene::FEntityManager::GetChildren_ParentFirst

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1945 · function

```
void UE::MovieScene::FEntityManager::GetChildren_ParentFirst(FMovieSceneEntityID ParentID,TArray<FMovieSceneEntityID> & OutChildren) const
```

AST · строки 1945–1952

```
1947 Цикл — for (auto ChildIt = ParentToChild.CreateConstKeyIterator(ParentID); ChildIt; ++ChildIt)
1949   Вызывает OutChildren.Add(ChildIt.Value())
1950   Вызывает GetChildren_ParentFirst(ChildIt.Value(), OutChildren)
```

<a id="sym-1468071"></a>

## UE::MovieScene::FEntityManager::InitializeChildAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1954 · function

```
void UE::MovieScene::FEntityManager::InitializeChildAllocation(const FComponentMask & ParentType,const FComponentMask & ChildType,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets,const FEntityRange & InChildEntityRange)
```

AST · строки 1954–1965

```
1956 Вызывает ComponentRegistry->Factories.RunInitializers(ParentType, ChildType, ParentAllocation, ParentAllocationOffsets, InChildEntityRange)
1958 Перебор — for (TInlineValue<FChildEntityInitializer>& ChildInit : InstancedChildInitializers)
1960   Если (ChildInit->IsRelevant(ParentType, ChildType))
1962     Вызывает ChildInit->Run(InChildEntityRange, ParentAllocation, ParentAllocationOffsets)
```

<a id="sym-1468072"></a>

## UE::MovieScene::FEntityManager::AddMutualComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1967 · function

```
void UE::MovieScene::FEntityManager::AddMutualComponents()
```

AST · строки 1967–1970

```
1969 Вызывает AddMutualComponents(FEntityComponentFilter())
```

<a id="sym-1468073"></a>

## UE::MovieScene::FEntityManager::AddMutualComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1972 · function

```
void UE::MovieScene::FEntityManager::AddMutualComponents(const FEntityComponentFilter & InFilter)
```

AST · строки 1972–1984

```
1974 Вызывает CheckCanChangeStructure()
1976 Операция — struct FBenignMutation : IMovieSceneEntityMutation { void CreateMutation(FEntityManager* EntityManager, FComponentMask* InOutEntityComponentTypes) const override {} }
1982 Объявляет — FBenignMutation BenignMutation;
1983 Вызывает MutateAll(InFilter, BenignMutation, EMutuallyInclusiveComponentType::All)
```

<a id="sym-1468074"></a>

## UE::MovieScene::FEntityManager::AddMutualComponents::FBenignMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1978 · function

```
void UE::MovieScene::FEntityManager::AddMutualComponents::FBenignMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

AST · строки 1978–1979

```
1979 Пустое тело функции.
```

<a id="sym-1468075"></a>

## UE::MovieScene::FEntityManager::MigrateAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 1986 · function

```
FEntityAllocation * UE::MovieScene::FEntityManager::MigrateAllocation(int32 AllocationIndex,const FComponentMask & NewComponentMask)
```

AST · строки 1986–2055

```
1988 Вызывает CheckCanChangeStructure()
1990 Вызывает check(EntityAllocations.IsValidIndex(AllocationIndex))
1991 Объявляет — FEntityAllocation* Source = EntityAllocations[AllocationIndex];
1995 Объявляет — const FComponentMask OldComponentMask = EntityAllocationMasks[AllocationIndex];
1996 Объявляет — const FComponentMask ChangedComponentsMask = FComponentMask::BitwiseXOR(OldComponentMask, NewComponentMask, EBitwiseOperatorFlags::MaxSize);
1997 Объявляет — const FComponentMask ChangedNonTagComponentsMask = FComponentMask::BitwiseAND(ComponentRegistry->GetDataComponentTypes(), ChangedComponentsMask, EBitwiseOperatorFlags::MaxSize);
1998 Объявляет — const bool bOnlyTagComponentsChanged = (ChangedNonTagComponentsMask.Find(true) == INDEX_NONE);
2001 Объявляет — FEntityAllocation* Dest = nullptr;
2002 Если (bOnlyTagComponentsChanged)
2005   Записывает в Dest значение CreateEntityAllocation(NewComponentMask, Source->GetCapacity(), Source->GetMaxCapacity(), Source)
2007 Иначе
2009   Записывает в Dest значение CreateEntityAllocation(NewComponentMask, Source->GetCapacity(), Source->GetMaxCapacity())
2011 Вызывает check(Dest != nullptr)
2013 Вызывает FEntityInitializer::Duplicate(Dest, Source)
2018 Если (!bOnlyTagComponentsChanged)
2021   Объявляет — FComponentHeader* SrcComponentHeader = Source->ComponentHeaders;
2022   Объявляет — FComponentHeader* SrcLastComponentHeader = Source->ComponentHeaders + Source->GetNumComponentTypes() - 1;
2024   Цикл — for (int32 DstHeaderOffset = 0; DstHeaderOffset < Dest->GetNumComponentTypes(); ++DstHeaderOffset)
2026     Объявляет — FComponentHeader* DstComponentHeader = &Dest->ComponentHeaders[DstHeaderOffset];
2029     Цикл с условием — while (SrcComponentHeader != SrcLastComponentHeader && SrcComponentHeader->ComponentType.BitIndex() < DstComponentHeader->ComponentType.BitIndex())
2031       Операция — ++SrcComponentHeader
2035     Если (DstComponentHeader->ComponentType == SrcComponentHeader->ComponentType && !SrcComponentHeader->IsTag())
2037       Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(SrcComponentHeader->ComponentType);
2039       Объявляет — void* DstValue = DstComponentHeader->GetValuePtr(0);
2040       Объявляет — void* SrcValue = SrcComponentHeader->GetValuePtr(0);
2042       Вызывает ComponentTypeInfo.RelocateConstructItems(DstValue, SrcValue, Source->Num())
2045       Записывает в SrcComponentHeader->Components значение nullptr
2050 Вызывает CheckInvariants()
2052 Вызывает OnStructureChanged()
2054 Возвращает Dest
```

<a id="sym-1468076"></a>

## UE::MovieScene::FEntityManager::CombineAllocations

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2057 · function

```
void UE::MovieScene::FEntityManager::CombineAllocations(int32 DestinationIndex,int32 SourceIndex)
```

AST с фрагментами · строки 2057–2099

```
2059 Вызывает CheckCanChangeStructure()
2061 Объявляет — FEntityAllocation* DstAllocation = EntityAllocations[DestinationIndex];
2062 Объявляет — FEntityAllocation* SrcAllocation = EntityAllocations[SourceIndex];
2064 Вызывает check(DstAllocation->GetMaxCapacity() - DstAllocation->Num() >= SrcAllocation->Num())
2065 Если (DstAllocation->GetCapacity() - DstAllocation->Num() < SrcAllocation->Num())
2068   Записывает в DstAllocation значение GrowAllocation(DestinationIndex, SrcAllocation->Num())
2073 Объявляет — const int32 NewEntityStart = DstAllocation->Num();
2075 Объявляет — TArrayView<const FMovieSceneEntityID> EntityIDs = SrcAllocation->GetEntityIDs();
2076 Цикл — for (int32 EntityIndex = 0; EntityIndex < EntityIDs.Num(); ++EntityIndex)
2078   Объявляет — FMovieSceneEntityID EntityID = EntityIDs[EntityIndex];
2079   Вызывает EntityLocations[EntityID.AsIndex()].Set(DestinationIndex, NewEntityStart + EntityIndex)
2084 Вызывает FEntityInitializer::MigrateAllocation(DstAllocation, SrcAllocation, ComponentRegistry)
2087 Объявляет — const bool bDestructComponentData = false;
2088 Вызывает DestroyAllocation(SrcAllocation, bDestructComponentData)
2091 Вызывает EntityAllocationMasks.RemoveAt(SourceIndex)
2092 Вызывает EntityAllocations.RemoveAt(SourceIndex)
2094 Записывает в AllocationsWithCapacity[SourceIndex] значение false
2095 Записывает в AllocationsWithCapacity[DestinationIndex] значение DstAllocation->GetMaxCapacity() > DstAllocation->Num()
2097 Вызывает CheckInvariants()
2098 Вызывает OnStructureChanged()
```

<a id="sym-1468077"></a>

## UE::MovieScene::FEntityManager::AddReferencedObjects

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2102 · function

```
void UE::MovieScene::FEntityManager::AddReferencedObjects(FReferenceCollector & ReferenceCollector)
```

AST · строки 2102–2117

```
2104 Перебор — for (FEntityAllocation* Allocation : EntityAllocations)
2106   Объявляет — const int32 AllocationSize = Allocation->Num();
2107   Перебор — for (const FComponentHeader& Header : Allocation->GetComponentHeaders())
2109     Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(Header.ComponentType);
2111     Если (!Header.IsTag() && ComponentTypeInfo.bHasReferencedObjects)
2113       Вызывает ComponentTypeInfo.AddReferencedObjects(ReferenceCollector, Header.Components, AllocationSize)
```

<a id="sym-1468078"></a>

## UE::MovieScene::FEntityManager::GetReferencerName

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2119 · function

```
FString UE::MovieScene::FEntityManager::GetReferencerName() const
```

AST · строки 2119–2122

```
2121 Возвращает ManagerDebugName
```

<a id="sym-1468079"></a>

## UE::MovieScene::FEntityManager::NotifyUObjectDeleted

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2124 · function

```
void UE::MovieScene::FEntityManager::NotifyUObjectDeleted(const UObjectBase * Object,int32 Index)
```

AST · строки 2124–2126

```
2125 Пустое тело функции.
```

<a id="sym-1468080"></a>

## UE::MovieScene::FEntityManager::OnUObjectArrayShutdown

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2128 · function

```
void UE::MovieScene::FEntityManager::OnUObjectArrayShutdown()
```

AST · строки 2128–2130

```
2129 Пустое тело функции.
```

<a id="sym-1468081"></a>

## UE::MovieScene::FEntityManager::MigrateEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2132 · function

```
int32 UE::MovieScene::FEntityManager::MigrateEntity(int32 DestAllocationIndex,int32 SourceAllocationIndex,int32 SourceEntityIndex)
```

AST · строки 2132–2282

```
2134 Вызывает check(DestAllocationIndex != SourceAllocationIndex)
2136 Вызывает CheckCanChangeStructure()
2138 Объявляет — FEntityAllocation* Dst = EntityAllocations[DestAllocationIndex];
2139 Объявляет — FEntityAllocation* Src = EntityAllocations[SourceAllocationIndex];
2141 Вызывает check(SourceEntityIndex < Src->Num())
2143 Если (Dst->GetCapacity() == Dst->Num())
2145   Записывает в Dst значение GrowAllocation(DestAllocationIndex)
2148 Объявляет — FMovieSceneEntityID EntityID = Src->GetEntityIDs()[SourceEntityIndex];
2152 Объявляет — const int32 DestEntityIndex = AddEntityToAllocation(DestAllocationIndex, EntityID, EMemoryType::DefaultConstructed);
2154 Объявляет — const int32 SrcOffset = SourceEntityIndex;
2155 Объявляет — const int32 DstOffset = DestEntityIndex;
2157 Объявляет — const int32 LastEntityIndex = Src->Num() - 1;
2159 Вызывает check(SrcOffset < Src->Num() && DstOffset < Dst->Num())
2161 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
2162 Вызывает Src->PostModifyStructureExcludingHeaders(WriteContext)
2163 Вызывает Dst->PostModifyStructureExcludingHeaders(WriteContext)
2165 Объявляет — const int32 NumSrcHeaders = Src->GetNumComponentTypes();
2166 Объявляет — int32 SrcHeaderIndex = 0;
2171 Объявляет — auto RemoveAtSwapComponent = [this, LastEntityIndex, WriteContext](const FComponentHeader& SrcComponentHeader, int32 RemoveAtIndex) { SrcComponentHeader.PostWriteComponents(WriteContext); if (!SrcComponentHeader.IsTag()) { const FComponentTypeInfo& ComponentTypeInfo = this->ComponentRegistry->GetComponentTypeChecked(SrcComponentHeader.ComponentType); void* RemovedValueAddress = SrcComponentHeader.GetValuePtr(RemoveAtIndex); // Destroy the component at the address ComponentTypeInfo.DestructItems(RemovedValueAddress, 1); // Swap the last entity's components in this allocation with the migrated one if (RemoveAtIndex != LastEntityIndex) { void* LastItem = SrcComponentHeader.GetValuePtr(LastEntityIndex); ComponentTypeInfo.RelocateConstructItems(RemovedValueAddress, LastItem, 1); } } };
2193 Цикл — for (int32 DstHeaderOffset = 0; DstHeaderOffset < Dst->GetNumComponentTypes(); ++DstHeaderOffset)
2195   Объявляет — FComponentHeader* DstComponentHeader = &Dst->ComponentHeaders[DstHeaderOffset];
2196   Если (DstComponentHeader->IsTag())
2198     Переходит к следующей итерации — continue;
2204   Цикл с условием — while (SrcHeaderIndex < NumSrcHeaders && Src->ComponentHeaders[SrcHeaderIndex].ComponentType.BitIndex() < DstComponentHeader->ComponentType.BitIndex())
2207     Вызывает RemoveAtSwapComponent(Src->ComponentHeaders[SrcHeaderIndex], SrcOffset)
2208     Операция — ++SrcHeaderIndex
2211   Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(DstComponentHeader->ComponentType);
2212   Объявляет — void* DstValue = DstComponentHeader->GetValuePtr(DstOffset);
2215   Если (SrcHeaderIndex < NumSrcHeaders && Src->ComponentHeaders[SrcHeaderIndex].ComponentType.BitIndex() == DstComponentHeader->ComponentType.BitIndex())
2217     Объявляет — void* MigratedValueAddress = Src->ComponentHeaders[SrcHeaderIndex].GetValuePtr(SrcOffset);
2218     Вызывает ComponentTypeInfo.RelocateConstructItems(DstValue, MigratedValueAddress, 1)
2222     Если (LastEntityIndex != SrcOffset)
2224       Объявляет — void* LastItem = Src->ComponentHeaders[SrcHeaderIndex].GetValuePtr(LastEntityIndex);
2225       Вызывает ComponentTypeInfo.RelocateConstructItems(MigratedValueAddress, LastItem, 1)
2229     Операция — ++SrcHeaderIndex
2232   Иначе
2234     Вызывает ComponentTypeInfo.ConstructItems(DstValue, 1)
2240 Цикл — for ( ; SrcHeaderIndex < NumSrcHeaders; ++SrcHeaderIndex)
2242   Вызывает RemoveAtSwapComponent(Src->ComponentHeaders[SrcHeaderIndex], SrcOffset)
2246 Если (LastEntityIndex != SrcOffset)
2248   Вызывает FEntityInitializer::MoveEntryIndex(Src, LastEntityIndex, SrcOffset)
2251   Объявляет — FMovieSceneEntityID SwappedEntityID = Src->GetEntityIDs()[SrcOffset];
2252   Вызывает EntityLocations[SwappedEntityID.AsIndex()].Set(SourceAllocationIndex, SrcOffset)
2256 Вызывает FEntityInitializer::FreeEntryIndex(Src, LastEntityIndex)
2259 Если (Dst->Num() == Dst->GetMaxCapacity())
2261   Записывает в AllocationsWithCapacity[DestAllocationIndex] значение false
2265 Если (Src->Num() == 0)
2267   Вызывает DestroyAllocation(Src)
2269   Вызывает EntityAllocationMasks.RemoveAt(SourceAllocationIndex)
2270   Вызывает EntityAllocations.RemoveAt(SourceAllocationIndex)
2272   Записывает в AllocationsWithCapacity[SourceAllocationIndex] значение false
2274 Иначе
2274   Если (Src->Num() == Src->GetMaxCapacity()-1)
2276     Записывает в AllocationsWithCapacity[SourceAllocationIndex] значение true
2279 Вызывает OnStructureChanged()
2281 Возвращает DestEntityIndex
```

<a id="sym-1468082"></a>

## UE::MovieScene::FEntityManager::MigrateEntity::__anon5e90c4e70702

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2172 · function

```
UE::MovieScene::FEntityManager::MigrateEntity::__anon5e90c4e70702(const FComponentHeader& SrcComponentHeader, int32 RemoveAtIndex)
```

Лямбда AST · строки 2172–2190

```
2171 Захват лямбды — [this, LastEntityIndex, WriteContext]
2173 Вызывает SrcComponentHeader.PostWriteComponents(WriteContext)
2174 Если (!SrcComponentHeader.IsTag())
2176   Объявляет — const FComponentTypeInfo& ComponentTypeInfo = this->ComponentRegistry->GetComponentTypeChecked(SrcComponentHeader.ComponentType);
2178   Объявляет — void* RemovedValueAddress = SrcComponentHeader.GetValuePtr(RemoveAtIndex);
2181   Вызывает ComponentTypeInfo.DestructItems(RemovedValueAddress, 1)
2184   Если (RemoveAtIndex != LastEntityIndex)
2186     Объявляет — void* LastItem = SrcComponentHeader.GetValuePtr(LastEntityIndex);
2187     Вызывает ComponentTypeInfo.RelocateConstructItems(RemovedValueAddress, LastItem, 1)
```

<a id="sym-1468083"></a>

## UE::MovieScene::FEntityManager::CopyComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2284 · function

```
void UE::MovieScene::FEntityManager::CopyComponents(int32 DestAllocationIndex,int32 DestEntityIndex,int32 SourceAllocationIndex,int32 SourceEntityIndex,const FComponentMask * OptionalMask)
```

AST · строки 2284–2332

```
2286 Вызывает CheckCanChangeStructure()
2288 Объявляет — FEntityAllocation* Dst = EntityAllocations[DestAllocationIndex];
2289 Объявляет — FEntityAllocation* Src = EntityAllocations[SourceAllocationIndex];
2291 Объявляет — FComponentHeader* SrcComponentHeader = Src->ComponentHeaders;
2292 Объявляет — FComponentHeader* SrcLastComponentHeader = Src->ComponentHeaders + Src->GetNumComponentTypes() - 1;
2294 Объявляет — const int32 SrcOffset = SourceEntityIndex;
2295 Объявляет — const int32 DstOffset = DestEntityIndex;
2297 Вызывает check(SrcOffset < Src->Num() && DstOffset < Dst->Num())
2299 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
2300 Вызывает Dst->PostModifyStructureExcludingHeaders(WriteContext)
2303 Цикл — for (int32 DstHeaderOffset = 0; DstHeaderOffset < Dst->GetNumComponentTypes(); ++DstHeaderOffset)
2305   Объявляет — FComponentHeader* DstComponentHeader = &Dst->ComponentHeaders[DstHeaderOffset];
2306   Если (OptionalMask && !OptionalMask->Contains(DstComponentHeader->ComponentType))
2308     Переходит к следующей итерации — continue;
2311   Вызывает DstComponentHeader->PostWriteComponents(WriteContext)
2314   Цикл с условием — while (SrcComponentHeader != SrcLastComponentHeader && SrcComponentHeader->ComponentType.BitIndex() < DstComponentHeader->ComponentType.BitIndex())
2316     Операция — ++SrcComponentHeader
2320   Если (DstComponentHeader->ComponentType == SrcComponentHeader->ComponentType && !SrcComponentHeader->IsTag())
2322     Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(SrcComponentHeader->ComponentType);
2324     Объявляет — void* DstValue = DstComponentHeader->GetValuePtr(DstOffset);
2325     Объявляет — const void* SrcValue = SrcComponentHeader->GetValuePtr(SrcOffset);
2327     Вызывает ComponentTypeInfo.CopyItems(DstValue, SrcValue, 1)
2331 Вызывает OnStructureChanged()
```

<a id="sym-1468084"></a>

## UE::MovieScene::FEntityManager::ReserveAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2334 · function

```
int32 UE::MovieScene::FEntityManager::ReserveAllocation(int32 AllocationIndex,int32 NumToReserve)
```

AST · строки 2334–2350

```
2336 Вызывает CheckCanChangeStructure()
2338 Объявляет — FEntityAllocation* Allocation = EntityAllocations[AllocationIndex];
2341 Объявляет — const int32 MaxAvailableSlack = Allocation->GetMaxCapacity() - Allocation->Num();
2343 Записывает в NumToReserve значение FMath::Min(MaxAvailableSlack, NumToReserve)
2344 Если (Allocation->Num() + NumToReserve > Allocation->GetCapacity())
2346   Вызывает GrowAllocation(AllocationIndex, NumToReserve)
2349 Возвращает NumToReserve
```

<a id="sym-1468085"></a>

## UE::MovieScene::FEntityManager::GrowAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2352 · function

```
FEntityAllocation * UE::MovieScene::FEntityManager::GrowAllocation(int32 AllocationIndex,int32 MinNumToGrowBy)
```

AST · строки 2352–2398

```
2354 Вызывает CheckCanChangeStructure()
2356 Объявляет — FEntityAllocation* Allocation = EntityAllocations[AllocationIndex];
2358 Вызывает check(MinNumToGrowBy > 0 && Allocation->Num() + MinNumToGrowBy <= Allocation->GetMaxCapacity())
2360 Объявляет — const int32 EntityCount = Allocation->Num();
2362 Объявляет — const bool bAllowQuantize = true;
2364 Объявляет — int32 NewCapacity = DefaultCalculateSlackGrow(EntityCount + MinNumToGrowBy, Allocation->GetCapacity(), 1, bAllowQuantize);
2366 Записывает в NewCapacity значение FMath::Max(EntityCount + MinNumToGrowBy, NewCapacity)
2367 Записывает в NewCapacity значение FMath::Min(NewCapacity, Allocation->GetMaxCapacity())
2370 Объявляет — FEntityAllocation* NewAllocation = CreateEntityAllocation(EntityAllocationMasks[AllocationIndex], NewCapacity, Allocation->GetMaxCapacity());
2371 Вызывает FEntityInitializer::Duplicate(NewAllocation, Allocation)
2373 Вызывает check(Allocation->GetNumComponentTypes() == NewAllocation->GetNumComponentTypes())
2375 Цикл — for (int32 Index = 0; Index < Allocation->GetNumComponentTypes(); ++Index)
2377   Объявляет — const FComponentHeader* SrcHeader = Allocation->ComponentHeaders + Index;
2378   Объявляет — FComponentHeader* DstHeader = NewAllocation->ComponentHeaders + Index;
2380   Вызывает check(SrcHeader->ComponentType == DstHeader->ComponentType)
2381   Если (!SrcHeader->IsTag())
2383     Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(SrcHeader->ComponentType);
2385     Объявляет — void* SrcValue = SrcHeader->GetValuePtr(0);
2386     Объявляет — void* DstValue = DstHeader->GetValuePtr(0);
2388     Вызывает ComponentTypeInfo.RelocateConstructItems(DstValue, SrcValue, Allocation->Num())
2392 Объявляет — const bool bDestructComponentData = false;
2393 Вызывает DestroyAllocation(Allocation, bDestructComponentData)
2395 Записывает в EntityAllocations[AllocationIndex] значение NewAllocation
2397 Возвращает NewAllocation
```

<a id="sym-1468086"></a>

## UE::MovieScene::FEntityManager::AddEntityToAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2400 · function

```
int32 UE::MovieScene::FEntityManager::AddEntityToAllocation(int32 AllocationIndex,FMovieSceneEntityID ID,EMemoryType MemoryType)
```

AST · строки 2400–2438

```
2402 Вызывает CheckCanChangeStructure()
2404 Объявляет — FEntityAllocation* Allocation = EntityAllocations[AllocationIndex];
2406 Вызывает check(Allocation->Num() < Allocation->GetMaxCapacity())
2407 Если (Allocation->Num() == Allocation->GetCapacity())
2409   Записывает в Allocation значение GrowAllocation(AllocationIndex)
2412 Объявляет — const int32 ActualEntityOffset = Allocation->Num();
2413 Вызывает FEntityInitializer::AddEntity(Allocation, ActualEntityOffset, ID)
2415 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
2416 Вызывает Allocation->PostModifyStructureExcludingHeaders(WriteContext)
2418 Перебор — for (FComponentHeader& Header : Allocation->GetComponentHeaders())
2420   Вызывает Header.PostWriteComponents(WriteContext)
2422   Если (!Header.IsTag() && MemoryType == EMemoryType::DefaultConstructed)
2424     Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(Header.ComponentType);
2425     Объявляет — void* Value = Header.GetValuePtr(ActualEntityOffset);
2426     Вызывает ComponentTypeInfo.ConstructItems(Value, 1)
2430 Если (Allocation->Num() == Allocation->GetMaxCapacity())
2432   Записывает в AllocationsWithCapacity[AllocationIndex] значение false
2435 Вызывает OnStructureChanged()
2437 Возвращает ActualEntityOffset
```

<a id="sym-1468087"></a>

## UE::MovieScene::FEntityManager::RemoveEntityFromAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2440 · function

```
void UE::MovieScene::FEntityManager::RemoveEntityFromAllocation(int32 AllocationIndex,int32 EntryIndexWithinAllocation)
```

AST · строки 2440–2505

```
2442 Вызывает CheckCanChangeStructure()
2444 Объявляет — FEntityAllocation* Allocation = EntityAllocations[AllocationIndex];
2446 Объявляет — const int32 ActualEntityOffset = EntryIndexWithinAllocation;
2447 Объявляет — const int32 LastEntityIndex = Allocation->Num() - 1;
2449 Объявляет — const bool bHadCapacity = Allocation->Num() != Allocation->GetMaxCapacity();
2451 Объявляет — FEntityAllocationWriteContext WriteContext(*this);
2452 Вызывает Allocation->PostModifyStructureExcludingHeaders(WriteContext)
2455 Перебор — for (FComponentHeader& Header : Allocation->GetComponentHeaders())
2457   Вызывает Header.PostWriteComponents(WriteContext)
2459   Если (Header.IsTag())
2461     Переходит к следующей итерации — continue;
2464   Объявляет — const FComponentTypeInfo& ComponentTypeInfo = ComponentRegistry->GetComponentTypeChecked(Header.ComponentType);
2466   Объявляет — void* Value = Header.GetValuePtr(ActualEntityOffset);
2467   Вызывает ComponentTypeInfo.DestructItems(Value, 1)
2469   Если (LastEntityIndex != ActualEntityOffset)
2471     Объявляет — void* SwapSource = Header.GetValuePtr(LastEntityIndex);
2472     Вызывает ComponentTypeInfo.RelocateConstructItems(Value, SwapSource, 1)
2477 Если (LastEntityIndex != ActualEntityOffset)
2479   Вызывает FEntityInitializer::MoveEntryIndex(Allocation, LastEntityIndex, ActualEntityOffset)
2482   Объявляет — FMovieSceneEntityID SwappedEntityID = Allocation->GetEntityIDs()[ActualEntityOffset];
2483   Вызывает EntityLocations[SwappedEntityID.AsIndex()].Set(AllocationIndex, ActualEntityOffset)
2487 Вызывает FEntityInitializer::FreeEntryIndex(Allocation, LastEntityIndex)
2490 Если (Allocation->Num() == 0)
2492   Вызывает DestroyAllocation(Allocation)
2494   Вызывает EntityAllocationMasks.RemoveAt(AllocationIndex)
2495   Вызывает EntityAllocations.RemoveAt(AllocationIndex)
2497   Записывает в AllocationsWithCapacity[AllocationIndex] значение false
2499 Иначе
2499   Если (!bHadCapacity)
2501     Записывает в AllocationsWithCapacity[AllocationIndex] значение true
2504 Вызывает OnStructureChanged()
```

<a id="sym-1468088"></a>

## UE::MovieScene::FEntityManager::OnStructureChanged

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2507 · function

```
void UE::MovieScene::FEntityManager::OnStructureChanged()
```

AST · строки 2507–2511

```
2509 Записывает в StructureMutationSystemSerialNumber значение SystemSerialNumber
2510 Записывает в bAccumulatedMaskStale значение true
```

<a id="sym-1468089"></a>

## UE::MovieScene::FEntityManager::CheckInvariants

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityManager.cpp, строка 2513 · function

```
void UE::MovieScene::FEntityManager::CheckInvariants()
```

AST · строки 2513–2549

```
2515 Ветка препроцессора — #if DO_GUARD_SLOW
2516   Если (!GCheckMovieSceneEntityManagerInvariants)
2518     Завершает вызов без значения
2521   Цикл — for (int32 AllocationIndex = 0; AllocationIndex < EntityAllocations.GetMaxIndex(); ++AllocationIndex)
2523     Если (EntityAllocations.IsAllocated(AllocationIndex))
2525       Объявляет — TArrayView<const FMovieSceneEntityID> EntityIDs = EntityAllocations[AllocationIndex]->GetEntityIDs();
2527       Цикл — for (int32 EntityIndex = 0; EntityIndex < EntityIDs.Num(); ++EntityIndex)
2529         Объявляет — FEntityLocation Location = EntityLocations[EntityIDs[EntityIndex].AsIndex()];
2530         Вызывает check(Location.GetAllocationIndex() == AllocationIndex && Location.GetEntryIndexWithinAllocation() == EntityIndex)
2535   Цикл — for (int32 EntityIndex = 0; EntityIndex < EntityLocations.GetMaxIndex(); ++EntityIndex)
2537     Если (EntityLocations.IsAllocated(EntityIndex))
2539       Объявляет — FEntityLocation Location = EntityLocations[EntityIndex];
2540       Если (Location.IsValid())
2542         Объявляет — const FEntityAllocation* Allocation = EntityAllocations[Location.GetAllocationIndex()];
2543         Вызывает check(Allocation->GetEntityIDs()[Location.GetEntryIndexWithinAllocation()].AsIndex() == EntityIndex)
```

<a id="sym-1468090"></a>

## UE::MovieScene::FAddSingleMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityMutations.cpp, строка 11 · function

```
void UE::MovieScene::FAddSingleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Передаёт управление InOutEntityComponentTypes->Set с аргументами ComponentToAdd. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает InOutEntityComponentTypes->Set(ComponentToAdd)
```

<a id="sym-1468091"></a>

## UE::MovieScene::FRemoveSingleMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityMutations.cpp, строка 16 · function

```
void UE::MovieScene::FRemoveSingleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Передаёт управление InOutEntityComponentTypes->Remove с аргументами ComponentToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает InOutEntityComponentTypes->Remove(ComponentToRemove)
```

<a id="sym-1468092"></a>

## UE::MovieScene::FAddMultipleMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityMutations.cpp, строка 21 · function

```
void UE::MovieScene::FAddMultipleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Передаёт управление InOutEntityComponentTypes->CombineWithBitwiseOR с аргументами MaskToAdd, EBitwiseOperatorFlags::MaintainSize. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает InOutEntityComponentTypes->CombineWithBitwiseOR(MaskToAdd, EBitwiseOperatorFlags::MaintainSize)
```

<a id="sym-1468093"></a>

## UE::MovieScene::FRemoveMultipleMutation::RemoveComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityMutations.cpp, строка 26 · function

```
void UE::MovieScene::FRemoveMultipleMutation::RemoveComponent(FComponentTypeID InComponentType)
```

AST · строки 26–31

```
28 Вызывает checkSlow(InComponentType)
29 Вызывает MaskToRemove.PadToNum(InComponentType.BitIndex() + 1, true)
30 Вызывает MaskToRemove.Remove(InComponentType)
```

<a id="sym-1468094"></a>

## UE::MovieScene::FRemoveMultipleMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityMutations.cpp, строка 33 · function

```
void UE::MovieScene::FRemoveMultipleMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Передаёт управление InOutEntityComponentTypes->CombineWithBitwiseAND с аргументами MaskToRemove, EBitwiseOperatorFlags::MaintainSize | EBitwiseOperatorFlags::OneFillMissingBits. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает InOutEntityComponentTypes->CombineWithBitwiseAND(MaskToRemove, EBitwiseOperatorFlags::MaintainSize | EBitwiseOperatorFlags::OneFillMissingBits)
```

<a id="sym-1468095"></a>

## UE::MovieScene::FSystemDependencyGraph::GetGraphID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 18 · function

```
uint16 UE::MovieScene::FSystemDependencyGraph::GetGraphID(UClass * Class)
```

AST · строки 18–41

```
20 Объявляет — const uint16* Existing = GraphIDsByClass.Find(Class->GetFName());
21 Если (Existing)
23   Возвращает *Existing
26 Объявляет — const int32 NewIndex = Nodes.Add(FNode::FromClass(Class));
27 Вызывает check(NewIndex >= 0 && NewIndex < TNumericLimits<uint16>::Max())
29 Объявляет — const uint16 NewGraphID = static_cast<uint16>(NewIndex);
31 Вызывает ImplicitPrerequisites.AllocateNode(NewGraphID)
32 Вызывает ImplicitSubsequents.AllocateNode(NewGraphID)
34 Вызывает GraphIDsByClass.Add(Class->GetFName(), NewGraphID)
36 Вызывает FlowGraph.AllocateNode(NewGraphID)
38 Операция — ++SerialNumber
40 Возвращает NewGraphID
```

<a id="sym-1468096"></a>

## UE::MovieScene::FSystemDependencyGraph::GetGraphID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 43 · function

```
uint16 UE::MovieScene::FSystemDependencyGraph::GetGraphID(FComponentTypeID InComponentType)
```

AST · строки 43–66

```
45 Объявляет — const uint16* Existing = GraphIDsByComponent.Find(InComponentType);
46 Если (Existing)
48   Возвращает *Existing
51 Объявляет — const int32 NewIndex = Nodes.Add(FNode::FromComponent(InComponentType));
52 Вызывает check(NewIndex >= 0 && NewIndex < TNumericLimits<uint16>::Max())
54 Объявляет — const uint16 NewGraphID = static_cast<uint16>(NewIndex);
56 Вызывает ImplicitPrerequisites.AllocateNode(NewGraphID)
57 Вызывает ImplicitSubsequents.AllocateNode(NewGraphID)
59 Вызывает GraphIDsByComponent.Add(InComponentType, NewGraphID)
61 Вызывает FlowGraph.AllocateNode(NewGraphID)
63 Операция — ++SerialNumber
65 Возвращает NewGraphID
```

<a id="sym-1468097"></a>

## UE::MovieScene::FSystemDependencyGraph::MakeRelationship

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 68 · function

```
void UE::MovieScene::FSystemDependencyGraph::MakeRelationship(uint16 UpstreamGraphID,uint16 DownstreamGraphID)
```

AST · строки 68–76

```
70 Объявляет — const bool bSubsequentEdgeAdded = ImplicitSubsequents.MakeEdge(UpstreamGraphID, DownstreamGraphID);
71 Объявляет — const bool bPrerequisiteEdgeAdded = ImplicitPrerequisites.MakeEdge(DownstreamGraphID, UpstreamGraphID);
72 Если (bSubsequentEdgeAdded || bPrerequisiteEdgeAdded)
74   Операция — ++SerialNumber
```

<a id="sym-1468098"></a>

## UE::MovieScene::FSystemDependencyGraph::ClassFromGraphID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 78 · function

```
UClass * UE::MovieScene::FSystemDependencyGraph::ClassFromGraphID(uint16 GraphID) const
```

AST · строки 78–82

```
80 Вызывает check(Nodes.IsValidIndex(GraphID))
81 Возвращает Nodes[GraphID].Class.Get()
```

<a id="sym-1468099"></a>

## UE::MovieScene::FSystemDependencyGraph::NumGraphIDs

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 84 · function

```
uint16 UE::MovieScene::FSystemDependencyGraph::NumGraphIDs() const
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Nodes.Num()
```

<a id="sym-1468100"></a>

## UE::MovieScene::FSystemDependencyGraph::SortByFlowOrder

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 89 · function

```
void UE::MovieScene::FSystemDependencyGraph::SortByFlowOrder(TArray<uint16> & InOutNodeIDs)
```

AST · строки 89–111

```
91 Операция — struct FSortableID { uint16 NodeID; uint16 FlowOrder; }
97 Вызывает UpdateCache()
99 Объявляет — TArray<FSortableID, TInlineAllocator<32>> SortableNodeIDs;
100 Перебор — for (uint16 NodeID : InOutNodeIDs)
102   Вызывает SortableNodeIDs.Add(FSortableID{ NodeID, ReverseLookupFlowOrderNodes[NodeID] })
104 Вызывает Algo::SortBy(SortableNodeIDs, &FSortableID::FlowOrder)
106 Вызывает InOutNodeIDs.Reset()
107 Перебор — for (const FSortableID& SortableNodeID : SortableNodeIDs)
109   Вызывает InOutNodeIDs.Add(SortableNodeID.NodeID)
```

<a id="sym-1468101"></a>

## UE::MovieScene::FSystemDependencyGraph::GetSubsequents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 113 · function

```
void UE::MovieScene::FSystemDependencyGraph::GetSubsequents(uint16 FromNodeID,TArray<uint16> & OutSubsequentNodeIDs)
```

AST · строки 113–123

```
115 Операция — using FDirectionalEdge = FDirectedGraph::FDirectionalEdge;
117 Вызывает UpdateCache()
119 Перебор — for (FDirectionalEdge Edge : FlowGraph.GetEdgesFrom(FromNodeID))
121   Вызывает OutSubsequentNodeIDs.Add(Edge.ToNode)
```

<a id="sym-1468102"></a>

## UE::MovieScene::FSystemDependencyGraph::PrintFilteredFlowGraph

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 125 · function

```
void UE::MovieScene::FSystemDependencyGraph::PrintFilteredFlowGraph(TArrayView<const TBitArray<>> GroupFilters,FStringBuilderBase & OutString)
```

AST · строки 125–152

```
127 Операция — using FDirectionalEdge = FDirectedGraph::FDirectionalEdge;
129 Объявляет — FDirectedGraph::FDiscoverCyclicEdges CyclicEdges(&FlowGraph);
130 Вызывает CyclicEdges.Search()
132 Объявляет — TArrayView<const FDirectionalEdge> FlowEdges = FlowGraph.GetEdges();
133 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < FlowEdges.Num(); ++EdgeIndex)
135   Объявляет — FDirectionalEdge Edge = FlowEdges[EdgeIndex];
137   Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupFilters.Num(); ++GroupIndex)
139     Если (GroupFilters[GroupIndex].IsValidIndex(Edge.FromNode) && GroupFilters[GroupIndex][Edge.FromNode] && GroupFilters[GroupIndex].IsValidIndex(Edge.ToNode) && GroupFilters[GroupIndex][Edge.ToNode])
142       Объявляет — const bool bIsCyclic = CyclicEdges.IsCyclic(EdgeIndex);
144       Вызывает OutString.Appendf(TEXT("\tflow_node%d_%d -> flow_node%d_%d [color=\"%s\"];\n"), (int32)Edge.FromNode, GroupIndex, (int32)Edge.ToNode, GroupIndex, bIsCyclic ? TEXT("#FF0000") : TEXT("#3992ad") )
```

<a id="sym-1468103"></a>

## UE::MovieScene::FSystemDependencyGraph::DebugPrint

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 154 · function

```
void UE::MovieScene::FSystemDependencyGraph::DebugPrint(bool bUpdateCache)
```

AST с фрагментами · строки 154–168

```
156 Объявляет — static constexpr TCHAR FormatString[] = TEXT("----------------------------------------------------------------------------------\n")
158 Вызывает TEXT("%s\n")
159 Вызывает TEXT("----------------------------------------------------------------------------------\n")
161 Если (bUpdateCache)
163   Вызывает UpdateCache()
166 Вызывает GLog->Log(TEXT("Printing debug graph for Entity System Graph (in standard graphviz syntax):"))
167 Вызывает GLog->Log(FString::Printf(FormatString, *ToString()))
```

<a id="sym-1468104"></a>

## UE::MovieScene::FSystemDependencyGraph::DebugPrint

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 170 · function

```
void UE::MovieScene::FSystemDependencyGraph::DebugPrint()
```

Передаёт управление DebugPrint с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает DebugPrint(true)
```

<a id="sym-1468105"></a>

## UE::MovieScene::FSystemDependencyGraph::ToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 175 · function

```
FString UE::MovieScene::FSystemDependencyGraph::ToString() const
```

AST · строки 175–337

```
177 Операция — using FDirectionalEdge = FDirectedGraph::FDirectionalEdge;
179 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
181 Объявляет — FString String;
182 Обновляет String операцией += с TEXT("\ndigraph FMovieSceneEntitySystemGraph {\n")
183 Обновляет String операцией += с TEXT("\tnode [shape=record,height=.1];\n")
185 Объявляет — FString FlowStrings[] = { TEXT("\tsubgraph cluster_flow_0 { label=\"Spawn\"; color=\"#0e868c\";\n"), TEXT("\tsubgraph cluster_flow_1 { label=\"Instantiation\"; color=\"#96c74c\";\n"), TEXT("\tsubgraph cluster_flow_2 { label=\"Evaluation\"; color=\"#6dc74c\";\n"), TEXT("\tsubgraph cluster_flow_3 { label=\"Finalization\"; color=\"#aa42f5\";\n"), };
193 Объявляет — TMap<uint16, ESystemPhase> SystemPhasesConnectedToWriteComponents;
194 Перебор — for (FDirectionalEdge Edge : FlowGraph.GetEdges())
196   Если (Nodes[Edge.FromNode].WriteComponentType)
198     Если (UClass* SystemClass = Nodes[Edge.ToNode].Class.Get())
200       Объявляет — UMovieSceneEntitySystem* System = SystemClass->GetDefaultObject<UMovieSceneEntitySystem>();
201       Обновляет SystemPhasesConnectedToWriteComponents.FindOrAdd(Edge.FromNode) операцией |= с System->GetPhase()
204   Иначе
204     Если (Nodes[Edge.ToNode].WriteComponentType)
206       Если (UClass* SystemClass = Nodes[Edge.FromNode].Class.Get())
208         Объявляет — UMovieSceneEntitySystem* System = SystemClass->GetDefaultObject<UMovieSceneEntitySystem>();
209         Обновляет SystemPhasesConnectedToWriteComponents.FindOrAdd(Edge.ToNode) операцией |= с System->GetPhase()
214 Цикл — for (int32 NodeID = 0; NodeID < Nodes.Num(); ++NodeID)
216   Объявляет — const FNode& Node(Nodes[NodeID]);
217   Если (UClass* SystemClass = Node.Class.Get())
219     Объявляет — UMovieSceneEntitySystem* DefaultSystem = SystemClass->GetDefaultObject<UMovieSceneEntitySystem>();
221     Объявляет — ESystemPhase SystemPhase = DefaultSystem->GetPhase();
223     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Spawn))
225       Обновляет FlowStrings[0] операцией += с FString::Printf(TEXT("\t\tflow_node%d_0[label=\"%s\"];\n"), NodeID, *SystemClass->GetName())
227     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Instantiation))
229       Обновляет FlowStrings[1] операцией += с FString::Printf(TEXT("\t\tflow_node%d_1[label=\"%s\"];\n"), NodeID, *SystemClass->GetName())
231     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Evaluation | ESystemPhase::Scheduling))
233       Обновляет FlowStrings[2] операцией += с FString::Printf(TEXT("\t\tflow_node%d_2[label=\"%s\"];\n"), NodeID, *SystemClass->GetName())
235     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Finalization))
237       Обновляет FlowStrings[3] операцией += с FString::Printf(TEXT("\t\tflow_node%d_3[label=\"%s\"];\n"), NodeID, *SystemClass->GetName())
240   Иначе
240     Если (Node.WriteComponentType)
242       Объявляет — const FComponentTypeInfo& WriteComponentInfo = ComponentRegistry->GetComponentTypeChecked(Node.WriteComponentType);
244       Объявляет — ESystemPhase* ConnectedSystemPhase = SystemPhasesConnectedToWriteComponents.Find(NodeID);
245       Если (ConnectedSystemPhase)
247         Если (EnumHasAnyFlags(*ConnectedSystemPhase, ESystemPhase::Spawn))
249           Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
250             Обновляет FlowStrings[0] операцией += с FString::Printf(TEXT("\t\tflow_node%d_0[label=\"%s\"];\n"), NodeID, *WriteComponentInfo.DebugInfo->DebugName)
251             Ветка препроцессора — #else
252               Обновляет FlowStrings[0] операцией += с FString::Printf(TEXT("\t\tflow_node%d_0[label=\"Component ID=%d\"];\n"), NodeID, Node.WriteComponentType.BitIndex())
255         Если (EnumHasAnyFlags(*ConnectedSystemPhase, ESystemPhase::Instantiation))
257           Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
258             Обновляет FlowStrings[1] операцией += с FString::Printf(TEXT("\t\tflow_node%d_1[label=\"%s\"];\n"), NodeID, *WriteComponentInfo.DebugInfo->DebugName)
259             Ветка препроцессора — #else
260               Обновляет FlowStrings[1] операцией += с FString::Printf(TEXT("\t\tflow_node%d_1[label=\"Component ID=%d\"];\n"), NodeID, Node.WriteComponentType.BitIndex())
263         Если (EnumHasAnyFlags(*ConnectedSystemPhase, ESystemPhase::Evaluation | ESystemPhase::Scheduling))
265           Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
266             Обновляет FlowStrings[2] операцией += с FString::Printf(TEXT("\t\tflow_node%d_2[label=\"%s\"];\n"), NodeID, *WriteComponentInfo.DebugInfo->DebugName)
267             Ветка препроцессора — #else
268               Обновляет FlowStrings[2] операцией += с FString::Printf(TEXT("\t\tflow_node%d_2[label=\"Component ID=%d\"];\n"), NodeID, Node.WriteComponentType.BitIndex())
271         Если (EnumHasAnyFlags(*ConnectedSystemPhase, ESystemPhase::Finalization))
273           Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
274             Обновляет FlowStrings[3] операцией += с FString::Printf(TEXT("\t\tflow_node%d_3[label=\"%s\"];\n"), NodeID, *WriteComponentInfo.DebugInfo->DebugName)
275             Ветка препроцессора — #else
276               Обновляет FlowStrings[3] операцией += с FString::Printf(TEXT("\t\tflow_node%d_3[label=\"Component ID=%d\"];\n"), NodeID, Node.WriteComponentType.BitIndex())
283 Перебор — for (FString& FlowString : FlowStrings)
285   Обновляет String операцией += с FlowString
286   Обновляет String операцией += с TEXT("\t}\n")
290 Объявляет — FDirectedGraph::FDiscoverCyclicEdges CyclicEdges(&FlowGraph);
291 Вызывает CyclicEdges.Search()
293 Объявляет — TArrayView<const FDirectionalEdge> FlowEdges = FlowGraph.GetEdges();
294 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < FlowEdges.Num(); ++EdgeIndex)
296   Объявляет — FDirectionalEdge Edge = FlowEdges[EdgeIndex];
297   Объявляет — const bool bIsCyclic = CyclicEdges.IsCyclic(EdgeIndex);
298   Объявляет — const FString EdgeColor = bIsCyclic ? TEXT("#FF0000") : TEXT("#39ad3b");
300   Объявляет — ESystemPhase FromPhase = ESystemPhase::None;
301   Если (UClass* FromClass = Nodes[Edge.FromNode].Class.Get())
303     Записывает в FromPhase значение FromClass->GetDefaultObject<UMovieSceneEntitySystem>()->GetPhase()
306   Объявляет — ESystemPhase ToPhase = ESystemPhase::None;
307   Если (UClass* ToClass = Nodes[Edge.ToNode].Class.Get())
309     Записывает в ToPhase значение ToClass->GetDefaultObject<UMovieSceneEntitySystem>()->GetPhase()
312   Если ((FromPhase == ESystemPhase::None || EnumHasAnyFlags(FromPhase, ESystemPhase::Spawn)) && (ToPhase == ESystemPhase::None || EnumHasAnyFlags(ToPhase, ESystemPhase::Spawn)))
315     Обновляет String операцией += с FString::Printf(TEXT("\tflow_node%d_0 -> flow_node%d_0 [color=\"%s\"];\n"), (int32)Edge.FromNode, (int32)Edge.ToNode, *EdgeColor)
317   Если ((FromPhase == ESystemPhase::None || EnumHasAnyFlags(FromPhase, ESystemPhase::Instantiation)) && (ToPhase == ESystemPhase::None || EnumHasAnyFlags(ToPhase, ESystemPhase::Instantiation)))
320     Обновляет String операцией += с FString::Printf(TEXT("\tflow_node%d_1 -> flow_node%d_1 [color=\"%s\"];\n"), (int32)Edge.FromNode, (int32)Edge.ToNode, *EdgeColor)
322   Если ((FromPhase == ESystemPhase::None || EnumHasAnyFlags(FromPhase, ESystemPhase::Evaluation | ESystemPhase::Scheduling)) && (ToPhase == ESystemPhase::None || EnumHasAnyFlags(ToPhase, ESystemPhase::Evaluation | ESystemPhase::Scheduling)))
325     Обновляет String операцией += с FString::Printf(TEXT("\tflow_node%d_2 -> flow_node%d_2 [color=\"%s\"];\n"), (int32)Edge.FromNode, (int32)Edge.ToNode, *EdgeColor)
327   Если ((FromPhase == ESystemPhase::None || EnumHasAnyFlags(FromPhase, ESystemPhase::Finalization)) && (ToPhase == ESystemPhase::None || EnumHasAnyFlags(ToPhase, ESystemPhase::Finalization)))
330     Обновляет String операцией += с FString::Printf(TEXT("\tflow_node%d_3 -> flow_node%d_3 [color=\"%s\"];\n"), (int32)Edge.FromNode, (int32)Edge.ToNode, *EdgeColor)
335 Обновляет String операцией += с TEXT("}")
336 Возвращает String
```

<a id="sym-1468106"></a>

## UE::MovieScene::FSystemDependencyGraph::UpdateCache

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 339 · function

```
void UE::MovieScene::FSystemDependencyGraph::UpdateCache()
```

AST · строки 339–373

```
341 Если (PreviousSerialNumber == SerialNumber)
343   Завершает вызов без значения
346 Вызывает BuildFlowGraph()
348 Объявляет — FDirectedGraph::FDepthFirstSearch DepthFirstSearch(&FlowGraph);
350 Объявляет — TBitArray<> EdgeNodes = FlowGraph.FindEdgeUpstreamNodes();
351 Цикл — for (TConstSetBitIterator<> EdgeNodeIt(EdgeNodes); EdgeNodeIt; ++EdgeNodeIt)
353   Объявляет — const uint16 NodeID = static_cast<uint16>(EdgeNodeIt.GetIndex());
354   Вызывает check(Nodes.IsValidIndex(NodeID))
356   Вызывает DepthFirstSearch.Search(NodeID)
359 Вызывает Algo::Reverse(DepthFirstSearch.PostNodes)
362 Записывает в FlowOrderNodes значение DepthFirstSearch.PostNodes
366 Вызывает ReverseLookupFlowOrderNodes.SetNum(Nodes.Num())
367 Цикл — for (int32 Index = 0; Index < FlowOrderNodes.Num(); ++Index)
369   Записывает в ReverseLookupFlowOrderNodes[FlowOrderNodes[Index]] значение Index
372 Записывает в PreviousSerialNumber значение SerialNumber
```

<a id="sym-1468107"></a>

## UE::MovieScene::FSystemDependencyGraph::BuildFlowGraph

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 377 · function

```
void UE::MovieScene::FSystemDependencyGraph::BuildFlowGraph()
```

AST · строки 377–389

```
379 Вызывает FlowGraph.DestroyAllEdges()
381 Цикл — for (int32 NodeIndex = 0, NodeCount = Nodes.Num(); NodeIndex < NodeCount; ++NodeIndex)
383   Вызывает SetupFlowDependencies(NodeIndex)
386 Вызывает FlowGraph.CleanUpDanglingEdges()
388 Вызывает checkf(!FlowGraph.IsCyclic(), TEXT("Cycle detected in system flow graph! \n\n %s"), *ToString())
```

<a id="sym-1468108"></a>

## UE::MovieScene::FSystemDependencyGraph::SetupFlowDependencies

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 391 · function

```
void UE::MovieScene::FSystemDependencyGraph::SetupFlowDependencies(int32 NodeIndex)
```

AST · строки 391–436

```
393 Операция — using FDirectionalEdge = FDirectedGraph::FDirectionalEdge;
395 Объявляет — const uint16 CurrentNodeID(static_cast<uint16>(NodeIndex));
398 Перебор — for (FDirectionalEdge Edge : ImplicitPrerequisites.GetEdgesFrom(CurrentNodeID))
400   Объявляет — const FNode& Node = Nodes[Edge.ToNode];
403   Если (Node.WriteComponentType)
405     Перебор — for (FDirectionalEdge ComponentEdge : ImplicitPrerequisites.GetEdgesFrom(Edge.ToNode))
408       Вызывает SetupFlowDependency(ComponentEdge.ToNode, CurrentNodeID)
411   Иначе
413     Вызывает SetupFlowDependency(Edge.ToNode, CurrentNodeID)
418 Перебор — for (FDirectionalEdge Edge : ImplicitSubsequents.GetEdgesFrom(CurrentNodeID))
420   Объявляет — const FNode& Node = Nodes[Edge.ToNode];
423   Если (Node.WriteComponentType)
425     Перебор — for (FDirectionalEdge ComponentEdge : ImplicitSubsequents.GetEdgesFrom(Edge.ToNode))
428       Вызывает SetupFlowDependency(CurrentNodeID, ComponentEdge.ToNode)
431   Иначе
433     Вызывает SetupFlowDependency(CurrentNodeID, Edge.ToNode)
```

<a id="sym-1468109"></a>

## UE::MovieScene::FSystemDependencyGraph::SetupFlowDependency

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 438 · function

```
void UE::MovieScene::FSystemDependencyGraph::SetupFlowDependency(uint16 UpstreamID,uint16 DownstreamID)
```

AST · строки 438–443

```
440 Вызывает check(UpstreamID != TNumericLimits<uint16>::Max() && DownstreamID != TNumericLimits<uint16>::Max())
442 Вызывает FlowGraph.MakeEdge(UpstreamID, DownstreamID)
```

<a id="sym-1468110"></a>

## UE::MovieScene::FSystemDependencyGraph::FNode::FromClass

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 452 · function

```
FNode UE::MovieScene::FSystemDependencyGraph::FNode::FromClass(UClass * InClass)
```

AST · строки 452–455

```
454 Возвращает FNode{ InClass, FComponentTypeID::Invalid() }
```

<a id="sym-1468111"></a>

## UE::MovieScene::FSystemDependencyGraph::FNode::FromComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 456 · function

```
FNode UE::MovieScene::FSystemDependencyGraph::FNode::FromComponent(FComponentTypeID InComponent)
```

AST · строки 456–459

```
458 Возвращает FNode{ nullptr, InComponent }
```

<a id="sym-1468112"></a>

## UMovieSceneEntitySystem::UMovieSceneEntitySystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 485 · function

```
UMovieSceneEntitySystem::UMovieSceneEntitySystem(const FObjectInitializer & ObjInit)
```

AST · строки 485–525

```
486 Инициализирует — : Super(ObjInit)
488 Объявляет — using namespace UE::MovieScene;
490 Записывает в bSystemIsEnabled значение true
491 Записывает в SystemCategories значение EEntitySystemCategory::Unspecified
493 Записывает в Phase значение ESystemPhase::Evaluation
494 Записывает в GraphID значение TNumericLimits<uint16>::Max()
496 Если (!GetClass()->HasAnyClassFlags(CLASS_Abstract))
498   Записывает в GlobalDependencyGraphID значение GlobalDependencyGraph.GetGraphID(GetClass())
500 Иначе
502   Записывает в GlobalDependencyGraphID значение MAX_uint16
505 Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS
506   Объявляет — const TStatId* ExistingStat = SystemStats.Find(GetClass()->GetFName());
508   Если (ExistingStat)
510     Записывает в StatID значение *ExistingStat
512   Иначе
514     Ветка препроцессора — #if STATS
515       Объявляет — TStatId NewStatID = FDynamicStats::CreateStatId<STAT_GROUP_TO_FStatGroup(STATGROUP_MovieSceneECS)>(GetClass()->GetName());
516       Ветка препроцессора — #else
518         Объявляет — TStatId NewStatID = GetStatID(true /* bForDeferredUse */);
521     Записывает в StatID значение NewStatID
522     Вызывает SystemStats.Add(GetClass()->GetFName(), NewStatID)
```

<a id="sym-1468113"></a>

## UMovieSceneEntitySystem::~UMovieSceneEntitySystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 527 · function

```
UMovieSceneEntitySystem::~UMovieSceneEntitySystem()
```

AST · строки 527–529

```
528 Пустое тело функции.
```

<a id="sym-1468114"></a>

## UMovieSceneEntitySystem::StaticInitialize

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 531 · function

```
void UMovieSceneEntitySystem::StaticInitialize()
```

AST · строки 531–539

```
533 Объявляет — using namespace UE::MovieScene;
538 Вызывает GlobalDependencyGraph.UpdateCache()
```

<a id="sym-1468115"></a>

## UMovieSceneEntitySystem::DefineImplicitPrerequisite

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 541 · function

```
void UMovieSceneEntitySystem::DefineImplicitPrerequisite(TSubclassOf<UMovieSceneEntitySystem> UpstreamSystemType,TSubclassOf<UMovieSceneEntitySystem> DownstreamSystemType)
```

AST · строки 541–549

```
543 Объявляет — using namespace UE::MovieScene;
545 Объявляет — const uint16 UpstreamGlobalDependencyGraphID = GlobalDependencyGraph.GetGraphID(UpstreamSystemType.Get());
546 Объявляет — const uint16 DownstreamGlobalDependencyGraphID = GlobalDependencyGraph.GetGraphID(DownstreamSystemType.Get());
548 Вызывает GlobalDependencyGraph.MakeRelationship(UpstreamGlobalDependencyGraphID, DownstreamGlobalDependencyGraphID)
```

<a id="sym-1468116"></a>

## UMovieSceneEntitySystem::DefineComponentProducer

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 551 · function

```
void UMovieSceneEntitySystem::DefineComponentProducer(TSubclassOf<UMovieSceneEntitySystem> ThisClassType,FComponentTypeID ComponentType)
```

AST · строки 551–559

```
553 Объявляет — using namespace UE::MovieScene;
555 Объявляет — const uint16 UpstreamGlobalDependencyGraphID = GlobalDependencyGraph.GetGraphID(ThisClassType.Get());
556 Объявляет — const uint16 DownstreamGlobalDependencyGraphID = GlobalDependencyGraph.GetGraphID(ComponentType);
558 Вызывает GlobalDependencyGraph.MakeRelationship(UpstreamGlobalDependencyGraphID, DownstreamGlobalDependencyGraphID)
```

<a id="sym-1468117"></a>

## UMovieSceneEntitySystem::DefineComponentConsumer

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 561 · function

```
void UMovieSceneEntitySystem::DefineComponentConsumer(TSubclassOf<UMovieSceneEntitySystem> ThisClassType,FComponentTypeID ComponentType)
```

AST · строки 561–569

```
563 Объявляет — using namespace UE::MovieScene;
565 Объявляет — const uint16 UpstreamGlobalDependencyGraphID = GlobalDependencyGraph.GetGraphID(ComponentType);
566 Объявляет — const uint16 DownstreamGlobalDependencyGraphID = GlobalDependencyGraph.GetGraphID(ThisClassType.Get());
568 Вызывает GlobalDependencyGraph.MakeRelationship(UpstreamGlobalDependencyGraphID, DownstreamGlobalDependencyGraphID)
```

<a id="sym-1468118"></a>

## UMovieSceneEntitySystem::LinkRelevantSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 571 · function

```
void UMovieSceneEntitySystem::LinkRelevantSystems(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 571–590

```
573 Объявляет — using namespace UE::MovieScene;
575 Цикл — for (uint16 GraphID = 0; GraphID < GlobalDependencyGraph.NumGraphIDs(); ++GraphID)
577   Если (InLinker->HasLinkedSystem(GraphID))
579     Переходит к следующей итерации — continue;
582   Объявляет — UClass* Class = GlobalDependencyGraph.ClassFromGraphID(GraphID);
583   Объявляет — UMovieSceneEntitySystem* SystemCDO = Class ? Cast<UMovieSceneEntitySystem>(Class->GetDefaultObject()) : nullptr;
585   Если (SystemCDO && InLinker->GetSystemFilter().CheckSystem(SystemCDO))
587     Вызывает SystemCDO->ConditionalLinkSystem(InLinker)
```

<a id="sym-1468119"></a>

## UMovieSceneEntitySystem::LinkCategorySystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 592 · function

```
void UMovieSceneEntitySystem::LinkCategorySystems(UMovieSceneEntitySystemLinker * InLinker,UE::MovieScene::EEntitySystemCategory InCategory)
```

AST · строки 592–616

```
594 Объявляет — using namespace UE::MovieScene;
596 Цикл — for (uint16 GraphID = 0; GraphID < GlobalDependencyGraph.NumGraphIDs(); ++GraphID)
598   Если (InLinker->HasLinkedSystem(GraphID))
600     Переходит к следующей итерации — continue;
603   Объявляет — UClass* Class = GlobalDependencyGraph.ClassFromGraphID(GraphID);
604   Если (Class == UMovieSceneEntitySystem::StaticClass())
607     Переходит к следующей итерации — continue;
610   Объявляет — UMovieSceneEntitySystem* SystemCDO = Class ? Cast<UMovieSceneEntitySystem>(Class->GetDefaultObject()) : nullptr;
611   Если (SystemCDO && EnumHasAnyFlags(SystemCDO->SystemCategories, InCategory))
613     Вызывает InLinker->LinkSystemIfAllowed(Class)
```

<a id="sym-1468120"></a>

## UMovieSceneEntitySystem::LinkAllSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 618 · function

```
void UMovieSceneEntitySystem::LinkAllSystems(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 618–636

```
620 Объявляет — using namespace UE::MovieScene;
622 Цикл — for (uint16 GraphID = 0; GraphID < GlobalDependencyGraph.NumGraphIDs(); ++GraphID)
624   Если (InLinker->HasLinkedSystem(GraphID))
626     Переходит к следующей итерации — continue;
629   Объявляет — UClass* Class = GlobalDependencyGraph.ClassFromGraphID(GraphID);
631   Если (Class && Class != UMovieSceneEntitySystem::StaticClass())
633     Вызывает InLinker->LinkSystemIfAllowed(Class)
```

<a id="sym-1468121"></a>

## UMovieSceneEntitySystem::RegisterCustomSystemCategory

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 638 · function

```
UE::MovieScene::EEntitySystemCategory UMovieSceneEntitySystem::RegisterCustomSystemCategory()
```

AST · строки 638–648

```
640 Объявляет — using namespace UE::MovieScene;
642 Объявляет — static EEntitySystemCategory NextCustomCategory = EEntitySystemCategory::Custom;
644 Объявляет — EEntitySystemCategory Result = NextCustomCategory;
645 Записывает в NextCustomCategory значение (EEntitySystemCategory)((uint32)NextCustomCategory << 1)
646 Вызывает check(NextCustomCategory != EEntitySystemCategory::Last)
647 Возвращает Result
```

<a id="sym-1468122"></a>

## UMovieSceneEntitySystem::IsCustomSchedulingEnabled

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 650 · function

```
bool UMovieSceneEntitySystem::IsCustomSchedulingEnabled()
```

Возвращает результат UE::MovieScene::FEntitySystemScheduler::IsCustomSchedulingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает UE::MovieScene::FEntitySystemScheduler::IsCustomSchedulingEnabled()
```

<a id="sym-1468123"></a>

## UMovieSceneEntitySystem::SortByFlowOrder

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 655 · function

```
void UMovieSceneEntitySystem::SortByFlowOrder(TArray<uint16> & InOutGlobalNodeIDs)
```

AST · строки 655–660

```
657 Объявляет — using namespace UE::MovieScene;
659 Вызывает GlobalDependencyGraph.SortByFlowOrder(InOutGlobalNodeIDs)
```

<a id="sym-1468124"></a>

## UMovieSceneEntitySystem::GetSubsequentSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 662 · function

```
void UMovieSceneEntitySystem::GetSubsequentSystems(uint16 FromGlobalNodeID,TArray<uint16> & OutSubsequentGlobalNodeIDs)
```

AST · строки 662–667

```
664 Объявляет — using namespace UE::MovieScene;
666 Вызывает GlobalDependencyGraph.GetSubsequents(FromGlobalNodeID, OutSubsequentGlobalNodeIDs)
```

<a id="sym-1468125"></a>

## UMovieSceneEntitySystem::PrintFilteredFlowGraph

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 669 · function

```
void UMovieSceneEntitySystem::PrintFilteredFlowGraph(TArrayView<const TBitArray<>> GroupFilters,FStringBuilderBase & OutString)
```

AST · строки 669–674

```
671 Объявляет — using namespace UE::MovieScene;
673 Вызывает GlobalDependencyGraph.PrintFilteredFlowGraph(GroupFilters, OutString)
```

<a id="sym-1468126"></a>

## UMovieSceneEntitySystem::DebugPrintGlobalDependencyGraph

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 676 · function

```
void UMovieSceneEntitySystem::DebugPrintGlobalDependencyGraph(bool bUpdateCache)
```

AST · строки 676–681

```
678 Объявляет — using namespace UE::MovieScene;
680 Вызывает GlobalDependencyGraph.DebugPrint(bUpdateCache)
```

<a id="sym-1468127"></a>

## UMovieSceneEntitySystem::IsRelevant

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 683 · function

```
bool UMovieSceneEntitySystem::IsRelevant(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 683–691

```
685 Если (RelevantComponent && InLinker->EntityManager.ContainsComponent(RelevantComponent))
687   Возвращает true
690 Возвращает IsRelevantImpl(InLinker)
```

<a id="sym-1468128"></a>

## UMovieSceneEntitySystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 693 · function

```
bool UMovieSceneEntitySystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 693–696

```
695 Возвращает false
```

<a id="sym-1468129"></a>

## UMovieSceneEntitySystem::ConditionalLinkSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 698 · function

```
void UMovieSceneEntitySystem::ConditionalLinkSystem(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 698–702

```
700 Вызывает check(HasAnyFlags(RF_ClassDefaultObject))
701 Вызывает ConditionalLinkSystemImpl(InLinker)
```

<a id="sym-1468130"></a>

## UMovieSceneEntitySystem::ConditionalLinkSystemImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 704 · function

```
void UMovieSceneEntitySystem::ConditionalLinkSystemImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 704–710

```
706 Если (IsRelevant(InLinker))
708   Вызывает InLinker->LinkSystem(GetClass())
```

<a id="sym-1468131"></a>

## UMovieSceneEntitySystem::Enable

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 712 · function

```
void UMovieSceneEntitySystem::Enable()
```

Выполняет присваивание bSystemIsEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 712–715

```
714 Записывает в bSystemIsEnabled значение true
```

<a id="sym-1468132"></a>

## UMovieSceneEntitySystem::Disable

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 717 · function

```
void UMovieSceneEntitySystem::Disable()
```

Выполняет присваивание bSystemIsEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 717–720

```
719 Записывает в bSystemIsEnabled значение false
```

<a id="sym-1468133"></a>

## UMovieSceneEntitySystem::TagGarbage

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 722 · function

```
void UMovieSceneEntitySystem::TagGarbage()
```

Передаёт управление OnTagGarbage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 722–725

```
724 Вызывает OnTagGarbage()
```

<a id="sym-1468134"></a>

## UMovieSceneEntitySystem::CleanTaggedGarbage

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 727 · function

```
void UMovieSceneEntitySystem::CleanTaggedGarbage()
```

Передаёт управление OnCleanTaggedGarbage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 727–730

```
729 Вызывает OnCleanTaggedGarbage()
```

<a id="sym-1468135"></a>

## UMovieSceneEntitySystem::IsReadyForFinishDestroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 732 · function

```
bool UMovieSceneEntitySystem::IsReadyForFinishDestroy()
```

Результат определяет оператор == для левого операнда Linker и правого операнда nullptr.

AST · строки 732–735

```
734 Возвращает Linker == nullptr
```

<a id="sym-1468136"></a>

## UMovieSceneEntitySystem::Abandon

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 737 · function

```
void UMovieSceneEntitySystem::Abandon()
```

AST · строки 737–741

```
739 Записывает в Linker значение nullptr
740 Записывает в GraphID значение TNumericLimits<uint16>::Max()
```

<a id="sym-1468137"></a>

## UMovieSceneEntitySystem::FinishDestroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 743 · function

```
void UMovieSceneEntitySystem::FinishDestroy()
```

AST · строки 743–748

```
745 Вызывает checkf(!Linker, TEXT("System being destroyed without Unlink being called"))
747 Вызывает Super::FinishDestroy()
```

<a id="sym-1468138"></a>

## UMovieSceneEntitySystem::SchedulePersistentTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 750 · function

```
void UMovieSceneEntitySystem::SchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 750–767

```
752 Если (!bSystemIsEnabled)
754   Завершает вызов без значения
757 Вызывает checkf(Linker != nullptr, TEXT("Attempting to evaluate a system that has been unlinked!"))
760 Если (!Linker->GetSystemFilter().CheckSystem(this))
762   Завершает вызов без значения
765 Вызывает Linker->EntityManager.IncrementSystemSerial()
766 Вызывает OnSchedulePersistentTasks(TaskScheduler)
```

<a id="sym-1468139"></a>

## UMovieSceneEntitySystem::Run

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 769 · function

```
void UMovieSceneEntitySystem::Run(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 769–792

```
771 Если (!bSystemIsEnabled)
773   Завершает вызов без значения
776 Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS
777   Объявляет — FScopeCycleCounter Scope(StatID);
780 Вызывает checkf(Linker != nullptr, TEXT("Attempting to evaluate a system that has been unlinked!"))
783 Если (!Linker->GetSystemFilter().CheckSystem(this))
785   Завершает вызов без значения
788 Вызывает Linker->EntityManager.IncrementSystemSerial()
790 Вызывает UE_LOGF(LogMovieSceneECS, Verbose, "Running moviescene system for phase %d: %ls", (int32)Phase, *GetName())
791 Вызывает OnRun(InPrerequisites, Subsequents)
```

<a id="sym-1468140"></a>

## UMovieSceneEntitySystem::Link

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 794 · function

```
void UMovieSceneEntitySystem::Link(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 794–804

```
796 Объявляет — using namespace UE::MovieScene;
798 Вызывает check(GraphID != TNumericLimits<uint16>::Max())
800 Записывает в Linker значение InLinker
801 Вызывает Linker->SystemLinked(this)
803 Вызывает OnLink()
```

<a id="sym-1468141"></a>

## UMovieSceneEntitySystem::Unlink

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystem.cpp, строка 806 · function

```
void UMovieSceneEntitySystem::Unlink()
```

AST · строки 806–817

```
808 Если (GraphID != TNumericLimits<uint16>::Max())
810   Вызывает Linker->SystemGraph.RemoveSystem(this)
813 Вызывает OnUnlink()
815 Вызывает Linker->SystemUnlinked(this)
816 Записывает в Linker значение nullptr
```

<a id="sym-1468142"></a>

## UE::MovieScene::FDirectedGraph::FDepthFirstSearch::FDepthFirstSearch

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 12 · function

```
UE::MovieScene::FDirectedGraph::FDepthFirstSearch::FDepthFirstSearch(const FDirectedGraph * InGraph)
```

Границы Ctags · строки 12–19

```
16 Записывает в Graph значение InGraph
17 Вызывает PostNodes.Reserve(InGraph->Nodes.CountSetBits())
18 Вызывает check(!Graph->bHasDanglingEdges)
```

<a id="sym-1468143"></a>

## UE::MovieScene::FDirectedGraph::FDepthFirstSearch::Search

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 21 · function

```
void UE::MovieScene::FDirectedGraph::FDepthFirstSearch::Search(uint16 InNodeID)
```

Границы Ctags · строки 21–41

```
23 Записывает в IsVisiting[InNodeID] значение true
25 Перебор — for (FDirectedGraph::FDirectionalEdge Edge : Graph->GetEdgesFrom(InNodeID))
27   Если (Visited[Edge.ToNode] == false)
29     Если (!ensureMsgf(IsVisiting[Edge.ToNode] == false, TEXT("Cycle found in graph.")))
31       Завершает вызов без значения
33     Записывает в Visited[Edge.ToNode] значение true
34     Вызывает Search(Edge.ToNode)
38 Вызывает PostNodes.Add(InNodeID)
40 Записывает в IsVisiting[InNodeID] значение false
```

<a id="sym-1468144"></a>

## UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::FBreadthFirstSearch

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 43 · function

```
UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::FBreadthFirstSearch(const FDirectedGraph * InGraph)
```

Границы Ctags · строки 43–50

```
47 Записывает в Graph значение InGraph
48 Вызывает Nodes.Reserve(InGraph->Nodes.CountSetBits())
49 Вызывает check(!InGraph->bHasDanglingEdges)
```

<a id="sym-1468145"></a>

## UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::Search

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 52 · function

```
void UE::MovieScene::FDirectedGraph::FBreadthFirstSearch::Search(uint16 InNodeID)
```

Границы Ctags · строки 52–83

```
54 Если (Visited[InNodeID] == true)
56   Завершает вызов без значения
59 Вызывает Nodes.Reset()
60 Записывает в StackIndex значение 0
62 Записывает в Visited[InNodeID] значение true
63 Вызывает Nodes.Add(InNodeID)
65 Цикл с условием — while (StackIndex < Nodes.Num())
67   Объявляет — const int32 StackEnd = Nodes.Num();
68   Цикл — for ( ; StackIndex < StackEnd; ++StackIndex)
70     Объявляет — const uint16 NodeID = Nodes[StackIndex];
73     Перебор — for (FDirectedGraph::FDirectionalEdge Edge : Graph->GetEdgesFrom(NodeID))
75       Если (Visited[Edge.ToNode] == false)
77         Записывает в Visited[Edge.ToNode] значение true
78         Вызывает Nodes.Add(Edge.ToNode)
```

<a id="sym-1468146"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::FDiscoverCyclicEdges

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 85 · function

```
UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::FDiscoverCyclicEdges(const FDirectedGraph * InGraph)
```

Границы Ctags · строки 85–91

```
89 Записывает в Graph значение InGraph
90 Вызывает check(!Graph->bHasDanglingEdges)
```

<a id="sym-1468147"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::Search

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 93 · function

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::Search()
```

Границы Ctags · строки 93–107

```
95 Цикл — for (uint16 EdgeIndex = 0; EdgeIndex < Graph->SortedEdges.Num(); ++EdgeIndex)
97   Если (VisitedEdges[EdgeIndex] == false)
99     Вызывает EdgeChain.Reset()
100     Вызывает EdgeChain.Add(EdgeIndex)
102     Вызывает SearchFrom(Graph->SortedEdges[EdgeIndex].FromNode)
104     Записывает в VisitedEdges[EdgeIndex] значение true
```

<a id="sym-1468148"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::SearchFrom

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 109 · function

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::SearchFrom(uint16 NodeID)
```

Границы Ctags · строки 109–114

```
111 Объявляет — TBitArray<> VisitedNodes(false, Graph->Nodes.Num());
112 Записывает в VisitedNodes[NodeID] значение true
113 Вызывает DiscoverCycles(NodeID, VisitedNodes)
```

<a id="sym-1468149"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::DiscoverCycles

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 116 · function

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::DiscoverCycles(uint16 NodeID,TBitArray<> & VisitedNodes)
```

Границы Ctags · строки 116–143

```
119 Цикл — for (int32 SubsequentEdge = Graph->FindEdgeStart(NodeID); SubsequentEdge < Graph->SortedEdges.Num() && Graph->SortedEdges[SubsequentEdge].FromNode == NodeID; ++SubsequentEdge)
121   Если (VisitedEdges[SubsequentEdge] == true)
123     Переходит к следующей итерации — continue;
126   Записывает в VisitedEdges[SubsequentEdge] значение true
127   Вызывает EdgeChain.Add(SubsequentEdge)
129   Объявляет — const uint16 SubsequentNode = Graph->SortedEdges[SubsequentEdge].ToNode;
130   Если (VisitedNodes[SubsequentNode] == true)
132     Вызывает TagCyclicChain(SubsequentNode)
134   Иначе
136     Записывает в VisitedNodes[SubsequentNode] значение true
137     Вызывает DiscoverCycles(SubsequentNode, VisitedNodes)
138     Записывает в VisitedNodes[SubsequentNode] значение false
141   Вызывает EdgeChain.Pop()
```

<a id="sym-1468150"></a>

## UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::TagCyclicChain

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 145 · function

```
void UE::MovieScene::FDirectedGraph::FDiscoverCyclicEdges::TagCyclicChain(uint16 CyclicNodeID)
```

Границы Ctags · строки 145–159

```
148 Цикл — for (int32 EdgeChainIndex = EdgeChain.Num() - 1; EdgeChainIndex >= 0; --EdgeChainIndex)
150   Объявляет — const uint16 UpstreamEdgeIndex = EdgeChain[EdgeChainIndex];
151   Вызывает CyclicEdges.PadToNum(UpstreamEdgeIndex + 1, false)
152   Записывает в CyclicEdges[UpstreamEdgeIndex] значение true
154   Если (Graph->SortedEdges[UpstreamEdgeIndex].FromNode == CyclicNodeID)
156     Завершает вызов без значения
```

<a id="sym-1468151"></a>

## UE::MovieScene::FDirectedGraph::AllocateNode

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 161 · function

```
void UE::MovieScene::FDirectedGraph::AllocateNode(uint16 NodeID)
```

AST · строки 161–166

```
163 Вызывает CleanUpDanglingEdges()
164 Вызывает Nodes.PadToNum(NodeID + 1, false)
165 Записывает в Nodes[NodeID] значение true
```

<a id="sym-1468152"></a>

## UE::MovieScene::FDirectedGraph::IsNodeAllocated

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 168 · function

```
bool UE::MovieScene::FDirectedGraph::IsNodeAllocated(uint16 NodeID) const
```

AST · строки 168–171

```
170 Возвращает Nodes.IsValidIndex(NodeID) && Nodes[NodeID] == true
```

<a id="sym-1468153"></a>

## UE::MovieScene::FDirectedGraph::RemoveNode

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 173 · function

```
void UE::MovieScene::FDirectedGraph::RemoveNode(uint16 NodeID)
```

AST · строки 173–181

```
175 Вызывает check(NodeID != TNumericLimits<uint16>::Max() && IsNodeAllocated(NodeID))
178 Записывает в Nodes[NodeID] значение false
180 Записывает в bHasDanglingEdges значение true
```

<a id="sym-1468154"></a>

## UE::MovieScene::FDirectedGraph::CleanUpDanglingEdges

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 183 · function

```
void UE::MovieScene::FDirectedGraph::CleanUpDanglingEdges()
```

AST · строки 183–203

```
185 Если (!bHasDanglingEdges)
187   Завершает вызов без значения
190 Записывает в bHasDanglingEdges значение false
191 Цикл — for (int32 Index = 0; Index < SortedEdges.Num(); )
193   Объявляет — FDirectionalEdge Edge = SortedEdges[Index];
194   Если (!IsNodeAllocated(Edge.ToNode) || !IsNodeAllocated(Edge.FromNode))
196     Вызывает SortedEdges.RemoveAt(Index, EAllowShrinking::No)
198   Иначе
200     Операция — ++Index
```

<a id="sym-1468155"></a>

## UE::MovieScene::FDirectedGraph::IsCyclic

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 205 · function

```
bool UE::MovieScene::FDirectedGraph::IsCyclic() const
```

AST · строки 205–226

```
207 Объявляет — TBitArray<> Visited(false, Nodes.Num());
209 Перебор — for (FDirectionalEdge Edge : SortedEdges)
211   Если (Visited[Edge.ToNode] == true)
213     Переходит к следующей итерации — continue;
216   Объявляет — TBitArray<> Visiting(false, Nodes.Num());
217   Если (IsCyclicImpl(Edge.ToNode, Visiting))
219     Возвращает true
222   Вызывает Visited.CombineWithBitwiseOR(Visiting, EBitwiseOperatorFlags::MaxSize)
225 Возвращает false
```

<a id="sym-1468156"></a>

## UE::MovieScene::FDirectedGraph::IsCyclicImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 228 · function

```
bool UE::MovieScene::FDirectedGraph::IsCyclicImpl(uint16 NodeID,TBitArray<> & Visiting) const
```

AST · строки 228–247

```
230 Если (Visiting[NodeID] == true)
232   Возвращает true
235 Записывает в Visiting[NodeID] значение true
237 Перебор — for (FDirectionalEdge Edge : GetEdgesFrom(NodeID))
239   Если (IsCyclicImpl(Edge.ToNode, Visiting))
241     Возвращает true
245 Записывает в Visiting[NodeID] значение false
246 Возвращает false
```

<a id="sym-1468157"></a>

## UE::MovieScene::FDirectedGraph::MakeEdge

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 249 · function

```
bool UE::MovieScene::FDirectedGraph::MakeEdge(uint16 FromNode,uint16 ToNode)
```

AST · строки 249–260

```
251 Объявляет — FDirectionalEdge NewEdge(FromNode, ToNode);
253 Объявляет — const int32 InsertIndex = FindEdgeIndex(NewEdge);
254 Если (!SortedEdges.IsValidIndex(InsertIndex) || SortedEdges[InsertIndex] != NewEdge)
256   Вызывает SortedEdges.Insert(NewEdge, InsertIndex)
257   Возвращает true
259 Возвращает false
```

<a id="sym-1468158"></a>

## UE::MovieScene::FDirectedGraph::DestroyEdge

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 262 · function

```
void UE::MovieScene::FDirectedGraph::DestroyEdge(uint16 FromNode,uint16 ToNode)
```

AST · строки 262–271

```
264 Объявляет — FDirectionalEdge Edge(FromNode, ToNode);
266 Объявляет — const int32 RemoveIndex = Algo::BinarySearch(SortedEdges, Edge);
267 Если (RemoveIndex != INDEX_NONE)
269   Вызывает SortedEdges.RemoveAt(RemoveIndex, EAllowShrinking::No)
```

<a id="sym-1468159"></a>

## UE::MovieScene::FDirectedGraph::DestroyAllEdges

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 273 · function

```
void UE::MovieScene::FDirectedGraph::DestroyAllEdges()
```

AST · строки 273–277

```
275 Вызывает SortedEdges.Reset()
276 Записывает в bHasDanglingEdges значение false
```

<a id="sym-1468160"></a>

## UE::MovieScene::FDirectedGraph::FindEdgeStart

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 279 · function

```
int32 UE::MovieScene::FDirectedGraph::FindEdgeStart(uint16 FromNode) const
```

Возвращает результат Algo::LowerBoundBy с аргументами SortedEdges, FromNode, &FDirectionalEdge::FromNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает Algo::LowerBoundBy(SortedEdges, FromNode, &FDirectionalEdge::FromNode)
```

<a id="sym-1468161"></a>

## UE::MovieScene::FDirectedGraph::GetEdges

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 284 · function

```
TArrayView<const FDirectedGraph::FDirectionalEdge> UE::MovieScene::FDirectedGraph::GetEdges() const
```

AST · строки 284–288

```
286 Вызывает check(!bHasDanglingEdges)
287 Возвращает SortedEdges
```

<a id="sym-1468162"></a>

## UE::MovieScene::FDirectedGraph::HasEdgeFrom

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 290 · function

```
bool UE::MovieScene::FDirectedGraph::HasEdgeFrom(uint16 InNode) const
```

AST · строки 290–294

```
292 Объявляет — const int32 ExpectedIndex = FindEdgeStart(InNode);
293 Возвращает SortedEdges.IsValidIndex(ExpectedIndex) && SortedEdges[ExpectedIndex].FromNode == InNode
```

<a id="sym-1468163"></a>

## UE::MovieScene::FDirectedGraph::HasEdgeTo

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 296 · function

```
bool UE::MovieScene::FDirectedGraph::HasEdgeTo(uint16 InNode) const
```

AST · строки 296–300

```
298 Вызывает check(InNode != TNumericLimits<uint16>::Max())
299 Возвращает Algo::FindBy(SortedEdges, InNode, &FDirectionalEdge::ToNode) != nullptr
```

<a id="sym-1468164"></a>

## UE::MovieScene::FDirectedGraph::GetEdgesFrom

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 302 · function

```
TArrayView<const FDirectedGraph::FDirectionalEdge> UE::MovieScene::FDirectedGraph::GetEdgesFrom(uint16 InNodeID) const
```

AST · строки 302–319

```
304 Вызывает check(!bHasDanglingEdges)
306 Объявляет — const int32 EdgeIndex = FindEdgeStart(InNodeID);
308 Объявляет — int32 Num = 0;
309 Цикл с условием — while (EdgeIndex + Num < SortedEdges.Num() && SortedEdges[EdgeIndex + Num].FromNode == InNodeID)
311   Операция — ++Num
314 Если (Num > 0)
316   Возвращает MakeArrayView(SortedEdges.GetData() + EdgeIndex, Num)
318 Возвращает TArrayView<const FDirectionalEdge>()
```

<a id="sym-1468165"></a>

## UE::MovieScene::FDirectedGraph::FindEdgeUpstreamNodes

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 321 · function

```
TBitArray<> UE::MovieScene::FDirectedGraph::FindEdgeUpstreamNodes() const
```

AST · строки 321–336

```
323 Вызывает check(!bHasDanglingEdges)
325 Объявляет — TBitArray<> EdgeNodes(true, Nodes.Num());
328 Цикл — for (uint16 EdgeIndex = 0; EdgeIndex < SortedEdges.Num(); ++EdgeIndex)
330   Объявляет — const uint16 ToNode = SortedEdges[EdgeIndex].ToNode;
331   Записывает в EdgeNodes[ToNode] значение false
335 Возвращает TBitArray<>::BitwiseAND(EdgeNodes, Nodes, EBitwiseOperatorFlags::MaxSize)
```

<a id="sym-1468166"></a>

## UE::MovieScene::FDirectedGraph::FindEdgeIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 338 · function

```
int32 UE::MovieScene::FDirectedGraph::FindEdgeIndex(const FDirectionalEdge & Edge) const
```

AST · строки 338–342

```
340 Вызывает check(!bHasDanglingEdges)
341 Возвращает Algo::LowerBound(SortedEdges, Edge)
```

<a id="sym-1468167"></a>

## UE::MovieScene::FDirectedGraph::EdgeExists

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 344 · function

```
bool UE::MovieScene::FDirectedGraph::EdgeExists(const FDirectionalEdge & Edge) const
```

AST · строки 344–350

```
346 Вызывает check(!bHasDanglingEdges)
348 Объявляет — const int32 EdgeIndex = FindEdgeIndex(Edge);
349 Возвращает EdgeIndex < SortedEdges.Num() && SortedEdges[EdgeIndex] == Edge
```

<a id="sym-1468168"></a>

## UE::MovieScene::FDirectedGraph::ToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 352 · function

```
FString UE::MovieScene::FDirectedGraph::ToString(const FDirectedGraphStringParameters & Parameters,TFunctionRef<void (uint16,FStringBuilderBase &)> EmitLabel) const
```

AST · строки 352–400

```
354 Объявляет — TStringBuilder<256> String;
356 Обновляет String операцией += с TEXT("\ndigraph FDirectedGraph {\n")
357 Обновляет String операцией += с TEXT("\tnode [shape=record,height=.1];\n")
358 Обновляет String операцией += с TEXT("\tsubgraph cluster_flow_0\n\t{\n")
359 Если (Parameters.ClusterName.Len() != 0)
361   Вызывает String.Append(TEXT("\tlabel=\""))
362   Вызывает String.Append(Parameters.ClusterName)
363   Вызывает String.Append(TEXT("\";\n"))
365 Если (Parameters.Color != FColor::White)
367   Вызывает String.Appendf(TEXT("\tcolor=\"%s\";\n"), *Parameters.Color.ToHex())
369 Обновляет String операцией += с TEXT("\t}\n")
372 Цикл — for (TConstSetBitIterator<> SetBitIt(Nodes); SetBitIt; ++SetBitIt)
374   Объявляет — const uint16 NodeID = static_cast<uint16>(SetBitIt.GetIndex());
376   Обновляет String операцией += с TEXT("\t\tnode%d[label=\"")
377   Вызывает EmitLabel(NodeID, String)
378   Обновляет String операцией += с TEXT("\"];\n")
381 Обновляет String операцией += с TEXT("\t}\n\n")
385 Объявляет — FDirectedGraph::FDiscoverCyclicEdges CyclicEdges(this);
386 Вызывает CyclicEdges.Search()
388 Объявляет — TArrayView<const FDirectedGraph::FDirectionalEdge> Edges = GetEdges();
389 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < Edges.Num(); ++EdgeIndex)
391   Объявляет — FDirectedGraph::FDirectionalEdge Edge = Edges[EdgeIndex];
392   Объявляет — const bool bIsCyclic = CyclicEdges.IsCyclic(EdgeIndex);
394   Обновляет String операцией += с FString::Printf(TEXT("\tnode%d -> node%d [color=\"%s\"];\n"), (int32)Edge.FromNode, (int32)Edge.ToNode, bIsCyclic ? TEXT("#FF0000") : TEXT("#3992ad"))
398 Обновляет String операцией += с TEXT("}\n\n")
399 Возвращает String.ToString()
```

<a id="sym-1468169"></a>

## UE::MovieScene::FDirectedGraph::ToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 402 · function

```
FString UE::MovieScene::FDirectedGraph::ToString(const FDirectedGraphStringParameters & Parameters) const
```

AST · строки 402–407

```
404 Возвращает ToString(Parameters, [](uint16 NodeID, FStringBuilderBase& OutStringBuilder){ OutStringBuilder.Appendf(TEXT("Node %d"), NodeID); })
```

<a id="sym-1468170"></a>

## UE::MovieScene::FDirectedGraph::ToString::__anondb2f95270102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemDirectedGraph.cpp, строка 404 · function

```
UE::MovieScene::FDirectedGraph::ToString::__anondb2f95270102(uint16 NodeID, FStringBuilderBase& OutStringBuilder)
```

Лямбда AST · строки 404–406

```
404 Захват лямбды — []
405 Вызывает OutStringBuilder.Appendf(TEXT("Node %d"), NodeID)
```

<a id="sym-1468171"></a>

## FMovieSceneEntitySystemGraphNodes::AddStructReferencedObjects

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 17 · function

```
void FMovieSceneEntitySystemGraphNodes::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 17–23

```
19 Перебор — for (FMovieSceneEntitySystemGraphNode& Node : const_cast<TSparseArray<FMovieSceneEntitySystemGraphNode>&>(Array))
21   Вызывает Collector.AddReferencedObject(Node.System)
```

<a id="sym-1468172"></a>

## FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 25 · prototype

```
FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468173"></a>

## FMovieSceneEntitySystemGraph::~FMovieSceneEntitySystemGraph

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 26 · prototype

```
FMovieSceneEntitySystemGraph::~FMovieSceneEntitySystemGraph()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468174"></a>

## FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 28 · prototype

```
FMovieSceneEntitySystemGraph::FMovieSceneEntitySystemGraph(FMovieSceneEntitySystemGraph &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468175"></a>

## FMovieSceneEntitySystemGraph::operator =

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 29 · prototype

```
FMovieSceneEntitySystemGraph & FMovieSceneEntitySystemGraph::operator =(FMovieSceneEntitySystemGraph &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1468176"></a>

## FMovieSceneEntitySystemGraph::AddSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 31 · function

```
void FMovieSceneEntitySystemGraph::AddSystem(UMovieSceneEntitySystem * InSystem)
```

AST · строки 31–50

```
33 Вызывает checkf(ReentrancyGuard == 0, TEXT("Attempting to add a system to the graph recursively."))
35 Вызывает checkSlow(InSystem->GetGraphID() == TNumericLimits<uint16>::Max() && Nodes.Array.GetMaxIndex() < TNumericLimits<uint16>::Max() - 1)
37 Объявляет — const int32 NewIndex = Nodes.Array.Add(FMovieSceneEntitySystemGraphNode(InSystem));
38 Вызывает check(NewIndex >= 0 && NewIndex < TNumericLimits<uint16>::Max())
40 Объявляет — const uint16 NewNodeID = static_cast<uint16>(NewIndex);
42 Вызывает ReferenceGraph.AllocateNode(NewNodeID)
44 Вызывает InSystem->SetGraphID(NewNodeID)
46 Вызывает checkf(!GlobalToLocalNodeIDs.Contains(InSystem->GetGlobalDependencyGraphID()), TEXT("Got more than one instance of a given system class"))
47 Вызывает GlobalToLocalNodeIDs.Add(InSystem->GetGlobalDependencyGraphID(), NewNodeID)
49 Операция — ++SerialNumber
```

<a id="sym-1468177"></a>

## FMovieSceneEntitySystemGraph::AddReference

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 52 · function

```
void FMovieSceneEntitySystemGraph::AddReference(UMovieSceneEntitySystem * FromReference,UMovieSceneEntitySystem * ToReference)
```

AST · строки 52–60

```
54 Объявляет — const uint16 FromID = FromReference->GetGraphID();
55 Объявляет — const uint16 ToID = ToReference->GetGraphID();
57 Вызывает check(FromID != TNumericLimits<uint16>::Max() && ToID != TNumericLimits<uint16>::Max())
59 Вызывает ReferenceGraph.MakeEdge(FromID, ToID)
```

<a id="sym-1468178"></a>

## FMovieSceneEntitySystemGraph::RemoveReference

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 62 · function

```
void FMovieSceneEntitySystemGraph::RemoveReference(UMovieSceneEntitySystem * FromReference,UMovieSceneEntitySystem * ToReference)
```

AST · строки 62–70

```
64 Объявляет — const uint16 FromID = FromReference->GetGraphID();
65 Объявляет — const uint16 ToID = ToReference->GetGraphID();
67 Вызывает check(FromID != TNumericLimits<uint16>::Max() && ToID != TNumericLimits<uint16>::Max())
69 Вызывает ReferenceGraph.DestroyEdge(FromID, ToID)
```

<a id="sym-1468179"></a>

## FMovieSceneEntitySystemGraph::RemoveSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 72 · function

```
void FMovieSceneEntitySystemGraph::RemoveSystem(UMovieSceneEntitySystem * InSystem)
```

AST · строки 72–93

```
74 Вызывает checkf(ReentrancyGuard == 0, TEXT("Attempting to remove a system from the graph recursively."))
76 Операция — ++ReentrancyGuard
78 Объявляет — const uint16 NodeID = InSystem->GetGraphID();
79 Вызывает check(NodeID != TNumericLimits<uint16>::Max())
81 Вызывает ReferenceGraph.RemoveNode(NodeID)
83 Вызывает Nodes.Array.RemoveAt(NodeID)
85 Вызывает InSystem->SetGraphID(TNumericLimits<uint16>::Max())
87 Вызывает GlobalToLocalNodeIDs.Remove(InSystem->GetGlobalDependencyGraphID())
89 Операция — ++SerialNumber
90 Операция — --ReentrancyGuard
92 Вызывает ReferenceGraph.CleanUpDanglingEdges()
```

<a id="sym-1468180"></a>

## FMovieSceneEntitySystemGraph::RemoveIrrelevantSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 95 · function

```
int32 FMovieSceneEntitySystemGraph::RemoveIrrelevantSystems(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 95–150

```
97 Вызывает checkf(ReentrancyGuard == 0, TEXT("Attempting to remove a system from the graph recursively."))
98 Операция — ++ReentrancyGuard
100 Вызывает check(PreviousSerialNumber == SerialNumber)
102 Объявляет — int32 NumRemoved = 0;
104 Объявляет — UE::MovieScene::FDirectedGraph::FBreadthFirstSearch Search(&ReferenceGraph);
107 Перебор — for (const FMovieSceneEntitySystemGraphNode& Node : Nodes.Array)
109   Объявляет — const uint16 GraphID = Node.System->GetGraphID();
110   Если (Search.GetVisited()[GraphID] == false && Node.System->IsRelevant(Linker))
112     Вызывает Search.Search(GraphID)
116 Объявляет — const bool bAnyNotVisited = Search.GetVisited().Num() < Nodes.Array.GetMaxIndex() || Search.GetVisited().Find(false) != INDEX_NONE;
117 Если (bAnyNotVisited)
119   Цикл — for (int32 Index = 0; Index < Nodes.Array.GetMaxIndex(); ++Index)
121     Если (Nodes.Array.IsAllocated(Index) && Search.GetVisited()[Index] == false)
123       Объявляет — const uint16 NodeID = Index;
125       Вызывает ReferenceGraph.RemoveNode(NodeID)
127       Объявляет — UMovieSceneEntitySystem* System = Nodes.Array[NodeID].System;
128       Вызывает Nodes.Array.RemoveAt(NodeID)
131       Вызывает System->SetGraphID(TNumericLimits<uint16>::Max())
133       Вызывает GlobalToLocalNodeIDs.Remove(System->GetGlobalDependencyGraphID())
135       Вызывает System->Unlink()
136       Операция — ++NumRemoved
141 Если (NumRemoved > 0)
143   Операция — ++SerialNumber
145   Вызывает ReferenceGraph.CleanUpDanglingEdges()
148 Операция — --ReentrancyGuard
149 Возвращает NumRemoved
```

<a id="sym-1468181"></a>

## FMovieSceneEntitySystemGraph::UpdateCache

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 152 · function

```
void FMovieSceneEntitySystemGraph::UpdateCache()
```

AST с фрагментами · строки 152–224

```
154 Объявляет — using namespace UE::MovieScene;
156 Если (PreviousSerialNumber == SerialNumber)
158   Завершает вызов без значения
161 Вызывает ReferenceGraph.CleanUpDanglingEdges()
163 Вызывает checkf(!ReferenceGraph.IsCyclic(), TEXT("Cycle detected in system reference graph.\n") TEXT("----------------------------------------------------------------------------------\n") TEXT("%s\n") TEXT("----------------------------------------------------------------------------------\n"), *ToString())
169 Вызывает SpawnPhase.Empty()
170 Вызывает InstantiationPhase.Empty()
171 Вызывает SchedulingPhase.Empty()
172 Вызывает EvaluationPhase.Empty()
173 Вызывает FinalizationPhase.Empty()
175 Объявляет — TArray<uint16> SortedGlobalNodeIDs;
176 Перебор — for (const FMovieSceneEntitySystemGraphNode& Node : Nodes.Array)
178   Вызывает SortedGlobalNodeIDs.Add(Node.System->GetGlobalDependencyGraphID())
180 Вызывает UMovieSceneEntitySystem::SortByFlowOrder(SortedGlobalNodeIDs)
182 Объявляет — TArray<uint16> SortedNodeIDs;
183 Перебор — for (uint16 GlobalNodeID : SortedGlobalNodeIDs)
185   Вызывает SortedNodeIDs.Add(GlobalToLocalNodeIDs[GlobalNodeID])
188 Объявляет — const bool bCombineSchedulingAndEvaluation = !FEntitySystemScheduler::IsCustomSchedulingEnabled();
190 Перебор — for (uint16 NodeID : SortedNodeIDs)
192   Объявляет — ESystemPhase SystemPhase = Nodes.Array[NodeID].System->GetPhase();
194   Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Spawn))
196     Вызывает SpawnPhase.Emplace(NodeID)
198   Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Instantiation))
200     Вызывает InstantiationPhase.Emplace(NodeID)
202   Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Scheduling))
204     Если (bCombineSchedulingAndEvaluation)
206       Вызывает EvaluationPhase.Emplace(NodeID)
208     Иначе
210       Вызывает SchedulingPhase.Emplace(NodeID)
213   Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Evaluation))
215     Вызывает EvaluationPhase.Emplace(NodeID)
217   Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Finalization))
219     Вызывает FinalizationPhase.Emplace(NodeID)
223 Записывает в PreviousSerialNumber значение SerialNumber
```

<a id="sym-1468182"></a>

## FMovieSceneEntitySystemGraph::DebugPrint

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 226 · function

```
void FMovieSceneEntitySystemGraph::DebugPrint() const
```

AST с фрагментами · строки 226–235

```
228 Объявляет — static constexpr TCHAR FormatString[] = TEXT("----------------------------------------------------------------------------------\n")
230 Вызывает TEXT("%s\n")
231 Вызывает TEXT("----------------------------------------------------------------------------------\n")
233 Вызывает GLog->Log(TEXT("Printing debug graph for Entity System Graph (in standard graphviz syntax):"))
234 Вызывает GLog->Log(FString::Printf(FormatString, *ToString()))
```

<a id="sym-1468183"></a>

## FMovieSceneEntitySystemGraph::ToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 237 · function

```
FString FMovieSceneEntitySystemGraph::ToString() const
```

AST · строки 237–344

```
239 Объявляет — using namespace UE::MovieScene;
241 Объявляет — TStringBuilder<1024> String;
243 Обновляет String операцией += с TEXT("\ndigraph FMovieSceneEntitySystemGraph {\n")
244 Обновляет String операцией += с TEXT("\tnode [shape=record,height=.1];\n")
246 Объявляет — FString FlowStrings[] = { TEXT("\tsubgraph cluster_flow_0 { label=\"Spawn\"; color=\"#0e868c\";\n"), TEXT("\tsubgraph cluster_flow_1 { label=\"Instantiation\"; color=\"#96c74c\";\n"), TEXT("\tsubgraph cluster_flow_2 { label=\"Evaluation\"; color=\"#6dc74c\";\n"), TEXT("\tsubgraph cluster_flow_3 { label=\"Finalization\"; color=\"#aa42f5\";\n"), };
254 Объявляет — FString ReferenceGraphString = "\tsubgraph cluster_references { label=\"Explicit Reference Graph (connections imply ownership)\"; color=\"#bfc74c\";\n";
256 Объявляет — TBitArray<> FlowFilter[4];
257 Объявляет — TBitArray<> ReferencedSystems;
259 Цикл — for (int32 SystemIndex = 0; SystemIndex < this->Nodes.Array.GetMaxIndex(); ++SystemIndex)
261   Если (Nodes.Array.IsAllocated(SystemIndex))
263     Объявляет — UMovieSceneEntitySystem* System = Nodes.Array[SystemIndex].System;
265     Объявляет — ESystemPhase SystemPhase = System->GetPhase();
266     Объявляет — const uint16 GlobalIndex = System->GetGlobalDependencyGraphID();
268     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Spawn))
270       Обновляет FlowStrings[0] операцией += с FString::Printf(TEXT("\t\tflow_node%d_0[label=\"%s\"];\n"), GlobalIndex, *System->GetName())
271       Вызывает FlowFilter[0].PadToNum(GlobalIndex+1, false)
272       Записывает в FlowFilter[0][GlobalIndex] значение true
274     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Instantiation))
276       Обновляет FlowStrings[1] операцией += с FString::Printf(TEXT("\t\tflow_node%d_1[label=\"%s\"];\n"), GlobalIndex, *System->GetName())
277       Вызывает FlowFilter[1].PadToNum(GlobalIndex+1, false)
278       Записывает в FlowFilter[1][GlobalIndex] значение true
280     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Evaluation | ESystemPhase::Scheduling))
282       Обновляет FlowStrings[2] операцией += с FString::Printf(TEXT("\t\tflow_node%d_2[label=\"%s\"];\n"), GlobalIndex, *System->GetName())
283       Вызывает FlowFilter[2].PadToNum(GlobalIndex+1, false)
284       Записывает в FlowFilter[2][GlobalIndex] значение true
286     Если (EnumHasAnyFlags(SystemPhase, ESystemPhase::Finalization))
288       Обновляет FlowStrings[3] операцией += с FString::Printf(TEXT("\t\tflow_node%d_3[label=\"%s\"];\n"), GlobalIndex, *System->GetName())
289       Вызывает FlowFilter[3].PadToNum(GlobalIndex+1, false)
290       Записывает в FlowFilter[3][GlobalIndex] значение true
293     Объявляет — TArrayView<const FDirectionalEdge> ReferenceEdges = ReferenceGraph.GetEdgesFrom(SystemIndex);
294     Если (ReferenceEdges.Num() > 0)
296       Вызывает ReferencedSystems.PadToNum(SystemIndex+1, false)
297       Записывает в ReferencedSystems[SystemIndex] значение true
299       Перебор — for (FDirectionalEdge Edge : ReferenceEdges)
301         Вызывает ReferencedSystems.PadToNum(Edge.ToNode+1, false)
302         Записывает в ReferencedSystems[Edge.ToNode] значение true
308 Цикл — for (TConstSetBitIterator<> ReferencedSystemIt(ReferencedSystems); ReferencedSystemIt; ++ReferencedSystemIt)
310   Объявляет — UMovieSceneEntitySystem* System = Nodes.Array[ReferencedSystemIt.GetIndex()].System;
311   Объявляет — const uint16 GlobalIndex = System->GetGlobalDependencyGraphID();
313   Обновляет ReferenceGraphString операцией += с FString::Printf(TEXT("\t\treference_node%d[label=\"%s\"];\n"), GlobalIndex, *System->GetName())
316 Перебор — for (FString& FlowString : FlowStrings)
318   Обновляет String операцией += с FlowString
319   Обновляет String операцией += с TEXT("\t}\n")
321 Обновляет String операцией += с ReferenceGraphString
322 Обновляет String операцией += с TEXT("\t}\n")
324 Вызывает UMovieSceneEntitySystem::PrintFilteredFlowGraph(FlowFilter, String)
327 Объявляет — FDirectedGraph::FDiscoverCyclicEdges CyclicEdges(&ReferenceGraph);
328 Вызывает CyclicEdges.Search()
330 Объявляет — TArrayView<const FDirectionalEdge> ReferenceEdges = ReferenceGraph.GetEdges();
331 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < ReferenceEdges.Num(); ++EdgeIndex)
333   Объявляет — FDirectionalEdge Edge = ReferenceEdges[EdgeIndex];
334   Объявляет — const bool bIsCyclic = CyclicEdges.IsCyclic(EdgeIndex);
336   Объявляет — const uint16 FromGlobalIndex = Nodes.Array[Edge.FromNode].System->GetGlobalDependencyGraphID();
337   Объявляет — const uint16 ToGlobalIndex = Nodes.Array[Edge.ToNode].System->GetGlobalDependencyGraphID();
338   Обновляет String операцией += с FString::Printf(TEXT("\treference_node%d -> reference_node%d [color=\"%s\"];\n"), (int32)FromGlobalIndex, (int32)ToGlobalIndex, bIsCyclic ? TEXT("#FF0000") : TEXT("#3992ad"))
342 Обновляет String операцией += с TEXT("}")
343 Возвращает String.ToString()
```

<a id="sym-1468184"></a>

## FMovieSceneEntitySystemGraph::GetSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 346 · function

```
TArray<UMovieSceneEntitySystem * > FMovieSceneEntitySystemGraph::GetSystems() const
```

AST · строки 346–354

```
348 Объявляет — TArray<UMovieSceneEntitySystem*> Systems;
349 Перебор — for (const FMovieSceneEntitySystemGraphNode& Node : Nodes.Array)
351   Вызывает Systems.Add(Node.System)
353 Возвращает Systems
```

<a id="sym-1468185"></a>

## FMovieSceneEntitySystemGraph::FindSystemOfType

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 356 · function

```
UMovieSceneEntitySystem * FMovieSceneEntitySystemGraph::FindSystemOfType(TSubclassOf<UMovieSceneEntitySystem> InClassType) const
```

AST · строки 356–367

```
358 Объявляет — UClass* ClassType = InClassType.Get();
359 Перебор — for (const FMovieSceneEntitySystemGraphNode& Node : Nodes.Array)
361   Если (Node.System->GetClass() == ClassType)
363     Возвращает Node.System
366 Возвращает nullptr
```

<a id="sym-1468186"></a>

## FMovieSceneEntitySystemGraph::NumInPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 369 · function

```
int32 FMovieSceneEntitySystemGraph::NumInPhase(UE::MovieScene::ESystemPhase Phase) const
```

AST · строки 369–379

```
371 Выбор ветви — switch (Phase)
373   Ветка UE::MovieScene::ESystemPhase::Spawn
373     Возвращает SpawnPhase.Num()
374   Ветка UE::MovieScene::ESystemPhase::Instantiation
374     Возвращает InstantiationPhase.Num()
375   Ветка UE::MovieScene::ESystemPhase::Evaluation
375     Возвращает EvaluationPhase.Num()
376   Ветка UE::MovieScene::ESystemPhase::Finalization
376     Возвращает FinalizationPhase.Num()
377   Ветка default
377     Вызывает ensureMsgf(false, TEXT("Invalid phase specified for execution."))
377     Возвращает 0
```

<a id="sym-1468187"></a>

## FMovieSceneEntitySystemGraph::ExecutePhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 381 · function

```
void FMovieSceneEntitySystemGraph::ExecutePhase(UE::MovieScene::ESystemPhase Phase,UMovieSceneEntitySystemLinker * Linker,FGraphEventArray & OutTasks)
```

AST · строки 381–393

```
383 Вызывает UpdateCache()
385 Выбор ветви — switch (Phase)
387   Ветка UE::MovieScene::ESystemPhase::Spawn
387     Вызывает ExecutePhase(Phase, SpawnPhase, Linker, OutTasks)
387     Выходит из ближайшего цикла или switch — break;
388   Ветка UE::MovieScene::ESystemPhase::Instantiation
388     Вызывает ExecutePhase(Phase, InstantiationPhase, Linker, OutTasks)
388     Выходит из ближайшего цикла или switch — break;
389   Ветка UE::MovieScene::ESystemPhase::Evaluation
389     Вызывает ExecutePhase(Phase, EvaluationPhase, Linker, OutTasks)
389     Выходит из ближайшего цикла или switch — break;
390   Ветка UE::MovieScene::ESystemPhase::Finalization
390     Вызывает ExecutePhase(Phase, FinalizationPhase, Linker, OutTasks)
390     Выходит из ближайшего цикла или switch — break;
391   Ветка default
391     Вызывает ensureMsgf(false, TEXT("Invalid phase specified for execution."))
391     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468188"></a>

## FMovieSceneEntitySystemGraph::IteratePhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 395 · function

```
void FMovieSceneEntitySystemGraph::IteratePhase(UE::MovieScene::ESystemPhase Phase,TFunctionRef<void (UMovieSceneEntitySystem *)> InIter)
```

AST · строки 395–414

```
397 Вызывает UpdateCache()
399 Объявляет — TArrayView<const uint16> Array;
400 Выбор ветви — switch (Phase)
402   Ветка UE::MovieScene::ESystemPhase::Spawn
402     Записывает в Array значение SpawnPhase
402     Выходит из ближайшего цикла или switch — break;
403   Ветка UE::MovieScene::ESystemPhase::Instantiation
403     Записывает в Array значение InstantiationPhase
403     Выходит из ближайшего цикла или switch — break;
404   Ветка UE::MovieScene::ESystemPhase::Scheduling
404     Записывает в Array значение SchedulingPhase
404     Выходит из ближайшего цикла или switch — break;
405   Ветка UE::MovieScene::ESystemPhase::Evaluation
405     Записывает в Array значение EvaluationPhase
405     Выходит из ближайшего цикла или switch — break;
406   Ветка UE::MovieScene::ESystemPhase::Finalization
406     Записывает в Array значение FinalizationPhase
406     Выходит из ближайшего цикла или switch — break;
407   Ветка default
407     Вызывает ensureMsgf(false, TEXT("Invalid phase specified for iteration."))
407     Завершает вызов без значения
410 Перебор — for (uint16 NodeID : Array)
412   Вызывает InIter(Nodes.Array[NodeID].System)
```

<a id="sym-1468189"></a>

## FMovieSceneEntitySystemGraph::ExecutePhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 417 · function

```
void FMovieSceneEntitySystemGraph::ExecutePhase(UE::MovieScene::ESystemPhase Phase,const ArrayType & SortedEntries,UMovieSceneEntitySystemLinker * Linker,FGraphEventArray & OutTasks)
```

AST с фрагментами · строки 417–521

```
419 Объявляет — using namespace UE::MovieScene;
421 Объявляет — const bool bCustomSchedulingEnabled = FEntitySystemScheduler::IsCustomSchedulingEnabled();
423 Объявляет — const EEntityThreadingModel ThreadingModel = Linker->EntityManager.GetThreadingModel();
426 Вызывает check(!AutoRTFM::IsTransactional() || (EEntityThreadingModel::NoThreading == ThreadingModel))
428 Объявляет — FSystemSubsequentTasks DownstreamTasks(this, &OutTasks, ThreadingModel);
430 Объявляет — FSystemTaskPrerequisites NoPrerequisites;
432 Объявляет — const bool bStructureCanChange = !Linker->EntityManager.IsLockedDown();
434 Цикл — for (int32 CurrentIndex = 0; CurrentIndex < SortedEntries.Num(); ++CurrentIndex)
436   Объявляет — const uint16 NodeID = SortedEntries[CurrentIndex];
438   Объявляет — UMovieSceneEntitySystem* System = Nodes.Array[NodeID].System;
439   Вызывает checkSlow(System)
442   Вызывает DownstreamTasks.ResetNode(NodeID)
444   Объявляет — TSharedPtr<FSystemTaskPrerequisites> Prerequisites = Nodes.Array[NodeID].Prerequisites;
445   Вызывает System->Run(Prerequisites ? *Prerequisites : NoPrerequisites, DownstreamTasks)
447   Если (bStructureCanChange)
449     Вызывает Linker->AutoLinkRelevantSystems()
453   Если (SerialNumber != PreviousSerialNumber)
455     Ветка препроцессора — #if DO_CHECK
457       Объявляет — TArray<uint16> HeadList(SortedEntries.GetData(), CurrentIndex+1);
461     Вызывает UpdateCache()
463     Записывает в CurrentIndex значение Algo::IndexOf(SortedEntries, NodeID)
464     Вызывает checkf(CurrentIndex != INDEX_NONE, TEXT("System has removed itself while being Run. This is not supported."))
466     Ветка препроцессора — #if DO_CHECK
467       Цикл — for (int32 NewIndex = 0; NewIndex < CurrentIndex; ++NewIndex)
469         Если (!HeadList.Contains(SortedEntries[NewIndex]))
471           Объявляет — const uint16 NewNodeIndex = SortedEntries[NewIndex];
472           Объявляет — const uint16 CurrentNodeIndex = SortedEntries[CurrentIndex];
473           Вызывает ensureAlwaysMsgf(false, TEXT("System %s has been inserted upstream of %s in the same execution phase that is currently in-flight, and will not be run this frame. " "This can be either because this system has been newly linked, or because it has been re-ordered due to other newly linked systems."), *this->Nodes.Array[NewNodeIndex].System->GetName(), *this->Nodes.Array[CurrentNodeIndex].System->GetName() )
485   Если (Prerequisites)
487     Вызывает Prerequisites->Empty()
491   Если (DownstreamTasks.Subsequents && DownstreamTasks.Subsequents->Num() != 0)
493     Операция — SCOPE_CYCLE_COUNTER(MovieSceneEval_SystemDependencyCost) TArray<uint16> ToGlobalNodeIDs
496     Вызывает UMovieSceneEntitySystem::GetSubsequentSystems(System->GetGlobalDependencyGraphID(), ToGlobalNodeIDs)
497     Перебор — for (uint16 ToGlobalNodeID : ToGlobalNodeIDs)
499       Объявляет — uint16* ToNodeID = GlobalToLocalNodeIDs.Find(ToGlobalNodeID);
500       Если (ToNodeID)
502         Объявляет — FMovieSceneEntitySystemGraphNode& ToNode = Nodes.Array[*ToNodeID];
503         Если (EnumHasAnyFlags(ToNode.System->GetPhase(), Phase) // If custom scheduling is disabled, allow propagation between evaluation/scheduling phase as well || (!bCustomSchedulingEnabled && Phase == ESystemPhase::Evaluation && EnumHasAnyFlags(ToNode.System->GetPhase(), ESystemPhase::Scheduling)) )
508           Если (!ToNode.Prerequisites)
510             Записывает в ToNode.Prerequisites значение MakeShared<FSystemTaskPrerequisites>()
512           Вызывает ToNode.Prerequisites->Consume(*DownstreamTasks.Subsequents)
518     Вызывает DownstreamTasks.Subsequents->Empty()
```

<a id="sym-1468190"></a>

## FMovieSceneEntitySystemGraph::ReconstructTaskSchedule

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 523 · function

```
void FMovieSceneEntitySystemGraph::ReconstructTaskSchedule(UE::MovieScene::FEntityManager * EntityManager)
```

AST · строки 523–577

```
525 Объявляет — using namespace UE::MovieScene;
527 Если (!FEntitySystemScheduler::IsCustomSchedulingEnabled())
532   Завершает вызов без значения
535 Вызывает UpdateCache()
537 Если (!TaskScheduler)
539   Записывает в TaskScheduler значение MakeUnique<FEntitySystemScheduler>(EntityManager)
542 Вызывает TaskScheduler->BeginConstruction()
544 Цикл — for (int32 CurrentIndex = 0; CurrentIndex < SchedulingPhase.Num(); ++CurrentIndex)
546   Объявляет — const uint16 NodeID = SchedulingPhase[CurrentIndex];
548   Объявляет — UMovieSceneEntitySystem* System = Nodes.Array[NodeID].System;
549   Вызывает checkSlow(System)
552   Вызывает TaskScheduler->BeginSystem(NodeID)
554   Вызывает System->SchedulePersistentTasks(TaskScheduler.Get())
557   Если (TaskScheduler->HasAnyTasksToPropagateDownstream())
559     Объявляет — TArray<uint16> ToGlobalNodeIDs;
560     Вызывает UMovieSceneEntitySystem::GetSubsequentSystems(System->GetGlobalDependencyGraphID(), ToGlobalNodeIDs)
561     Перебор — for (uint16 ToGlobalNodeID : ToGlobalNodeIDs)
563       Объявляет — uint16* ToNodeID = GlobalToLocalNodeIDs.Find(ToGlobalNodeID);
564       Если (ToNodeID)
566         Вызывает TaskScheduler->PropagatePrerequisite(*ToNodeID)
571   Вызывает TaskScheduler->EndSystem(NodeID)
574 Вызывает TaskScheduler->EndConstruction()
576 Записывает в SchedulerSerialNumber значение EntityManager->GetSystemSerial()
```

<a id="sym-1468191"></a>

## FMovieSceneEntitySystemGraph::ScheduleTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 579 · function

```
void FMovieSceneEntitySystemGraph::ScheduleTasks(UE::MovieScene::FEntityManager * EntityManager)
```

AST · строки 579–593

```
582 Если (TaskScheduler)
584   Вызывает EntityManager->IncrementSystemSerial()
586   Если (EntityManager->HasStructureChangedSince(SchedulerSerialNumber))
588     Вызывает ReconstructTaskSchedule(EntityManager)
591   Вызывает TaskScheduler->ExecuteTasks()
```

<a id="sym-1468192"></a>

## FMovieSceneEntitySystemGraph::Shutdown

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 595 · function

```
void FMovieSceneEntitySystemGraph::Shutdown()
```

AST · строки 595–617

```
597 Вызывает checkf(ReentrancyGuard == 0, TEXT("Attempting to shutdown the system graph while it is in use."))
599 Операция — ++ReentrancyGuard
601 Цикл — for (int32 Index = 0; Index < Nodes.Array.GetMaxIndex(); ++Index)
607   Объявляет — UMovieSceneEntitySystem* System = Nodes.Array.IsAllocated(Index) ? Nodes.Array[Index].System : nullptr;
608   Если (System)
610     Вызывает System->Abandon()
614 Операция — --ReentrancyGuard
616 Записывает в *this значение FMovieSceneEntitySystemGraph()
```

<a id="sym-1468193"></a>

## FMovieSceneEntitySystemGraph::GetGraphID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemGraphs.cpp, строка 619 · function

```
uint16 FMovieSceneEntitySystemGraph::GetGraphID(const UMovieSceneEntitySystem * InSystem)
```

Возвращает результат InSystem->GetGraphID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает InSystem->GetGraphID()
```

<a id="sym-1468194"></a>

## UE::MovieScene::FCustomEventDeleter::operator ()

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 35 · function

```
void UE::MovieScene::FCustomEventDeleter::operator ()(FEvent * Event)
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами Event. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-1468195"></a>

## UE::MovieScene::RegisterCustomEntitySystemLinkerRole

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 43 · function

```
EEntitySystemLinkerRole UE::MovieScene::RegisterCustomEntitySystemLinkerRole()
```

AST · строки 43–51

```
45 Объявляет — static EEntitySystemLinkerRole NextCustom = EEntitySystemLinkerRole::Custom;
47 Объявляет — EEntitySystemLinkerRole Result = NextCustom;
48 Записывает в NextCustom значение (EEntitySystemLinkerRole)((uint32)NextCustom + 1)
49 Вызывает check((uint32)NextCustom != TNumericLimits<uint32>::Max())
50 Возвращает Result
```

<a id="sym-1468196"></a>

## UE::MovieScene::FSystemFilter::FSystemFilter

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 53 · function

```
UE::MovieScene::FSystemFilter::FSystemFilter()
```

AST · строки 53–57

```
55 Записывает в CategoriesAllowed значение EEntitySystemCategory::All
56 Записывает в CategoriesDisallowed значение EEntitySystemCategory::None
```

<a id="sym-1468197"></a>

## UE::MovieScene::FSystemFilter::CheckSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 59 · function

```
bool UE::MovieScene::FSystemFilter::CheckSystem(TSubclassOf<UMovieSceneEntitySystem> InClass) const
```

AST · строки 59–68

```
61 Объявляет — const UMovieSceneEntitySystem* SystemCDO = InClass.GetDefaultObject();
62 Если (SystemCDO)
64   Возвращает CheckSystem(SystemCDO)
67 Возвращает true
```

<a id="sym-1468198"></a>

## UE::MovieScene::FSystemFilter::CheckSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 70 · function

```
bool UE::MovieScene::FSystemFilter::CheckSystem(const UMovieSceneEntitySystem * InSystem) const
```

AST · строки 70–95

```
73 Объявляет — const uint16 SystemClassID = InSystem->GetGlobalDependencyGraphID();
74 Если (SystemsDisallowed.IsValidIndex(SystemClassID) && SystemsDisallowed[SystemClassID])
76   Возвращает false
78 Если (SystemsAllowed.IsValidIndex(SystemClassID) && SystemsAllowed[SystemClassID])
80   Возвращает true
84 Если (EnumHasAnyFlags(InSystem->GetCategories(), CategoriesDisallowed))
86   Возвращает false
89 Если (EnumHasAnyFlags(InSystem->GetCategories(), CategoriesAllowed))
91   Возвращает true
94 Возвращает false
```

<a id="sym-1468199"></a>

## UE::MovieScene::FSystemFilter::SetAllowedCategories

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 97 · function

```
void UE::MovieScene::FSystemFilter::SetAllowedCategories(EEntitySystemCategory InCategory)
```

Выполняет присваивание CategoriesAllowed из InCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в CategoriesAllowed значение InCategory
```

<a id="sym-1468200"></a>

## UE::MovieScene::FSystemFilter::AllowCategory

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 102 · function

```
void UE::MovieScene::FSystemFilter::AllowCategory(EEntitySystemCategory InCategory)
```

AST · строки 102–105

```
104 Обновляет CategoriesAllowed операцией |= с InCategory
```

<a id="sym-1468201"></a>

## UE::MovieScene::FSystemFilter::SetDisallowedCategories

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 107 · function

```
void UE::MovieScene::FSystemFilter::SetDisallowedCategories(EEntitySystemCategory InCategory)
```

Выполняет присваивание CategoriesDisallowed из InCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в CategoriesDisallowed значение InCategory
```

<a id="sym-1468202"></a>

## UE::MovieScene::FSystemFilter::DisallowCategory

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 112 · function

```
void UE::MovieScene::FSystemFilter::DisallowCategory(EEntitySystemCategory InCategory)
```

AST · строки 112–115

```
114 Обновляет CategoriesDisallowed операцией |= с InCategory
```

<a id="sym-1468203"></a>

## UE::MovieScene::FSystemFilter::AllowSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 117 · function

```
void UE::MovieScene::FSystemFilter::AllowSystem(TSubclassOf<UMovieSceneEntitySystem> InClass)
```

AST · строки 117–126

```
119 Объявляет — const UMovieSceneEntitySystem* SystemCDO = InClass.GetDefaultObject();
120 Если (ensure(SystemCDO))
122   Объявляет — const uint16 SystemClassID = SystemCDO->GetGlobalDependencyGraphID();
123   Вызывает SystemsAllowed.PadToNum(SystemClassID + 1, false)
124   Записывает в SystemsAllowed[SystemClassID] значение true
```

<a id="sym-1468204"></a>

## UE::MovieScene::FSystemFilter::DisallowSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 128 · function

```
void UE::MovieScene::FSystemFilter::DisallowSystem(TSubclassOf<UMovieSceneEntitySystem> InClass)
```

AST · строки 128–137

```
130 Объявляет — const UMovieSceneEntitySystem* SystemCDO = InClass.GetDefaultObject();
131 Если (ensure(SystemCDO))
133   Объявляет — const uint16 SystemClassID = SystemCDO->GetGlobalDependencyGraphID();
134   Вызывает SystemsDisallowed.PadToNum(SystemClassID + 1, false)
135   Записывает в SystemsDisallowed[SystemClassID] значение true
```

<a id="sym-1468205"></a>

## UMovieSceneEntitySystemLinker::UMovieSceneEntitySystemLinker

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 143 · function

```
UMovieSceneEntitySystemLinker::UMovieSceneEntitySystemLinker(const FObjectInitializer & ObjInit)
```

AST · строки 143–172

```
144 Инициализирует — : Super(ObjInit)
146 Объявляет — using namespace UE::MovieScene;
148 Записывает в Role значение EEntitySystemLinkerRole::Unknown
149 Записывает в LastSystemLinkVersion значение 0
150 Записывает в LastSystemUnlinkVersion значение 0
151 Записывает в LastInstantiationVersion значение 0
152 Записывает в AutoLinkMode значение EAutoLinkRelevantSystems::Enabled
154 Если (!HasAnyFlags(RF_ClassDefaultObject))
156   Вызывает PreAnimatedState.Initialize(this)
158   Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &UMovieSceneEntitySystemLinker::HandlePreGarbageCollection)
159   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UMovieSceneEntitySystemLinker::HandlePostGarbageCollection)
161   Вызывает EntityManager.SetDebugName(GetName() + TEXT("[Entity Manager]"))
162   Вызывает EntityManager.SetComponentRegistry(&GComponentRegistry)
164   Вызывает InstanceRegistry.Reset(new FInstanceRegistry(this))
166   Записывает в Runner значение MakeShared<FMovieSceneEntitySystemRunner>(this)
168   Ветка препроцессора — #if WITH_EDITOR
169     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UMovieSceneEntitySystemLinker::OnObjectsReplaced)
```

<a id="sym-1468206"></a>

## UMovieSceneEntitySystemLinker::RegisterExtension

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 174 · function

```
UE::MovieScene::FEntitySystemLinkerExtensionID UMovieSceneEntitySystemLinker::RegisterExtension()
```

AST · строки 174–178

```
176 Объявляет — static int32 StaticID = 0;
177 Возвращает UE::MovieScene::FEntitySystemLinkerExtensionID{ StaticID++ }
```

<a id="sym-1468207"></a>

## UMovieSceneEntitySystemLinker::Reset

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 180 · function

```
void UMovieSceneEntitySystemLinker::Reset()
```

AST · строки 180–193

```
182 Вызывает Events.AbandonLinker.Broadcast(this)
184 Вызывает Events.TagGarbage.Clear()
185 Вызывает Events.CleanTaggedGarbage.Clear()
186 Вызывает Events.AddReferencedObjects.Clear()
187 Вызывает Events.AbandonLinker.Clear()
189 Вызывает SystemGraph.Shutdown()
190 Вызывает EntitySystemsByGlobalGraphID.Reset()
192 Вызывает EntityManager.Destroy()
```

<a id="sym-1468208"></a>

## UMovieSceneEntitySystemLinker::FindOrCreateLinker

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 195 · function

```
UMovieSceneEntitySystemLinker * UMovieSceneEntitySystemLinker::FindOrCreateLinker(UObject * PreferredOuter,UE::MovieScene::EEntitySystemLinkerRole LinkerRole,const TCHAR * Name)
```

AST · строки 195–210

```
197 Если (!PreferredOuter)
199   Записывает в PreferredOuter значение GetTransientPackage()
202 Объявляет — UMovieSceneEntitySystemLinker* Existing = FindObject<UMovieSceneEntitySystemLinker>(PreferredOuter, Name);
203 Если (!Existing)
205   Записывает в Existing значение NewObject<UMovieSceneEntitySystemLinker>(PreferredOuter, Name)
206   Вызывает Existing->SetLinkerRole(LinkerRole)
208 Вызывает ensure(Existing->Role == LinkerRole)
209 Возвращает Existing
```

<a id="sym-1468209"></a>

## UMovieSceneEntitySystemLinker::CreateLinker

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 212 · function

```
UMovieSceneEntitySystemLinker * UMovieSceneEntitySystemLinker::CreateLinker(UObject * PreferredOuter,UE::MovieScene::EEntitySystemLinkerRole LinkerRole)
```

AST · строки 212–222

```
214 Если (!PreferredOuter)
216   Записывает в PreferredOuter значение GetTransientPackage()
219 Объявляет — UMovieSceneEntitySystemLinker* NewLinker = NewObject<UMovieSceneEntitySystemLinker>(PreferredOuter);
220 Записывает в NewLinker->Role значение LinkerRole
221 Возвращает NewLinker
```

<a id="sym-1468210"></a>

## UMovieSceneEntitySystemLinker::GetComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 224 · function

```
UE::MovieScene::FComponentRegistry * UMovieSceneEntitySystemLinker::GetComponents()
```

Применяет унарный оператор & к UE::MovieScene::GComponentRegistry и возвращает результат.

AST · строки 224–227

```
226 Возвращает &UE::MovieScene::GComponentRegistry
```

<a id="sym-1468211"></a>

## UMovieSceneEntitySystemLinker::InvalidateObjectBinding

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 229 · function

```
void UMovieSceneEntitySystemLinker::InvalidateObjectBinding(const FGuid & ObjectBindingID,FInstanceHandle InInstanceHandle)
```

AST · строки 229–235

```
231 Если (InstanceRegistry->IsHandleValid(InInstanceHandle))
233   Вызывает InstanceRegistry->InvalidateObjectBinding(ObjectBindingID, InInstanceHandle)
```

<a id="sym-1468212"></a>

## UMovieSceneEntitySystemLinker::SystemLinked

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 237 · function

```
void UMovieSceneEntitySystemLinker::SystemLinked(UMovieSceneEntitySystem * InSystem)
```

AST · строки 237–242

```
239 Объявляет — const uint16 GlobalID = InSystem->GetGlobalDependencyGraphID();
241 Вызывает EntitySystemsByGlobalGraphID.Insert(GlobalID, InSystem)
```

<a id="sym-1468213"></a>

## UMovieSceneEntitySystemLinker::SystemUnlinked

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 244 · function

```
void UMovieSceneEntitySystemLinker::SystemUnlinked(UMovieSceneEntitySystem * InSystem)
```

AST · строки 244–260

```
246 Объявляет — const uint16 GlobalID = InSystem->GetGlobalDependencyGraphID();
248 Вызывает check(EntitySystemsByGlobalGraphID[GlobalID] == InSystem)
249 Вызывает EntitySystemsByGlobalGraphID.RemoveAt(GlobalID)
251 Вызывает Events.PostSpawnEvent.RemoveAll(InSystem)
252 Вызывает Events.TagGarbage.RemoveAll(InSystem)
253 Вызывает Events.CleanTaggedGarbage.RemoveAll(InSystem)
254 Вызывает Events.AddReferencedObjects.RemoveAll(InSystem)
255 Вызывает Events.AbandonLinker.RemoveAll(InSystem)
258 Вызывает ensure(EntitySystemsRecyclingPool.Contains(InSystem->GetClass()) == false)
259 Вызывает EntitySystemsRecyclingPool.Add(InSystem->GetClass(), InSystem)
```

<a id="sym-1468214"></a>

## UMovieSceneEntitySystemLinker::HasLinkedSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 262 · function

```
bool UMovieSceneEntitySystemLinker::HasLinkedSystem(const uint16 GlobalDependencyGraphID)
```

Возвращает результат EntitySystemsByGlobalGraphID.IsValidIndex с аргументами GlobalDependencyGraphID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает EntitySystemsByGlobalGraphID.IsValidIndex(GlobalDependencyGraphID)
```

<a id="sym-1468215"></a>

## UMovieSceneEntitySystemLinker::BeginDestroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 267 · function

```
void UMovieSceneEntitySystemLinker::BeginDestroy()
```

AST · строки 267–276

```
269 Вызывает Events.AbandonLinker.Broadcast(this)
271 Вызывает SystemGraph.Shutdown()
273 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
275 Вызывает Super::BeginDestroy()
```

<a id="sym-1468216"></a>

## UMovieSceneEntitySystemLinker::CleanupInvalidBoundObjects

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 278 · function

```
void UMovieSceneEntitySystemLinker::CleanupInvalidBoundObjects()
```

AST · строки 278–283

```
280 Вызывает TagInvalidBoundObjects()
281 Вызывает Events.TagGarbage.Broadcast(this)
282 Вызывает CleanGarbage()
```

<a id="sym-1468217"></a>

## UMovieSceneEntitySystemLinker::TagInvalidBoundObjects

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 285 · function

```
void UMovieSceneEntitySystemLinker::TagInvalidBoundObjects()
```

AST · строки 285–312

```
287 Объявляет — using namespace UE::MovieScene;
289 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
292 Объявляет — TArray<FMovieSceneEntityID> ExpiredBoundObjects;
294 Объявляет — auto Iter = [&ExpiredBoundObjects](FMovieSceneEntityID EntityID, const FObjectKey& BoundObjectKey) { UObject* BoundObject = BoundObjectKey.ResolveObjectPtr(); if (FBuiltInComponentTypes::IsBoundObjectGarbage(BoundObject)) { ExpiredBoundObjects.Add(EntityID); } };
302 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->BoundObjectKey) .Iterate_PerEntity(&EntityManager, Iter)
307 Перебор — for (FMovieSceneEntityID Entity : ExpiredBoundObjects)
309   Вызывает EntityManager.RemoveComponent(Entity, BuiltInComponents->Tags.NeedsLink, EEntityRecursion::Full)
310   Вызывает EntityManager.AddComponent(Entity, BuiltInComponents->Tags.NeedsUnlink, EEntityRecursion::Full)
```

<a id="sym-1468218"></a>

## UMovieSceneEntitySystemLinker::TagInvalidBoundObjects::__anon87506cd60102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 295 · function

```
UMovieSceneEntitySystemLinker::TagInvalidBoundObjects::__anon87506cd60102(FMovieSceneEntityID EntityID, const FObjectKey& BoundObjectKey)
```

Лямбда AST · строки 295–301

```
294 Захват лямбды — [&ExpiredBoundObjects]
296 Объявляет — UObject* BoundObject = BoundObjectKey.ResolveObjectPtr();
297 Если (FBuiltInComponentTypes::IsBoundObjectGarbage(BoundObject))
299   Вызывает ExpiredBoundObjects.Add(EntityID)
```

<a id="sym-1468219"></a>

## UMovieSceneEntitySystemLinker::HasStructureChangedSinceLastRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 314 · function

```
bool UMovieSceneEntitySystemLinker::HasStructureChangedSinceLastRun() const
```

Возвращает результат EntityManager.HasStructureChangedSince с аргументами LastInstantiationVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает EntityManager.HasStructureChangedSince(LastInstantiationVersion)
```

<a id="sym-1468220"></a>

## UMovieSceneEntitySystemLinker::StartEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 319 · function

```
bool UMovieSceneEntitySystemLinker::StartEvaluation()
```

AST · строки 319–331

```
321 Если (RunnerReentrancyFlags.Num() == 0 || RunnerReentrancyFlags[RunnerReentrancyFlags.Num() - 1])
325   Вызывает RunnerReentrancyFlags.Add(false)
326   Возвращает true
329 Вызывает UE_LOGF(LogMovieSceneECS, Warning, "Can't start a new evaluation: the active runner is not in a re-entrancy window.")
330 Возвращает false
```

<a id="sym-1468221"></a>

## UMovieSceneEntitySystemLinker::GetRunner

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 333 · function

```
TSharedRef<FMovieSceneEntitySystemRunner> UMovieSceneEntitySystemLinker::GetRunner() const
```

Возвращает результат Runner.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–338

```
337 Возвращает Runner.ToSharedRef()
```

<a id="sym-1468222"></a>

## UMovieSceneEntitySystemLinker::PostInstantation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 340 · function

```
void UMovieSceneEntitySystemLinker::PostInstantation()
```

AST · строки 340–345

```
342 Записывает в LastInstantiationVersion значение EntityManager.GetSystemSerial()
344 Вызывает GetInstanceRegistry()->PostInstantation()
```

<a id="sym-1468223"></a>

## UMovieSceneEntitySystemLinker::EndEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 347 · function

```
void UMovieSceneEntitySystemLinker::EndEvaluation()
```

AST · строки 347–352

```
349 Объявляет — const int32 LastIndex = RunnerReentrancyFlags.Num()-1;
350 Вызывает ensureAlways(RunnerReentrancyFlags[LastIndex] == false)
351 Вызывает RunnerReentrancyFlags.RemoveAt(LastIndex)
```

<a id="sym-1468224"></a>

## UMovieSceneEntitySystemLinker::HandlePreGarbageCollection

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 354 · function

```
void UMovieSceneEntitySystemLinker::HandlePreGarbageCollection()
```

AST · строки 354–356

```
355 Пустое тело функции.
```

<a id="sym-1468225"></a>

## UMovieSceneEntitySystemLinker::HandlePostGarbageCollection

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 358 · function

```
void UMovieSceneEntitySystemLinker::HandlePostGarbageCollection()
```

AST · строки 358–384

```
360 Объявляет — using namespace UE::MovieScene;
363 Вызывает EntityManager.IncrementSystemSerial()
366 Вызывает InstanceRegistry->TagGarbage()
369 Вызывает TagInvalidBoundObjects()
372 Вызывает Events.TagGarbage.Broadcast(this)
374 Объявляет — TSet<UMovieSceneEntitySystem*> SystemsToTag;
375 Объявляет — auto GatherSystemsToTag = [&SystemsToTag](UMovieSceneEntitySystem* System){ SystemsToTag.Add(System); };
376 Вызывает SystemGraph.IteratePhase(ESystemPhase::Spawn, GatherSystemsToTag)
377 Вызывает SystemGraph.IteratePhase(ESystemPhase::Instantiation, GatherSystemsToTag)
378 Перебор — for (UMovieSceneEntitySystem* System : SystemsToTag)
380   Вызывает System->TagGarbage()
383 Вызывает CleanGarbage()
```

<a id="sym-1468226"></a>

## UMovieSceneEntitySystemLinker::HandlePostGarbageCollection::__anon87506cd60202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 375 · function

```
UMovieSceneEntitySystemLinker::HandlePostGarbageCollection::__anon87506cd60202(UMovieSceneEntitySystem* System)
```

Лямбда AST · строки 375–375

```
375 Захват лямбды — [&SystemsToTag]
375 Вызывает SystemsToTag.Add(System)
```

<a id="sym-1468227"></a>

## UMovieSceneEntitySystemLinker::CleanGarbage

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 386 · function

```
void UMovieSceneEntitySystemLinker::CleanGarbage()
```

AST · строки 386–454

```
388 Объявляет — using namespace UE::MovieScene;
391 Вызывает PreAnimatedState.DiscardStaleObjectState()
393 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
394 Объявляет — FComponentTypeID NeedsUnlink = BuiltInComponents->Tags.NeedsUnlink;
395 Если (!EntityManager.ContainsComponent(NeedsUnlink))
397   Завершает вызов без значения
402 Записывает в LastInstantiationVersion значение 0
406 Объявляет — TSet<UMovieSceneEntitySystem*> SystemsToClean;
407 Объявляет — auto GatherSystemsToClean = [&SystemsToClean](UMovieSceneEntitySystem* System){ SystemsToClean.Add(System); };
408 Вызывает SystemGraph.IteratePhase(ESystemPhase::Spawn, GatherSystemsToClean)
409 Вызывает SystemGraph.IteratePhase(ESystemPhase::Instantiation, GatherSystemsToClean)
410 Перебор — for (UMovieSceneEntitySystem* System : SystemsToClean)
412   Вызывает System->CleanTaggedGarbage()
419 Вызывает Events.CleanTaggedGarbage.Broadcast(this)
422 Объявляет — TArray<FMovieSceneEntityID> UnresolvedEntities;
424 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .Read(BuiltInComponents->ParentEntity) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink, BuiltInComponents->Tags.Ignored, BuiltInComponents->Tags.Finished }) .Iterate_PerEntity(&EntityManager, [&UnresolvedEntities](UObject* Object, FMovieSceneEntityID ParentEntityID) { if (!Object) { UnresolvedEntities.Add(ParentEntityID); } })
436 Перебор — for (FMovieSceneEntityID EntityID : UnresolvedEntities)
438   Вызывает EntityManager.AddComponent(EntityID, BuiltInComponents->Tags.HasUnresolvedBinding)
443 Объявляет — FRemoveSingleMutation RemoveNeedsLink(BuiltInComponents->Tags.NeedsLink);
444 Вызывает EntityManager.MutateAll(FEntityComponentFilter().All({ BuiltInComponents->Tags.NeedsLink, NeedsUnlink }), RemoveNeedsLink)
447 Объявляет — TSet<FMovieSceneEntityID> FreedEntities;
448 Вызывает EntityManager.FreeEntities(FEntityComponentFilter().All({ NeedsUnlink }), &FreedEntities)
450 Вызывает InstanceRegistry->CleanupLinkerEntities(FreedEntities)
453 Вызывает ResetRunner()
```

<a id="sym-1468228"></a>

## UMovieSceneEntitySystemLinker::CleanGarbage::__anon87506cd60302

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 407 · function

```
UMovieSceneEntitySystemLinker::CleanGarbage::__anon87506cd60302(UMovieSceneEntitySystem* System)
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — [&SystemsToClean]
407 Вызывает SystemsToClean.Add(System)
```

<a id="sym-1468229"></a>

## UMovieSceneEntitySystemLinker::CleanGarbage::__anon87506cd60402

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 429 · function

```
UMovieSceneEntitySystemLinker::CleanGarbage::__anon87506cd60402(UObject* Object, FMovieSceneEntityID ParentEntityID)
```

Лямбда AST · строки 429–434

```
428 Захват лямбды — [&UnresolvedEntities]
430 Если (!Object)
432   Вызывает UnresolvedEntities.Add(ParentEntityID)
```

<a id="sym-1468230"></a>

## UMovieSceneEntitySystemLinker::ResetRunner

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 456 · function

```
void UMovieSceneEntitySystemLinker::ResetRunner()
```

Передаёт управление Runner->ResetFlushState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 456–460

```
459 Вызывает Runner->ResetFlushState()
```

<a id="sym-1468231"></a>

## UMovieSceneEntitySystemLinker::DestroyInstanceImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 462 · function

```
void UMovieSceneEntitySystemLinker::DestroyInstanceImmediately(UE::MovieScene::FRootInstanceHandle Instance)
```

AST · строки 462–471

```
465 Вызывает EntityManager.IncrementSystemSerial()
468 Вызывает GetInstanceRegistry()->DestroyInstance(Instance)
469 Вызывает CleanGarbage()
470 Вызывает ResetRunner()
```

<a id="sym-1468232"></a>

## UMovieSceneEntitySystemLinker::OnObjectsReplaced

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 473 · function

```
void UMovieSceneEntitySystemLinker::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 473–494

```
475 Ветка препроцессора — #if WITH_EDITOR
476   Объявляет — using namespace UE::MovieScene;
478   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
480   Вызывает FEntityTaskBuilder() .Write(BuiltInComponents->BoundObjectKey) .Write(BuiltInComponents->BoundObject) .Iterate_PerEntity(&EntityManager, [&ReplacementMap](FObjectKey& ObjectKey, UObject*& Object) { if (UObject* Replacement = ReplacementMap.FindRef(Object)) { Object = Replacement; ObjectKey = Replacement; } })
493 Вызывает PreAnimatedState.OnObjectsReplaced(ReplacementMap)
```

<a id="sym-1468233"></a>

## UMovieSceneEntitySystemLinker::OnObjectsReplaced::__anon87506cd60502

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 484 · function

```
UMovieSceneEntitySystemLinker::OnObjectsReplaced::__anon87506cd60502(FObjectKey& ObjectKey, UObject*& Object)
```

Лямбда AST · строки 484–490

```
483 Захват лямбды — [&ReplacementMap]
485 Если (UObject* Replacement = ReplacementMap.FindRef(Object))
487   Записывает в Object значение Replacement
488   Записывает в ObjectKey значение Replacement
```

<a id="sym-1468234"></a>

## UMovieSceneEntitySystemLinker::AddReferencedObjects

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 496 · function

```
void UMovieSceneEntitySystemLinker::AddReferencedObjects(UObject * Object,FReferenceCollector & Collector)
```

AST · строки 496–505

```
498 Вызывает Super::AddReferencedObjects(Object, Collector)
500 Объявляет — UMovieSceneEntitySystemLinker* This = CastChecked<UMovieSceneEntitySystemLinker>(Object);
502 Вызывает This->EntityManager.AddReferencedObjects(Collector)
503 Вызывает This->Events.AddReferencedObjects.Broadcast(This, Collector)
504 Вызывает Collector.AddReferencedObjects(This->EntitySystemsRecyclingPool)
```

<a id="sym-1468235"></a>

## UMovieSceneEntitySystemLinker::LinkSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 507 · function

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::LinkSystem(TSubclassOf<UMovieSceneEntitySystem> InClassType)
```

AST · строки 507–516

```
509 Объявляет — UMovieSceneEntitySystem* Existing = FindSystem(InClassType);
510 Если (Existing)
512   Возвращает Existing
515 Возвращает LinkSystemImpl(InClassType)
```

<a id="sym-1468236"></a>

## UMovieSceneEntitySystemLinker::LinkSystemIfAllowed

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 518 · function

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::LinkSystemIfAllowed(TSubclassOf<UMovieSceneEntitySystem> InClassType)
```

AST · строки 518–532

```
520 Объявляет — UMovieSceneEntitySystem* Existing = FindSystem(InClassType);
521 Если (Existing)
523   Возвращает Existing
526 Если (!SystemFilter.CheckSystem(InClassType))
528   Возвращает nullptr
531 Возвращает LinkSystemImpl(InClassType)
```

<a id="sym-1468237"></a>

## UMovieSceneEntitySystemLinker::LinkSystemImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 534 · function

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::LinkSystemImpl(TSubclassOf<UMovieSceneEntitySystem> InClassType)
```

AST · строки 534–564

```
539 Объявляет — UMovieSceneEntitySystem* NewSystem = nullptr;
540 Объявляет — auto* Recycled = EntitySystemsRecyclingPool.Find(InClassType);
541 Если (Recycled)
544   Записывает в NewSystem значение *Recycled
545   Вызывает check(NewSystem)
546   Вызывает EntitySystemsRecyclingPool.Remove(InClassType)
547   Вызывает UE_LOGF(LogMovieSceneECS, Verbose, "Recycling system: ")
549 Иначе
553   Объявляет — UClass* SystemClass = InClassType.Get();
554   Объявляет — FName SystemName = SystemClass->GetFName();
555   Записывает в NewSystem значение NewObject<UMovieSceneEntitySystem>(this, SystemClass, SystemName)
559 Вызывает ensureMsgf(SystemFilter.CheckSystem(NewSystem), TEXT("Attempting to link a system that should have been excluded - this is probably an explicit call to Link a system that should have been excluded."))
561 Вызывает SystemGraph.AddSystem(NewSystem)
562 Вызывает NewSystem->Link(this)
563 Возвращает NewSystem
```

<a id="sym-1468238"></a>

## UMovieSceneEntitySystemLinker::FindSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 566 · function

```
UMovieSceneEntitySystem * UMovieSceneEntitySystemLinker::FindSystem(TSubclassOf<UMovieSceneEntitySystem> InClassType) const
```

AST · строки 566–580

```
568 Объявляет — UClass* Class = InClassType.Get();
569 Объявляет — UMovieSceneEntitySystem* SystemCDO = Class ? Cast<UMovieSceneEntitySystem>(Class->GetDefaultObject()) : nullptr;
570 Если (SystemCDO)
572   Объявляет — const uint16 GlobalID = SystemCDO->GetGlobalDependencyGraphID();
573   Если (EntitySystemsByGlobalGraphID.IsValidIndex(GlobalID))
575     Возвращает EntitySystemsByGlobalGraphID[GlobalID]
579 Возвращает nullptr
```

<a id="sym-1468239"></a>

## UMovieSceneEntitySystemLinker::LinkRelevantSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 582 · function

```
void UMovieSceneEntitySystemLinker::LinkRelevantSystems()
```

AST · строки 582–593

```
584 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_LinkRelevantSystems)
587 Если (EntityManager.HasStructureChangedSince(LastSystemLinkVersion))
589   Вызывает UMovieSceneEntitySystem::LinkRelevantSystems(this)
591   Записывает в LastSystemLinkVersion значение EntityManager.GetSystemSerial()
```

<a id="sym-1468240"></a>

## UMovieSceneEntitySystemLinker::UnlinkIrrelevantSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 595 · function

```
void UMovieSceneEntitySystemLinker::UnlinkIrrelevantSystems()
```

AST · строки 595–603

```
597 Если (EntityManager.HasStructureChangedSince(LastSystemUnlinkVersion))
599   Вызывает SystemGraph.RemoveIrrelevantSystems(this)
601   Записывает в LastSystemUnlinkVersion значение EntityManager.GetSystemSerial()
```

<a id="sym-1468241"></a>

## UMovieSceneEntitySystemLinker::AutoLinkRelevantSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 605 · function

```
void UMovieSceneEntitySystemLinker::AutoLinkRelevantSystems()
```

AST · строки 605–611

```
607 Если (AutoLinkMode == UE::MovieScene::EAutoLinkRelevantSystems::Enabled)
609   Вызывает LinkRelevantSystems()
```

<a id="sym-1468242"></a>

## UMovieSceneEntitySystemLinker::AutoUnlinkIrrelevantSystems

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemLinker.cpp, строка 612 · function

```
void UMovieSceneEntitySystemLinker::AutoUnlinkIrrelevantSystems()
```

AST · строки 612–618

```
614 Если (AutoLinkMode == UE::MovieScene::EAutoLinkRelevantSystems::Enabled)
616   Вызывает UnlinkIrrelevantSystems()
```

<a id="sym-1468243"></a>

## FMovieSceneEntitySystemEvaluationReentrancyWindow::FMovieSceneEntitySystemEvaluationReentrancyWindow

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 60 · function

```
FMovieSceneEntitySystemEvaluationReentrancyWindow::FMovieSceneEntitySystemEvaluationReentrancyWindow(FMovieSceneEntitySystemRunner * InRunner,UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 60–76

```
61 Инициализирует — : Runner(InRunner) , Linker(InLinker) , ReentrancyLevel(Linker->RunnerReentrancyFlags.Num() - 1) , CachedFlushState(Runner->FlushState) , CachedCurrentFlushState(Runner->CurrentFlushState)
67 Вызывает check(ReentrancyLevel >= 0)
68 Вызывает checkf(Linker->RunnerReentrancyFlags[ReentrancyLevel] == false, TEXT("Nested FMovieSceneEntitySystemEvaluationReentrancyWindows are not supported for the same active runner"))
70 Записывает в Linker->RunnerReentrancyFlags[ReentrancyLevel] значение true
74 Записывает в Runner->FlushState значение UE::MovieScene::ERunnerFlushState::None
75 Записывает в Runner->CurrentFlushState значение UE::MovieScene::ERunnerFlushState::None
```

<a id="sym-1468244"></a>

## FMovieSceneEntitySystemEvaluationReentrancyWindow::~FMovieSceneEntitySystemEvaluationReentrancyWindow

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 78 · function

```
FMovieSceneEntitySystemEvaluationReentrancyWindow::~FMovieSceneEntitySystemEvaluationReentrancyWindow()
```

AST · строки 78–92

```
81 Если (Runner->FlushState != UE::MovieScene::ERunnerFlushState::None)
83   Вызывает Runner->FlushOutstanding()
86 Записывает в Runner->FlushState значение CachedFlushState
87 Записывает в Runner->CurrentFlushState значение CachedCurrentFlushState
88 Если (ensure(Linker->RunnerReentrancyFlags.IsValidIndex(ReentrancyLevel)))
90   Записывает в Linker->RunnerReentrancyFlags[ReentrancyLevel] значение false
```

<a id="sym-1468245"></a>

## FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 95 · function

```
FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner()
```

AST · строки 95–103

```
96 Инициализирует — : GameThread(ENamedThreads::GameThread_Local) , CurrentPhase(UE::MovieScene::ESystemPhase::None) , FlushState(UE::MovieScene::ERunnerFlushState::None) , CurrentFlushState(UE::MovieScene::ERunnerFlushState::None) , bRequireFullFlush(false) , bIsUpdatingSequence(false)
102 Пустое тело функции.
```

<a id="sym-1468246"></a>

## FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 105 · function

```
FMovieSceneEntitySystemRunner::FMovieSceneEntitySystemRunner(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 105–114

```
106 Инициализирует — : WeakLinker(InLinker) , GameThread(ENamedThreads::GameThread_Local) , CurrentPhase(UE::MovieScene::ESystemPhase::None) , FlushState(UE::MovieScene::ERunnerFlushState::None) , CurrentFlushState(UE::MovieScene::ERunnerFlushState::None) , bRequireFullFlush(false) , bIsUpdatingSequence(false)
113 Пустое тело функции.
```

<a id="sym-1468247"></a>

## FMovieSceneEntitySystemRunner::~FMovieSceneEntitySystemRunner

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 116 · function

```
FMovieSceneEntitySystemRunner::~FMovieSceneEntitySystemRunner()
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-1468248"></a>

## FMovieSceneEntitySystemRunner::GetEntityManager

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 120 · function

```
UE::MovieScene::FEntityManager * FMovieSceneEntitySystemRunner::GetEntityManager() const
```

AST · строки 120–127

```
122 Если (UMovieSceneEntitySystemLinker* Linker = GetLinker())
124   Возвращает &Linker->EntityManager
126 Возвращает nullptr
```

<a id="sym-1468249"></a>

## FMovieSceneEntitySystemRunner::GetInstanceRegistry

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 129 · function

```
UE::MovieScene::FInstanceRegistry * FMovieSceneEntitySystemRunner::GetInstanceRegistry() const
```

AST · строки 129–136

```
131 Если (UMovieSceneEntitySystemLinker* Linker = GetLinker())
133   Возвращает Linker->GetInstanceRegistry()
135 Возвращает nullptr
```

<a id="sym-1468250"></a>

## FMovieSceneEntitySystemRunner::IsCurrentlyEvaluating

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 138 · function

```
bool FMovieSceneEntitySystemRunner::IsCurrentlyEvaluating() const
```

Результат определяет оператор != для левого операнда FlushState и правого операнда UE::MovieScene::ERunnerFlushState::None.

AST · строки 138–141

```
140 Возвращает FlushState != UE::MovieScene::ERunnerFlushState::None
```

<a id="sym-1468251"></a>

## FMovieSceneEntitySystemRunner::IsUpdatingSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 143 · function

```
bool FMovieSceneEntitySystemRunner::IsUpdatingSequence() const
```

AST · строки 143–146

```
145 Возвращает bIsUpdatingSequence
```

<a id="sym-1468252"></a>

## FMovieSceneEntitySystemRunner::GetQueuedUpdateCount

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 148 · function

```
int32 FMovieSceneEntitySystemRunner::GetQueuedUpdateCount() const
```

AST · строки 148–151

```
150 Возвращает UpdateQueue.Num() + DissectedUpdates.Num()
```

<a id="sym-1468253"></a>

## FMovieSceneEntitySystemRunner::HasQueuedUpdates

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 153 · function

```
bool FMovieSceneEntitySystemRunner::HasQueuedUpdates() const
```

AST · строки 153–164

```
155 Если (UpdateQueue.Num() != 0 || DissectedUpdates.Num() != 0)
157   Возвращает true
159 Если (const UMovieSceneEntitySystemLinker* Linker = GetLinker())
161   Возвращает Linker->HasStructureChangedSinceLastRun()
163 Возвращает false
```

<a id="sym-1468254"></a>

## FMovieSceneEntitySystemRunner::HasQueuedUpdates

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 166 · function

```
bool FMovieSceneEntitySystemRunner::HasQueuedUpdates(FInstanceHandle InInstanceHandle) const
```

AST · строки 166–172

```
168 Объявляет — using namespace UE::MovieScene;
170 Возвращает Algo::FindBy(UpdateQueue, InInstanceHandle, [](const FUpdateParamsAndContext& In){ return In.Params.InstanceHandle; }) != nullptr || Algo::FindBy(DissectedUpdates, InInstanceHandle, &FDissectedUpdate::InstanceHandle) != nullptr
```

<a id="sym-1468255"></a>

## FMovieSceneEntitySystemRunner::HasQueuedUpdates::__anonfc53d5eb0102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 170 · function

```
FMovieSceneEntitySystemRunner::HasQueuedUpdates::__anonfc53d5eb0102(const FUpdateParamsAndContext& In)
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — []
170 Возвращает In.Params.InstanceHandle
```

<a id="sym-1468256"></a>

## FMovieSceneEntitySystemRunner::QueueUpdate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 174 · function

```
void FMovieSceneEntitySystemRunner::QueueUpdate(const FMovieSceneContext & Context,FInstanceHandle Instance,UE::MovieScene::ERunnerUpdateFlags Flags)
```

AST · строки 174–199

```
176 Если (EnumHasAnyFlags(Flags, UE::MovieScene::ERunnerUpdateFlags::Flush))
178   Записывает в bRequireFullFlush значение true
180 Вызывает UpdateQueue.Add(FUpdateParamsAndContext{ FSimpleDelegate(), Context, { Instance, Flags } })
182 Ветка препроцессора — #if !NO_LOGGING
183   Если (LogMovieSceneECS.GetVerbosity() >= ELogVerbosity::VeryVerbose)
185     Объявляет — using namespace UE::MovieScene;
187     Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
188     Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(Instance);
189     Объявляет — const TSharedRef<FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState();
190     Объявляет — const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(SequenceInstance.GetSequenceID());
192     Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Queue update: Instance(%d,%d); Status='%ls'; Range=%ls; Sequence='%ls'", Instance.InstanceID, Instance.InstanceSerial, *UEnum::GetValueAsString(Context.GetStatus()), *LexToString(Context.GetRange()), *GetNameSafe(Sequence))
```

<a id="sym-1468257"></a>

## FMovieSceneEntitySystemRunner::QueueUpdate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 201 · function

```
void FMovieSceneEntitySystemRunner::QueueUpdate(const FMovieSceneContext & Context,FInstanceHandle Instance,FSimpleDelegate && OnFlushedDelegate,UE::MovieScene::ERunnerUpdateFlags Flags)
```

AST · строки 201–227

```
203 Если (EnumHasAnyFlags(Flags, UE::MovieScene::ERunnerUpdateFlags::Flush))
205   Записывает в bRequireFullFlush значение true
208 Вызывает UpdateQueue.Add(FUpdateParamsAndContext{ OnFlushedDelegate, Context, { Instance, Flags } })
210 Ветка препроцессора — #if !NO_LOGGING
211   Если (LogMovieSceneECS.GetVerbosity() >= ELogVerbosity::VeryVerbose)
213     Объявляет — using namespace UE::MovieScene;
215     Объявляет — const FInstanceRegistry* InstanceRegistry = GetLinker()->GetInstanceRegistry();
216     Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(Instance);
217     Объявляет — const TSharedRef<FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState();
218     Объявляет — const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(SequenceInstance.GetSequenceID());
220     Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Queue update: Instance(%d,%d); Status='%ls'; Range=%ls; Sequence='%ls'", Instance.InstanceID, Instance.InstanceSerial, *UEnum::GetValueAsString(Context.GetStatus()), *LexToString(Context.GetRange()), *GetNameSafe(Sequence))
```

<a id="sym-1468258"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 229 · function

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdate(FInstanceHandle InInstanceHandle)
```

AST · строки 229–232

```
231 Возвращает QueueFinalUpdateImpl(InInstanceHandle, FSimpleDelegate(), false)
```

<a id="sym-1468259"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 234 · function

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdate(FInstanceHandle InInstanceHandle,FSimpleDelegate && InOnLastFlushDelegate)
```

AST · строки 234–237

```
236 Возвращает QueueFinalUpdateImpl(InInstanceHandle, MoveTemp(InOnLastFlushDelegate), false)
```

<a id="sym-1468260"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 239 · function

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy(FInstanceHandle InInstanceHandle)
```

AST · строки 239–242

```
241 Возвращает QueueFinalUpdateImpl(InInstanceHandle, FSimpleDelegate(), true)
```

<a id="sym-1468261"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 244 · function

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdateAndDestroy(FInstanceHandle InInstanceHandle,FSimpleDelegate && InOnLastFlushDelegate)
```

AST · строки 244–247

```
246 Возвращает QueueFinalUpdateImpl(InInstanceHandle, MoveTemp(InOnLastFlushDelegate), true)
```

<a id="sym-1468262"></a>

## FMovieSceneEntitySystemRunner::QueueFinalUpdateImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 249 · function

```
bool FMovieSceneEntitySystemRunner::QueueFinalUpdateImpl(FInstanceHandle InInstanceHandle,FSimpleDelegate && InOnLastFlushDelegate,bool bDestroyInstance)
```

AST · строки 249–318

```
251 Объявляет — using namespace UE::MovieScene;
253 Объявляет — UMovieSceneEntitySystemLinker* Linker = GetLinker();
254 Если (!Linker)
256   Возвращает false
259 Объявляет — FInstanceRegistry* InstanceRegistry = GetInstanceRegistry();
260 Если (!InstanceRegistry->IsHandleValid(InInstanceHandle))
262   Возвращает false
265 Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(InInstanceHandle);
273 Объявляет — const bool bCanFinishImmediately = Instance.CanFinishImmediately();
274 Объявляет — const ERunnerFlushState UnsafeDestroyMask = FlushState::Everything & ~(ERunnerFlushState::PostEvaluation | ERunnerFlushState::End);
275 Объявляет — const bool bSafeToDestroyNow = !EnumHasAnyFlags(FlushState, UnsafeDestroyMask);
276 Если (bCanFinishImmediately && bSafeToDestroyNow && !HasQueuedUpdates(InInstanceHandle))
278   Вызывает Instance.Finish()
279   Вызывает Instance.PostEvaluation()
281   Вызывает InOnLastFlushDelegate.ExecuteIfBound()
284   Если (bDestroyInstance && InstanceRegistry->IsHandleValid(InInstanceHandle))
286     Вызывает InstanceRegistry->DestroyInstance(InInstanceHandle)
289   Возвращает false
296 Объявляет — FUpdateParamsAndContext LastUpdate;
297 Записывает в LastUpdate.Params.InstanceHandle значение InInstanceHandle
298 Записывает в LastUpdate.Params.UpdateFlags значение (bDestroyInstance ? (ERunnerUpdateFlags::Finish | ERunnerUpdateFlags::Destroy) : ERunnerUpdateFlags::Finish)
299 Записывает в LastUpdate.OnFlushed значение InOnLastFlushDelegate
300 Вызывает UpdateQueue.Add(LastUpdate)
302 Ветка препроцессора — #if !NO_LOGGING
303   Если (LogMovieSceneECS.GetVerbosity() >= ELogVerbosity::VeryVerbose)
305     Объявляет — using namespace UE::MovieScene;
307     Объявляет — const TSharedRef<FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
308     Объявляет — const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(Instance.GetSequenceID());
310     Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Queue update: Instance(%d,%d); %ls; Sequence='%ls'", InInstanceHandle.InstanceID, InInstanceHandle.InstanceSerial, bDestroyInstance ? TEXT("Destroy Instance") : TEXT("Finish Instance"), *GetNameSafe(Sequence))
317 Возвращает true
```

<a id="sym-1468263"></a>

## FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 320 · function

```
void FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance(FInstanceHandle Instance)
```

AST · строки 320–326

```
322 Если (QueueFinalUpdateAndDestroy(Instance))
324   Вызывает Flush()
```

<a id="sym-1468264"></a>

## FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 328 · function

```
void FMovieSceneEntitySystemRunner::AbandonAndDestroyInstance(FInstanceHandle Instance,FSimpleDelegate && InOnLastFlushDelegate)
```

AST · строки 328–334

```
330 Если (QueueFinalUpdateAndDestroy(Instance, MoveTemp(InOnLastFlushDelegate)))
332   Вызывает Flush()
```

<a id="sym-1468265"></a>

## FMovieSceneEntitySystemRunner::StartEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 336 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::StartEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 336–367

```
338 Объявляет — using namespace UE::MovieScene;
342 Объявляет — const bool bStructureHadChanged = Linker->HasStructureChangedSinceLastRun();
344 Если (!bStructureHadChanged && UpdateQueue.Num() == 0 && DissectedUpdates.Num() == 0)
347   Записывает в FlushState значение ERunnerFlushState::None
348   Возвращает ERunnerFlushResult::Break
351 Если (!Linker->StartEvaluation())
353   Возвращает ERunnerFlushResult::Break
356 Вызывает EnterFlushState(ERunnerFlushState::Start)
360 Объявляет — FEntityManager& EntityManager = Linker->EntityManager;
361 Вызывает check(!EntityManager.IsLockedDown())
363 Вызывает EntityManager.SetDispatchThread(ENamedThreads::GameThread_Local)
364 Вызывает EntityManager.SetGatherThread(ENamedThreads::GameThread_Local)
366 Возвращает ERunnerFlushResult::ContinueAllowBudget
```

<a id="sym-1468266"></a>

## FMovieSceneEntitySystemRunner::EndEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 369 · function

```
void FMovieSceneEntitySystemRunner::EndEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 369–373

```
371 Объявляет — using namespace UE::MovieScene;
372 Вызывает Linker->EndEvaluation()
```

<a id="sym-1468267"></a>

## FMovieSceneEntitySystemRunner::FlushNext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 375 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::FlushNext(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 375–480

```
377 Объявляет — using namespace UE::MovieScene;
386 Объявляет — TGuardValue<ESystemPhase> CurrentPhaseGuard(CurrentPhase, ESystemPhase::None);
387 Объявляет — TGuardValue<ERunnerFlushState> CurrentFlushStateGuard(CurrentFlushState, ERunnerFlushState::None);
391 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::Start))
394   Возвращает StartEvaluation(Linker)
398 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::ConditionalRecompile))
400   Вызывает EnterFlushState(ERunnerFlushState::ConditionalRecompile)
401   Возвращает GameThread_ConditionalRecompile(Linker)
406 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::Import))
408   Вызывает EnterFlushState(ERunnerFlushState::Import)
409   Возвращает GameThread_UpdateSequenceInstances(Linker)
413 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::ReimportAfterCompile))
415   Вызывает EnterFlushState(ERunnerFlushState::ReimportAfterCompile)
416   Возвращает GameThread_ReimportSequenceInstances(Linker)
421 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::Spawn))
423   Вызывает EnterFlushState(ERunnerFlushState::Spawn)
424   Возвращает GameThread_SpawnPhase(Linker)
429 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::Instantiation))
431   Вызывает EnterFlushState(ERunnerFlushState::Instantiation)
432   Возвращает GameThread_InstantiationPhase(Linker)
437 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::Evaluation))
439   Вызывает EnterFlushState(ERunnerFlushState::Evaluation)
440   Возвращает GameThread_EvaluationPhase(Linker)
445 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::Finalization))
447   Вызывает EnterFlushState(ERunnerFlushState::Finalization)
448   Вызывает GameThread_EvaluationFinalizationPhase(Linker)
449   Возвращает ERunnerFlushResult::ContinueAllowBudget
454 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::EventTriggers))
456   Вызывает EnterFlushState(ERunnerFlushState::EventTriggers)
457   Вызывает GameThread_EventTriggerPhase(Linker)
458   Возвращает ERunnerFlushResult::ContinueAllowBudget
463 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::PostEvaluation))
465   Вызывает EnterFlushState(ERunnerFlushState::PostEvaluation)
466   Вызывает GameThread_PostEvaluationPhase(Linker)
467   Возвращает ERunnerFlushResult::ContinueAllowBudget
472 Если (EnumHasAnyFlags(FlushState, ERunnerFlushState::End))
474   Вызывает EnterFlushState(ERunnerFlushState::End)
475   Вызывает EndEvaluation(Linker)
476   Возвращает ERunnerFlushResult::ContinueAllowBudget
479 Возвращает ERunnerFlushResult::Break
```

<a id="sym-1468268"></a>

## FMovieSceneEntitySystemRunner::Flush

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 482 · function

```
void FMovieSceneEntitySystemRunner::Flush(double BudgetMs,UE::MovieScene::ERunnerFlushState TargetState)
```

AST · строки 482–497

```
484 Объявляет — using namespace UE::MovieScene;
487 Если (FlushState == ERunnerFlushState::None)
489   Записывает в FlushState значение FlushState::Everything
491 Если (TargetState == ERunnerFlushState::None)
493   Записывает в TargetState значение FlushState::Everything
496 Вызывает FlushOutstanding(BudgetMs, TargetState)
```

<a id="sym-1468269"></a>

## FMovieSceneEntitySystemRunner::FlushOutstanding

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 499 · function

```
void FMovieSceneEntitySystemRunner::FlushOutstanding(double BudgetMs,UE::MovieScene::ERunnerFlushState TargetState)
```

AST · строки 499–596

```
501 Объявляет — using namespace UE::MovieScene;
504 Если (FlushState == ERunnerFlushState::None)
506   Завершает вызов без значения
510 Если (CurrentFlushState != ERunnerFlushState::None)
512   Вызывает UE_LOGF(LogMovieSceneECS, Warning, "Cannot flush this runner while it is already being flushed outside of a re-entrancy window")
513   Завершает вызов без значения
517 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
518 Если (!Linker)
520   Завершает вызов без значения
526 Вызывает Linker->Events.PreFlush.Broadcast(Linker)
528 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_RunnerFlush)
531 Вызывает check(IsInGameThread())
540 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, GetEntityManager());
543 Если (TargetState == ERunnerFlushState::None)
545   Записывает в TargetState значение FlushState::Everything
548 Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Flushing ECS runner state '0x%#08x' with budget %fms", EnumToUnderlyingType(FlushState), BudgetMs)
550 Объявляет — const double BudgetSeconds = BudgetMs / 1000.f;
551 Если (bRequireFullFlush)
553   Цикл с условием — while (EnumHasAnyFlags(FlushState, FlushState::Everything))
555     Если (FlushNext(Linker) == ERunnerFlushResult::Break)
557       Выходит из ближайшего цикла или switch — break;
561   Записывает в bRequireFullFlush значение false
563 Иначе
563   Если (BudgetSeconds > 0.0)
565     Объявляет — double StartTime = FPlatformTime::Seconds();
566     Цикл с условием — while (EnumHasAnyFlags(FlushState, TargetState))
568       Объявляет — ERunnerFlushResult Result = FlushNext(Linker);
569       Если (Result == ERunnerFlushResult::Break)
571         Выходит из ближайшего цикла или switch — break;
574       Если (Result == ERunnerFlushResult::ContinueAllowBudget && FPlatformTime::Seconds() - StartTime >= BudgetSeconds)
576         Выходит из ближайшего цикла или switch — break;
580   Иначе
582     Цикл с условием — while (EnumHasAnyFlags(FlushState, TargetState))
584       Если (FlushNext(Linker) == ERunnerFlushResult::Break)
586         Выходит из ближайшего цикла или switch — break;
592 Если (FlushState != ERunnerFlushState::None && FlushState != ERunnerFlushState::End)
594   Обновляет FlushState операцией |= с ERunnerFlushState::ConditionalRecompile
```

<a id="sym-1468270"></a>

## FMovieSceneEntitySystemRunner::ResetFlushState

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 598 · function

```
void FMovieSceneEntitySystemRunner::ResetFlushState()
```

AST · строки 598–612

```
600 Объявляет — using namespace UE::MovieScene;
602 Объявляет — constexpr ERunnerFlushState StatesThatTriggerReset = ERunnerFlushState::Instantiation | ERunnerFlushState::Evaluation | ERunnerFlushState::Finalization | ERunnerFlushState::EventTriggers;
603 Объявляет — constexpr ERunnerFlushState StatesThatDontTriggerReset = ERunnerFlushState::Import | ERunnerFlushState::Spawn;
606 Если (EnumHasAnyFlags(FlushState, StatesThatTriggerReset) && !EnumHasAnyFlags(FlushState, StatesThatDontTriggerReset))
610   Записывает в FlushState значение UE::MovieScene::FlushState::LoopEval & ~UE::MovieScene::ERunnerFlushState::Import
```

<a id="sym-1468271"></a>

## FMovieSceneEntitySystemRunner::DiscardQueuedUpdates

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 614 · function

```
void FMovieSceneEntitySystemRunner::DiscardQueuedUpdates(FInstanceHandle Instance)
```

AST · строки 614–640

```
616 Объявляет — using namespace UE::MovieScene;
618 Цикл — for (int32 Index = UpdateQueue.Num()-1; Index >= 0; --Index)
620   Если (UpdateQueue[Index].Params.InstanceHandle == Instance)
622     Вызывает UpdateQueue.RemoveAt(Index, EAllowShrinking::No)
625 Цикл — for (int32 Index = DissectedUpdates.Num()-1; Index >= 0; --Index)
627   Если (DissectedUpdates[Index].InstanceHandle == Instance)
629     Вызывает DissectedUpdates.RemoveAt(Index, EAllowShrinking::No)
633 Цикл — for (int32 Index = CurrentInstances.Num()-1; Index >= 0; --Index)
635   Если (CurrentInstances[Index].InstanceHandle == Instance)
637     Вызывает CurrentInstances.RemoveAt(Index, EAllowShrinking::No)
```

<a id="sym-1468272"></a>

## FMovieSceneEntitySystemRunner::EnterFlushState

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 642 · function

```
void FMovieSceneEntitySystemRunner::EnterFlushState(UE::MovieScene::ERunnerFlushState EnteredFlushState)
```

AST · строки 642–648

```
645 Обновляет FlushState операцией &= с ~EnteredFlushState
647 Записывает в CurrentFlushState значение EnteredFlushState
```

<a id="sym-1468273"></a>

## FMovieSceneEntitySystemRunner::SkipFlushState

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 650 · function

```
void FMovieSceneEntitySystemRunner::SkipFlushState(UE::MovieScene::ERunnerFlushState FlushStateToSkip)
```

AST · строки 650–653

```
652 Обновляет FlushState операцией &= с ~FlushStateToSkip
```

<a id="sym-1468274"></a>

## FMovieSceneEntitySystemRunner::GameThread_ConditionalRecompile

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 655 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_ConditionalRecompile(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 655–718

```
657 Объявляет — using namespace UE::MovieScene;
659 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMovieSceneEntitySystemRunner::GameThread_ConditionalRecompile)
661 Объявляет — FInstanceRegistry* InstanceRegistry = GetInstanceRegistry();
663 Объявляет — bool bAnyRecompile = false;
666 Если (CurrentInstances.Num())
668   Перебор — for (const FQueuedUpdateParams& UpdatedInstance : CurrentInstances)
670     Если (InstanceRegistry->IsHandleValid(UpdatedInstance.InstanceHandle) && !EnumHasAnyFlags(UpdatedInstance.UpdateFlags, ERunnerUpdateFlags::Finish | ERunnerUpdateFlags::Destroy))
672       Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(UpdatedInstance.InstanceHandle);
673       Если (Instance.IsRootSequence() && Instance.ConditionalRecompile())
675         Записывает в bAnyRecompile значение true
681 Иначе
681   Цикл — for (int32 UpdateIndex = 0; UpdateIndex < UpdateQueue.Num(); ++UpdateIndex)
683     Объявляет — const FUpdateParamsAndContext& Request = UpdateQueue[UpdateIndex];
684     Если (InstanceRegistry->IsHandleValid(Request.Params.InstanceHandle) && !EnumHasAnyFlags(Request.Params.UpdateFlags, ERunnerUpdateFlags::Finish | ERunnerUpdateFlags::Destroy))
686       Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(Request.Params.InstanceHandle);
687       Если (Instance.IsRootSequence() && Instance.ConditionalRecompile())
689         Записывает в bAnyRecompile значение true
694 Если (bAnyRecompile)
696   Если (!EnumHasAnyFlags(FlushState, ERunnerFlushState::Import))
700     Если (Linker->EntityManager.ContainsComponent(FBuiltInComponentTypes::Get()->Tags.NeedsUnlink) || Linker->EntityManager.ContainsComponent(FBuiltInComponentTypes::Get()->Tags.NeedsLink))
702       Объявляет — TGuardValue<ERunnerFlushState> FlushStateGuard(CurrentFlushState, ERunnerFlushState::None);
703       Вызывает FlushOutstanding(0.0, ERunnerFlushState::Spawn | ERunnerFlushState::Instantiation)
707     Обновляет FlushState операцией |= с ERunnerFlushState::ReimportAfterCompile
711   Обновляет FlushState операцией |= с (FlushState::LoopEval & ~(ERunnerFlushState::ConditionalRecompile | ERunnerFlushState::Import))
713   Возвращает ERunnerFlushResult::ContinueAllowBudget
717 Возвращает ERunnerFlushResult::ContinueNoBudgeting
```

<a id="sym-1468275"></a>

## FMovieSceneEntitySystemRunner::GameThread_UpdateSequenceInstances

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 720 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_UpdateSequenceInstances(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 720–1009

```
722 Объявляет — using namespace UE::MovieScene;
724 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMovieSceneEntitySystemRunner::GameThread_UpdateSequenceInstances)
728 Объявляет — TGuardValue<FScopedPreAnimatedCaptureSource*> CaptureSourceGuard(FScopedPreAnimatedCaptureSource::GetCaptureSourcePtr(), nullptr);
730 Объявляет — FInstanceRegistry* InstanceRegistry = GetInstanceRegistry();
732 Если (DissectedUpdates.Num() == 0)
734   Объявляет — TArray<TRange<FFrameTime>> Dissections;
735   Объявляет — TBitArray<> UpdatedSequenceInstances;
737   Объявляет — TArray<FUpdateParamsAndContext> TempUpdateQueue;
738   Вызывает Swap(TempUpdateQueue, UpdateQueue)
740   Вызывает DissectedUpdates.Reserve(TempUpdateQueue.Num())
742   Цикл — for (int32 UpdateIndex = 0; UpdateIndex < TempUpdateQueue.Num(); ++UpdateIndex)
744     Объявляет — FUpdateParamsAndContext& Request = TempUpdateQueue[UpdateIndex];
745     Объявляет — const int32 InstanceID = Request.Params.InstanceHandle.InstanceID;
747     Если (!InstanceRegistry->IsHandleValid(Request.Params.InstanceHandle))
749       Переходит к следующей итерации — continue;
751     Иначе
751       Если (UpdatedSequenceInstances.IsValidIndex(InstanceID) && UpdatedSequenceInstances[InstanceID] == true)
754         Вызывает UpdateQueue.Add(Request)
755         Переходит к следующей итерации — continue;
759     Вызывает UpdatedSequenceInstances.PadToNum(InstanceID + 1, false)
760     Записывает в UpdatedSequenceInstances[InstanceID] значение true
764     Если (EnumHasAnyFlags(Request.Params.UpdateFlags, ERunnerUpdateFlags::Finish | ERunnerUpdateFlags::Destroy))
766       Вызывает DissectedUpdates.Add(FDissectedUpdate{ MoveTemp(Request.OnFlushed), Request.Context, Request.Params.InstanceHandle, MAX_int32, Request.Params.UpdateFlags })
767       Вызывает MarkForUpdate(Request.Params.InstanceHandle, Request.Params.UpdateFlags)
768       Переходит к следующей итерации — continue;
772     Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(Request.Params.InstanceHandle);
773     Если (!Instance.IsRootSequence())
775       Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
776       Объявляет — UMovieSceneSequence* RootSequence = SharedPlaybackState->GetRootSequence();
777       Объявляет — UMovieSceneSequence* SubSequence = SharedPlaybackState->GetSequence(Instance.GetSequenceID());
779       Вызывает ensureMsgf(Instance.IsRootSequence(), TEXT("Update request received for a non-root sequence ID 0x%08X (%s) in root-sequence %s. This is not supported."), Instance.GetSequenceID().GetInternalValue(), SubSequence ? *SubSequence->GetName() : TEXT("<nullptr>"), RootSequence ? *RootSequence->GetName() : TEXT("<nullptr>") )
784       Переходит к следующей итерации — continue;
787     Вызывает Instance.DissectContext(Request.Context, Dissections)
789     Если (Dissections.Num() != 0)
791       Если (Request.Context.GetDirection() == EPlayDirection::Backwards)
793         Вызывает Algo::Reverse(Dissections)
796       Объявляет — bool bHasJumped = Request.Context.HasJumped();
798       Цикл — for (int32 Index = 0; Index < Dissections.Num() - 1; ++Index)
801         Объявляет — ERunnerUpdateFlags Flags = Request.Params.UpdateFlags & ~ERunnerUpdateFlags::FinalDissectionMask;
803         Объявляет — FDissectedUpdate Dissection{ FSimpleDelegate(), // Never trigger the OnFlushed delegate until the final dissection FMovieSceneContext(FMovieSceneEvaluationRange(Dissections[Index], Request.Context.GetFrameRate(), Request.Context.GetDirection()), Request.Context.GetStatus()).SetHasJumped(bHasJumped), Request.Params.InstanceHandle, Index, Flags };
810         Вызывает DissectedUpdates.Add(Dissection)
813         Записывает в bHasJumped значение false
816         Если (Index == 0)
818           Вызывает MarkForUpdate(Request.Params.InstanceHandle, Flags)
823       Объявляет — FDissectedUpdate Dissection{ MoveTemp(Request.OnFlushed), FMovieSceneContext(FMovieSceneEvaluationRange(Dissections.Last(), Request.Context.GetFrameRate(), Request.Context.GetDirection()), Request.Context.GetStatus()).SetHasJumped(bHasJumped), Request.Params.InstanceHandle, MAX_int32, Request.Params.UpdateFlags };
830       Вызывает DissectedUpdates.Add(Dissection)
833       Если (Dissections.Num() == 1)
835         Вызывает MarkForUpdate(Request.Params.InstanceHandle, Request.Params.UpdateFlags)
838       Вызывает Dissections.Reset()
840     Иначе
842       Вызывает DissectedUpdates.Add(FDissectedUpdate{ MoveTemp(Request.OnFlushed), Request.Context, Request.Params.InstanceHandle, MAX_int32, Request.Params.UpdateFlags })
843       Вызывает MarkForUpdate(Request.Params.InstanceHandle, Request.Params.UpdateFlags)
847   Вызывает Algo::SortBy(DissectedUpdates, &FDissectedUpdate::Order)
849 Иначе
852   Объявляет — const int32 PredicateOrder = DissectedUpdates[0].Order;
853   Цикл — for (int32 Index = 0; Index < DissectedUpdates.Num() && DissectedUpdates[Index].Order == PredicateOrder; ++Index)
855     Объявляет — FDissectedUpdate& Update = DissectedUpdates[Index];
856     Вызывает MarkForUpdate(Update.InstanceHandle, Update.UpdateFlags)
864 Если (CurrentInstances.Num() == 0)
866   Перебор — for (const FSequenceInstance& Instance : InstanceRegistry->GetSparseInstances())
868     Вызывает MarkForUpdate(Instance.GetInstanceHandle(), ERunnerUpdateFlags::None)
872 Записывает в AccumulatedUpdateFlags значение ESequenceInstanceUpdateFlags::None
875 Перебор — for (const FQueuedUpdateParams& UpdatedInstance : CurrentInstances)
877   Если (!EnumHasAnyFlags(UpdatedInstance.UpdateFlags, ERunnerUpdateFlags::Destroy))
879     Объявляет — FSequenceInstance& SequenceInstance = InstanceRegistry->MutateInstance(UpdatedInstance.InstanceHandle);
881     Обновляет AccumulatedUpdateFlags операцией |= с SequenceInstance.GetUpdateFlags()
882     Объявляет — uint16 PlayerIndex = FPlayerIndexPlaybackCapability::GetPlayerIndex(SequenceInstance.GetSharedPlaybackState());
883     Если (PlayerIndex != (uint16)-1)
885       Вызывает IMovieScenePlayer::SetIsEvaluatingFlag(PlayerIndex, true)
888     Если (EnumHasAnyFlags(SequenceInstance.GetUpdateFlags(), ESequenceInstanceUpdateFlags::NeedsPreEvaluation))
890       Вызывает SequenceInstance.PreEvaluation()
897 Вызывает Linker->EntityManager.IncrementSystemSerial()
899 Ветка препроцессора — #if !NO_LOGGING
900   Если (LogMovieSceneECS.GetVerbosity() >= ELogVerbosity::VeryVerbose && DissectedUpdates.Num() > 0)
902     Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Executing %d dissected updates", DissectedUpdates.Num())
904     Цикл — for (int32 Index = 0; Index < DissectedUpdates.Num(); ++Index)
906       Объявляет — const FDissectedUpdate& DissectedUpdate(DissectedUpdates[Index]);
907       Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(DissectedUpdate.InstanceHandle);
908       Объявляет — const TSharedRef<FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
909       Объявляет — const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(Instance.GetSequenceID());
911       Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "[%d] Order='%ls'; Instance(%d,%d); Status='%ls'; Range=%ls; OnFlushed='%ls'; Flags='%#03x', Sequence='%ls'", Index, DissectedUpdate.Order == MAX_int32 ? TEXT("MAX") : *LexToString(DissectedUpdate.Order), DissectedUpdate.InstanceHandle.InstanceID, DissectedUpdate.InstanceHandle.InstanceSerial, *UEnum::GetValueAsString(DissectedUpdate.Context.GetStatus()), *LexToString(DissectedUpdate.Context.GetRange()), DissectedUpdate.OnFlushed.IsBound() ? TEXT("BOUND") : TEXT("unbound"), EnumToUnderlyingType(DissectedUpdate.UpdateFlags), *GetNameSafe(Sequence))
926 Если (DissectedUpdates.Num() != 0)
928   Объявляет — TGuardValue<bool> IsUpdatingSequenceGuard(bIsUpdatingSequence, true);
930   Объявляет — const int32 PredicateOrder = DissectedUpdates[0].Order;
931   Объявляет — int32 Index = 0;
932   Цикл — for (; Index < DissectedUpdates.Num() && DissectedUpdates[Index].Order == PredicateOrder; ++Index)
934     Объявляет — FDissectedUpdate& Update = DissectedUpdates[Index];
937     Если (Update.OnFlushed.IsBound())
939       Вызывает OnFlushedDelegates.Add(MoveTemp(Update.OnFlushed))
942       Обновляет AccumulatedUpdateFlags операцией |= с ESequenceInstanceUpdateFlags::NeedsPostEvaluation
945     Если (ensure(InstanceRegistry->IsHandleValid(Update.InstanceHandle)))
947       Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(Update.InstanceHandle);
949       Если (EnumHasAnyFlags(Update.UpdateFlags, ERunnerUpdateFlags::Finish))
952         Вызывает Instance.Finish()
954       Иначе
954         Если (EnumHasAnyFlags(Update.UpdateFlags, ERunnerUpdateFlags::Destroy))
956           Вызывает ensure(Instance.HasFinished())
958         Иначе
960           Вызывает Instance.Update(Update.Context)
964   Вызывает DissectedUpdates.RemoveAt(0, Index)
967 Ветка препроцессора — #if !NO_LOGGING
968   Если (LogMovieSceneECS.GetVerbosity() >= ELogVerbosity::VeryVerbose && CurrentInstances.Num() > 0)
970     Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Running evaluation for %d current instances to update", CurrentInstances.Num())
972     Цикл — for (int32 Index = 0; Index < CurrentInstances.Num(); ++Index)
974       Объявляет — const FQueuedUpdateParams& UpdateParams(CurrentInstances[Index]);
975       Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(UpdateParams.InstanceHandle);
976       Объявляет — const TSharedRef<FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
977       Объявляет — const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(Instance.GetSequenceID());
979       Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "[%d] Instance(%d,%d); Status='%ls'; Range=%ls; Flags='%#03x', Sequence='%ls'", Index, UpdateParams.InstanceHandle.InstanceID, UpdateParams.InstanceHandle.InstanceSerial, *UEnum::GetValueAsString(Instance.GetContext().GetStatus()), *LexToString(Instance.GetContext().GetRange()), EnumToUnderlyingType(UpdateParams.UpdateFlags), *GetNameSafe(Sequence))
991 Ветка препроцессора — #if DO_GUARD_SLOW
994   Объявляет — TBitArray<> VisitedBits;
995   Вызывает VisitedBits.Reserve(InstanceRegistry->GetSparseInstances().GetMaxIndex())
996   Перебор — for (const FQueuedUpdateParams& Update : CurrentInstances)
998     Объявляет — const int32 Index = Update.InstanceHandle.InstanceID;
1000     Вызывает checkf(!VisitedBits.IsValidIndex(Index) || VisitedBits[Index] == false, TEXT("Multiple updates exist for the same sequence instance. This indicates a bookkeeping error with the CurrentInstances array."))
1002     Вызывает VisitedBits.PadToNum(Index + 1, false)
1003     Записывает в VisitedBits[Index] значение true
1008 Возвращает ERunnerFlushResult::ContinueAllowBudget
```

<a id="sym-1468276"></a>

## FMovieSceneEntitySystemRunner::GameThread_ReimportSequenceInstances

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1011 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_ReimportSequenceInstances(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1011–1063

```
1013 Объявляет — using namespace UE::MovieScene;
1018 Объявляет — TGuardValue<bool> IsUpdatingSequenceGuard(bIsUpdatingSequence, true);
1020 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
1024 Вызывает Linker->EntityManager.IncrementSystemSerial()
1027 Объявляет — TArray<FQueuedUpdateParams> CurrentInstancesCopy(MoveTemp(CurrentInstances));
1028 Вызывает CurrentInstances.Reset(CurrentInstancesCopy.Num())
1030 Перебор — for (const FQueuedUpdateParams& UpdatedInstance : CurrentInstancesCopy)
1032   Если (!InstanceRegistry->IsHandleValid(UpdatedInstance.InstanceHandle))
1034     Переходит к следующей итерации — continue;
1037   Если (EnumHasAnyFlags(UpdatedInstance.UpdateFlags, ERunnerUpdateFlags::Destroy | ERunnerUpdateFlags::Finish))
1039     Объявляет — FSequenceInstance& SequenceInstance = InstanceRegistry->MutateInstance(UpdatedInstance.InstanceHandle);
1041     Если (!SequenceInstance.HasFinished())
1043       Вызывает SequenceInstance.Finish()
1047     Вызывает CurrentInstances.Add(UpdatedInstance)
1049   Иначе
1051     Объявляет — FSequenceInstance& SequenceInstance = InstanceRegistry->MutateInstance(UpdatedInstance.InstanceHandle);
1053     Если (SequenceInstance.IsRootSequence())
1056       Вызывает CurrentInstances.Add(UpdatedInstance)
1057       Вызывает SequenceInstance.Update(SequenceInstance.GetContext())
1062 Возвращает ERunnerFlushResult::ContinueAllowBudget
```

<a id="sym-1468277"></a>

## FMovieSceneEntitySystemRunner::GameThread_SpawnPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1065 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_SpawnPhase(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1065–1130

```
1067 Объявляет — using namespace UE::MovieScene;
1069 Вызывает check(GameThread == ENamedThreads::GameThread || GameThread == ENamedThreads::GameThread_Local)
1072 Записывает в CurrentPhase значение ESystemPhase::Spawn
1074 Объявляет — FInstanceRegistry* InstanceRegistry = GetInstanceRegistry();
1076 Объявляет — const bool bInstantiationDirty = Linker->HasStructureChangedSinceLastRun() || InstanceRegistry->HasInvalidatedBindings();
1078 Объявляет — FGraphEventArray AllTasks;
1080 Вызывает Linker->AutoLinkRelevantSystems()
1085 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_SpawnPhase)
1086 Если (bInstantiationDirty)
1089   Записывает в bCanQueueEventTriggers значение true
1091   Вызывает Linker->EntityManager.UpdateThreadingModel()
1092   Вызывает Linker->SystemGraph.ExecutePhase(ESystemPhase::Spawn, Linker, AllTasks)
1094   Записывает в bCanQueueEventTriggers значение false
1098   Если (EventTriggers.IsBound())
1100     Вызывает EventTriggers.Broadcast()
1101     Вызывает EventTriggers.Clear()
1106 Если (AllTasks.Num() != 0)
1108   Объявляет — FGraphEventRef SpawnEvent = TGraphTask<FNullGraphTask>::CreateTask(&AllTasks, ENamedThreads::GameThread) .ConstructAndDispatchWhenReady(TStatId(), GameThread);
1111   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(SpawnEvent, ENamedThreads::GameThread_Local)
1116 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_PostSpawnEvent)
1117 Вызывает Linker->Events.PostSpawnEvent.Broadcast(Linker)
1123 Объявляет — const bool bAnyPending = Linker->EntityManager.ContainsAnyComponent(FBuiltInComponentTypes::Get()->RequiresInstantiationMask) || InstanceRegistry->HasInvalidatedBindings();
1124 Если (bInstantiationDirty == false && bAnyPending == false)
1126   Вызывает SkipFlushState(ERunnerFlushState::Instantiation)
1129 Возвращает ERunnerFlushResult::ContinueAllowBudget
```

<a id="sym-1468278"></a>

## FMovieSceneEntitySystemRunner::GameThread_InstantiationPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1132 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_InstantiationPhase(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1132–1157

```
1134 Объявляет — using namespace UE::MovieScene;
1136 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_InstantiationPhase)
1138 Вызывает check(GameThread == ENamedThreads::GameThread || GameThread == ENamedThreads::GameThread_Local)
1140 Записывает в CurrentPhase значение ESystemPhase::Instantiation
1142 Вызывает Linker->EntityManager.UpdateThreadingModel()
1144 Объявляет — FGraphEventArray AllTasks;
1145 Вызывает Linker->SystemGraph.ExecutePhase(ESystemPhase::Instantiation, Linker, AllTasks)
1148 Если (AllTasks.Num() != 0)
1150   Объявляет — FGraphEventRef InstantiationEvent = TGraphTask<FNullGraphTask>::CreateTask(&AllTasks, ENamedThreads::GameThread) .ConstructAndDispatchWhenReady(TStatId(), GameThread);
1153   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(InstantiationEvent, ENamedThreads::GameThread_Local)
1156 Возвращает GameThread_PostInstantiation(Linker)
```

<a id="sym-1468279"></a>

## FMovieSceneEntitySystemRunner::GameThread_PostInstantiation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1159 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_PostInstantiation(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1159–1194

```
1161 Объявляет — using namespace UE::MovieScene;
1163 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_PostInstantiation)
1165 Вызывает check(GameThread == ENamedThreads::GameThread || GameThread == ENamedThreads::GameThread_Local)
1167 Вызывает Linker->PostInstantation()
1169 Объявляет — FEntityManager& EntityManager = Linker->EntityManager;
1170 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
1173 Объявляет — FRemoveMultipleMutation Mutation;
1174 Записывает в Mutation.MaskToRemove значение BuiltInComponentTypes->RequiresInstantiationMask
1177 Вызывает Mutation.MaskToRemove.BitwiseNOT()
1179 Объявляет — FEntityComponentFilter Filter = FEntityComponentFilter().Any(BuiltInComponentTypes->RequiresInstantiationMask);
1180 Вызывает EntityManager.MutateAll(Filter, Mutation)
1183 Вызывает EntityManager.FreeEntities(FEntityComponentFilter().All({ BuiltInComponentTypes->Tags.NeedsUnlink }))
1185 Вызывает Linker->AutoUnlinkIrrelevantSystems()
1187 Вызывает EntityManager.Compact()
1189 Если (FEntitySystemScheduler::IsCustomSchedulingEnabled())
1191   Вызывает Linker->SystemGraph.ReconstructTaskSchedule(&Linker->EntityManager)
1193 Возвращает ERunnerFlushResult::ContinueAllowBudget
```

<a id="sym-1468280"></a>

## FMovieSceneEntitySystemRunner::GameThread_EvaluationPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1196 · function

```
UE::MovieScene::ERunnerFlushResult FMovieSceneEntitySystemRunner::GameThread_EvaluationPhase(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1196–1240

```
1198 Объявляет — using namespace UE::MovieScene;
1200 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_EvaluationPhase)
1202 Записывает в CurrentPhase значение ESystemPhase::Evaluation
1207 Вызывает Linker->EntityManager.LockDown()
1209 Вызывает checkf(!Linker->EntityManager.ContainsComponent(FBuiltInComponentTypes::Get()->Tags.NeedsUnlink), TEXT("Stale entities remain in the entity manager during evaluation - these should have been destroyed during the instantiation phase. Did it run?"))
1211 Вызывает Linker->EntityManager.UpdateThreadingModel()
1213 Если (FEntitySystemScheduler::IsCustomSchedulingEnabled())
1215   Вызывает Linker->SystemGraph.ScheduleTasks(&Linker->EntityManager)
1218 Объявляет — FGraphEventArray AllTasks;
1219 Вызывает Linker->SystemGraph.ExecutePhase(ESystemPhase::Evaluation, Linker, AllTasks)
1221 Если (AllTasks.Num() != 0)
1223   Объявляет — FGraphEventRef EvaluationEvent = TGraphTask<FNullGraphTask>::CreateTask(&AllTasks, ENamedThreads::GameThread) .ConstructAndDispatchWhenReady(TStatId(), GameThread);
1226   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(EvaluationEvent, ENamedThreads::GameThread_Local)
1229 Вызывает Linker->EntityManager.ReleaseLockDown()
1231 Если ( !EnumHasAnyFlags(AccumulatedUpdateFlags, ESequenceInstanceUpdateFlags::HasLegacyTemplates) && Linker->SystemGraph.NumInPhase(ESystemPhase::Finalization) == 0 && !EventTriggers.IsBound())
1236   Вызывает SkipFlushState(ERunnerFlushState::Finalization | ERunnerFlushState::EventTriggers)
1239 Возвращает ERunnerFlushResult::ContinueAllowBudget
```

<a id="sym-1468281"></a>

## FMovieSceneEntitySystemRunner::GameThread_EvaluationFinalizationPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1242 · function

```
void FMovieSceneEntitySystemRunner::GameThread_EvaluationFinalizationPhase(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1242–1285

```
1244 Объявляет — using namespace UE::MovieScene;
1246 Вызывает check(GameThread == ENamedThreads::GameThread || GameThread == ENamedThreads::GameThread_Local)
1248 Записывает в CurrentPhase значение ESystemPhase::Finalization
1252 Записывает в bCanQueueEventTriggers значение true
1254 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_FinalizationPhase)
1256 Объявляет — FInstanceRegistry* InstanceRegistry = GetInstanceRegistry();
1259 Объявляет — TArray<FQueuedUpdateParams> CurrentInstancesCopy(CurrentInstances);
1260 Перебор — for (const FQueuedUpdateParams& UpdateParams : CurrentInstancesCopy)
1262   Если (InstanceRegistry->IsHandleValid(UpdateParams.InstanceHandle))
1264     Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(UpdateParams.InstanceHandle);
1265     Если (Instance.IsRootSequence())
1267       Вызывает Instance.RunLegacyTrackTemplates()
1272 Вызывает Linker->EntityManager.UpdateThreadingModel()
1274 Объявляет — FGraphEventArray Tasks;
1275 Вызывает Linker->SystemGraph.ExecutePhase(ESystemPhase::Finalization, Linker, Tasks)
1276 Вызывает checkf(Tasks.Num() == 0, TEXT("Cannot dispatch new tasks during finalization"))
1278 Записывает в bCanQueueEventTriggers значение false
1280 Если (!EventTriggers.IsBound())
1283   Вызывает SkipFlushState(ERunnerFlushState::EventTriggers)
```

<a id="sym-1468282"></a>

## FMovieSceneEntitySystemRunner::GameThread_EventTriggerPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1287 · function

```
void FMovieSceneEntitySystemRunner::GameThread_EventTriggerPhase(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1287–1305

```
1289 Объявляет — using namespace UE::MovieScene;
1292 Если (EventTriggers.IsBound())
1295   Объявляет — FMovieSceneEntitySystemEvaluationReentrancyWindow Window(this, Linker);
1298   Объявляет — FMovieSceneEntitySystemEventTriggers TmpEventTriggers;
1300   Вызывает Swap(TmpEventTriggers, EventTriggers)
1301   Вызывает EventTriggers.Clear()
1303   Вызывает TmpEventTriggers.Broadcast()
```

<a id="sym-1468283"></a>

## FMovieSceneEntitySystemRunner::GameThread_PostEvaluationPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1307 · function

```
void FMovieSceneEntitySystemRunner::GameThread_PostEvaluationPhase(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 1307–1408

```
1309 Объявляет — using namespace UE::MovieScene;
1311 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_PostEvaluationPhase)
1326 Объявляет — TArray<FQueuedUpdateParams> TmpCurrentInstances;
1327 Объявляет — TArray<FUpdateParamsAndContext> TmpUpdateQueue;
1328 Объявляет — TArray<FDissectedUpdate> TmpDissectedUpdates;
1329 Объявляет — TArray<FInstanceHandle> TmpDestroyInstances;
1330 Объявляет — TArray<FSimpleDelegate> TmpOnFlushedDelegates;
1332 Вызывает Swap(UpdateQueue, TmpUpdateQueue)
1333 Вызывает Swap(DissectedUpdates, TmpDissectedUpdates)
1334 Вызывает Swap(CurrentInstances, TmpCurrentInstances)
1335 Вызывает Swap(OnFlushedDelegates, TmpOnFlushedDelegates)
1337 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
1340 Объявляет — FMovieSceneEntitySystemEvaluationReentrancyWindow Window(this, Linker);
1342 Перебор — for (const FQueuedUpdateParams& UpdateParams : TmpCurrentInstances)
1346   Если (InstanceRegistry->IsHandleValid(UpdateParams.InstanceHandle))
1348     Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(UpdateParams.InstanceHandle);
1350     Вызывает Instance.Ledger.UnlinkOneShots(Linker)
1351     Объявляет — uint16 PlayerIndex = FPlayerIndexPlaybackCapability::GetPlayerIndex(Instance.GetSharedPlaybackState());
1352     Если (PlayerIndex != (uint16)-1)
1354       Вызывает IMovieScenePlayer::SetIsEvaluatingFlag(PlayerIndex, false)
1357     Если (EnumHasAnyFlags(Instance.GetUpdateFlags(), ESequenceInstanceUpdateFlags::NeedsPostEvaluation))
1359       Вызывает Instance.PostEvaluation()
1362     Если (EnumHasAnyFlags(UpdateParams.UpdateFlags, ERunnerUpdateFlags::Destroy))
1364       Вызывает TmpDestroyInstances.Add(UpdateParams.InstanceHandle)
1369 Перебор — for (const FSimpleDelegate& OnFlushed : TmpOnFlushedDelegates)
1371   Вызывает OnFlushed.Execute()
1376 Перебор — for (FInstanceHandle Handle : TmpDestroyInstances)
1378   Если (InstanceRegistry->IsHandleValid(Handle))
1380     Вызывает InstanceRegistry->DestroyInstance(Handle)
1385 Вызывает Swap(TmpUpdateQueue, UpdateQueue)
1388 Если (TmpUpdateQueue.Num() > 0)
1390   Вызывает UpdateQueue.Append(TmpUpdateQueue)
1394 Вызывает Swap(TmpDissectedUpdates, DissectedUpdates)
1395 Если (TmpDissectedUpdates.Num() > 0)
1397   Вызывает DissectedUpdates.Append(TmpDissectedUpdates)
1404 Если (UpdateQueue.Num() > 0 || DissectedUpdates.Num() > 0)
1406   Записывает в FlushState значение FlushState::LoopEval
```

<a id="sym-1468284"></a>

## FMovieSceneEntitySystemRunner::MarkForUpdate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1410 · function

```
void FMovieSceneEntitySystemRunner::MarkForUpdate(FInstanceHandle InInstanceHandle,UE::MovieScene::ERunnerUpdateFlags UpdateFlags)
```

AST · строки 1410–1431

```
1412 Объявляет — using namespace UE::MovieScene;
1417 Если (bIsUpdatingSequence && EnumHasAnyFlags(UpdateFlags, ERunnerUpdateFlags::Finish | ERunnerUpdateFlags::Destroy))
1419   Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
1420   Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
1421   Объявляет — FSequenceInstance& SequenceInstance = InstanceRegistry->MutateInstance(InInstanceHandle);
1424   Если (!SequenceInstance.HasFinished())
1426     Вызывает SequenceInstance.Finish()
1430 Вызывает CurrentInstances.Add(FQueuedUpdateParams{ InInstanceHandle, UpdateFlags })
```

<a id="sym-1468285"></a>

## FMovieSceneEntitySystemRunner::GetQueuedEventTriggers

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1433 · function

```
FMovieSceneEntitySystemEventTriggers & FMovieSceneEntitySystemRunner::GetQueuedEventTriggers()
```

Границы Ctags · строки 1433–1437

```
1435 Вызывает checkf(bCanQueueEventTriggers, TEXT("Can't queue event triggers at this point in the update loop."))
1436 Возвращает EventTriggers
```

<a id="sym-1468286"></a>

## FMovieSceneEntitySystemRunner::FlushSingleEvaluationPhase

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemRunner.cpp, строка 1439 · function

```
bool FMovieSceneEntitySystemRunner::FlushSingleEvaluationPhase()
```

AST · строки 1439–1478

```
1441 Объявляет — using namespace UE::MovieScene;
1443 Если (!ensureMsgf( !IsCurrentlyEvaluating() && CurrentPhase == ESystemPhase::None, TEXT("Can't run nested flush phase while the runner is evaluating and no re-entrancy window is open")))
1447   Возвращает false
1450 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
1451 Если (!ensureMsgf(Linker, TEXT("Runner doesn't have a valid linker")))
1453   Возвращает false
1456 Объявляет — TGuardValue<ESystemPhase> PhaseGuard(CurrentPhase, ESystemPhase::Evaluation);
1458 Вызывает Linker->EntityManager.LockDown()
1460 Вызывает Linker->EntityManager.UpdateThreadingModel()
1462 Если (FEntitySystemScheduler::IsCustomSchedulingEnabled())
1464   Вызывает Linker->SystemGraph.ScheduleTasks(&Linker->EntityManager)
1467 Объявляет — FGraphEventArray AllTasks;
1468 Вызывает Linker->SystemGraph.ExecutePhase(ESystemPhase::Evaluation, Linker, AllTasks)
1470 Если (AllTasks.Num() != 0)
1472   Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(AllTasks, ENamedThreads::GameThread_Local)
1475 Вызывает Linker->EntityManager.ReleaseLockDown()
1477 Возвращает true
```

<a id="sym-1468287"></a>

## UE::MovieScene::InputMatchesAll

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 16 · function

```
bool UE::MovieScene::InputMatchesAll(const FComponentMask & Input,const FComponentMask & Mask)
```

AST · строки 16–21

```
18 Объявляет — FComponentMask Temp = Mask;
19 Вызывает Temp.CombineWithBitwiseAND(Input, EBitwiseOperatorFlags::MaintainSize)
20 Возвращает Temp == Mask
```

<a id="sym-1468288"></a>

## UE::MovieScene::InputMatchesAny

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 26 · function

```
bool UE::MovieScene::InputMatchesAny(const FComponentMask & Input,const FComponentMask & Mask)
```

AST · строки 26–31

```
28 Объявляет — FComponentMask Temp = Mask;
29 Вызывает Temp.CombineWithBitwiseAND(Input, EBitwiseOperatorFlags::MaintainSize)
30 Возвращает Temp.Find(true) != INDEX_NONE
```

<a id="sym-1468289"></a>

## UE::MovieScene::InputMatchesOne

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 36 · function

```
bool UE::MovieScene::InputMatchesOne(const FComponentMask & Input,const FComponentMask & Mask)
```

AST · строки 36–41

```
38 Объявляет — FComponentMask Temp = Mask;
39 Вызывает Temp.CombineWithBitwiseAND(Input, EBitwiseOperatorFlags::MaintainSize)
40 Возвращает Temp.NumComponents() == 1
```

<a id="sym-1468290"></a>

## UE::MovieScene::FEntityComponentFilter::Match

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 43 · function

```
bool UE::MovieScene::FEntityComponentFilter::Match(const FComponentMask & Input) const
```

AST · строки 43–84

```
45 Если (AllMask.Num() > 0 && !InputMatchesAll(Input, AllMask))
47   Возвращает false
50 Если (NoneMask.Num() > 0 && InputMatchesAny(Input, NoneMask))
52   Возвращает false
55 Перебор — for (const FComplexMask& ComplexMask : ComplexMasks)
57   Объявляет — bool bSuccess = false;
59   Если (EnumHasAnyFlags(ComplexMask.Mode, EComplexFilterMode::OneOf))
61     Записывает в bSuccess значение InputMatchesOne(Input, ComplexMask.Mask)
63   Иначе
63     Если (EnumHasAnyFlags(ComplexMask.Mode, EComplexFilterMode::OneOrMoreOf))
65       Записывает в bSuccess значение InputMatchesAny(Input, ComplexMask.Mask)
67     Иначе
67       Если (EnumHasAnyFlags(ComplexMask.Mode, EComplexFilterMode::AllOf))
69         Записывает в bSuccess значение InputMatchesAll(Input, ComplexMask.Mask)
72   Если (EnumHasAnyFlags(ComplexMask.Mode, EComplexFilterMode::Negate))
74     Записывает в bSuccess значение !bSuccess
77   Если (!bSuccess)
79     Возвращает false
83 Возвращает true
```

<a id="sym-1468291"></a>

## UE::MovieScene::FEntityComponentFilter::IsValid

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 86 · function

```
bool UE::MovieScene::FEntityComponentFilter::IsValid() const
```

AST · строки 86–106

```
88 Если (AllMask.Find(true) != INDEX_NONE)
90   Возвращает true
92 Если (NoneMask.Find(true) != INDEX_NONE)
94   Возвращает true
97 Перебор — for (const FComplexMask& ComplexMask : ComplexMasks)
99   Если (ComplexMask.Mask.Find(true) != INDEX_NONE)
101     Возвращает true
105 Возвращает false
```

<a id="sym-1468292"></a>

## UE::MovieScene::FEntityAllocationWriteContext::FEntityAllocationWriteContext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 108 · function

```
UE::MovieScene::FEntityAllocationWriteContext::FEntityAllocationWriteContext(const FEntityManager & EntityManager)
```

AST · строки 108–110

```
109 Инициализирует — : SystemSerial(EntityManager.GetSystemSerial())
110 Пустое тело функции.
```

<a id="sym-1468293"></a>

## UE::MovieScene::FEntityAllocation::ReadComponentsErased

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 112 · function

```
FComponentReader UE::MovieScene::FEntityAllocation::ReadComponentsErased(FComponentTypeID ComponentType) const
```

AST · строки 112–116

```
114 Объявляет — const FComponentHeader& Header = GetComponentHeaderChecked(ComponentType);
115 Возвращает FComponentReader(&Header, LockMode)
```

<a id="sym-1468294"></a>

## UE::MovieScene::FEntityAllocation::WriteComponentsErased

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 118 · function

```
FComponentWriter UE::MovieScene::FEntityAllocation::WriteComponentsErased(FComponentTypeID ComponentType,FEntityAllocationWriteContext InWriteContext) const
```

AST · строки 118–122

```
120 Объявляет — const FComponentHeader& Header = GetComponentHeaderChecked(ComponentType);
121 Возвращает FComponentWriter(&Header, LockMode, InWriteContext)
```

<a id="sym-1468295"></a>

## UE::MovieScene::FEntityAllocation::TryReadComponentsErased

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 124 · function

```
FOptionalComponentReader UE::MovieScene::FEntityAllocation::TryReadComponentsErased(FComponentTypeID ComponentType) const
```

AST · строки 124–132

```
126 Если (const FComponentHeader* Header = FindComponentHeader(ComponentType))
128   Возвращает FOptionalComponentReader(Header, LockMode)
131 Возвращает FOptionalComponentReader()
```

<a id="sym-1468296"></a>

## UE::MovieScene::FEntityAllocation::TryWriteComponentsErased

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 134 · function

```
FOptionalComponentWriter UE::MovieScene::FEntityAllocation::TryWriteComponentsErased(FComponentTypeID ComponentType,FEntityAllocationWriteContext InWriteContext) const
```

AST · строки 134–142

```
136 Если (const FComponentHeader* Header = FindComponentHeader(ComponentType))
138   Возвращает FOptionalComponentWriter(Header, LockMode, InWriteContext)
141 Возвращает FOptionalComponentWriter()
```

<a id="sym-1468297"></a>

## UE::MovieScene::FEntityAllocationProxy::GetAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 144 · function

```
const FEntityAllocation * UE::MovieScene::FEntityAllocationProxy::GetAllocation() const
```

Возвращает результат индексирования Manager->EntityAllocations значением AllocationIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Manager->EntityAllocations.

AST · строки 144–147

```
146 Возвращает Manager->EntityAllocations[AllocationIndex]
```

<a id="sym-1468298"></a>

## UE::MovieScene::FEntityAllocationProxy::GetAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 149 · function

```
FEntityAllocation * UE::MovieScene::FEntityAllocationProxy::GetAllocation()
```

Возвращает результат индексирования Manager->EntityAllocations значением AllocationIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Manager->EntityAllocations.

AST · строки 149–152

```
151 Возвращает Manager->EntityAllocations[AllocationIndex]
```

<a id="sym-1468299"></a>

## UE::MovieScene::FEntityAllocationProxy::GetAllocationType

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 154 · function

```
const FComponentMask & UE::MovieScene::FEntityAllocationProxy::GetAllocationType() const
```

Возвращает результат индексирования Manager->EntityAllocationMasks значением AllocationIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Manager->EntityAllocationMasks.

Границы Ctags · строки 154–157

```
156 Возвращает Manager->EntityAllocationMasks[AllocationIndex]
```

<a id="sym-1468300"></a>

## UE::MovieScene::FComponentHeader::~FComponentHeader

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntitySystemTypes.cpp, строка 160 · function

```
UE::MovieScene::FComponentHeader::~FComponentHeader()
```

AST · строки 160–168

```
164 Если (DebugComponents)
166   Операция — delete[] DebugComponents
```

<a id="sym-1468301"></a>

## UE::MovieScene::FGatherTimes::Run

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 25 · function

```
void UE::MovieScene::FGatherTimes::Run(FEntityAllocationWriteContext WriteContext) const
```

Передаёт управление Run без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Run()
```

<a id="sym-1468302"></a>

## UE::MovieScene::FGatherTimes::Run

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 29 · function

```
void UE::MovieScene::FGatherTimes::Run() const
```

AST · строки 29–43

```
31 Вызывает EvaluatedTimes->SetNum(InstanceRegistry->GetSparseInstances().GetMaxIndex())
32 Цикл — for (auto It = InstanceRegistry->GetSparseInstances().CreateConstIterator(); It; ++It)
34   Объявляет — const FMovieSceneContext& Context = It->GetContext();
36   Объявляет — FEvaluatedTime EvaluatedTime;
37   Записывает в EvaluatedTime.FrameTime значение Context.GetTime()
38   Записывает в EvaluatedTime.FrameRate значение Context.GetFrameRate()
39   Записывает в EvaluatedTime.Seconds значение EvaluatedTime.FrameRate.AsSeconds(EvaluatedTime.FrameTime)
41   Записывает в (*EvaluatedTimes)[It.GetIndex()] значение EvaluatedTime
```

<a id="sym-1468303"></a>

## UE::MovieScene::FAssignEvalTimesTask::FAssignEvalTimesTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 50 · function

```
UE::MovieScene::FAssignEvalTimesTask::FAssignEvalTimesTask(const TArray<FEvaluatedTime,TInlineAllocator<16>> * InEvaluatedTimes)
```

AST · строки 50–52

```
51 Инициализирует — : EvaluatedTimes(InEvaluatedTimes)
52 Пустое тело функции.
```

<a id="sym-1468304"></a>

## UE::MovieScene::FAssignEvalTimesTask::ForEachEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 54 · function

```
void UE::MovieScene::FAssignEvalTimesTask::ForEachEntity(FInstanceHandle InstanceHandle,FFrameTime & EvalTime) const
```

AST · строки 54–57

```
56 Записывает в EvalTime значение (*EvaluatedTimes)[InstanceHandle.InstanceID].FrameTime
```

<a id="sym-1468305"></a>

## UE::MovieScene::FAssignEvalSecondsTask::FAssignEvalSecondsTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 64 · function

```
UE::MovieScene::FAssignEvalSecondsTask::FAssignEvalSecondsTask(const TArray<FEvaluatedTime,TInlineAllocator<16>> * InEvaluatedTimes)
```

AST · строки 64–66

```
65 Инициализирует — : EvaluatedTimes(InEvaluatedTimes)
66 Пустое тело функции.
```

<a id="sym-1468306"></a>

## UE::MovieScene::FAssignEvalSecondsTask::ForEachEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 68 · function

```
void UE::MovieScene::FAssignEvalSecondsTask::ForEachEntity(FInstanceHandle InstanceHandle,double & EvalSeconds) const
```

AST · строки 68–71

```
70 Записывает в EvalSeconds значение (*EvaluatedTimes)[InstanceHandle.InstanceID].Seconds
```

<a id="sym-1468307"></a>

## UE::MovieScene::FAssignTimeWarpedEvalTimesTask::FAssignTimeWarpedEvalTimesTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 79 · function

```
UE::MovieScene::FAssignTimeWarpedEvalTimesTask::FAssignTimeWarpedEvalTimesTask(const TArray<FEvaluatedTime,TInlineAllocator<16>> * InEvaluatedTimes)
```

AST · строки 79–81

```
80 Инициализирует — : EvaluatedTimes(InEvaluatedTimes)
81 Пустое тело функции.
```

<a id="sym-1468308"></a>

## UE::MovieScene::FAssignTimeWarpedEvalTimesTask::ForEachEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 83 · function

```
void UE::MovieScene::FAssignTimeWarpedEvalTimesTask::ForEachEntity(FInstanceHandle InstanceHandle,UMovieSceneTimeWarpGetter * TimeWarp,FFrameTime & EvalTime) const
```

AST · строки 83–87

```
85 Объявляет — FFrameTime UnwarpedEvalTime = (*EvaluatedTimes)[InstanceHandle.InstanceID].FrameTime;
86 Записывает в EvalTime значение TimeWarp->RemapTime(UnwarpedEvalTime)
```

<a id="sym-1468309"></a>

## UE::MovieScene::FAssignTimeWarpedEvalSecondsTask::FAssignTimeWarpedEvalSecondsTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 94 · function

```
UE::MovieScene::FAssignTimeWarpedEvalSecondsTask::FAssignTimeWarpedEvalSecondsTask(const TArray<FEvaluatedTime,TInlineAllocator<16>> * InEvaluatedTimes)
```

AST · строки 94–96

```
95 Инициализирует — : EvaluatedTimes(InEvaluatedTimes)
96 Пустое тело функции.
```

<a id="sym-1468310"></a>

## UE::MovieScene::FAssignTimeWarpedEvalSecondsTask::ForEachEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 98 · function

```
void UE::MovieScene::FAssignTimeWarpedEvalSecondsTask::ForEachEntity(FInstanceHandle InstanceHandle,UMovieSceneTimeWarpGetter * TimeWarp,double & EvalSeconds) const
```

AST · строки 98–104

```
100 Объявляет — const FEvaluatedTime EvaluatedTime = (*EvaluatedTimes)[InstanceHandle.InstanceID];
101 Объявляет — const FFrameTime EvalTime = TimeWarp->RemapTime(EvaluatedTime.FrameTime);
103 Записывает в EvalSeconds значение EvaluatedTime.FrameRate.AsSeconds(EvalTime)
```

<a id="sym-1468311"></a>

## UMovieSceneEvalTimeSystem::UMovieSceneEvalTimeSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 109 · function

```
UMovieSceneEvalTimeSystem::UMovieSceneEvalTimeSystem(const FObjectInitializer & ObjInit)
```

AST · строки 109–126

```
110 Инициализирует — : Super(ObjInit)
112 Объявляет — using namespace UE::MovieScene;
114 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
116 Записывает в SystemCategories значение EEntitySystemCategory::Core
117 Вызывает RelevantFilter.Any({ BuiltInComponents->EvalTime, BuiltInComponents->EvalSeconds })
119 Записывает в Phase значение ESystemPhase::Scheduling
121 Если (HasAnyFlags(RF_ClassDefaultObject))
123   Вызывает DefineComponentProducer(GetClass(), BuiltInComponents->EvalTime)
124   Вызывает DefineComponentProducer(GetClass(), BuiltInComponents->EvalSeconds)
```

<a id="sym-1468312"></a>

## UMovieSceneEvalTimeSystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 128 · function

```
bool UMovieSceneEvalTimeSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

Возвращает результат InLinker->EntityManager.Contains с аргументами RelevantFilter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает InLinker->EntityManager.Contains(RelevantFilter)
```

<a id="sym-1468313"></a>

## UMovieSceneEvalTimeSystem::OnSchedulePersistentTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 133 · function

```
void UMovieSceneEvalTimeSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 133–179

```
135 Объявляет — using namespace UE::MovieScene;
137 Объявляет — FTaskID GatherTask = TaskScheduler->AddTask<FGatherTimes>( FTaskParams(TEXT("Gather Evaluation Times"), GET_STATID(MovieSceneEval_GatherEvalTimes)), Linker->GetInstanceRegistry(), &EvaluatedTimes );
143 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
145 Объявляет — FTaskID WriteTask1 = FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Write(BuiltInComponents->EvalTime) .FilterNone({ BuiltInComponents->Tags.FixedTime, BuiltInComponents->TimeWarp }) .SetStat(GET_STATID(MovieSceneEval_AssignEvalTimes)) .Fork_PerEntity<FAssignEvalTimesTask>(&Linker->EntityManager, TaskScheduler, &EvaluatedTimes);
152 Объявляет — FTaskID WriteTask2 = FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Write(BuiltInComponents->EvalSeconds) .FilterNone({ BuiltInComponents->Tags.FixedTime, BuiltInComponents->TimeWarp }) .SetStat(GET_STATID(MovieSceneEval_AssignEvalTimes)) .Fork_PerEntity<FAssignEvalSecondsTask>(&Linker->EntityManager, TaskScheduler, &EvaluatedTimes);
159 Объявляет — FTaskID WriteTask3 = FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->TimeWarp) .Write(BuiltInComponents->EvalTime) .FilterNone({ BuiltInComponents->Tags.FixedTime }) .SetStat(GET_STATID(MovieSceneEval_AssignEvalTimes)) .Fork_PerEntity<FAssignTimeWarpedEvalTimesTask>(&Linker->EntityManager, TaskScheduler, &EvaluatedTimes);
167 Объявляет — FTaskID WriteTask4 = FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->TimeWarp) .Write(BuiltInComponents->EvalSeconds) .FilterNone({ BuiltInComponents->Tags.FixedTime }) .SetStat(GET_STATID(MovieSceneEval_AssignEvalTimes)) .Fork_PerEntity<FAssignTimeWarpedEvalSecondsTask>(&Linker->EntityManager, TaskScheduler, &EvaluatedTimes);
175 Вызывает TaskScheduler->AddPrerequisite(GatherTask, WriteTask1)
176 Вызывает TaskScheduler->AddPrerequisite(GatherTask, WriteTask2)
177 Вызывает TaskScheduler->AddPrerequisite(GatherTask, WriteTask3)
178 Вызывает TaskScheduler->AddPrerequisite(GatherTask, WriteTask4)
```

<a id="sym-1468314"></a>

## UMovieSceneEvalTimeSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvalTimeSystem.cpp, строка 181 · function

```
void UMovieSceneEvalTimeSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 181–211

```
183 Объявляет — using namespace UE::MovieScene;
185 Объявляет — FSystemTaskPrerequisites EvalPrereqs;
186 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
188 Объявляет — FGraphEventRef GatherEvalTimesEvent = TEntityTaskComponents<>() .SetStat(GET_STATID(MovieSceneEval_GatherEvalTimes)) .Dispatch<FGatherTimes>(&Linker->EntityManager, InPrerequisites, nullptr, Linker->GetInstanceRegistry(), &EvaluatedTimes);
192 Если (GatherEvalTimesEvent)
194   Вызывает EvalPrereqs.AddComponentTask(BuiltInComponents->EvalTime, GatherEvalTimesEvent)
195   Вызывает EvalPrereqs.AddComponentTask(BuiltInComponents->EvalSeconds, GatherEvalTimesEvent)
198 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Write(BuiltInComponents->EvalTime) .FilterNone({ FBuiltInComponentTypes::Get()->Tags.FixedTime }) .SetStat(GET_STATID(MovieSceneEval_AssignEvalTimes)) .Dispatch_PerEntity<FAssignEvalTimesTask>(&Linker->EntityManager, EvalPrereqs, &Subsequents, &EvaluatedTimes)
205 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Write(BuiltInComponents->EvalSeconds) .FilterNone({ FBuiltInComponentTypes::Get()->Tags.FixedTime }) .SetStat(GET_STATID(MovieSceneEval_AssignEvalTimes)) .Dispatch_PerEntity<FAssignEvalSecondsTask>(&Linker->EntityManager, EvalPrereqs, &Subsequents, &EvaluatedTimes)
```

<a id="sym-1468315"></a>

## UE::MovieScene::FEvaluationHookUpdater::FEvaluationHookUpdater

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 29 · function

```
UE::MovieScene::FEvaluationHookUpdater::FEvaluationHookUpdater(UMovieSceneEvaluationHookSystem * InHookSystem,FInstanceRegistry * InInstanceRegistry)
```

AST · строки 29–31

```
30 Инициализирует — : HookSystem(InHookSystem), InstanceRegistry(InInstanceRegistry)
31 Пустое тело функции.
```

<a id="sym-1468316"></a>

## UE::MovieScene::FEvaluationHookUpdater::ForEachAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 33 · function

```
void UE::MovieScene::FEvaluationHookUpdater::ForEachAllocation(FEntityAllocationProxy Item,TRead<FInstanceHandle> InstanceHandles,TRead<FMovieSceneEvaluationHookComponent> Hooks,TRead<FFrameTime> EvalTimes,TWrite<FEvaluationHookFlags> WriteFlags) const
```

AST · строки 33–59

```
35 Объявляет — const int32 Num = Item.GetAllocation()->Num();
36 Объявляет — const bool bRestoreState = Item.GetAllocationType().Contains(FBuiltInComponentTypes::Get()->Tags.RestoreState);
38 Цикл — for (int32 Index = 0; Index < Num; ++Index)
40   Если (WriteFlags[Index].bHasBegun == false)
42     Записывает в WriteFlags[Index].bHasBegun значение true
43     Переходит к следующей итерации — continue;
46   Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandles[Index]);
47   Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = SequenceInstance.GetContext().GetRootToSequenceTransform().Inverse();
49   Объявляет — FMovieSceneEvaluationHookEvent NewEvent;
50   Записывает в NewEvent.Hook значение Hooks[Index]
51   Записывает в NewEvent.Type значение EEvaluationHookEvent::Update
52   Записывает в NewEvent.RootTime значение SequenceToRootTransform.TryTransformTime(EvalTimes[Index], SequenceInstance.GetContext().GetRootToSequenceWarpCounter()).Get(FFrameTime())
53   Записывает в NewEvent.RootInstanceHandle значение SequenceInstance.GetRootInstanceHandle()
54   Записывает в NewEvent.SequenceID значение SequenceInstance.GetSequenceID()
55   Записывает в NewEvent.bRestoreState значение bRestoreState
57   Вызывает HookSystem->AddEvent(SequenceInstance.GetRootInstanceHandle(), NewEvent)
```

<a id="sym-1468317"></a>

## UE::MovieScene::FEvaluationHookUpdater::PostTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 61 · function

```
void UE::MovieScene::FEvaluationHookUpdater::PostTask()
```

Передаёт управление HookSystem->SortEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает HookSystem->SortEvents()
```

<a id="sym-1468318"></a>

## UMovieSceneEvaluationHookSystem::UMovieSceneEvaluationHookSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 70 · function

```
UMovieSceneEvaluationHookSystem::UMovieSceneEvaluationHookSystem(const FObjectInitializer & ObjInit)
```

AST · строки 70–79

```
71 Инициализирует — : Super(ObjInit)
73 Записывает в Phase значение UE::MovieScene::ESystemPhase::Instantiation | UE::MovieScene::ESystemPhase::Scheduling | UE::MovieScene::ESystemPhase::Finalization
75 Если (HasAnyFlags(RF_ClassDefaultObject))
77   Вызывает DefineComponentConsumer(GetClass(), UE::MovieScene::FBuiltInComponentTypes::Get()->EvalTime)
```

<a id="sym-1468319"></a>

## UMovieSceneEvaluationHookSystem::AddEvent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 81 · function

```
void UMovieSceneEvaluationHookSystem::AddEvent(UE::MovieScene::FInstanceHandle RootInstance,const FMovieSceneEvaluationHookEvent & InEvent)
```

AST · строки 81–84

```
83 Вызывает PendingEventsByRootInstance.FindOrAdd(RootInstance).Events.Add(InEvent)
```

<a id="sym-1468320"></a>

## UMovieSceneEvaluationHookSystem::HasEvents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 86 · function

```
bool UMovieSceneEvaluationHookSystem::HasEvents() const
```

AST · строки 86–89

```
88 Возвращает PendingEventsByRootInstance.Num() != 0
```

<a id="sym-1468321"></a>

## UMovieSceneEvaluationHookSystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 91 · function

```
bool UMovieSceneEvaluationHookSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 91–94

```
93 Возвращает HasEvents() || InLinker->EntityManager.ContainsComponent(UE::MovieScene::FBuiltInComponentTypes::Get()->EvaluationHook)
```

<a id="sym-1468322"></a>

## UMovieSceneEvaluationHookSystem::OnSchedulePersistentTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 96 · function

```
void UMovieSceneEvaluationHookSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 96–109

```
98 Объявляет — using namespace UE::MovieScene;
100 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
102 Вызывает FEntityTaskBuilder() .Read(Components->InstanceHandle) .Read(Components->EvaluationHook) .Read(Components->EvalTime) .Write(Components->EvaluationHookFlags) .SetDesiredThread(Linker->EntityManager.GetDispatchThread()) .Schedule_PerAllocation<FEvaluationHookUpdater>(&Linker->EntityManager, TaskScheduler, this, Linker->GetInstanceRegistry())
```

<a id="sym-1468323"></a>

## UMovieSceneEvaluationHookSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 111 · function

```
void UMovieSceneEvaluationHookSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 111–139

```
113 Объявляет — using namespace UE::MovieScene;
115 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
117 Объявляет — ESystemPhase CurrentPhase = Runner->GetCurrentPhase();
118 Если (CurrentPhase == ESystemPhase::Instantiation)
120   Вызывает UpdateHooks()
122 Иначе
122   Если (CurrentPhase == ESystemPhase::Evaluation)
124     Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
126     Объявляет — FGraphEventRef UpdateEvent = FEntityTaskBuilder() .Read(Components->InstanceHandle) .Read(Components->EvaluationHook) .Read(Components->EvalTime) .Write(Components->EvaluationHookFlags) .SetDesiredThread(Linker->EntityManager.GetDispatchThread()) .Dispatch_PerAllocation<FEvaluationHookUpdater>(&Linker->EntityManager, InPrerequisites, &Subsequents, this, Linker->GetInstanceRegistry());
134   Иначе
134     Если (HasEvents())
136       Вызывает ensure(CurrentPhase == ESystemPhase::Finalization)
137       Вызывает Runner->GetQueuedEventTriggers().AddUObject(this, &UMovieSceneEvaluationHookSystem::TriggerAllEvents)
```

<a id="sym-1468324"></a>

## UMovieSceneEvaluationHookSystem::UpdateHooks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 141 · function

```
void UMovieSceneEvaluationHookSystem::UpdateHooks()
```

AST · строки 141–206

```
143 Объявляет — using namespace UE::MovieScene;
145 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
147 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
149 Объявляет — auto VisitNew = [this, InstanceRegistry](FEntityAllocationProxy Item, TRead<FInstanceHandle> InstanceHandles, TRead<FFrameTime> EvalTimes, TRead<FMovieSceneEvaluationHookComponent> Hooks) { const int32 Num = Item.GetAllocation()->Num(); const bool bRestoreState = Item.GetAllocationType().Contains(FBuiltInComponentTypes::Get()->Tags.RestoreState); for (int32 Index = 0; Index < Num; ++Index) { const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandles[Index]); FMovieSceneInverseSequenceTransform SequenceToRootTransform = SequenceInstance.GetContext().GetRootToSequenceTransform().Inverse(); FMovieSceneEvaluationHookEvent NewEvent; NewEvent.Hook = Hooks[Index]; NewEvent.Type = EEvaluationHookEvent::Begin; NewEvent.RootTime = SequenceToRootTransform.TryTransformTime(EvalTimes[Index], SequenceInstance.GetContext().GetRootToSequenceWarpCounter()).Get(FFrameTime()); NewEvent.RootInstanceHandle = SequenceInstance.GetRootInstanceHandle(); NewEvent.SequenceID = SequenceInstance.GetSequenceID(); NewEvent.bRestoreState = bRestoreState; this->AddEvent(SequenceInstance.GetRootInstanceHandle(), NewEvent); } };
171 Объявляет — auto VisitOld = [this, InstanceRegistry](FEntityAllocationProxy Item, TRead<FInstanceHandle> InstanceHandles, TRead<FFrameTime> EvalTimes, TRead<FMovieSceneEvaluationHookComponent> Hooks) { const int32 Num = Item.GetAllocation()->Num(); const bool bRestoreState = Item.GetAllocationType().Contains(FBuiltInComponentTypes::Get()->Tags.RestoreState); for (int32 Index = 0; Index < Num; ++Index) { const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandles[Index]); FMovieSceneInverseSequenceTransform SequenceToRootTransform = SequenceInstance.GetContext().GetRootToSequenceTransform().Inverse(); FMovieSceneEvaluationHookEvent NewEvent; NewEvent.Hook = Hooks[Index]; NewEvent.Type = EEvaluationHookEvent::End; NewEvent.RootTime = SequenceToRootTransform.TryTransformTime(EvalTimes[Index], SequenceInstance.GetContext().GetRootToSequenceWarpCounter()).Get(FFrameTime()); NewEvent.RootInstanceHandle = SequenceInstance.GetRootInstanceHandle(); NewEvent.SequenceID = SequenceInstance.GetSequenceID(); NewEvent.bRestoreState = bRestoreState; this->AddEvent(SequenceInstance.GetRootInstanceHandle(), NewEvent); } };
193 Вызывает FEntityTaskBuilder() .Read(Components->InstanceHandle) .Read(Components->EvalTime) .Read(Components->EvaluationHook) .FilterAny({ Components->Tags.NeedsLink }) .Iterate_PerAllocation(&Linker->EntityManager, VisitNew)
200 Вызывает FEntityTaskBuilder() .Read(Components->InstanceHandle) .Read(Components->EvalTime) .Read(Components->EvaluationHook) .FilterAny({ Components->Tags.Finished }) .Iterate_PerAllocation(&Linker->EntityManager, VisitOld)
```

<a id="sym-1468325"></a>

## UMovieSceneEvaluationHookSystem::UpdateHooks::__anona224187d0102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 150 · function

```
UMovieSceneEvaluationHookSystem::UpdateHooks::__anona224187d0102(FEntityAllocationProxy Item, TRead<FInstanceHandle> InstanceHandles, TRead<FFrameTime> EvalTimes, TRead<FMovieSceneEvaluationHookComponent> Hooks)
```

Лямбда AST · строки 150–169

```
149 Захват лямбды — [this, InstanceRegistry]
151 Объявляет — const int32 Num = Item.GetAllocation()->Num();
152 Объявляет — const bool bRestoreState = Item.GetAllocationType().Contains(FBuiltInComponentTypes::Get()->Tags.RestoreState);
154 Цикл — for (int32 Index = 0; Index < Num; ++Index)
156   Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandles[Index]);
157   Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = SequenceInstance.GetContext().GetRootToSequenceTransform().Inverse();
159   Объявляет — FMovieSceneEvaluationHookEvent NewEvent;
160   Записывает в NewEvent.Hook значение Hooks[Index]
161   Записывает в NewEvent.Type значение EEvaluationHookEvent::Begin
162   Записывает в NewEvent.RootTime значение SequenceToRootTransform.TryTransformTime(EvalTimes[Index], SequenceInstance.GetContext().GetRootToSequenceWarpCounter()).Get(FFrameTime())
163   Записывает в NewEvent.RootInstanceHandle значение SequenceInstance.GetRootInstanceHandle()
164   Записывает в NewEvent.SequenceID значение SequenceInstance.GetSequenceID()
165   Записывает в NewEvent.bRestoreState значение bRestoreState
167   Вызывает this->AddEvent(SequenceInstance.GetRootInstanceHandle(), NewEvent)
```

<a id="sym-1468326"></a>

## UMovieSceneEvaluationHookSystem::UpdateHooks::__anona224187d0202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 172 · function

```
UMovieSceneEvaluationHookSystem::UpdateHooks::__anona224187d0202(FEntityAllocationProxy Item, TRead<FInstanceHandle> InstanceHandles, TRead<FFrameTime> EvalTimes, TRead<FMovieSceneEvaluationHookComponent> Hooks)
```

Лямбда AST · строки 172–191

```
171 Захват лямбды — [this, InstanceRegistry]
173 Объявляет — const int32 Num = Item.GetAllocation()->Num();
174 Объявляет — const bool bRestoreState = Item.GetAllocationType().Contains(FBuiltInComponentTypes::Get()->Tags.RestoreState);
176 Цикл — for (int32 Index = 0; Index < Num; ++Index)
178   Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandles[Index]);
179   Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = SequenceInstance.GetContext().GetRootToSequenceTransform().Inverse();
181   Объявляет — FMovieSceneEvaluationHookEvent NewEvent;
182   Записывает в NewEvent.Hook значение Hooks[Index]
183   Записывает в NewEvent.Type значение EEvaluationHookEvent::End
184   Записывает в NewEvent.RootTime значение SequenceToRootTransform.TryTransformTime(EvalTimes[Index], SequenceInstance.GetContext().GetRootToSequenceWarpCounter()).Get(FFrameTime())
185   Записывает в NewEvent.RootInstanceHandle значение SequenceInstance.GetRootInstanceHandle()
186   Записывает в NewEvent.SequenceID значение SequenceInstance.GetSequenceID()
187   Записывает в NewEvent.bRestoreState значение bRestoreState
189   Вызывает this->AddEvent(SequenceInstance.GetRootInstanceHandle(), NewEvent)
```

<a id="sym-1468327"></a>

## UMovieSceneEvaluationHookSystem::SortEvents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 208 · function

```
void UMovieSceneEvaluationHookSystem::SortEvents()
```

AST · строки 208–226

```
210 Объявляет — using namespace UE::MovieScene;
212 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
214 Перебор — for (TPair<FMovieSceneEvaluationInstanceKey, FMovieSceneEvaluationHookEventContainer>& Pair : PendingEventsByRootInstance)
216   Объявляет — const FSequenceInstance& RootInstance = InstanceRegistry->GetInstance(Pair.Key.InstanceHandle);
217   Если (RootInstance.GetContext().GetDirection() == EPlayDirection::Forwards)
219     Вызывает Algo::SortBy(Pair.Value.Events, &FMovieSceneEvaluationHookEvent::RootTime)
221   Иначе
223     Вызывает Algo::SortBy(Pair.Value.Events, &FMovieSceneEvaluationHookEvent::RootTime, TGreater<>())
```

<a id="sym-1468328"></a>

## UMovieSceneEvaluationHookSystem::TriggerAllEvents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEvaluationHookSystem.cpp, строка 228 · function

```
void UMovieSceneEvaluationHookSystem::TriggerAllEvents()
```

AST · строки 228–293

```
230 Объявляет — using namespace UE::MovieScene;
232 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneECS_GenericHooks)
234 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
235 Объявляет — FPreAnimatedEvaluationHookCaptureSources* EvaluationHookMetaData = Linker->PreAnimatedState.GetEvaluationHookMetaData();
240 Объявляет — TMap<FMovieSceneEvaluationInstanceKey, FMovieSceneEvaluationHookEventContainer> LocalEvents;
241 Вызывает Swap(LocalEvents, PendingEventsByRootInstance)
243 Перебор — for (TPair<FMovieSceneEvaluationInstanceKey, FMovieSceneEvaluationHookEventContainer>& Pair : LocalEvents)
245   Перебор — for (const FMovieSceneEvaluationHookEvent& Event : Pair.Value.Events)
251     Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(Pair.Key.InstanceHandle);
253     Объявляет — FMovieSceneContext RootContext = SequenceInstance.GetContext();
254     Объявляет — TSharedRef<FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState();
256     Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(SharedPlaybackState, Event.Hook.Interface.GetObject(), Event.SequenceID, Event.bRestoreState);
258     Объявляет — FEvaluationHookParams Params = { Event.Hook.ObjectBindingID, RootContext, Event.SequenceID, Event.TriggerIndex };
262     Если (Event.SequenceID != MovieSceneSequenceID::Root)
264       Объявляет — FInstanceHandle SubInstance = SequenceInstance.FindSubInstance(Event.SequenceID);
265       Если (SubInstance.IsValid())
267         Записывает в Params.Context значение InstanceRegistry->GetInstance(SubInstance).GetContext()
271     Выбор ветви — switch (Event.Type)
273       Ветка EEvaluationHookEvent::Begin
274         Вызывает Event.Hook.Interface->Begin(SharedPlaybackState, Params)
275         Выходит из ближайшего цикла или switch — break;
276       Ветка EEvaluationHookEvent::Update
277         Вызывает Event.Hook.Interface->Update(SharedPlaybackState, Params)
278         Выходит из ближайшего цикла или switch — break;
279       Ветка EEvaluationHookEvent::End
280         Вызывает Event.Hook.Interface->End(SharedPlaybackState, Params)
281         Если (EvaluationHookMetaData)
283           Вызывает EvaluationHookMetaData->StopTrackingCaptureSource(Event.Hook.Interface.GetObject(), Event.RootInstanceHandle, Event.SequenceID)
285         Выходит из ближайшего цикла или switch — break;
287       Ветка EEvaluationHookEvent::Trigger
288         Вызывает Event.Hook.Interface->Trigger(SharedPlaybackState, Params)
289         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468329"></a>

## UE::MovieScene::FInitialValueCache::GetExtensionID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueCache.cpp, строка 12 · function

```
TEntitySystemLinkerExtensionID<FInitialValueCache> UE::MovieScene::FInitialValueCache::GetExtensionID()
```

AST · строки 12–16

```
14 Объявляет — static TEntitySystemLinkerExtensionID<FInitialValueCache> ID = UMovieSceneEntitySystemLinker::RegisterExtension<FInitialValueCache>();
15 Возвращает ID
```

<a id="sym-1468330"></a>

## UE::MovieScene::FInitialValueCache::GetGlobalInitialValues

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueCache.cpp, строка 18 · function

```
TSharedPtr<FInitialValueCache> UE::MovieScene::FInitialValueCache::GetGlobalInitialValues()
```

AST · строки 18–29

```
20 Объявляет — static TWeakPtr<FInitialValueCache> GSharedInitialValues = MakeShared<FInitialValueCache>();
22 Объявляет — TSharedPtr<FInitialValueCache> Ptr = GSharedInitialValues.Pin();
23 Если (!Ptr)
25   Записывает в Ptr значение MakeShared<FInitialValueCache>()
26   Записывает в GSharedInitialValues значение Ptr
28 Возвращает Ptr
```

<a id="sym-1468331"></a>

## UE::MovieScene::FInitialValueMutation::FInitialValueMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 37 · function

```
UE::MovieScene::FInitialValueMutation::FInitialValueMutation(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 37–57

```
39 Записывает в BuiltInComponents значение FBuiltInComponentTypes::Get()
41 Записывает в InitialValueCache значение Linker->FindExtension<FInitialValueCache>()
43 Объявляет — const int32 NumProcessors = GInitialValueProcessors.Num();
44 Цикл — for (int32 Index = 0; Index < NumProcessors; ++Index)
46   Объявляет — const FInitialValueProcessorEntry& Entry = GInitialValueProcessors[Index];
48   Если (Linker->EntityManager.ContainsComponent(Entry.InitialValueType) && (!Entry.Filter.IsValid() || Linker->EntityManager.Contains(Entry.Filter)) )
52     Вызывает Entry.Processor->Initialize(Linker, InitialValueCache)
53     Вызывает AnyInitialValue.Set(Entry.InitialValueType)
54     Вызывает InitialValueTypeToProcessor.Add(Entry.InitialValueType, Index)
```

<a id="sym-1468332"></a>

## UE::MovieScene::FInitialValueMutation::~FInitialValueMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 59 · function

```
UE::MovieScene::FInitialValueMutation::~FInitialValueMutation()
```

AST · строки 59–65

```
61 Перебор — for (TPair<FComponentTypeID, int32> Pair : InitialValueTypeToProcessor)
63   Вызывает GInitialValueProcessors[Pair.Value].Processor->Finalize()
```

<a id="sym-1468333"></a>

## UE::MovieScene::FInitialValueMutation::IsCached

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 67 · function

```
bool UE::MovieScene::FInitialValueMutation::IsCached() const
```

Результат определяет оператор != для левого операнда InitialValueCache и правого операнда nullptr.

AST · строки 67–70

```
69 Возвращает InitialValueCache != nullptr
```

<a id="sym-1468334"></a>

## UE::MovieScene::FInitialValueMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 72 · function

```
void UE::MovieScene::FInitialValueMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

AST · строки 72–79

```
74 Если (IsCached())
76   Вызывает InOutEntityComponentTypes->Set(BuiltInComponents->InitialValueIndex)
78 Вызывает InOutEntityComponentTypes->Set(BuiltInComponents->Tags.HasAssignedInitialValue)
```

<a id="sym-1468335"></a>

## UE::MovieScene::FInitialValueMutation::InitializeAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 81 · function

```
void UE::MovieScene::FInitialValueMutation::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 81–93

```
83 Объявляет — FComponentTypeID InitialValueType = FComponentMask::BitwiseAND(AllocationType, AnyInitialValue, EBitwiseOperatorFlags::MinSize).First();
85 Цикл — for (auto IndexIt = InitialValueTypeToProcessor.CreateConstKeyIterator(InitialValueType); IndexIt; ++IndexIt)
87   Объявляет — const FInitialValueProcessorEntry& Entry = GInitialValueProcessors[IndexIt.Value()];
88   Если (!Entry.Filter.IsValid() || Entry.Filter.Match(AllocationType))
90     Вызывает Entry.Processor->Process(Allocation, AllocationType)
```

<a id="sym-1468336"></a>

## UMovieSceneInitialValueSystem::UMovieSceneInitialValueSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 99 · function

```
UMovieSceneInitialValueSystem::UMovieSceneInitialValueSystem(const FObjectInitializer & ObjInit)
```

AST · строки 99–103

```
100 Инициализирует — : Super(ObjInit)
102 Записывает в SystemCategories значение UE::MovieScene::EEntitySystemCategory::Core
```

<a id="sym-1468337"></a>

## UMovieSceneInitialValueSystem::RegisterProcessor

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 105 · function

```
void UMovieSceneInitialValueSystem::RegisterProcessor(UE::MovieScene::FComponentTypeID InitialValueComponent,TSharedPtr<UE::MovieScene::IInitialValueProcessor> Processor,UE::MovieScene::FEntityComponentFilter && OptionalFilter)
```

AST · строки 105–119

```
110 Объявляет — using namespace UE::MovieScene;
112 Вызывает Processor->PopulateFilter(OptionalFilter)
114 Вызывает GInitialValueProcessors.Add(FInitialValueProcessorEntry{ InitialValueComponent, MoveTemp(OptionalFilter), MoveTemp(Processor) })
```

<a id="sym-1468338"></a>

## UMovieSceneInitialValueSystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 121 · function

```
bool UMovieSceneInitialValueSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 121–133

```
123 Объявляет — using namespace UE::MovieScene;
125 Перебор — for (const FInitialValueProcessorEntry& Entry : GInitialValueProcessors)
127   Если (InLinker->EntityManager.ContainsComponent(Entry.InitialValueType))
129     Возвращает true
132 Возвращает false
```

<a id="sym-1468339"></a>

## UMovieSceneInitialValueSystem::OnLink

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 135 · function

```
void UMovieSceneInitialValueSystem::OnLink()
```

AST · строки 135–138

```
136 Пустое тело функции.
```

<a id="sym-1468340"></a>

## UMovieSceneInitialValueSystem::OnUnlink

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 140 · function

```
void UMovieSceneInitialValueSystem::OnUnlink()
```

AST · строки 140–143

```
141 Пустое тело функции.
```

<a id="sym-1468341"></a>

## UMovieSceneInitialValueSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInitialValueSystem.cpp, строка 145 · function

```
void UMovieSceneInitialValueSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 145–203

```
147 Объявляет — using namespace UE::MovieScene;
149 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
151 Объявляет — FInitialValueMutation Mutation(Linker);
154 Если (Mutation.AnyInitialValue.NumComponents() == 0)
156   Завершает вызов без значения
159 Если (Mutation.IsCached() && Linker->FindExtension<IInterrogationExtension>() == nullptr)
165   Объявляет — FEntityComponentFilter Filter;
166   Вызывает Filter.Any(Mutation.AnyInitialValue)
167   Вызывает Filter.All({ BuiltInComponents->Tags.NeedsLink })
168   Вызывает Filter.None({ BuiltInComponents->InitialValueIndex })
169   Вызывает Filter.None({ BuiltInComponents->Tags.HasAssignedInitialValue, BuiltInComponents->Tags.Ignored })
171   Вызывает Linker->EntityManager.MutateAll(Filter, Mutation)
176   Объявляет — FEntityComponentFilter Filter;
177   Вызывает Filter.Any(Mutation.AnyInitialValue)
178   Вызывает Filter.All({ BuiltInComponents->InitialValueIndex, BuiltInComponents->Tags.NeedsUnlink })
180   Перебор — for (FEntityAllocationIteratorItem Item : Linker->EntityManager.Iterate(&Filter))
182     Объявляет — const FEntityAllocation* Allocation = Item.GetAllocation();
183     Объявляет — FComponentMask AllocationType = Item.GetAllocationType();
185     Объявляет — FComponentTypeID InitialValueType = FComponentMask::BitwiseAND(AllocationType, Mutation.AnyInitialValue, EBitwiseOperatorFlags::MinSize).First();
187     Объявляет — TComponentReader<FInitialValueIndex> Indices = Allocation->ReadComponents(BuiltInComponents->InitialValueIndex);
188     Вызывает Mutation.InitialValueCache->Reset(InitialValueType, Indices.AsArray(Allocation->Num()))
192 Иначе
195   Объявляет — FEntityComponentFilter Filter;
196   Вызывает Filter.Any(Mutation.AnyInitialValue)
198   Вызывает Filter.All({ BuiltInComponents->Tags.NeedsLink })
199   Вызывает Filter.None({ BuiltInComponents->Tags.HasAssignedInitialValue, BuiltInComponents->Tags.Ignored })
201   Вызывает Linker->EntityManager.MutateAll(Filter, Mutation)
```

<a id="sym-1468342"></a>

## UE::MovieScene::FInstanceRegistry::FInstanceRegistry

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 31 · function

```
UE::MovieScene::FInstanceRegistry::FInstanceRegistry(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 31–35

```
32 Инициализирует — : Linker(InLinker) , InstanceSerialNumber(0)
34 Пустое тело функции.
```

<a id="sym-1468343"></a>

## UE::MovieScene::FInstanceRegistry::~FInstanceRegistry

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 37 · function

```
UE::MovieScene::FInstanceRegistry::~FInstanceRegistry()
```

AST · строки 37–48

```
41 Цикл — for (auto It = Instances.CreateIterator(); It; ++It)
43   Если (!It->IsRootSequence())
45     Вызывает It.RemoveCurrent()
```

<a id="sym-1468344"></a>

## UE::MovieScene::FInstanceRegistry::FindRelatedInstanceHandle

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 50 · function

```
FInstanceHandle UE::MovieScene::FInstanceRegistry::FindRelatedInstanceHandle(FInstanceHandle InstanceHandle,FMovieSceneSequenceID SequenceID) const
```

AST · строки 50–67

```
52 Вызывает checkfSlow(IsHandleValid(InstanceHandle), TEXT("Given instance handle is not valid."))
53 Вызывает checkfSlow(SequenceID.IsValid(), TEXT("Given sequence ID is not valid."))
55 Объявляет — const FSequenceInstance* RootInstance = &GetInstance(InstanceHandle);
57 Если (SequenceID == MovieSceneSequenceID::Root)
59   Возвращает RootInstance->GetRootInstanceHandle()
62 Если (!RootInstance->IsRootSequence())
64   Записывает в RootInstance значение &GetInstance(RootInstance->GetRootInstanceHandle())
66 Возвращает RootInstance->FindSubInstance(SequenceID)
```

<a id="sym-1468345"></a>

## UE::MovieScene::FInstanceRegistry::AllocateRootInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 69 · function

```
FRootInstanceHandle UE::MovieScene::FInstanceRegistry::AllocateRootInstance(UMovieSceneSequence & InRootSequence,UObject * InPlaybackContext,UMovieSceneCompiledDataManager * InCompiledDataManager)
```

AST · строки 69–97

```
74 Вызывает check(Instances.Num() < 65535)
76 Объявляет — const uint16 InstanceSerial = InstanceSerialNumber++;
78 Объявляет — FSparseArrayAllocationInfo NewAllocation = Instances.AddUninitialized();
79 Объявляет — FRootInstanceHandle InstanceHandle { (uint16)NewAllocation.Index, InstanceSerial };
81 Если (!InCompiledDataManager)
83   Записывает в InCompiledDataManager значение UMovieSceneCompiledDataManager::GetPrecompiledData()
86 Объявляет — FSharedPlaybackStateCreateParams PlaybackStateCreateParams;
87 Записывает в PlaybackStateCreateParams.PlaybackContext значение InPlaybackContext
88 Записывает в PlaybackStateCreateParams.RootInstanceHandle значение InstanceHandle
89 Записывает в PlaybackStateCreateParams.Linker значение Linker
90 Записывает в PlaybackStateCreateParams.CompiledDataManager значение InCompiledDataManager
92 Объявляет — TSharedRef<FSharedPlaybackState> NewPlaybackState = MakeShared<FSharedPlaybackState>(InRootSequence, PlaybackStateCreateParams);
94 Операция — new (NewAllocation) FSequenceInstance(NewPlaybackState)
96 Возвращает InstanceHandle
```

<a id="sym-1468346"></a>

## UE::MovieScene::FInstanceRegistry::AllocateSubInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 99 · function

```
FInstanceHandle UE::MovieScene::FInstanceRegistry::AllocateSubInstance(FMovieSceneSequenceID SequenceID,FRootInstanceHandle RootInstanceHandle,FInstanceHandle ParentInstanceHandle)
```

AST · строки 99–114

```
101 Вызывает check(Instances.Num() < 65535 && SequenceID != MovieSceneSequenceID::Root && ParentInstanceHandle.IsValid())
103 Объявляет — const uint16 InstanceSerial = InstanceSerialNumber++;
104 Объявляет — FSparseArrayAllocationInfo NewAllocation = Instances.AddUninitialized();
105 Объявляет — FInstanceHandle InstanceHandle { (uint16)NewAllocation.Index, InstanceSerial };
107 Объявляет — TSharedRef<FSharedPlaybackState> PlaybackState = GetInstance(RootInstanceHandle).GetSharedPlaybackState();
109 Операция — new (NewAllocation) FSequenceInstance(PlaybackState, InstanceHandle, ParentInstanceHandle, SequenceID)
111 Вызывает PlaybackState->GetCapabilities().OnSubInstanceCreated(PlaybackState, InstanceHandle)
113 Возвращает InstanceHandle
```

<a id="sym-1468347"></a>

## UE::MovieScene::FInstanceRegistry::DestroyInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 116 · function

```
void UE::MovieScene::FInstanceRegistry::DestroyInstance(FInstanceHandle InstanceHandle)
```

AST · строки 116–129

```
118 Если (ensureMsgf(Instances.IsValidIndex(InstanceHandle.InstanceID) && Instances[InstanceHandle.InstanceID].GetSerialNumber() == InstanceHandle.InstanceSerial, TEXT("Attempting to destroy an instance an invalid instance handle.")))
120   Объявляет — FSequenceInstance& Instance = Instances[InstanceHandle.InstanceID];
121   Объявляет — const bool bHasFinished = (GExitPurge || Instance.HasFinished());
122   Если (!bHasFinished)
124     Вызывает UE_LOGF(LogMovieSceneECS, Verbose, "Instance being destroyed without finishing evaluation.")
126   Вызывает Instance.DestroyImmediately()
127   Вызывает Instances.RemoveAt(InstanceHandle.InstanceID)
```

<a id="sym-1468348"></a>

## UE::MovieScene::FInstanceRegistry::PostInstantation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 131 · function

```
void UE::MovieScene::FInstanceRegistry::PostInstantation()
```

AST · строки 131–135

```
133 Вызывает InvalidatedObjectBindings.Empty()
134 Вызывает Instances.Shrink()
```

<a id="sym-1468349"></a>

## UE::MovieScene::FInstanceRegistry::TagGarbage

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 137 · function

```
void UE::MovieScene::FInstanceRegistry::TagGarbage()
```

AST · строки 137–143

```
139 Перебор — for (FSequenceInstance& Instance : Instances)
141   Вызывает Instance.Ledger.TagGarbage(Linker)
```

<a id="sym-1468350"></a>

## UE::MovieScene::FInstanceRegistry::CleanupLinkerEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 145 · function

```
void UE::MovieScene::FInstanceRegistry::CleanupLinkerEntities(const TSet<FMovieSceneEntityID> & ExpiredBoundObjects)
```

AST · строки 145–154

```
147 Если (ExpiredBoundObjects.Num() != 0)
149   Перебор — for (FSequenceInstance& Instance : Instances)
151     Вызывает Instance.Ledger.CleanupLinkerEntities(ExpiredBoundObjects)
```

<a id="sym-1468351"></a>

## UE::MovieScene::FScopedVolatilityManagerSuppression::FScopedVolatilityManagerSuppression

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 156 · function

```
UE::MovieScene::FScopedVolatilityManagerSuppression::FScopedVolatilityManagerSuppression(TSharedPtr<FSharedPlaybackState> PlaybackState)
```

AST · строки 156–166

```
157 Инициализирует — : WeakPlaybackState(PlaybackState)
159 Вызывает ensure(PlaybackState.IsValid())
161 Объявляет — FRootInstanceHandle RootInstanceHandle = PlaybackState->GetRootInstanceHandle();
162 Объявляет — FInstanceRegistry* InstanceRegistry = PlaybackState->GetLinker()->GetInstanceRegistry();
164 Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(RootInstanceHandle);
165 Записывает в PreviousVolatilityManager значение MoveTemp(Instance.VolatilityManager)
```

<a id="sym-1468352"></a>

## UE::MovieScene::FScopedVolatilityManagerSuppression::~FScopedVolatilityManagerSuppression

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInstanceRegistry.cpp, строка 168 · function

```
UE::MovieScene::FScopedVolatilityManagerSuppression::~FScopedVolatilityManagerSuppression()
```

AST · строки 168–181

```
170 Если (!WeakPlaybackState.IsValid())
172   Завершает вызов без значения
175 Объявляет — FRootInstanceHandle RootInstanceHandle = WeakPlaybackState.Pin()->GetRootInstanceHandle();
176 Объявляет — FInstanceRegistry* InstanceRegistry = WeakPlaybackState.Pin()->GetLinker()->GetInstanceRegistry();
178 Объявляет — FSequenceInstance& Instance = InstanceRegistry->MutateInstance(RootInstanceHandle);
179 Записывает в Instance.VolatilityManager значение MoveTemp(PreviousVolatilityManager)
180 Вызывает Instance.ConditionalRecompile()
```

<a id="sym-1468353"></a>

## UE::MovieScene::IInterrogationExtension::GetExtensionID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneInterrogation.cpp, строка 10 · function

```
TEntitySystemLinkerExtensionID<IInterrogationExtension> UE::MovieScene::IInterrogationExtension::GetExtensionID()
```

AST · строки 10–14

```
12 Объявляет — static TEntitySystemLinkerExtensionID<IInterrogationExtension> ID = UMovieSceneEntitySystemLinker::RegisterExtension<IInterrogationExtension>();
13 Возвращает ID
```

<a id="sym-1468354"></a>

## UMovieSceneCachePreAnimatedStateSystem::UMovieSceneCachePreAnimatedStateSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 17 · function

```
UMovieSceneCachePreAnimatedStateSystem::UMovieSceneCachePreAnimatedStateSystem(const FObjectInitializer & ObjInit)
```

AST · строки 17–27

```
18 Инициализирует — : Super(ObjInit)
20 Объявляет — using namespace UE::MovieScene;
22 Если (HasAnyFlags(RF_ClassDefaultObject))
25   Вызывает DefineComponentConsumer(GetClass(), FBuiltInComponentTypes::Get()->SymbolicTags.CreatesEntities)
```

<a id="sym-1468355"></a>

## UMovieSceneCachePreAnimatedStateSystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 29 · function

```
bool UMovieSceneCachePreAnimatedStateSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 29–38

```
31 Объявляет — using namespace UE::MovieScene;
34 Объявляет — const bool bHasRestoreStateEntities = InLinker->EntityManager.ContainsComponent(FBuiltInComponentTypes::Get()->Tags.RestoreState);
35 Объявляет — const bool bIsCapturingGlobalState = InLinker->PreAnimatedState.IsCapturingGlobalState();
37 Возвращает bHasRestoreStateEntities || bIsCapturingGlobalState
```

<a id="sym-1468356"></a>

## UMovieSceneCachePreAnimatedStateSystem::OnLink

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 40 · function

```
void UMovieSceneCachePreAnimatedStateSystem::OnLink()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1468357"></a>

## UMovieSceneCachePreAnimatedStateSystem::OnUnlink

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 44 · function

```
void UMovieSceneCachePreAnimatedStateSystem::OnUnlink()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1468358"></a>

## UMovieSceneCachePreAnimatedStateSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 48 · function

```
void UMovieSceneCachePreAnimatedStateSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 48–70

```
50 Объявляет — using namespace UE::MovieScene;
52 Объявляет — TArray<IMovieScenePreAnimatedStateSystemInterface*, TInlineAllocator<16>> Interfaces;
53 Объявляет — auto ForEachSystem = [&Interfaces](UMovieSceneEntitySystem* InSystem) { if (IMovieScenePreAnimatedStateSystemInterface* PreAnimInterface = Cast<IMovieScenePreAnimatedStateSystemInterface>(InSystem)) { Interfaces.Add(PreAnimInterface); } };
60 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Spawn, ForEachSystem)
61 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Instantiation, ForEachSystem)
62 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Scheduling, ForEachSystem)
63 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Evaluation, ForEachSystem)
65 Объявляет — IMovieScenePreAnimatedStateSystemInterface::FPreAnimationParameters Params{ &InPrerequisites, &Subsequents, &Linker->PreAnimatedState };
66 Перебор — for (IMovieScenePreAnimatedStateSystemInterface* Interface : Interfaces)
68   Вызывает Interface->SavePreAnimatedState(Params)
```

<a id="sym-1468359"></a>

## UMovieSceneCachePreAnimatedStateSystem::OnRun::__anon2bf4487f0102

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 54 · function

```
UMovieSceneCachePreAnimatedStateSystem::OnRun::__anon2bf4487f0102(UMovieSceneEntitySystem* InSystem)
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [&Interfaces]
55 Если (IMovieScenePreAnimatedStateSystemInterface* PreAnimInterface = Cast<IMovieScenePreAnimatedStateSystemInterface>(InSystem))
57   Вызывает Interfaces.Add(PreAnimInterface)
```

<a id="sym-1468360"></a>

## UMovieSceneRestorePreAnimatedStateSystem::UMovieSceneRestorePreAnimatedStateSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 72 · function

```
UMovieSceneRestorePreAnimatedStateSystem::UMovieSceneRestorePreAnimatedStateSystem(const FObjectInitializer & ObjInit)
```

AST · строки 72–82

```
73 Инициализирует — : Super(ObjInit)
75 Объявляет — using namespace UE::MovieScene;
77 Если (HasAnyFlags(RF_ClassDefaultObject))
80   Вызывает DefineImplicitPrerequisite(UMovieSceneCachePreAnimatedStateSystem::StaticClass(), GetClass())
```

<a id="sym-1468361"></a>

## UMovieSceneRestorePreAnimatedStateSystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 84 · function

```
bool UMovieSceneRestorePreAnimatedStateSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 84–89

```
86 Объявляет — using namespace UE::MovieScene;
88 Возвращает InLinker->EntityManager.ContainsComponent(FBuiltInComponentTypes::Get()->Tags.RestoreState)
```

<a id="sym-1468362"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnLink

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 91 · function

```
void UMovieSceneRestorePreAnimatedStateSystem::OnLink()
```

AST · строки 91–97

```
93 Объявляет — using namespace UE::MovieScene;
95 Объявляет — UMovieSceneCachePreAnimatedStateSystem* CacheSystem = Linker->LinkSystem<UMovieSceneCachePreAnimatedStateSystem>();
96 Вызывает Linker->SystemGraph.AddReference(this, CacheSystem)
```

<a id="sym-1468363"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnUnlink

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 99 · function

```
void UMovieSceneRestorePreAnimatedStateSystem::OnUnlink()
```

AST · строки 99–101

```
100 Пустое тело функции.
```

<a id="sym-1468364"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 103 · function

```
void UMovieSceneRestorePreAnimatedStateSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 103–145

```
105 Объявляет — using namespace UE::MovieScene;
107 Объявляет — TArray<IMovieScenePreAnimatedStateSystemInterface*, TInlineAllocator<16>> Interfaces;
109 Объявляет — auto ForEachSystem = [&Interfaces](UMovieSceneEntitySystem* InSystem) { IMovieScenePreAnimatedStateSystemInterface* PreAnimInterface = Cast<IMovieScenePreAnimatedStateSystemInterface>(InSystem); if (PreAnimInterface) { Interfaces.Add(PreAnimInterface); } };
117 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Spawn, ForEachSystem)
118 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Instantiation, ForEachSystem)
119 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Scheduling, ForEachSystem)
120 Вызывает Linker->SystemGraph.IteratePhase(ESystemPhase::Evaluation, ForEachSystem)
122 Объявляет — IMovieScenePreAnimatedStateSystemInterface::FPreAnimationParameters Params{ &InPrerequisites, &Subsequents, &Linker->PreAnimatedState };
125 Цикл — for (int32 Index = Interfaces.Num()-1; Index >= 0; --Index)
127   Вызывает Interfaces[Index]->RestorePreAnimatedState(Params)
130 Объявляет — FPreAnimatedEntityCaptureSource* EntityMetaData = Linker->PreAnimatedState.GetEntityMetaData();
131 Если (EntityMetaData)
133   Объявляет — auto CleanupExpiredObjects = [EntityMetaData](FMovieSceneEntityID EntityID) { EntityMetaData->StopTrackingEntity(EntityID); };
138   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .FilterAll({ FBuiltInComponentTypes::Get()->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, CleanupExpiredObjects)
144 Вызывает Params.CacheExtension->ResetEntryInvalidation()
```

<a id="sym-1468365"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnRun::__anon2bf4487f0202

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 110 · function

```
UMovieSceneRestorePreAnimatedStateSystem::OnRun::__anon2bf4487f0202(UMovieSceneEntitySystem* InSystem)
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [&Interfaces]
111 Объявляет — IMovieScenePreAnimatedStateSystemInterface* PreAnimInterface = Cast<IMovieScenePreAnimatedStateSystemInterface>(InSystem);
112 Если (PreAnimInterface)
114   Вызывает Interfaces.Add(PreAnimInterface)
```

<a id="sym-1468366"></a>

## UMovieSceneRestorePreAnimatedStateSystem::OnRun::__anon2bf4487f0302

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePreAnimatedStateSystem.cpp, строка 134 · function

```
UMovieSceneRestorePreAnimatedStateSystem::OnRun::__anon2bf4487f0302(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [EntityMetaData]
135 Вызывает EntityMetaData->StopTrackingEntity(EntityID)
```

<a id="sym-1468367"></a>

## UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyComponentHandler.cpp, строка 10 · function

```
FRecompositionResult UE::MovieScene::FPropertyRecomposerImpl::RecomposeBlendOperational(const FPropertyDefinition & PropertyDefinition,const FDecompositionQuery & InQuery,const FIntermediatePropertyValueConstRef & InCurrentValue)
```

AST · строки 10–51

```
12 Объявляет — using namespace UE::MovieScene;
14 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
16 Объявляет — FRecompositionResult Result;
17 Цикл — for (int32 Index = 0; Index < InQuery.Entities.Num(); ++Index)
19   Вызывает Result.Values.Emplace(InCurrentValue.Copy())
22 Если (InQuery.Entities.Num() == 0)
24   Возвращает Result
27 Объявляет — const FPropertyRecomposerPropertyInfo Property = OnGetPropertyInfo.Execute(InQuery.Entities[0], InQuery.Object);
29 Если (Property.BlendChannel == FPropertyRecomposerPropertyInfo::INVALID_BLEND_CHANNEL)
31   Возвращает Result
34 Объявляет — UMovieSceneBlenderSystem* Blender = Property.BlenderSystem;
35 Если (!Blender)
37   Возвращает Result
40 Объявляет — FValueDecompositionParams Params;
41 Записывает в Params.Query значение InQuery
42 Записывает в Params.PropertyEntityID значение Property.PropertyEntityID
43 Записывает в Params.DecomposeBlendChannel значение Property.BlendChannel
44 Записывает в Params.PropertyTag значение PropertyDefinition.PropertyType
46 Объявляет — TArrayView<const FPropertyCompositeDefinition> Composites = BuiltInComponents->PropertyRegistry.GetComposites(PropertyDefinition);
48 Вызывает PropertyDefinition.Handler->RecomposeBlendOperational(PropertyDefinition, Composites, Params, Blender, InCurrentValue, Result.Values)
50 Возвращает Result
```

<a id="sym-1468368"></a>

## UE::MovieScene::FindPropertyFromNestedPath

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyRegistry.cpp, строка 30 · function

```
FPropertyAndAddress UE::MovieScene::FindPropertyFromNestedPath(UStruct * Struct,void * Container,TStringView<CharType> InPath)
```

AST · строки 30–67

```
33 Объявляет — int32 DotIndex = InPath.Len();
34 Объявляет — const bool bHasTail = InPath.FindChar('.', DotIndex);
37 Объявляет — TStringView<CharType> Head = bHasTail ? InPath.Left(DotIndex) : InPath;
38 Объявляет — FName PropertyName(Head.Len(), Head.GetData(), FNAME_Find);
39 Если (PropertyName.IsNone())
41   Возвращает FPropertyAndAddress{}
45 Объявляет — FProperty* Property = Struct->FindPropertyByName(PropertyName);
46 Если (!Property)
48   Возвращает FPropertyAndAddress{}
51 Объявляет — uint8* PropertyAddress = Property->ContainerPtrToValuePtr<uint8>(Container);
54 Если (bHasTail)
56   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
57   Если (!StructProperty || !StructProperty->Struct)
59     Возвращает FPropertyAndAddress{}
62   Объявляет — TStringView<CharType> Tail = InPath.RightChop(DotIndex+1);
63   Возвращает FindPropertyFromNestedPath(StructProperty->Struct, PropertyAddress, Tail)
66 Возвращает FPropertyAndAddress{ Property, PropertyAddress }
```

<a id="sym-1468369"></a>

## UE::MovieScene::FindPropertyFromPath

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyRegistry.cpp, строка 69 · function

```
FPropertyAndAddress UE::MovieScene::FindPropertyFromPath(UClass * ObjectClass,const FMovieScenePropertyBinding & PropertyBinding)
```

AST · строки 69–105

```
71 Если (PropertyBinding.PropertyName == PropertyBinding.PropertyPath)
74   Объявляет — FProperty* Property = ObjectClass->FindPropertyByName(PropertyBinding.PropertyName);
75   Если (Property)
77     Объявляет — UObject* DefaultObject = ObjectClass->GetDefaultObject();
78     Объявляет — uint8* PropertyAddress = Property->ContainerPtrToValuePtr<uint8>(DefaultObject);
79     Возвращает FPropertyAndAddress{ Property, PropertyAddress }
82 Иначе
86   Объявляет — const FNameEntry* NameEntry = PropertyBinding.PropertyPath.GetComparisonNameEntry();
87   Если (NameEntry)
89     Если (NameEntry->IsWide())
91       Объявляет — TWideStringBuilder<128> Path;
92       Вызывает NameEntry->AppendNameToString(Path)
93       Возвращает FindPropertyFromNestedPath(ObjectClass, ObjectClass->GetDefaultObject(), Path.ToView())
95     Иначе
97       Объявляет — TAnsiStringBuilder<128> Path;
98       Вызывает NameEntry->AppendAnsiNameToString(Path)
99       Возвращает FindPropertyFromNestedPath(ObjectClass, ObjectClass->GetDefaultObject(), Path.ToView())
104 Возвращает FPropertyAndAddress{}
```

<a id="sym-1468370"></a>

## UE::MovieScene::ComputeFastPropertyPtrOffset

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyRegistry.cpp, строка 109 · function

```
TOptional<uint16> UE::MovieScene::ComputeFastPropertyPtrOffset(UClass * ObjectClass,const FMovieScenePropertyBinding & PropertyBinding)
```

AST · строки 109–169

```
111 Объявляет — using namespace UE::MovieScene;
113 Объявляет — FPropertyAndAddress PropertyAndAddress = FindPropertyFromPath(ObjectClass, PropertyBinding);
115 Объявляет — const bool bFoundSetter = (!PropertyAndAddress.Property || PropertyAndAddress.Property->HasSetter());
116 Если (bFoundSetter)
118   Возвращает TOptional<uint16>()
121 Если (!PropertyAndAddress.Property)
123   Возвращает TOptional<uint16>()
127 Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(PropertyAndAddress.Property))
129   Возвращает TOptional<uint16>()
132 Объявляет — FString PropertyName = PropertyBinding.PropertyName.ToString();
136 Объявляет — FBoolProperty* BoolProperty = CastField<FBoolProperty>(PropertyAndAddress.Property);
137 Если (BoolProperty)
139   Вызывает PropertyName.RemoveFromStart("b", ESearchCase::CaseSensitive)
144 Объявляет — TStringBuilder<128> SetterName;
145 Вызывает SetterName.Append(TEXT("Set"))
146 Записывает в SetterName значение SetterName + PropertyName
148 Объявляет — FName SetterFunctionName(SetterName.ToString(), FNAME_Find);
150 Если (SetterFunctionName.IsNone() || ObjectClass->FindFunctionByName(SetterFunctionName) == nullptr)
152   Если (BoolProperty)
156     Обновляет PropertyAndAddress.PropertyAddress операцией += с BoolProperty->GetByteOffset()
159   Объявляет — UObject* DefaultObject = ObjectClass->GetDefaultObject();
160   Объявляет — int32 PropertyOffset = PropertyAndAddress.PropertyAddress - reinterpret_cast<uint8*>(DefaultObject);
162   Если (PropertyOffset >= 0 && PropertyOffset < int32(uint16(0xFFFF)))
164     Возвращает uint16(PropertyOffset)
168 Возвращает TOptional<uint16>()
```

<a id="sym-1468371"></a>

## UE::MovieScene::FPropertyRegistry::ResolveFastProperty

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyRegistry.cpp, строка 171 · function

```
TOptional<FResolvedFastProperty> UE::MovieScene::FPropertyRegistry::ResolveFastProperty(UObject * Object,const FMovieScenePropertyBinding & PropertyBinding,FCustomAccessorView CustomAccessors)
```

AST · строки 171–204

```
173 Если (!Object)
175   Возвращает TOptional<FResolvedFastProperty>()
178 Объявляет — UClass* Class = Object->GetClass();
180 Если (CustomAccessors.Num() != 0)
182   Объявляет — const int32 CustomPropertyIndex = CustomAccessors.FindCustomAccessorIndex(Class, PropertyBinding.PropertyPath);
183   Если (CustomPropertyIndex != INDEX_NONE)
185     Вызывает check(CustomPropertyIndex < MAX_uint16)
189     Возвращает FResolvedFastProperty(TInPlaceType<FCustomPropertyIndex>(), FCustomPropertyIndex{ static_cast<uint16>(CustomPropertyIndex) })
193 Если (PropertyBinding.CanUseClassLookup())
195   Объявляет — TOptional<uint16> FastPtrOffset = ComputeFastPropertyPtrOffset(Class, PropertyBinding);
196   Если (FastPtrOffset.IsSet())
199     Возвращает FResolvedFastProperty(TInPlaceType<uint16>(), FastPtrOffset.GetValue())
203 Возвращает TOptional<FResolvedFastProperty>()
```

<a id="sym-1468372"></a>

## UE::MovieScene::FPropertyRegistry::ResolveProperty

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyRegistry.cpp, строка 206 · function

```
TOptional<FResolvedProperty> UE::MovieScene::FPropertyRegistry::ResolveProperty(UObject * Object,const FMovieScenePropertyBinding & PropertyBinding,FCustomAccessorView CustomAccessors)
```

AST · строки 206–232

```
208 Если (!Object)
210   Возвращает TOptional<FResolvedProperty>()
213 Объявляет — TOptional< FResolvedFastProperty > FastProperty = FPropertyRegistry::ResolveFastProperty(Object, PropertyBinding, CustomAccessors);
214 Если (FastProperty.IsSet())
216   Если (const FCustomPropertyIndex* CustomIndex = FastProperty->TryGet<FCustomPropertyIndex>())
218     Возвращает FResolvedProperty(TInPlaceType<FCustomPropertyIndex>(), *CustomIndex)
220   Возвращает FResolvedProperty(TInPlaceType<uint16>(), FastProperty->Get<uint16>())
224 Объявляет — TSharedPtr<FTrackInstancePropertyBindings> SlowBindings = MakeShared<FTrackInstancePropertyBindings>(PropertyBinding.PropertyName, PropertyBinding.PropertyPath.ToString());
225 Если (!SlowBindings->HasValidBinding(*Object))
227   Вызывает UE_LOGF(LogMovieSceneECS, Warning, "Unable to resolve property '%ls' from '%ls' instance '%ls'", *PropertyBinding.PropertyPath.ToString(), *Object->GetClass()->GetName(), *Object->GetName())
228   Возвращает TOptional<FResolvedProperty>()
231 Возвращает FResolvedProperty(TInPlaceType<TSharedPtr<FTrackInstancePropertyBindings>>(), SlowBindings)
```

<a id="sym-1468373"></a>

## UE::MovieScene::FPropertyRegistry::FindPropertyDefinition

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyRegistry.cpp, строка 234 · function

```
const FPropertyDefinition * UE::MovieScene::FPropertyRegistry::FindPropertyDefinition(FComponentTypeID ComponentTypeID) const
```

Возвращает результат Algo::FindBy с аргументами Properties, ComponentTypeID, &FPropertyDefinition::PropertyType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает Algo::FindBy(Properties, ComponentTypeID, &FPropertyDefinition::PropertyType)
```

<a id="sym-1468374"></a>

## UE::MovieScene::FPropertyDefinition::SetupInitialValueProcessor

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertyRegistry.cpp, строка 240 · function

```
void UE::MovieScene::FPropertyDefinition::SetupInitialValueProcessor() const
```

AST · строки 240–252

```
242 Если (InitialValueType)
244   Объявляет — TSharedPtr<IInitialValueProcessor> InitialValueProcessor = Handler->MakeInitialValueProcessor(*this);
245   Если (InitialValueProcessor)
247     Объявляет — FEntityComponentFilter Filter;
248     Вызывает InitialValueProcessor->PopulateFilter(Filter)
249     Вызывает UMovieSceneInitialValueSystem::RegisterProcessor(InitialValueType, MoveTemp(InitialValueProcessor), MoveTemp(Filter))
```

<a id="sym-1468375"></a>

## UE::MovieScene::AddGlobalCustomAccessor

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertySystemTypes.cpp, строка 16 · function

```
void UE::MovieScene::AddGlobalCustomAccessor(const UClass * ClassType,FName PropertyPath)
```

AST · строки 16–19

```
18 Вызывает GRegisteredCustomAccessors.Add(TTuple<FObjectKey, FName>(ClassType, PropertyPath))
```

<a id="sym-1468376"></a>

## UE::MovieScene::RemoveGlobalCustomAccessor

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertySystemTypes.cpp, строка 20 · function

```
void UE::MovieScene::RemoveGlobalCustomAccessor(const UClass * ClassType,FName PropertyPath)
```

AST · строки 20–27

```
22 Если (UObjectInitialized())
24   Вызывает GRegisteredCustomAccessors.Remove(TTuple<FObjectKey, FName>(ClassType, PropertyPath))
```

<a id="sym-1468377"></a>

## UE::MovieScene::GlobalCustomAccessorExists

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertySystemTypes.cpp, строка 28 · function

```
bool UE::MovieScene::GlobalCustomAccessorExists(const UClass * ClassType,TStringView<WIDECHAR> PropertyPath)
```

AST · строки 28–36

```
30 Объявляет — FName PropertyPathName(PropertyPath.Len(), PropertyPath.GetData(), FNAME_Find);
31 Если (PropertyPathName != NAME_None)
33   Возвращает GRegisteredCustomAccessors.Contains(TTuple<FObjectKey, FName>(ClassType, PropertyPath))
35 Возвращает false
```

<a id="sym-1468378"></a>

## UE::MovieScene::GlobalCustomAccessorExists

Source/Runtime/MovieScene/Private/EntitySystem/MovieScenePropertySystemTypes.cpp, строка 37 · function

```
bool UE::MovieScene::GlobalCustomAccessorExists(const UClass * ClassType,TStringView<ANSICHAR> PropertyPath)
```

AST · строки 37–45

```
39 Объявляет — FName PropertyPathName(PropertyPath.Len(), PropertyPath.GetData(), FNAME_Find);
40 Если (PropertyPathName != NAME_None)
42   Возвращает GRegisteredCustomAccessors.Contains(TTuple<FObjectKey, FName>(ClassType, PropertyPath))
44 Возвращает false
```

<a id="sym-1468379"></a>

## UMovieSceneRootInstantiatorSystem::UMovieSceneRootInstantiatorSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneRootInstantiatorSystem.cpp, строка 13 · function

```
UMovieSceneRootInstantiatorSystem::UMovieSceneRootInstantiatorSystem(const FObjectInitializer & ObjInit)
```

AST · строки 13–21

```
14 Инициализирует — : Super(ObjInit)
16 Записывает в RelevantComponent значение UE::MovieScene::FBuiltInComponentTypes::Get()->Tags.Root
17 Если (HasAnyFlags(RF_ClassDefaultObject))
19   Вызывает DefineComponentProducer(GetClass(), UE::MovieScene::FBuiltInComponentTypes::Get()->Tags.Root)
```

<a id="sym-1468380"></a>

## UMovieSceneRootInstantiatorSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneRootInstantiatorSystem.cpp, строка 23 · function

```
void UMovieSceneRootInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 23–42

```
25 Объявляет — using namespace UE::MovieScene;
27 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
29 Объявляет — FEntityComponentFilter Filter;
30 Вызывает Filter.All({Components->Tags.Root,Components->Tags.NeedsLink})
32 Объявляет — TArray<const FEntityAllocation*> Allocations;
33 Перебор — for (const FEntityAllocation* Allocation : Linker->EntityManager.Iterate(&Filter))
35   Вызывает Allocations.Add(Allocation)
38 Перебор — for (const FEntityAllocation* Allocation : Allocations)
40   Вызывает InstantiateAllocation(Allocation)
```

<a id="sym-1468381"></a>

## UMovieSceneRootInstantiatorSystem::InstantiateAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneRootInstantiatorSystem.cpp, строка 44 · function

```
void UMovieSceneRootInstantiatorSystem::InstantiateAllocation(const UE::MovieScene::FEntityAllocation * ParentAllocation)
```

AST · строки 44–116

```
46 Объявляет — using namespace UE::MovieScene;
48 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
50 Объявляет — const FComponentMask PreservationMask = Linker->EntityManager.GetComponents()->GetPreservationMask();
52 Объявляет — FMutualComponentInitializers MutualInitializers;
53 Объявляет — FComponentMask DerivedEntityType;
55 Объявляет — FComponentMask ParentType;
56 Перебор — for (const FComponentHeader& Header : ParentAllocation->GetComponentHeaders())
58   Вызывает ParentType.Set(Header.ComponentType)
60 Вызывает Linker->EntityManager.GetComponents()->Factories.ComputeChildComponents(ParentType, DerivedEntityType)
61 Вызывает Linker->EntityManager.GetComponents()->Factories.ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType::All, DerivedEntityType, MutualInitializers)
63 Объявляет — const bool bHasAnyType = DerivedEntityType.Find(true) != INDEX_NONE;
64 Если (!bHasAnyType)
66   Завершает вызов без значения
69 Объявляет — const int32 NumToAdd = ParentAllocation->Num();
71 Объявляет — TArray<int32> ParentOffsets;
72 Вызывает ParentOffsets.Reserve(NumToAdd)
73 Цикл — for (int32 ParentOffset = 0; ParentOffset < NumToAdd; ++ParentOffset)
75   Вызывает ParentOffsets.Emplace(ParentOffset)
78 Объявляет — TArrayView<const FMovieSceneEntityID> ParentIDs = ParentAllocation->GetEntityIDs();
80 Объявляет — FEntityAllocationWriteContext WriteContext(Linker->EntityManager);
81 Объявляет — int32 CurrentParentOffset = 0;
85 Цикл с условием — while(CurrentParentOffset < NumToAdd)
88   Объявляет — int32 NumAdded = NumToAdd - CurrentParentOffset;
90   Объявляет — FEntityDataLocation NewLinkerEntities = Linker->EntityManager.AllocateContiguousEntities(DerivedEntityType, &NumAdded);
91   Объявляет — FEntityRange ChildRange{ NewLinkerEntities.Allocation, NewLinkerEntities.ComponentOffset, NumAdded };
93   Вызывает MutualInitializers.Execute(ChildRange, WriteContext)
95   Вызывает Linker->EntityManager.InitializeChildAllocation(ParentType, DerivedEntityType, ParentAllocation, MakeArrayView(ParentOffsets.GetData() + CurrentParentOffset, NumAdded), ChildRange)
97   Объявляет — TArrayView<const FMovieSceneEntityID> ChildIDs = NewLinkerEntities.Allocation->GetEntityIDs();
99   Цикл — for (int32 Index = ChildRange.Num-1; Index >= 0; --Index)
101     Объявляет — const FMovieSceneEntityID ParentID = ParentIDs[CurrentParentOffset + Index];
102     Объявляет — const FMovieSceneEntityID ChildID = ChildIDs[ChildRange.ComponentStartOffset + Index];
104     Объявляет — auto CombineChildren = [this, ChildID, &PreservationMask](FMovieSceneEntityID OldChild) { this->Linker->EntityManager.CombineComponents(ChildID, OldChild, &PreservationMask); };
108     Вызывает Linker->EntityManager.IterateImmediateChildren(ParentID, CombineChildren)
110     Вызывает Linker->EntityManager.AddComponent(ParentID, Components->Tags.NeedsUnlink, EEntityRecursion::Children)
111     Вызывает Linker->EntityManager.AddChild(ParentID, ChildID)
114   Обновляет CurrentParentOffset операцией += с NumAdded
```

<a id="sym-1468382"></a>

## UMovieSceneRootInstantiatorSystem::InstantiateAllocation::__anon01f0c8980102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneRootInstantiatorSystem.cpp, строка 105 · function

```
UMovieSceneRootInstantiatorSystem::InstantiateAllocation::__anon01f0c8980102(FMovieSceneEntityID OldChild)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [this, ChildID, &PreservationMask]
106 Вызывает this->Linker->EntityManager.CombineComponents(ChildID, OldChild, &PreservationMask)
```

<a id="sym-1468383"></a>

## UE::MovieScene::PurgeStaleTrackTemplates

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 36 · function

```
void UE::MovieScene::PurgeStaleTrackTemplates(UMovieSceneCompiledDataManager * CompiledDataManager,FMovieSceneCompiledDataID CompiledDataID)
```

AST · строки 36–68

```
38 Объявляет — FMovieSceneEvaluationTemplate* EvalTemplate = const_cast<FMovieSceneEvaluationTemplate*>(CompiledDataManager->FindTrackTemplate(CompiledDataID));
39 Если (EvalTemplate)
41   Вызывает EvalTemplate->PurgeStaleTracks()
45 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(CompiledDataID);
46 Если (Hierarchy)
48   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
50     Объявляет — UMovieSceneSequence* SubSequence = Pair.Value.GetLoadedSequence();
51     Если (!SubSequence)
53       Переходит к следующей итерации — continue;
55     Объявляет — FMovieSceneCompiledDataID SubCompiledDataID = CompiledDataManager->FindDataID(SubSequence);
56     Если (!SubCompiledDataID.IsValid())
58       Переходит к следующей итерации — continue;
61     Объявляет — FMovieSceneEvaluationTemplate* SubEvalTemplate = const_cast<FMovieSceneEvaluationTemplate*>(CompiledDataManager->FindTrackTemplate(SubCompiledDataID));
62     Если (SubEvalTemplate)
64       Вызывает SubEvalTemplate->PurgeStaleTracks()
```

<a id="sym-1468384"></a>

## UE::MovieScene::FSequenceInstance::FSequenceInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 73 · function

```
UE::MovieScene::FSequenceInstance::FSequenceInstance(TSharedRef<FSharedPlaybackState> PlaybackState)
```

AST · строки 73–93

```
74 Инициализирует — : SharedPlaybackState(PlaybackState) , SequenceID(MovieSceneSequenceID::Root) , RootOverrideSequenceID(MovieSceneSequenceID::Root) , InstanceHandle(PlaybackState->GetRootInstanceHandle()) , RootInstanceHandle(PlaybackState->GetRootInstanceHandle()) , bInitialized(false)
81 Записывает в UpdateFlags значение ESequenceInstanceUpdateFlags::None
86 Записывает в bFinished значение true
87 Записывает в bHasEverUpdated значение false
89 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST
90   Объявляет — UMovieSceneSequence* RootSequence = PlaybackState->GetRootSequence();
91   Записывает в RootSequenceName значение RootSequence->GetPathName()
```

<a id="sym-1468385"></a>

## UE::MovieScene::FSequenceInstance::FSequenceInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 95 · function

```
UE::MovieScene::FSequenceInstance::FSequenceInstance(TSharedRef<FSharedPlaybackState> PlaybackState,FInstanceHandle InInstanceHandle,FInstanceHandle InParentInstanceHandle,FMovieSceneSequenceID InSequenceID)
```

AST · строки 95–110

```
96 Инициализирует — : SharedPlaybackState(PlaybackState) , SequenceID(InSequenceID) , RootOverrideSequenceID(MovieSceneSequenceID::Invalid) , InstanceHandle(InInstanceHandle) , ParentInstanceHandle(InParentInstanceHandle) , RootInstanceHandle(PlaybackState->GetRootInstanceHandle()) , bInitialized(false)
104 Записывает в UpdateFlags значение ESequenceInstanceUpdateFlags::None
108 Записывает в bFinished значение false
109 Записывает в bHasEverUpdated значение false
```

<a id="sym-1468386"></a>

## UE::MovieScene::FSequenceInstance::Initialize

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 112 · function

```
void UE::MovieScene::FSequenceInstance::Initialize()
```

AST · строки 112–118

```
114 Вызывает ensureMsgf(!bInitialized, TEXT("This instance was already initialized!"))
115 Записывает в bInitialized значение true
117 Вызывает InvalidateCachedData()
```

<a id="sym-1468387"></a>

## UE::MovieScene::FSequenceInstance::~FSequenceInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 120 · function

```
UE::MovieScene::FSequenceInstance::~FSequenceInstance()
```

AST · строки 120–132

```
122 Объявляет — const int32 RefCount = SharedPlaybackState.GetSharedReferenceCount();
123 Если (!ensureAlwaysMsgf( RootInstanceHandle != InstanceHandle || RefCount == 1, TEXT("References to SharedPlaybackState should not be held past the lifetime of its root sequence instance. SharedPlaybackState has %d references."), RefCount))
128   Ветка препроцессора — #if !UE_BUILD_SHIPPING
129     Вызывает SharedPlaybackState->SetDebugBreakOnDestroy()
```

<a id="sym-1468388"></a>

## UE::MovieScene::FSequenceInstance::FSequenceInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 134 · prototype

```
UE::MovieScene::FSequenceInstance::FSequenceInstance(FSequenceInstance &&)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468389"></a>

## UE::MovieScene::FSequenceInstance::operator =

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 136 · prototype

```
FSequenceInstance & UE::MovieScene::FSequenceInstance::operator =(FSequenceInstance &&)
```

Явное объявление · строки 136–136

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1468390"></a>

## UE::MovieScene::FSequenceInstance::GetPlayer

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 138 · function

```
IMovieScenePlayer * UE::MovieScene::FSequenceInstance::GetPlayer() const
```

Возвращает результат FPlayerIndexPlaybackCapability::GetPlayer с аргументами SharedPlaybackState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState)
```

<a id="sym-1468391"></a>

## UE::MovieScene::FSequenceInstance::GetPlayerIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 143 · function

```
uint16 UE::MovieScene::FSequenceInstance::GetPlayerIndex() const
```

Возвращает результат FPlayerIndexPlaybackCapability::GetPlayerIndex с аргументами SharedPlaybackState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает FPlayerIndexPlaybackCapability::GetPlayerIndex(SharedPlaybackState)
```

<a id="sym-1468392"></a>

## UE::MovieScene::FSequenceInstance::InitializeLegacyEvaluator

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 148 · function

```
void UE::MovieScene::FSequenceInstance::InitializeLegacyEvaluator()
```

AST · строки 148–199

```
150 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
151 Объявляет — const FMovieSceneCompiledDataID RootCompiledDataID = SharedPlaybackState->GetRootCompiledDataID();
152 Объявляет — const FMovieSceneCompiledDataEntry& CompiledEntry = CompiledDataManager->GetEntryRef(RootCompiledDataID);
154 Если (EnumHasAnyFlags(CompiledEntry.AccumulatedMask, EMovieSceneSequenceCompilerMask::EvaluationTemplate))
156   Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
157   Если (!Player)
159     Если (ILegacyPlayerProviderPlaybackCapability* LegacyPlayerProvider = SharedPlaybackState->FindCapability<ILegacyPlayerProviderPlaybackCapability>())
161       Вызывает UE_LOGF(LogMovieScene, Log, "Initializing a legacy player for sequence '%ls'.", *GetNameSafe(SharedPlaybackState->GetRootSequence()))
162       Записывает в Player значение LegacyPlayerProvider->CreateLegacyPlayer(SharedPlaybackState)
163       Если (Player)
165         Вызывает SharedPlaybackState->SetOrAddCapability<FPlayerIndexPlaybackCapability>(Player->GetUniqueIndex())
169   Если (!Player)
171     Вызывает UE_LOGF(LogMovieScene, Log, "Initializing a default legacy player for sequence '%ls'.", *GetNameSafe(SharedPlaybackState->GetRootSequence()))
172     Вызывает InitializeLegacyPlayer()
173     Записывает в Player значение LegacyPlayer.Get()
174     Если (ensure(Player))
176       Вызывает SharedPlaybackState->SetOrAddCapability<FPlayerIndexPlaybackCapability>(Player->GetUniqueIndex())
179   Если (ensureMsgf(Player, TEXT("Sequence has legacy templates but no player! Legacy tracks will be disabled!")))
181     Обновляет UpdateFlags операцией |= с ESequenceInstanceUpdateFlags::HasLegacyTemplates
183     Если (!LegacyEvaluator)
185       Записывает в LegacyEvaluator значение MakeUnique<FMovieSceneTrackEvaluator>(CompiledEntry.GetSequence(), RootCompiledDataID, CompiledDataManager)
189 Иначе
189   Если (LegacyEvaluator)
191     Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
192     Если (ensureMsgf(Player, TEXT("Sequence needs to teardown legacy evaluator, but has no player! Legacy track evaluators will leak!")))
194       Вызывает LegacyEvaluator->Finish(*Player)
195       Записывает в LegacyEvaluator значение nullptr
197     Обновляет UpdateFlags операцией &= с ~ESequenceInstanceUpdateFlags::HasLegacyTemplates
```

<a id="sym-1468393"></a>

## UE::MovieScene::FSequenceInstance::InitializeLegacyPlayer

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 201 · function

```
void UE::MovieScene::FSequenceInstance::InitializeLegacyPlayer()
```

AST · строки 201–209

```
203 Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
204 Если (!Player)
206   Записывает в LegacyPlayer значение MakeUnique<FMovieSceneLegacyPlayer>(SharedPlaybackState)
207   Вызывает SharedPlaybackState->AddCapability<FPlayerIndexPlaybackCapability>(LegacyPlayer->GetUniqueIndex())
```

<a id="sym-1468394"></a>

## UE::MovieScene::FSequenceInstance::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 211 · function

```
void UE::MovieScene::FSequenceInstance::InvalidateCachedData(ESequenceInstanceInvalidationType InvalidationType)
```

AST · строки 211–287

```
213 Вызывает ensureMsgf(bInitialized, TEXT("Sequence instance hasn't been initialized yet!"))
215 Объявляет — UMovieSceneSequence* RootSequence = SharedPlaybackState->GetRootSequence();
216 Если (!ensureMsgf(RootSequence, TEXT("Sequence instance has a null root sequence!")))
218   Завершает вызов без значения
221 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
222 Если (!ensureMsgf( CompiledDataManager, TEXT("Sequence instance (%s) has no compiled data manager! Re-building a default one."), *RootSequence->GetPathName()))
227   Записывает в CompiledDataManager значение UMovieSceneCompiledDataManager::GetPrecompiledData()
230 Объявляет — FMovieSceneCompiledDataID RootCompiledDataID = SharedPlaybackState->GetRootCompiledDataID();
231 Если (!ensureMsgf( RootCompiledDataID.IsValid(), TEXT("Sequence instance (%s) has invalid data ID for root sequence! Re-building it."), *RootSequence->GetPathName()))
236   Записывает в RootCompiledDataID значение CompiledDataManager->GetDataID(RootSequence)
239 Если (!ensureMsgf( CompiledDataManager->ValidateEntry(RootCompiledDataID, RootSequence), TEXT("Sequence instance (%s) has invalid data ID for root sequence! Aborting invalidation of cached data."), *RootSequence->GetPathName()))
244   Завершает вызов без значения
247 Вызывает Ledger.Invalidate()
249 Записывает в UpdateFlags значение ESequenceInstanceUpdateFlags::None
251 Объявляет — FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>();
253 Если (SequenceID == MovieSceneSequenceID::Root)
255   Вызывает SharedPlaybackState->InvalidateCachedData()
257   Если (State)
259     Вызывает State->AssignSequence(SequenceID, *SharedPlaybackState->GetRootSequence(), SharedPlaybackState)
263   Если (!VolatilityManager)
265     Записывает в VolatilityManager значение FCompiledDataVolatilityManager::Construct(SharedPlaybackState)
268   Вызывает ISequenceUpdater::FactoryInstance(SequenceUpdater, CompiledDataManager, RootCompiledDataID)
270   Вызывает SequenceUpdater->InvalidateCachedData(SharedPlaybackState, InvalidationType)
271   Вызывает SequenceUpdater->PopulateUpdateFlags(SharedPlaybackState, UpdateFlags)
273   Если (LegacyEvaluator)
275     Вызывает LegacyEvaluator->InvalidateCachedData()
278   Вызывает InitializeLegacyEvaluator()
280 Иначе
280   Если (UMovieSceneSequence* SubSequence = SharedPlaybackState->GetSequence(SequenceID))
282     Если (State)
284       Вызывает State->AssignSequence(SequenceID, *SubSequence, SharedPlaybackState)
```

<a id="sym-1468395"></a>

## UE::MovieScene::FSequenceInstance::ConditionalRecompile

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 289 · function

```
bool UE::MovieScene::FSequenceInstance::ConditionalRecompile()
```

AST · строки 289–303

```
291 Вызывает ensureMsgf(bInitialized, TEXT("This instance hasn't been initialized yet!"))
293 Если (VolatilityManager)
295   Если (VolatilityManager->ConditionalRecompile())
297     Вызывает InvalidateCachedData(ESequenceInstanceInvalidationType::DataChanged)
298     Возвращает true
302 Возвращает false
```

<a id="sym-1468396"></a>

## UE::MovieScene::FSequenceInstance::DissectContext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 305 · function

```
void UE::MovieScene::FSequenceInstance::DissectContext(const FMovieSceneContext & InContext,TArray<TRange<FFrameTime>> & OutDissections)
```

AST · строки 305–314

```
307 Вызывает ensureMsgf(bInitialized, TEXT("This instance hasn't been initialized yet!"))
309 Если (EnumHasAnyFlags(UpdateFlags, ESequenceInstanceUpdateFlags::NeedsDissection))
311   Вызывает check(SequenceID == MovieSceneSequenceID::Root)
312   Вызывает SequenceUpdater->DissectContext(SharedPlaybackState, InContext, OutDissections)
```

<a id="sym-1468397"></a>

## UE::MovieScene::FSequenceInstance::Start

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 316 · function

```
void UE::MovieScene::FSequenceInstance::Start(const FMovieSceneContext & InContext)
```

AST · строки 316–327

```
318 Вызывает ensureMsgf(bInitialized, TEXT("This instance hasn't been initialized yet!"))
319 Вызывает ensureMsgf(SequenceID == MovieSceneSequenceID::Root, TEXT("Only root sequences should be started"))
321 Записывает в bFinished значение false
322 Записывает в bHasEverUpdated значение true
324 Вызывает check(RootInstanceHandle == InstanceHandle)
326 Вызывает SequenceUpdater->Start(SharedPlaybackState, InContext)
```

<a id="sym-1468398"></a>

## UE::MovieScene::FSequenceInstance::Update

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 329 · function

```
void UE::MovieScene::FSequenceInstance::Update(const FMovieSceneContext & InContext)
```

AST · строки 329–347

```
331 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_SequenceInstanceUpdate)
332 Вызывает SCOPE_CYCLE_UOBJECT(ContextScope, SharedPlaybackState->GetRootSequence())
334 Вызывает ensureMsgf(bInitialized, TEXT("This instance hasn't been initialized yet!"))
336 Записывает в bHasEverUpdated значение true
338 Если (bFinished)
340   Вызывает Start(InContext)
343 Вызывает check(RootInstanceHandle == InstanceHandle)
345 Записывает в Context значение InContext
346 Вызывает SequenceUpdater->Update(SharedPlaybackState, InContext)
```

<a id="sym-1468399"></a>

## UE::MovieScene::FSequenceInstance::CanFinishImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 349 · function

```
bool UE::MovieScene::FSequenceInstance::CanFinishImmediately() const
```

AST · строки 349–359

```
351 Если (SequenceUpdater)
353   Вызывает check(RootInstanceHandle == InstanceHandle)
355   Возвращает SequenceUpdater->CanFinishImmediately(SharedPlaybackState)
358 Возвращает true
```

<a id="sym-1468400"></a>

## UE::MovieScene::FSequenceInstance::Finish

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 361 · function

```
void UE::MovieScene::FSequenceInstance::Finish()
```

AST · строки 361–400

```
363 Если (IsRootSequence() && !bHasEverUpdated)
365   Завершает вызов без значения
368 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
369 Вызывает Linker->EntityManager.IncrementSystemSerial()
370 Записывает в bFinished значение true
371 Вызывает Ledger.UnlinkEverything(Linker)
373 Записывает в Ledger значение FEntityLedger()
375 Если (SequenceUpdater)
377   Вызывает check(RootInstanceHandle == InstanceHandle)
378   Вызывает SequenceUpdater->Finish(SharedPlaybackState)
381 Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
382 Если (LegacyEvaluator && ensure(Player))
384   Вызывает LegacyEvaluator->Finish(*Player)
387 Если (IsRootSequence())
389   Если (FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>())
391     Вызывает SpawnRegister->ForgetExternallyOwnedSpawnedObjects(SharedPlaybackState)
392     Вызывает SpawnRegister->CleanUp(SharedPlaybackState)
395   Если (Player && Player->PreAnimatedState.IsCapturingGlobalPreAnimatedState())
397     Вызывает Linker->PreAnimatedState.RestoreGlobalState(FRestoreStateParams{ Linker, RootInstanceHandle })
```

<a id="sym-1468401"></a>

## UE::MovieScene::FSequenceInstance::PreEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 402 · function

```
void UE::MovieScene::FSequenceInstance::PreEvaluation()
```

AST · строки 402–417

```
404 Если (!EnumHasAnyFlags(UpdateFlags, ESequenceInstanceUpdateFlags::NeedsPreEvaluation))
406   Завершает вызов без значения
409 Если (IsRootSequence())
411   Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
412   Если (Player)
414     Вызывает Player->PreEvaluation(Context)
```

<a id="sym-1468402"></a>

## UE::MovieScene::FSequenceInstance::RunLegacyTrackTemplates

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 419 · function

```
void UE::MovieScene::FSequenceInstance::RunLegacyTrackTemplates()
```

AST · строки 419–436

```
421 Если (LegacyEvaluator)
423   Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
424   Если (Player)
426     Если (bFinished)
428       Вызывает LegacyEvaluator->Finish(*Player)
430     Иначе
432       Вызывает LegacyEvaluator->Evaluate(Context, *Player, RootOverrideSequenceID)
```

<a id="sym-1468403"></a>

## UE::MovieScene::FSequenceInstance::PostEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 438 · function

```
void UE::MovieScene::FSequenceInstance::PostEvaluation()
```

AST · строки 438–472

```
440 Если (IsRootSequence() && EnumHasAnyFlags(UpdateFlags, ESequenceInstanceUpdateFlags::NeedsPostEvaluation))
442   Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
443   Если (Player)
445     Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_SequenceInstancePostUpdate)
459     Объявляет — const bool bShouldPurgeTemplates = VolatilityManager && LegacyEvaluator;
461     Объявляет — UMovieSceneCompiledDataManager* LocalCompiledDataManager = bShouldPurgeTemplates ? Player->GetEvaluationTemplate().GetCompiledDataManager() : nullptr;
462     Объявляет — FMovieSceneCompiledDataID LocalCompiledDataID = bShouldPurgeTemplates ? Player->GetEvaluationTemplate().GetCompiledDataID() : FMovieSceneCompiledDataID();
464     Вызывает Player->PostEvaluation(Context)
466     Если (LocalCompiledDataManager)
468       Вызывает PurgeStaleTrackTemplates(LocalCompiledDataManager, LocalCompiledDataID)
```

<a id="sym-1468404"></a>

## UE::MovieScene::FSequenceInstance::DestroyImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 474 · function

```
void UE::MovieScene::FSequenceInstance::DestroyImmediately()
```

AST · строки 474–488

```
476 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
478 Если (!Ledger.IsEmpty() && ensure(Linker))
480   Вызывает UE_LOGF(LogMovieSceneECS, Verbose, "Instance being destroyed without first having been finished by calling Finish()")
481   Вызывает Ledger.UnlinkEverything(Linker, EUnlinkEverythingMode::CleanGarbage)
484 Если (SequenceUpdater)
486   Вызывает SequenceUpdater->Destroy(SharedPlaybackState)
```

<a id="sym-1468405"></a>

## UE::MovieScene::FSequenceInstance::OverrideRootSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 490 · function

```
void UE::MovieScene::FSequenceInstance::OverrideRootSequence(FMovieSceneSequenceID NewRootSequenceID)
```

AST · строки 490–499

```
492 Если (SequenceUpdater)
494   Вызывает check(RootInstanceHandle == InstanceHandle)
495   Вызывает SequenceUpdater->OverrideRootSequence(SharedPlaybackState, NewRootSequenceID)
498 Записывает в RootOverrideSequenceID значение NewRootSequenceID
```

<a id="sym-1468406"></a>

## UE::MovieScene::FSequenceInstance::EvaluateCondition

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 501 · function

```
bool UE::MovieScene::FSequenceInstance::EvaluateCondition(const FGuid & BindingID,const FMovieSceneSequenceID & InSequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject) const
```

AST · строки 501–508

```
503 Если (SequenceUpdater)
505   Возвращает SequenceUpdater->EvaluateCondition(BindingID, InSequenceID, Condition, ConditionOwnerObject, SharedPlaybackState)
507 Возвращает true
```

<a id="sym-1468407"></a>

## UE::MovieScene::FSequenceInstance::FindSubInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 510 · function

```
FInstanceHandle UE::MovieScene::FSequenceInstance::FindSubInstance(FMovieSceneSequenceID SubSequenceID) const
```

AST · строки 510–513

```
512 Возвращает SequenceUpdater ? SequenceUpdater->FindSubInstance(SubSequenceID) : FInstanceHandle()
```

<a id="sym-1468408"></a>

## UE::MovieScene::FSequenceInstance::FindEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 515 · function

```
FMovieSceneEntityID UE::MovieScene::FSequenceInstance::FindEntity(UObject * Owner,uint32 EntityID) const
```

AST с фрагментами · строки 515–518

```
517 Возвращает Ledger.FindImportedEntity(FMovieSceneEvaluationFieldEntityKey{ decltype(FMovieSceneEvaluationFieldEntityKey::EntityOwner)(Owner), EntityID })
```

<a id="sym-1468409"></a>

## UE::MovieScene::FSequenceInstance::FindEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 520 · function

```
void UE::MovieScene::FSequenceInstance::FindEntities(UObject * Owner,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

Передаёт управление Ledger.FindImportedEntities с аргументами Owner, OutEntityIDs. Сам вызов записан как отдельная инструкция.

AST · строки 520–523

```
522 Вызывает Ledger.FindImportedEntities(Owner, OutEntityIDs)
```

<a id="sym-1468410"></a>

## UE::MovieScene::FSequenceInstance::GetSubSequencePath

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 525 · function

```
FSubSequencePath UE::MovieScene::FSequenceInstance::GetSubSequencePath() const
```

Возвращает результат FSubSequencePath с аргументами SequenceID, SharedPlaybackState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает FSubSequencePath(SequenceID, SharedPlaybackState)
```

<a id="sym-1468411"></a>

## UE::MovieScene::FSequenceInstance::ConditionalRecompile

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 530 · function

```
bool UE::MovieScene::FSequenceInstance::ConditionalRecompile(UMovieSceneEntitySystemLinker * Linker)
```

Возвращает результат ConditionalRecompile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает ConditionalRecompile()
```

<a id="sym-1468412"></a>

## UE::MovieScene::FSequenceInstance::DissectContext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 535 · function

```
void UE::MovieScene::FSequenceInstance::DissectContext(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneContext & InContext,TArray<TRange<FFrameTime>> & OutDissections)
```

Передаёт управление DissectContext с аргументами InContext, OutDissections. Сам вызов записан как отдельная инструкция.

AST · строки 535–538

```
537 Вызывает DissectContext(InContext, OutDissections)
```

<a id="sym-1468413"></a>

## UE::MovieScene::FSequenceInstance::Start

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 540 · function

```
void UE::MovieScene::FSequenceInstance::Start(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneContext & InContext)
```

Передаёт управление Start с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 540–543

```
542 Вызывает Start(InContext)
```

<a id="sym-1468414"></a>

## UE::MovieScene::FSequenceInstance::PreEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 545 · function

```
void UE::MovieScene::FSequenceInstance::PreEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

Передаёт управление PreEvaluation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 545–548

```
547 Вызывает PreEvaluation()
```

<a id="sym-1468415"></a>

## UE::MovieScene::FSequenceInstance::Update

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 550 · function

```
void UE::MovieScene::FSequenceInstance::Update(UMovieSceneEntitySystemLinker * Linker,const FMovieSceneContext & InContext)
```

Передаёт управление Update с аргументами InContext. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает Update(InContext)
```

<a id="sym-1468416"></a>

## UE::MovieScene::FSequenceInstance::CanFinishImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 555 · function

```
bool UE::MovieScene::FSequenceInstance::CanFinishImmediately(UMovieSceneEntitySystemLinker * Linker) const
```

Возвращает результат CanFinishImmediately без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает CanFinishImmediately()
```

<a id="sym-1468417"></a>

## UE::MovieScene::FSequenceInstance::Finish

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 560 · function

```
void UE::MovieScene::FSequenceInstance::Finish(UMovieSceneEntitySystemLinker * Linker)
```

Передаёт управление Finish без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 560–563

```
562 Вызывает Finish()
```

<a id="sym-1468418"></a>

## UE::MovieScene::FSequenceInstance::PostEvaluation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 565 · function

```
void UE::MovieScene::FSequenceInstance::PostEvaluation(UMovieSceneEntitySystemLinker * Linker)
```

Передаёт управление PostEvaluation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает PostEvaluation()
```

<a id="sym-1468419"></a>

## UE::MovieScene::FSequenceInstance::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 570 · function

```
void UE::MovieScene::FSequenceInstance::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

Передаёт управление InvalidateCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает InvalidateCachedData()
```

<a id="sym-1468420"></a>

## UE::MovieScene::FSequenceInstance::DestroyImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 575 · function

```
void UE::MovieScene::FSequenceInstance::DestroyImmediately(UMovieSceneEntitySystemLinker * Linker)
```

Передаёт управление DestroyImmediately без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 575–578

```
577 Вызывает DestroyImmediately()
```

<a id="sym-1468421"></a>

## UE::MovieScene::FSequenceInstance::OverrideRootSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceInstance.cpp, строка 580 · function

```
void UE::MovieScene::FSequenceInstance::OverrideRootSequence(UMovieSceneEntitySystemLinker * Linker,FMovieSceneSequenceID NewRootSequenceID)
```

Передаёт управление OverrideRootSequence с аргументами NewRootSequenceID. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает OverrideRootSequence(NewRootSequenceID)
```

<a id="sym-1468422"></a>

## UE::MovieScene::FSequenceUpdater_Flat::FSequenceUpdater_Flat

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 45 · prototype

```
UE::MovieScene::FSequenceUpdater_Flat::FSequenceUpdater_Flat(FMovieSceneCompiledDataID InCompiledDataID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468456)

<a id="sym-1468423"></a>

## UE::MovieScene::FSequenceUpdater_Flat::~FSequenceUpdater_Flat

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 46 · prototype

```
UE::MovieScene::FSequenceUpdater_Flat::~FSequenceUpdater_Flat()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468457)

<a id="sym-1468424"></a>

## UE::MovieScene::FSequenceUpdater_Flat::PopulateUpdateFlags

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 48 · prototype

```
void UE::MovieScene::FSequenceUpdater_Flat::PopulateUpdateFlags(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceUpdateFlags & OutUpdateFlags)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468459)

<a id="sym-1468425"></a>

## UE::MovieScene::FSequenceUpdater_Flat::DissectContext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 49 · prototype

```
void UE::MovieScene::FSequenceUpdater_Flat::DissectContext(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context,TArray<TRange<FFrameTime>> & OutDissections)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468460)

<a id="sym-1468426"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Start

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 50 · prototype

```
void UE::MovieScene::FSequenceUpdater_Flat::Start(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & InContext)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468461)

<a id="sym-1468427"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Update

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 51 · prototype

```
void UE::MovieScene::FSequenceUpdater_Flat::Update(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468462)

<a id="sym-1468428"></a>

## UE::MovieScene::FSequenceUpdater_Flat::CanFinishImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 52 · prototype

```
bool UE::MovieScene::FSequenceUpdater_Flat::CanFinishImmediately(TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468463)

<a id="sym-1468429"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Finish

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 53 · prototype

```
void UE::MovieScene::FSequenceUpdater_Flat::Finish(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468464)

<a id="sym-1468430"></a>

## UE::MovieScene::FSequenceUpdater_Flat::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 54 · prototype

```
void UE::MovieScene::FSequenceUpdater_Flat::InvalidateCachedData(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceInvalidationType InvalidationType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468466)

<a id="sym-1468431"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Destroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 55 · prototype

```
void UE::MovieScene::FSequenceUpdater_Flat::Destroy(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468465)

<a id="sym-1468432"></a>

## UE::MovieScene::FSequenceUpdater_Flat::MigrateToHierarchical

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 56 · prototype

```
TUniquePtr<ISequenceUpdater> UE::MovieScene::FSequenceUpdater_Flat::MigrateToHierarchical()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468458)

<a id="sym-1468433"></a>

## UE::MovieScene::FSequenceUpdater_Flat::FindSubInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 57 · function

```
FInstanceHandle UE::MovieScene::FSequenceUpdater_Flat::FindSubInstance(FMovieSceneSequenceID SubSequenceID) const
```

Возвращает результат FInstanceHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FInstanceHandle()
```

<a id="sym-1468434"></a>

## UE::MovieScene::FSequenceUpdater_Flat::OverrideRootSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 58 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::OverrideRootSequence(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID NewRootOverrideSequenceID)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1468435"></a>

## UE::MovieScene::FSequenceUpdater_Flat::EvaluateCondition

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 59 · prototype

```
bool UE::MovieScene::FSequenceUpdater_Flat::EvaluateCondition(const FGuid & BindingID,const FMovieSceneSequenceID & SequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468467)

<a id="sym-1468436"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::FSequenceUpdater_Hierarchical

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 80 · prototype

```
UE::MovieScene::FSequenceUpdater_Hierarchical::FSequenceUpdater_Hierarchical(FMovieSceneCompiledDataID InCompiledDataID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468468)

<a id="sym-1468437"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::~FSequenceUpdater_Hierarchical

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 82 · prototype

```
UE::MovieScene::FSequenceUpdater_Hierarchical::~FSequenceUpdater_Hierarchical()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468469)

<a id="sym-1468438"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::PopulateUpdateFlags

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 84 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::PopulateUpdateFlags(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceUpdateFlags & OutUpdateFlags)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468470)

<a id="sym-1468439"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::DissectContext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 85 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::DissectContext(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context,TArray<TRange<FFrameTime>> & OutDissections)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468471)

<a id="sym-1468440"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Start

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 86 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Start(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & InContext)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468474)

<a id="sym-1468441"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Update

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 87 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Update(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468475)

<a id="sym-1468442"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::CanFinishImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 88 · prototype

```
bool UE::MovieScene::FSequenceUpdater_Hierarchical::CanFinishImmediately(TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468476)

<a id="sym-1468443"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Finish

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 89 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Finish(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468477)

<a id="sym-1468444"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 90 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::InvalidateCachedData(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceInvalidationType InvalidationType)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468479)

<a id="sym-1468445"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Destroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 91 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Destroy(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468478)

<a id="sym-1468446"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::MigrateToHierarchical

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 92 · function

```
TUniquePtr<ISequenceUpdater> UE::MovieScene::FSequenceUpdater_Hierarchical::MigrateToHierarchical()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 92–92

```
92 Возвращает nullptr
```

<a id="sym-1468447"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::FindSubInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 93 · function

```
FInstanceHandle UE::MovieScene::FSequenceUpdater_Hierarchical::FindSubInstance(FMovieSceneSequenceID SubSequenceID) const
```

AST · строки 93–93

```
93 Возвращает SequenceInstances.FindRef(SubSequenceID).Handle
```

<a id="sym-1468448"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::OverrideRootSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 94 · prototype

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::OverrideRootSequence(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID NewRootOverrideSequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468473)

<a id="sym-1468449"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::EvaluateCondition

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 95 · prototype

```
bool UE::MovieScene::FSequenceUpdater_Hierarchical::EvaluateCondition(const FGuid & BindingID,const FMovieSceneSequenceID & SequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468481)

<a id="sym-1468450"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::UpdateEntitiesForSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 99 · prototype

```
TRange<FFrameNumber> UE::MovieScene::FSequenceUpdater_Hierarchical::UpdateEntitiesForSequence(const FMovieSceneEntityComponentField * ComponentField,FFrameTime SequenceTime,FMovieSceneEvaluationFieldEntitySet & OutEntities)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468480)

<a id="sym-1468451"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::GetOrCreateSequenceInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 101 · prototype

```
FInstanceHandle UE::MovieScene::FSequenceUpdater_Hierarchical::GetOrCreateSequenceInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,UMovieSceneSequence * SubSequence,const FMovieSceneSequenceHierarchy * Hierarchy,FInstanceRegistry * InstanceRegistry,FMovieSceneSequenceID SequenceID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468472)

<a id="sym-1468452"></a>

## UE::MovieScene::DissectRange

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 127 · function

```
void UE::MovieScene::DissectRange(TArrayView<const FMovieSceneDeterminismFenceWithSubframe> InDissectionTimes,const TRange<FFrameTime> & Bounds,TArray<TRange<FFrameTime>> & OutDissections)
```

AST · строки 127–159

```
129 Если (InDissectionTimes.Num() == 0)
131   Завершает вызов без значения
134 Объявляет — TRangeBound<FFrameTime> LowerBound = Bounds.GetLowerBound();
136 Цикл — for (int32 Index = 0; Index < InDissectionTimes.Num(); ++Index)
138   Объявляет — FMovieSceneDeterminismFenceWithSubframe DissectionFence = InDissectionTimes[Index];
140   Объявляет — TRange<FFrameTime> Dissection = DissectionFence.bInclusive ? TRange<FFrameTime>(LowerBound, TRangeBound<FFrameTime>::Inclusive(DissectionFence.FrameTime)) : TRange<FFrameTime>(LowerBound, TRangeBound<FFrameTime>::Exclusive(DissectionFence.FrameTime));
144   Если (!Dissection.IsEmpty())
146     Вызывает ensureAlwaysMsgf(Bounds.Contains(Dissection), TEXT("Dissection specified for a range outside of the current bounds"))
148     Вызывает OutDissections.Add(Dissection)
150     Записывает в LowerBound значение TRangeBound<FFrameTime>::FlipInclusion(Dissection.GetUpperBound())
154 Объявляет — TRange<FFrameTime> TailRange(LowerBound, Bounds.GetUpperBound());
155 Если (!TailRange.IsEmpty())
157   Вызывает OutDissections.Add(TailRange)
```

<a id="sym-1468453"></a>

## UE::MovieScene::DissectRange

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 161 · function

```
void UE::MovieScene::DissectRange(TArrayView<const FMovieSceneDeterminismFence> InDissectionTimes,const TRange<FFrameTime> & Bounds,TArray<TRange<FFrameTime>> & OutDissections)
```

AST · строки 161–193

```
163 Если (InDissectionTimes.Num() == 0)
165   Завершает вызов без значения
168 Объявляет — TRangeBound<FFrameTime> LowerBound = Bounds.GetLowerBound();
170 Цикл — for (int32 Index = 0; Index < InDissectionTimes.Num(); ++Index)
172   Объявляет — FMovieSceneDeterminismFence DissectionFence = InDissectionTimes[Index];
174   Объявляет — TRange<FFrameTime> Dissection = DissectionFence.bInclusive ? TRange<FFrameTime>(LowerBound, TRangeBound<FFrameTime>::Inclusive(DissectionFence.FrameNumber)) : TRange<FFrameTime>(LowerBound, TRangeBound<FFrameTime>::Exclusive(DissectionFence.FrameNumber));
178   Если (!Dissection.IsEmpty())
180     Вызывает ensureAlwaysMsgf(Bounds.Contains(Dissection), TEXT("Dissection specified for a range outside of the current bounds"))
182     Вызывает OutDissections.Add(Dissection)
184     Записывает в LowerBound значение TRangeBound<FFrameTime>::FlipInclusion(Dissection.GetUpperBound())
188 Объявляет — TRange<FFrameTime> TailRange(LowerBound, Bounds.GetUpperBound());
189 Если (!TailRange.IsEmpty())
191   Вызывает OutDissections.Add(TailRange)
```

<a id="sym-1468454"></a>

## UE::MovieScene::GetFencesWithinRange

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 195 · function

```
TArrayView<const FMovieSceneDeterminismFence> UE::MovieScene::GetFencesWithinRange(TArrayView<const FMovieSceneDeterminismFence> Fences,const TRange<FFrameTime> & Boundary)
```

AST · строки 195–227

```
197 Если (Fences.Num() == 0 || Boundary.IsEmpty())
199   Возвращает TArrayView<const FMovieSceneDeterminismFence>()
203 Объявляет — const int32 StartFence = Boundary.GetLowerBound().IsOpen() ? 0 : Boundary.GetLowerBound().IsInclusive() && Boundary.GetLowerBoundValue().GetSubFrame() == 0.0 ? Algo::LowerBoundBy(Fences, Boundary.GetLowerBoundValue().FrameNumber, &FMovieSceneDeterminismFence::FrameNumber) : Algo::UpperBoundBy(Fences, Boundary.GetLowerBoundValue().FrameNumber, &FMovieSceneDeterminismFence::FrameNumber);
209 Если (StartFence >= Fences.Num())
211   Возвращает TArrayView<const FMovieSceneDeterminismFence>()
214 Объявляет — const int32 EndFence = Boundary.GetUpperBound().IsOpen() ? 0 : Boundary.GetUpperBound().IsInclusive() && Boundary.GetUpperBoundValue().GetSubFrame() == 0.0 ? Algo::LowerBoundBy(Fences, Boundary.GetUpperBoundValue().FrameNumber, &FMovieSceneDeterminismFence::FrameNumber) : Algo::UpperBoundBy(Fences, Boundary.GetUpperBoundValue().FrameNumber, &FMovieSceneDeterminismFence::FrameNumber);
220 Объявляет — const int32 NumFences = FMath::Max(0, EndFence - StartFence);
221 Если (NumFences == 0)
223   Возвращает TArrayView<const FMovieSceneDeterminismFence>()
226 Возвращает MakeArrayView(Fences.GetData() + StartFence, NumFences)
```

<a id="sym-1468455"></a>

## UE::MovieScene::ISequenceUpdater::FactoryInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 230 · function

```
void UE::MovieScene::ISequenceUpdater::FactoryInstance(TUniquePtr<ISequenceUpdater> & OutPtr,UMovieSceneCompiledDataManager * CompiledDataManager,FMovieSceneCompiledDataID CompiledDataID)
```

AST · строки 230–253

```
232 Объявляет — const bool bHierarchical = CompiledDataManager->FindHierarchy(CompiledDataID) != nullptr;
234 Если (!OutPtr)
236   Если (!bHierarchical)
238     Записывает в OutPtr значение MakeUnique<FSequenceUpdater_Flat>(CompiledDataID)
240   Иначе
242     Записывает в OutPtr значение MakeUnique<FSequenceUpdater_Hierarchical>(CompiledDataID)
245 Иначе
245   Если (bHierarchical)
247     Объявляет — TUniquePtr<ISequenceUpdater> NewHierarchical = OutPtr->MigrateToHierarchical();
248     Если (NewHierarchical)
250       Записывает в OutPtr значение MoveTemp(NewHierarchical)
```

<a id="sym-1468456"></a>

## UE::MovieScene::FSequenceUpdater_Flat::FSequenceUpdater_Flat

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 255 · function

```
UE::MovieScene::FSequenceUpdater_Flat::FSequenceUpdater_Flat(FMovieSceneCompiledDataID InCompiledDataID)
```

AST · строки 255–259

```
256 Инициализирует — : CompiledDataID(InCompiledDataID)
258 Записывает в CachedEntityRange значение TRange<FFrameNumber>::Empty()
```

<a id="sym-1468457"></a>

## UE::MovieScene::FSequenceUpdater_Flat::~FSequenceUpdater_Flat

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 261 · function

```
UE::MovieScene::FSequenceUpdater_Flat::~FSequenceUpdater_Flat()
```

AST · строки 261–263

```
262 Пустое тело функции.
```

<a id="sym-1468458"></a>

## UE::MovieScene::FSequenceUpdater_Flat::MigrateToHierarchical

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 265 · function

```
TUniquePtr<ISequenceUpdater> UE::MovieScene::FSequenceUpdater_Flat::MigrateToHierarchical()
```

AST · строки 265–268

```
267 Возвращает MakeUnique<FSequenceUpdater_Hierarchical>(CompiledDataID)
```

<a id="sym-1468459"></a>

## UE::MovieScene::FSequenceUpdater_Flat::PopulateUpdateFlags

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 270 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::PopulateUpdateFlags(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceUpdateFlags & OutUpdateFlags)
```

AST · строки 270–303

```
272 Если (!CachedDeterminismFences.IsSet())
274   Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
275   Объявляет — TArrayView<const FMovieSceneDeterminismFence> DeterminismFences = CompiledDataManager->GetEntryRef(CompiledDataID).DeterminismFences;
277   Если (DeterminismFences.Num() != 0)
279     Записывает в CachedDeterminismFences значение TArray<FMovieSceneDeterminismFence>(DeterminismFences.GetData(), DeterminismFences.Num())
281   Иначе
283     Вызывает CachedDeterminismFences.Emplace()
287 Если (IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState))
289   Вызывает Player->PopulateUpdateFlags(OutUpdateFlags)
292 Если (CachedDeterminismFences.IsSet() && CachedDeterminismFences->Num() > 0)
294   Обновляет OutUpdateFlags операцией |= с ESequenceInstanceUpdateFlags::NeedsDissection
297 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetCompiledDataManager()->FindHierarchy(CompiledDataID);
298 Если (Hierarchy && Hierarchy->GetRootTransform().FindFirstWarpDomain() == ETimeWarpChannelDomain::Time)
301   Обновляет OutUpdateFlags операцией |= с ESequenceInstanceUpdateFlags::NeedsDissection
```

<a id="sym-1468460"></a>

## UE::MovieScene::FSequenceUpdater_Flat::DissectContext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 305 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::DissectContext(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context,TArray<TRange<FFrameTime>> & OutDissections)
```

AST · строки 305–327

```
307 Если (!CachedDeterminismFences.IsSet())
309   Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
310   Объявляет — TArrayView<const FMovieSceneDeterminismFence> DeterminismFences = CompiledDataManager->GetEntryRef(CompiledDataID).DeterminismFences;
312   Если (DeterminismFences.Num() != 0)
314     Записывает в CachedDeterminismFences значение TArray<FMovieSceneDeterminismFence>(DeterminismFences.GetData(), DeterminismFences.Num())
316   Иначе
318     Вызывает CachedDeterminismFences.Emplace()
322 Если (CachedDeterminismFences->Num() != 0)
324   Объявляет — TArrayView<const FMovieSceneDeterminismFence> TraversedFences = GetFencesWithinRange(CachedDeterminismFences.GetValue(), Context.GetRange());
325   Вызывает UE::MovieScene::DissectRange(TraversedFences, Context.GetRange(), OutDissections)
```

<a id="sym-1468461"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Start

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 329 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::Start(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & InContext)
```

AST · строки 329–331

```
330 Пустое тело функции.
```

<a id="sym-1468462"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Update

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 333 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::Update(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context)
```

AST · строки 333–418

```
335 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
336 Объявляет — const FRootInstanceHandle& InstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
337 Объявляет — FSequenceInstance& SequenceInstance = Linker->GetInstanceRegistry()->MutateInstance(InstanceHandle);
338 Вызывает SequenceInstance.SetContext(Context)
340 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
341 Объявляет — const FMovieSceneEntityComponentField* ComponentField = CompiledDataManager->FindEntityComponentField(CompiledDataID);
342 Объявляет — UMovieSceneSequence* Sequence = SharedPlaybackState->GetRootSequence();
343 Если (Sequence == nullptr)
345   Вызывает SequenceInstance.Ledger.UnlinkEverything(Linker)
346   Завершает вызов без значения
349 Если (!bDynamicWeighting.IsSet())
351   Записывает в bDynamicWeighting значение EnumHasAnyFlags(Sequence->GetFlags(), EMovieSceneSequenceFlags::DynamicWeighting)
352   Если (IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState))
354     Записывает в bDynamicWeighting значение bDynamicWeighting || Player->HasDynamicWeighting()
358 Объявляет — FMovieSceneEvaluationFieldEntitySet EntitiesScratch;
360 Объявляет — FFrameNumber ImportTime = Context.GetEvaluationFieldTime();
362 Объявляет — const bool bOutsideCachedRange = !CachedEntityRange.Contains(ImportTime);
363 Если (bOutsideCachedRange)
365   Вызывает CachedPerTickConditionalEntities.Reset()
367   Если (ComponentField)
369     Вызывает ComponentField->QueryPersistentEntities(ImportTime, CachedEntityRange, EntitiesScratch)
371   Иначе
373     Записывает в CachedEntityRange значение TRange<FFrameNumber>::All()
376   Объявляет — FEntityImportSequenceParams Params;
377   Записывает в Params.SequenceID значение MovieSceneSequenceID::Root
378   Записывает в Params.InstanceHandle значение InstanceHandle
379   Записывает в Params.RootInstanceHandle значение InstanceHandle
380   Записывает в Params.DefaultCompletionMode значение Sequence->DefaultCompletionMode
381   Записывает в Params.HierarchicalBias значение 0
382   Записывает в Params.bDynamicWeighting значение bDynamicWeighting.Get(false)
384   Вызывает SequenceInstance.Ledger.UpdateEntities(Linker, Params, ComponentField, EntitiesScratch, CachedPerTickConditionalEntities, CachedConditionResults)
386 Иначе
386   Если (CachedPerTickConditionalEntities.Num() != 0)
388     Объявляет — FEntityImportSequenceParams Params;
389     Записывает в Params.SequenceID значение MovieSceneSequenceID::Root
390     Записывает в Params.InstanceHandle значение InstanceHandle
391     Записывает в Params.RootInstanceHandle значение InstanceHandle
392     Записывает в Params.DefaultCompletionMode значение Sequence->DefaultCompletionMode
393     Записывает в Params.HierarchicalBias значение 0
394     Записывает в Params.bDynamicWeighting значение bDynamicWeighting.Get(false)
396     Вызывает SequenceInstance.Ledger.UpdateConditionalEntities(Linker, Params, ComponentField, CachedPerTickConditionalEntities)
400 Если (ComponentField && ComponentField->HasAnyOneShotEntities())
402   Вызывает EntitiesScratch.Reset()
403   Вызывает ComponentField->QueryOneShotEntities(Context.GetFrameNumberRange(), EntitiesScratch)
405   Если (EntitiesScratch.Num() != 0)
407     Объявляет — FEntityImportSequenceParams Params;
408     Записывает в Params.SequenceID значение MovieSceneSequenceID::Root
409     Записывает в Params.InstanceHandle значение InstanceHandle
410     Записывает в Params.RootInstanceHandle значение InstanceHandle
411     Записывает в Params.DefaultCompletionMode значение Sequence->DefaultCompletionMode
412     Записывает в Params.HierarchicalBias значение 0
413     Записывает в Params.bDynamicWeighting значение bDynamicWeighting.Get(false)
415     Вызывает SequenceInstance.Ledger.UpdateOneShotEntities(Linker, Params, ComponentField, EntitiesScratch, CachedConditionResults)
```

<a id="sym-1468463"></a>

## UE::MovieScene::FSequenceUpdater_Flat::CanFinishImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 420 · function

```
bool UE::MovieScene::FSequenceUpdater_Flat::CanFinishImmediately(TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 420–426

```
422 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
423 Объявляет — const FRootInstanceHandle RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
424 Объявляет — const FSequenceInstance& SequenceInstance = Linker->GetInstanceRegistry()->GetInstance(RootInstanceHandle);
425 Возвращает SequenceInstance.Ledger.IsEmpty()
```

<a id="sym-1468464"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Finish

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 428 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::Finish(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Передаёт управление InvalidateCachedData с аргументами SharedPlaybackState, ESequenceInstanceInvalidationType::All. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает InvalidateCachedData(SharedPlaybackState, ESequenceInstanceInvalidationType::All)
```

<a id="sym-1468465"></a>

## UE::MovieScene::FSequenceUpdater_Flat::Destroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 433 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::Destroy(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-1468466"></a>

## UE::MovieScene::FSequenceUpdater_Flat::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 437 · function

```
void UE::MovieScene::FSequenceUpdater_Flat::InvalidateCachedData(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceInvalidationType InvalidationType)
```

AST · строки 437–444

```
439 Записывает в CachedEntityRange значение TRange<FFrameNumber>::Empty()
440 Вызывает CachedDeterminismFences.Reset()
441 Вызывает CachedPerTickConditionalEntities.Reset()
442 Вызывает CachedConditionResults.Reset()
443 Вызывает bDynamicWeighting.Reset()
```

<a id="sym-1468467"></a>

## UE::MovieScene::FSequenceUpdater_Flat::EvaluateCondition

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 447 · function

```
bool UE::MovieScene::FSequenceUpdater_Flat::EvaluateCondition(const FGuid & BindingID,const FMovieSceneSequenceID & SequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 447–465

```
449 Если (Condition)
451   Если (Condition->CanCacheResult(SharedPlaybackState))
453     Если (bool* ConditionResult = CachedConditionResults.Find(Condition->ComputeCacheKey(BindingID, SequenceID, SharedPlaybackState, ConditionOwnerObject)))
455       Возвращает *ConditionResult
462   Возвращает Condition->EvaluateCondition(BindingID, SequenceID, SharedPlaybackState)
464 Возвращает true
```

<a id="sym-1468468"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::FSequenceUpdater_Hierarchical

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 468 · function

```
UE::MovieScene::FSequenceUpdater_Hierarchical::FSequenceUpdater_Hierarchical(FMovieSceneCompiledDataID InCompiledDataID)
```

AST · строки 468–473

```
469 Инициализирует — : CompiledDataID(InCompiledDataID)
471 Записывает в CachedEntityRange значение TRange<FFrameNumber>::Empty()
472 Записывает в RootOverrideSequenceID значение MovieSceneSequenceID::Root
```

<a id="sym-1468469"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::~FSequenceUpdater_Hierarchical

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 475 · function

```
UE::MovieScene::FSequenceUpdater_Hierarchical::~FSequenceUpdater_Hierarchical()
```

AST · строки 475–477

```
476 Пустое тело функции.
```

<a id="sym-1468470"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::PopulateUpdateFlags

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 479 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::PopulateUpdateFlags(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceUpdateFlags & OutUpdateFlags)
```

AST · строки 479–520

```
481 Если (IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState))
483   Вызывает Player->PopulateUpdateFlags(OutUpdateFlags)
487 Если (EnumHasAnyFlags(OutUpdateFlags, ESequenceInstanceUpdateFlags::NeedsDissection))
489   Завершает вызов без значения
492 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
495 Объявляет — const FMovieSceneCompiledDataEntry& RootDataEntry = CompiledDataManager->GetEntryRef(CompiledDataID);
496 Если (RootDataEntry.DeterminismFences.Num() > 0)
498   Обновляет OutUpdateFlags операцией |= с ESequenceInstanceUpdateFlags::NeedsDissection
502 Если (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(CompiledDataID))
504   Если (Hierarchy->GetRootTransform().FindFirstWarpDomain() == ETimeWarpChannelDomain::Time)
506     Обновляет OutUpdateFlags операцией |= с ESequenceInstanceUpdateFlags::NeedsDissection
508   Иначе
508     Перебор — for (const TPair<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
510       Объявляет — UMovieSceneSequence* SubSequence = Pair.Value.GetSequence();
511       Объявляет — FMovieSceneCompiledDataID SubDataID = SubSequence ? CompiledDataManager->GetDataID(SubSequence) : FMovieSceneCompiledDataID();
513       Если (SubDataID.IsValid() && CompiledDataManager->GetEntryRef(SubDataID).DeterminismFences.Num() > 0)
515         Обновляет OutUpdateFlags операцией |= с ESequenceInstanceUpdateFlags::NeedsDissection
516         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468471"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::DissectContext

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 522 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::DissectContext(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context,TArray<TRange<FFrameTime>> & OutDissections)
```

AST · строки 522–642

```
524 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
526 Объявляет — FMovieSceneCompiledDataID RootCompiledDataID = CompiledDataID;
527 Объявляет — FMovieSceneContext RootContext = Context;
529 Объявляет — const FMovieSceneSequenceHierarchy* RootHierarchy = CompiledDataManager->FindHierarchy(CompiledDataID);
531 Если (!RootHierarchy)
533   Завершает вызов без значения
536 Если (RootOverrideSequenceID != MovieSceneSequenceID::Root)
538   Объявляет — const FMovieSceneSubSequenceData* SubData = RootHierarchy->FindSubData(RootOverrideSequenceID);
539   Если (SubData)
541     Записывает в RootCompiledDataID значение CompiledDataManager->GetDataID(SubData->GetSequence())
542     Записывает в RootContext значение Context.Transform(SubData->RootToSequenceTransform, SubData->TickResolution)
545 Иначе
545   Если (RootHierarchy->GetRootTransform().FindFirstWarpDomain() == ETimeWarpChannelDomain::Time)
547     Записывает в RootContext значение Context.Transform(RootHierarchy->GetRootTransform(), Context.GetFrameRate())
550 Объявляет — TRange<FFrameNumber> TraversedRange = RootContext.GetFrameNumberRange();
551 Объявляет — TArray<FMovieSceneDeterminismFenceWithSubframe> RootDissectionTimes;
554 Объявляет — const FMovieSceneCompiledDataEntry& DataEntry = CompiledDataManager->GetEntryRef(RootCompiledDataID);
555 Объявляет — TArrayView<const FMovieSceneDeterminismFence> TraversedFences = GetFencesWithinRange(DataEntry.DeterminismFences, RootContext.GetRange());
557 Перебор — for (const FMovieSceneDeterminismFence& Fence : TraversedFences)
559   Вызывает RootDissectionTimes.Add(FMovieSceneDeterminismFenceWithSubframe{ Fence.FrameNumber, Fence.bInclusive })
564 Если (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootCompiledDataID))
566   Объявляет — FMovieSceneEvaluationTreeRangeIterator SubSequenceIt = Hierarchy->GetTree().IterateFromLowerBound(TraversedRange.GetLowerBound());
567   Цикл — for ( ; SubSequenceIt && SubSequenceIt.Range().Overlaps(TraversedRange); ++SubSequenceIt)
569     Объявляет — TRange<FFrameTime> RootClampRange = TRange<FFrameTime>::Intersection(ConvertToFrameTimeRange(SubSequenceIt.Range()), RootContext.GetRange());
574     Если (RootClampRange.IsEmpty())
576       Переходит к следующей итерации — continue;
579     Перебор — for (const FMovieSceneSubSequenceTreeEntry& Entry : Hierarchy->GetTree().GetAllData(SubSequenceIt.Node()))
581       Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(Entry.SequenceID);
582       Вызывает checkf(SubData, TEXT("Sub data does not exist for a SequenceID that exists in the hierarchical tree - this indicates a corrupt compilation product."))
584       Объявляет — UMovieSceneSequence* SubSequence = SubData ? SubData->GetSequence() : nullptr;
585       Объявляет — FMovieSceneCompiledDataID SubDataID = SubSequence ? CompiledDataManager->GetDataID(SubSequence) : FMovieSceneCompiledDataID();
586       Если (!SubDataID.IsValid())
588         Переходит к следующей итерации — continue;
591       Объявляет — TArrayView<const FMovieSceneDeterminismFence> SubDeterminismFences = CompiledDataManager->GetEntryRef(SubDataID).DeterminismFences;
592       Если (SubDeterminismFences.Num() > 0)
594         Объявляет — TRange<FFrameTime> InnerRange = SubData->RootToSequenceTransform.ComputeTraversedHull(RootClampRange);
597         Если (InnerRange.GetLowerBound().IsClosed() && InnerRange.GetUpperBound().IsClosed() && InnerRange.GetLowerBoundValue() > InnerRange.GetUpperBoundValue())
599           Объявляет — TRangeBound<FFrameTime> OldLower = InnerRange.GetLowerBound();
600           Объявляет — TRangeBound<FFrameTime> OldUpper = InnerRange.GetUpperBound();
601           Вызывает InnerRange.SetLowerBound(OldUpper)
602           Вызывает InnerRange.SetUpperBound(OldLower)
605         Объявляет — TArrayView<const FMovieSceneDeterminismFence> TraversedFences = GetFencesWithinRange(SubDeterminismFences, InnerRange);
606         Если (TraversedFences.Num() > 0)
609           Объявляет — FMovieSceneTransformBreadcrumbs Breadcrumbs;
610           Вызывает SubData->RootToSequenceTransform.TransformTime(RootClampRange.GetLowerBoundValue(), FTransformTimeParams().HarvestBreadcrumbs(Breadcrumbs))
612           Объявляет — FMovieSceneInverseSequenceTransform InverseTransform = SubData->RootToSequenceTransform.Inverse();
614           Перебор — for (FMovieSceneDeterminismFence Fence : TraversedFences)
616             Объявляет — TOptional<FFrameTime> RootTime = InverseTransform.TryTransformTime(Fence.FrameNumber, Breadcrumbs);
617             Если (RootTime && TraversedRange.Contains(RootTime->FrameNumber))
619               Вызывает RootDissectionTimes.Emplace(FMovieSceneDeterminismFenceWithSubframe{ RootTime.GetValue(), Fence.bInclusive })
628 Если (RootDissectionTimes.Num() > 0)
630   Вызывает Algo::SortBy(RootDissectionTimes, &FMovieSceneDeterminismFenceWithSubframe::FrameTime)
631   Объявляет — int32 Index = Algo::UniqueBy(RootDissectionTimes, &FMovieSceneDeterminismFenceWithSubframe::FrameTime);
632   Если (Index < RootDissectionTimes.Num())
634     Вызывает RootDissectionTimes.SetNum(Index)
636   Вызывает UE::MovieScene::DissectRange(RootDissectionTimes, RootContext.GetRange(), OutDissections)
638 Иначе
638   Если (RootHierarchy->GetRootTransform().FindFirstWarpDomain() == ETimeWarpChannelDomain::Time)
640     Вызывает OutDissections.Add(RootContext.GetRange())
```

<a id="sym-1468472"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::GetOrCreateSequenceInstance

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 644 · function

```
FInstanceHandle UE::MovieScene::FSequenceUpdater_Hierarchical::GetOrCreateSequenceInstance(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,UMovieSceneSequence * SubSequence,const FMovieSceneSequenceHierarchy * Hierarchy,FInstanceRegistry * InstanceRegistry,FMovieSceneSequenceID SequenceID)
```

AST · строки 644–674

```
646 Вызывает check(SequenceID != MovieSceneSequenceID::Root)
648 Если (FSubInstanceData* Existing = SequenceInstances.Find(SequenceID))
650   Возвращает Existing->Handle
653 Объявляет — const FMovieSceneSequenceHierarchyNode* Node = Hierarchy->FindNode(SequenceID);
654 Вызывает checkf(Node, TEXT("Attempting to construct a new sub sequence instance with a sub sequence ID that does not exist in the hierarchy"))
655 Вызывает checkf(Node->ParentID != MovieSceneSequenceID::Invalid, TEXT("Parent should never be invalid for a non-root SequenceID"))
657 Объявляет — const FRootInstanceHandle& RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
659 Объявляет — FInstanceHandle ParentInstance;
660 Если (Node->ParentID == MovieSceneSequenceID::Root)
662   Записывает в ParentInstance значение RootInstanceHandle
664 Иначе
664   Если (UMovieSceneSequence* ParentSequence = Hierarchy->FindSubData(Node->ParentID)->GetSequence())
666     Записывает в ParentInstance значение GetOrCreateSequenceInstance(SharedPlaybackState, ParentSequence, Hierarchy, InstanceRegistry, Node->ParentID)
669 Объявляет — FInstanceHandle InstanceHandle = InstanceRegistry->AllocateSubInstance(SequenceID, RootInstanceHandle, ParentInstance);
670 Вызывает SequenceInstances.Add(SequenceID, FSubInstanceData { SubSequence->GetSignature(), InstanceHandle })
671 Вызывает InstanceRegistry->MutateInstance(InstanceHandle).Initialize()
673 Возвращает InstanceHandle
```

<a id="sym-1468473"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::OverrideRootSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 676 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::OverrideRootSequence(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,FMovieSceneSequenceID NewRootOverrideSequenceID)
```

AST · строки 676–695

```
678 Если (RootOverrideSequenceID != NewRootOverrideSequenceID)
680   Если (RootOverrideSequenceID == MovieSceneSequenceID::Root)
686     Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
687     Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
688     Объявляет — const FRootInstanceHandle& RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
689     Вызывает InstanceRegistry->MutateInstance(RootInstanceHandle).Ledger.UnlinkEverything(Linker)
692   Вызывает InvalidateCachedData(SharedPlaybackState, ESequenceInstanceInvalidationType::All)
693   Записывает в RootOverrideSequenceID значение NewRootOverrideSequenceID
```

<a id="sym-1468474"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Start

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 697 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Start(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & InContext)
```

AST · строки 697–699

```
698 Пустое тело функции.
```

<a id="sym-1468475"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Update

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 701 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Update(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,const FMovieSceneContext & Context)
```

AST · строки 701–1059

```
703 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
704 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
705 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
706 Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
708 Объявляет — FMovieSceneEvaluationFieldEntitySet EntitiesScratch;
710 Объявляет — FRootInstanceHandle RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
711 Объявляет — FMovieSceneCompiledDataID RootCompiledDataID = CompiledDataID;
712 Объявляет — FSubSequencePath RootOverridePath;
713 Объявляет — FMovieSceneContext RootContext = Context;
715 Объявляет — TArray<FMovieSceneSequenceID, TInlineAllocator<16>> ActiveSequences;
717 Объявляет — const FMovieSceneSequenceHierarchy* RootHierarchy = CompiledDataManager->FindHierarchy(CompiledDataID);
719 Если (RootOverrideSequenceID != MovieSceneSequenceID::Root)
721   Объявляет — const FMovieSceneSubSequenceData* SubData = RootHierarchy ? RootHierarchy->FindSubData(RootOverrideSequenceID) : nullptr;
722   Объявляет — UMovieSceneSequence* RootSequence = SubData ? SubData->GetSequence() : nullptr;
723   Если (ensure(RootSequence))
725     Объявляет — FInstanceHandle NewRootInstanceHandle = GetOrCreateSequenceInstance(SharedPlaybackState, RootSequence, RootHierarchy, InstanceRegistry, RootOverrideSequenceID);
726     Записывает в RootInstanceHandle значение FRootInstanceHandle(NewRootInstanceHandle.InstanceID, NewRootInstanceHandle.InstanceSerial)
727     Записывает в RootCompiledDataID значение CompiledDataManager->GetDataID(RootSequence)
728     Записывает в RootContext значение Context.Transform(SubData->RootToSequenceTransform, SubData->TickResolution)
730     Вызывает RootOverridePath.Reset(RootOverrideSequenceID, RootHierarchy)
732     Вызывает ActiveSequences.Add(RootOverrideSequenceID)
736 Объявляет — FFrameNumber ImportTime = RootContext.GetEvaluationFieldTime();
737 Объявляет — const bool bGatherEntities = !CachedEntityRange.Contains(ImportTime);
743 Объявляет — FSequenceInstance& RootInstance = InstanceRegistry->MutateInstance(RootInstanceHandle);
744 Вызывает RootInstance.SetContext(RootContext)
746 Объявляет — const FMovieSceneEntityComponentField* RootComponentField = CompiledDataManager->FindEntityComponentField(RootCompiledDataID);
747 Объявляет — UMovieSceneSequence* RootSequence = CompiledDataManager->GetEntryRef(RootCompiledDataID).GetSequence();
749 Если (RootSequence == nullptr)
751   Вызывает RootInstance.Ledger.UnlinkEverything(Linker)
753 Иначе
755   Если (!bDynamicWeighting.IsSet())
757     Записывает в bDynamicWeighting значение EnumHasAnyFlags(CompiledDataManager->GetEntryRef(RootCompiledDataID).AccumulatedFlags, EMovieSceneSequenceFlags::DynamicWeighting)
758     Если (Player)
760       Записывает в bDynamicWeighting значение bDynamicWeighting || Player->HasDynamicWeighting()
765   Если (bGatherEntities)
767     Вызывает CachedPerTickConditionalEntities.Reset()
769     Записывает в CachedEntityRange значение UpdateEntitiesForSequence(RootComponentField, ImportTime, EntitiesScratch)
771     Объявляет — FEntityImportSequenceParams Params;
772     Записывает в Params.SequenceID значение MovieSceneSequenceID::Root
773     Записывает в Params.InstanceHandle значение RootInstanceHandle
774     Записывает в Params.RootInstanceHandle значение RootInstanceHandle
775     Записывает в Params.DefaultCompletionMode значение RootSequence->DefaultCompletionMode
776     Записывает в Params.HierarchicalBias значение 0
777     Записывает в Params.bDynamicWeighting значение bDynamicWeighting.Get(false)
779     Объявляет — FMovieSceneEvaluationFieldEntitySet& RootSequenceCachedConditionalEntries = CachedPerTickConditionalEntities.Add(MovieSceneSequenceID::Root);
781     Вызывает RootInstance.Ledger.UpdateEntities(Linker, Params, RootComponentField, EntitiesScratch, RootSequenceCachedConditionalEntries, CachedConditionResults)
783   Иначе
783     Если (FMovieSceneEvaluationFieldEntitySet* RootSequenceCachedConditionalEntries = CachedPerTickConditionalEntities.Find(MovieSceneSequenceID::Root))
785       Если (RootSequenceCachedConditionalEntries->Num() != 0)
787         Объявляет — FEntityImportSequenceParams Params;
788         Записывает в Params.SequenceID значение MovieSceneSequenceID::Root
789         Записывает в Params.InstanceHandle значение RootInstanceHandle
790         Записывает в Params.RootInstanceHandle значение RootInstanceHandle
791         Записывает в Params.DefaultCompletionMode значение RootSequence->DefaultCompletionMode
792         Записывает в Params.HierarchicalBias значение 0
793         Записывает в Params.bDynamicWeighting значение bDynamicWeighting.Get(false)
795         Вызывает RootInstance.Ledger.UpdateConditionalEntities(Linker, Params, RootComponentField, *RootSequenceCachedConditionalEntries)
800   Если (RootComponentField && RootComponentField->HasAnyOneShotEntities())
802     Вызывает EntitiesScratch.Reset()
803     Вызывает RootComponentField->QueryOneShotEntities(RootContext.GetFrameNumberRange(), EntitiesScratch)
805     Если (EntitiesScratch.Num() != 0)
807       Объявляет — FEntityImportSequenceParams Params;
808       Записывает в Params.SequenceID значение MovieSceneSequenceID::Root
809       Записывает в Params.InstanceHandle значение RootInstanceHandle
810       Записывает в Params.RootInstanceHandle значение RootInstanceHandle
811       Записывает в Params.DefaultCompletionMode значение RootSequence->DefaultCompletionMode
812       Записывает в Params.HierarchicalBias значение 0
813       Записывает в Params.bDynamicWeighting значение bDynamicWeighting.Get(false)
815       Вызывает RootInstance.Ledger.UpdateOneShotEntities(Linker, Params, RootComponentField, EntitiesScratch, CachedConditionResults)
823 Объявляет — const FMovieSceneSequenceHierarchy* RootOverrideHierarchy = CompiledDataManager->FindHierarchy(RootCompiledDataID);
824 Если (RootOverrideHierarchy)
826   Объявляет — FMovieSceneEvaluationTreeRangeIterator SubSequenceIt = RootOverrideHierarchy->GetTree().IterateFromTime(ImportTime);
828   Если (bGatherEntities)
830     Записывает в CachedEntityRange значение TRange<FFrameNumber>::Intersection(CachedEntityRange, SubSequenceIt.Range())
836   Объявляет — TSet<FMovieSceneSequenceID> ConditionFailedSequences;
838   Перебор — for (const FMovieSceneSubSequenceTreeEntry& Entry : RootOverrideHierarchy->GetTree().GetAllData(SubSequenceIt.Node()))
841     Объявляет — FMovieSceneSequenceID SequenceIDFromRoot = RootOverridePath.ResolveChildSequenceID(Entry.SequenceID);
843     Объявляет — const FMovieSceneSubSequenceData* SubData = RootOverrideHierarchy->FindSubData(Entry.SequenceID);
845     Вызывает ActiveSequences.Add(SequenceIDFromRoot)
846     Вызывает checkf(SubData, TEXT("Sub data does not exist for a SequenceID that exists in the hierarchical tree - this indicates a corrupt compilation product."))
848     Объявляет — bool bSubSequenceConditionFailed = false;
851     Если (const FMovieSceneSequenceHierarchyNode* SubNode = RootOverrideHierarchy->FindNode(Entry.SequenceID))
853       Если (SubNode->ParentID != MovieSceneSequenceID::Root)
855         Объявляет — const FMovieSceneSequenceID ParentIDFromRoot = RootOverridePath.ResolveChildSequenceID(SubNode->ParentID);
856         Если (ConditionFailedSequences.Contains(ParentIDFromRoot))
858           Записывает в bSubSequenceConditionFailed значение true
863     Объявляет — const UMovieSceneCondition* Condition = SubData->WeakCondition.Get();
864     Если (!bSubSequenceConditionFailed && Condition)
869       Объявляет — FMovieSceneSequenceID ConditionOwnerSequenceID = RootOverrideSequenceID;
870       Если (const FMovieSceneSequenceHierarchyNode* SubNode = RootOverrideHierarchy->FindNode(Entry.SequenceID))
872         Если (SubNode->ParentID != MovieSceneSequenceID::Root)
874           Записывает в ConditionOwnerSequenceID значение RootOverridePath.ResolveChildSequenceID(SubNode->ParentID)
880       Если (Condition->CanCacheResult(SharedPlaybackState))
882         Если (bool* ConditionResult = CachedConditionResults.Find(Condition->ComputeCacheKey(FGuid(), ConditionOwnerSequenceID, SharedPlaybackState, FindObject<UMovieSceneSubSection>(CompiledDataManager->GetEntryRef(RootCompiledDataID).GetSequence(), *SubData->SectionPath.ToString()))))
884           Если (*ConditionResult == false)
886             Записывает в bSubSequenceConditionFailed значение true
889         Иначе
889           Если (!Condition->EvaluateCondition(FGuid(), ConditionOwnerSequenceID, SharedPlaybackState))
891             Записывает в bSubSequenceConditionFailed значение true
894       Иначе
894         Если (!Condition->EvaluateCondition(FGuid(), ConditionOwnerSequenceID, SharedPlaybackState))
896           Записывает в bSubSequenceConditionFailed значение true
900     Объявляет — UMovieSceneSequence* SubSequence = SubData->GetSequence();
901     Если (SubSequence == nullptr || bSubSequenceConditionFailed)
904       Вызывает ConditionFailedSequences.Add(SequenceIDFromRoot)
906       Объявляет — FInstanceHandle SubSequenceHandle = SequenceInstances.FindRef(SequenceIDFromRoot).Handle;
907       Если (SubSequenceHandle.IsValid())
909         Объявляет — FSequenceInstance& SubSequenceInstance = InstanceRegistry->MutateInstance(SubSequenceHandle);
910         Вызывает SubSequenceInstance.Ledger.UnlinkEverything(Linker)
912         Вызывает SubSequenceInstance.Ledger.Invalidate()
915     Иначе
917       Объявляет — FMovieSceneCompiledDataID SubDataID = CompiledDataManager->GetDataID(SubSequence);
920       Объявляет — FInstanceHandle SubSequenceHandle = GetOrCreateSequenceInstance(SharedPlaybackState, SubSequence, RootHierarchy, InstanceRegistry, SequenceIDFromRoot);
921       Объявляет — FSequenceInstance& SubSequenceInstance = InstanceRegistry->MutateInstance(SubSequenceHandle);
924       Объявляет — FMovieSceneContext SubContext = RootContext.Transform(SubData->RootToSequenceTransform, SubData->TickResolution);
925       Вызывает SubContext.ReportOuterSectionRanges(SubData->PreRollRange.Value, SubData->PostRollRange.Value)
926       Вызывает SubContext.SetHierarchicalBias(SubData->HierarchicalBias)
929       Объявляет — const bool bWasPreRoll = SubSequenceInstance.GetContext().IsPreRoll();
930       Объявляет — const bool bWasPostRoll = SubSequenceInstance.GetContext().IsPostRoll();
931       Объявляет — const bool bIsPreRoll = SubContext.IsPreRoll();
932       Объявляет — const bool bIsPostRoll = SubContext.IsPostRoll();
934       Если (bWasPreRoll != bIsPreRoll || bWasPostRoll != bIsPostRoll)
943         Вызывает SubSequenceInstance.Ledger.Invalidate()
946       Вызывает SubSequenceInstance.SetContext(SubContext)
947       Вызывает SubSequenceInstance.SetFinished(false)
949       Объявляет — const FMovieSceneEntityComponentField* SubComponentField = CompiledDataManager->FindEntityComponentField(SubDataID);
952       Объявляет — const FFrameTime SubSequenceTime = SubContext.GetEvaluationFieldTime();
954       Объявляет — FEntityImportSequenceParams Params;
955       Записывает в Params.SequenceID значение SequenceIDFromRoot
956       Записывает в Params.InstanceHandle значение SubSequenceHandle
957       Записывает в Params.RootInstanceHandle значение RootInstanceHandle
958       Записывает в Params.DefaultCompletionMode значение SubSequence->DefaultCompletionMode
959       Записывает в Params.HierarchicalBias значение SubData->HierarchicalBias
960       Записывает в Params.SubSectionFlags значение SubData->AccumulatedFlags
961       Записывает в Params.bPreRoll значение bIsPreRoll
962       Записывает в Params.bPostRoll значение bIsPostRoll
963       Записывает в Params.bDynamicWeighting значение bDynamicWeighting.Get(false)
965       Если (bGatherEntities || SubSequenceInstance.Ledger.IsInvalidated())
967         Вызывает EntitiesScratch.Reset()
969         Объявляет — TRange<FFrameNumber> SubEntityRange = UpdateEntitiesForSequence(SubComponentField, SubSequenceTime, EntitiesScratch);
970         Записывает в SubEntityRange значение TRange<FFrameNumber>::Intersection(SubEntityRange, SubData->PlayRange.Value)
972         Объявляет — FMovieSceneEvaluationFieldEntitySet& SubSequenceCachedConditionalEntries = CachedPerTickConditionalEntities.Add(SequenceIDFromRoot);
973         Вызывает SubSequenceInstance.Ledger.UpdateEntities(Linker, Params, SubComponentField, EntitiesScratch, SubSequenceCachedConditionalEntries, CachedConditionResults)
980         Объявляет — FMovieSceneInverseSequenceTransform Inv = SubContext.GetSequenceToRootSequenceTransform();
982         Объявляет — TRange<FFrameNumber> SubCachedRange = TRange<FFrameNumber>::All();
983         Если (!SubEntityRange.GetLowerBound().IsOpen())
985           Объявляет — TOptional<FFrameTime> LowerBoundRootSpace = Inv.TryTransformTime(SubEntityRange.GetLowerBoundValue(), SubContext.GetRootToSequenceWarpCounter());
986           Если (LowerBoundRootSpace)
988             Вызывает SubCachedRange.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(LowerBoundRootSpace.GetValue().CeilToFrame()))
990           Иначе
992             Вызывает SubCachedRange.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(ImportTime))
996         Если (!SubEntityRange.GetUpperBound().IsOpen())
998           Объявляет — TOptional<FFrameTime> UpperBoundRootSpace = Inv.TryTransformTime(SubEntityRange.GetUpperBoundValue(), SubContext.GetRootToSequenceWarpCounter());
999           Если (UpperBoundRootSpace)
1001             Вызывает SubCachedRange.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(UpperBoundRootSpace.GetValue().FloorToFrame()))
1003           Иначе
1006             Вызывает SubCachedRange.SetUpperBound(TRangeBound<FFrameNumber>::Inclusive(ImportTime))
1011         Если (SubCachedRange.GetLowerBound().IsClosed() && SubCachedRange.GetUpperBound().IsClosed() && SubCachedRange.GetLowerBoundValue() > SubCachedRange.GetUpperBoundValue())
1013           Объявляет — TRangeBound<FFrameNumber> OldLower = SubCachedRange.GetLowerBound();
1014           Объявляет — TRangeBound<FFrameNumber> OldUpper = SubCachedRange.GetUpperBound();
1015           Вызывает SubCachedRange.SetLowerBound(OldUpper)
1016           Вызывает SubCachedRange.SetUpperBound(OldLower)
1019         Записывает в CachedEntityRange значение TRange<FFrameNumber>::Intersection(CachedEntityRange, SubCachedRange)
1021       Иначе
1021         Если (FMovieSceneEvaluationFieldEntitySet* SubSequenceCachedConditionalEntries = CachedPerTickConditionalEntities.Find(SequenceIDFromRoot))
1023           Если (SubSequenceCachedConditionalEntries->Num() != 0)
1025             Вызывает SubSequenceInstance.Ledger.UpdateConditionalEntities(Linker, Params, SubComponentField, *SubSequenceCachedConditionalEntries)
1030       Если (SubComponentField && SubComponentField->HasAnyOneShotEntities())
1032         Вызывает EntitiesScratch.Reset()
1033         Вызывает SubComponentField->QueryOneShotEntities(SubContext.GetFrameNumberRange(), EntitiesScratch)
1035         Если (EntitiesScratch.Num() != 0)
1037           Вызывает SubSequenceInstance.Ledger.UpdateOneShotEntities(Linker, Params, SubComponentField, EntitiesScratch, CachedConditionResults)
1044 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
1046 Цикл — for (auto InstanceIt = SequenceInstances.CreateIterator(); InstanceIt; ++InstanceIt)
1048   Объявляет — FSubInstanceData SubData = InstanceIt.Value();
1050   Объявляет — ERunnerUpdateFlags Flags = ERunnerUpdateFlags::None;
1051   Если (!ActiveSequences.Contains(InstanceIt.Key()))
1053     Записывает в Flags значение ERunnerUpdateFlags::Finish | ERunnerUpdateFlags::Destroy
1054     Вызывает InstanceIt.RemoveCurrent()
1057   Вызывает Runner->MarkForUpdate(SubData.Handle, Flags)
```

<a id="sym-1468476"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::CanFinishImmediately

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 1061 · function

```
bool UE::MovieScene::FSequenceUpdater_Hierarchical::CanFinishImmediately(TSharedRef<const FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 1061–1084

```
1063 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
1064 Объявляет — const FRootInstanceHandle RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
1066 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
1068 Объявляет — const FSequenceInstance& RootInstance = InstanceRegistry->GetInstance(RootInstanceHandle);
1069 Если (!RootInstance.Ledger.IsEmpty())
1071   Возвращает false
1074 Перебор — for (TPair<FMovieSceneSequenceID, FSubInstanceData> Pair : SequenceInstances)
1076   Объявляет — const FSequenceInstance& SubInstance = InstanceRegistry->GetInstance(Pair.Value.Handle);
1077   Если (!SubInstance.Ledger.IsEmpty())
1079     Возвращает false
1083 Возвращает true
```

<a id="sym-1468477"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Finish

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 1086 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Finish(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 1086–1098

```
1088 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
1089 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
1092 Перебор — for (TPair<FMovieSceneSequenceID, FSubInstanceData> Pair : SequenceInstances)
1094   Вызывает InstanceRegistry->MutateInstance(Pair.Value.Handle).Finish()
1097 Вызывает InvalidateCachedData(SharedPlaybackState, ESequenceInstanceInvalidationType::All)
```

<a id="sym-1468478"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::Destroy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 1100 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::Destroy(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 1100–1109

```
1102 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
1103 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
1105 Перебор — for (TPair<FMovieSceneSequenceID, FSubInstanceData> Pair : SequenceInstances)
1107   Вызывает InstanceRegistry->DestroyInstance(Pair.Value.Handle)
```

<a id="sym-1468479"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 1111 · function

```
void UE::MovieScene::FSequenceUpdater_Hierarchical::InvalidateCachedData(TSharedRef<const FSharedPlaybackState> SharedPlaybackState,ESequenceInstanceInvalidationType InvalidationType)
```

AST · строки 1111–1149

```
1113 Вызывает bDynamicWeighting.Reset()
1114 Записывает в CachedEntityRange значение TRange<FFrameNumber>::Empty()
1115 Вызывает CachedPerTickConditionalEntities.Reset()
1116 Вызывает CachedConditionResults.Reset()
1118 Объявляет — UMovieSceneEntitySystemLinker* Linker = SharedPlaybackState->GetLinker();
1119 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
1121 Перебор — for (TPair<FMovieSceneSequenceID, FSubInstanceData>& Pair : SequenceInstances)
1123   Объявляет — FSequenceInstance& SubInstance = InstanceRegistry->MutateInstance(Pair.Value.Handle);
1125   Выбор ветви — switch (InvalidationType)
1127     Ветка ESequenceInstanceInvalidationType::All
1129       Вызывает SubInstance.Ledger.Invalidate()
1131       Выходит из ближайшего цикла или switch — break;
1132     Ветка ESequenceInstanceInvalidationType::DataChanged
1134       Объявляет — UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(Pair.Key);
1135       Если (!Sequence)
1137         Записывает в Pair.Value.SequenceSignature значение FGuid()
1138         Вызывает SubInstance.Ledger.Invalidate()
1140       Иначе
1140         Если (Pair.Value.SequenceSignature != Sequence->GetSignature())
1142           Записывает в Pair.Value.SequenceSignature значение Sequence->GetSignature()
1143           Вызывает SubInstance.Ledger.Invalidate()
1146       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468480"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::UpdateEntitiesForSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 1151 · function

```
TRange<FFrameNumber> UE::MovieScene::FSequenceUpdater_Hierarchical::UpdateEntitiesForSequence(const FMovieSceneEntityComponentField * ComponentField,FFrameTime SequenceTime,FMovieSceneEvaluationFieldEntitySet & OutEntities)
```

AST · строки 1151–1162

```
1153 Объявляет — TRange<FFrameNumber> CachedRange = TRange<FFrameNumber>::All();
1155 Если (ComponentField)
1158   Вызывает ComponentField->QueryPersistentEntities(SequenceTime.FrameNumber, CachedRange, OutEntities)
1161 Возвращает CachedRange
```

<a id="sym-1468481"></a>

## UE::MovieScene::FSequenceUpdater_Hierarchical::EvaluateCondition

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 1164 · function

```
bool UE::MovieScene::FSequenceUpdater_Hierarchical::EvaluateCondition(const FGuid & BindingID,const FMovieSceneSequenceID & SequenceID,const UMovieSceneCondition * Condition,UObject * ConditionOwnerObject,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 1164–1182

```
1166 Если (Condition)
1168   Если (Condition->CanCacheResult(SharedPlaybackState))
1170     Если (bool* ConditionResult = CachedConditionResults.Find(Condition->ComputeCacheKey(BindingID, SequenceID, SharedPlaybackState, ConditionOwnerObject)))
1172       Возвращает *ConditionResult
1179   Возвращает Condition->EvaluateCondition(BindingID, SequenceID, SharedPlaybackState)
1181 Возвращает true
```

<a id="sym-1468482"></a>

## UE::MovieScene::ISequenceUpdater::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSequenceUpdaters.cpp, строка 1184 · function

```
void UE::MovieScene::ISequenceUpdater::InvalidateCachedData(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

Передаёт управление InvalidateCachedData с аргументами SharedPlaybackState, ESequenceInstanceInvalidationType::All. Сам вызов записан как отдельная инструкция.

AST · строки 1184–1187

```
1186 Вызывает InvalidateCachedData(SharedPlaybackState, ESequenceInstanceInvalidationType::All)
```

<a id="sym-1468483"></a>

## UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 11 · function

```
UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FMovieSceneAudioRecordingCapability)
```

Границы Ctags · строки 11–17

```
16 Пустое тело функции.
```

<a id="sym-1468484"></a>

## UE::MovieScene::FSharedPlaybackState::FSharedPlaybackState

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 19 · function

```
UE::MovieScene::FSharedPlaybackState::FSharedPlaybackState(UMovieSceneSequence & InRootSequence,const FSharedPlaybackStateCreateParams & CreateParams)
```

AST · строки 19–33

```
22 Инициализирует — : WeakRootSequence(&InRootSequence) , WeakPlaybackContext(CreateParams.PlaybackContext) , WeakLinker(CreateParams.Linker) , CompiledDataManager(CreateParams.CompiledDataManager) , RootInstanceHandle(CreateParams.RootInstanceHandle) , PreAnimatedState(CreateParams.Linker, CreateParams.RootInstanceHandle)
29 Если (CompiledDataManager)
31   Записывает в RootCompiledDataID значение CompiledDataManager->GetDataID(&InRootSequence)
```

<a id="sym-1468485"></a>

## UE::MovieScene::FSharedPlaybackState::~FSharedPlaybackState

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 35 · function

```
UE::MovieScene::FSharedPlaybackState::~FSharedPlaybackState()
```

AST · строки 35–43

```
37 Ветка препроцессора — #if !UE_BUILD_SHIPPING
38   Если (bDebugBreakOnDestroy)
40     Вызывает ensureAlwaysMsgf(false, TEXT("Debug break was requested upon destruction of this state."))
```

<a id="sym-1468486"></a>

## UE::MovieScene::FSharedPlaybackState::GetRunner

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 45 · function

```
TSharedPtr<FMovieSceneEntitySystemRunner> UE::MovieScene::FSharedPlaybackState::GetRunner() const
```

AST · строки 45–52

```
47 Если (UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get())
49   Возвращает Linker->GetRunner()
51 Возвращает nullptr
```

<a id="sym-1468487"></a>

## UE::MovieScene::FSharedPlaybackState::GetHierarchy

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 54 · function

```
const FMovieSceneSequenceHierarchy * UE::MovieScene::FSharedPlaybackState::GetHierarchy() const
```

AST · строки 54–61

```
56 Если (CompiledDataManager && RootCompiledDataID.IsValid())
58   Возвращает CompiledDataManager->FindHierarchy(RootCompiledDataID)
60 Возвращает nullptr
```

<a id="sym-1468488"></a>

## UE::MovieScene::FSharedPlaybackState::GetSequence

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 63 · function

```
UMovieSceneSequence * UE::MovieScene::FSharedPlaybackState::GetSequence(FMovieSceneSequenceIDRef InSequenceID) const
```

AST · строки 63–75

```
65 Если (InSequenceID == MovieSceneSequenceID::Root)
67   Возвращает WeakRootSequence.Get()
69 Иначе
71   Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = GetHierarchy();
72   Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy ? Hierarchy->FindSubData(InSequenceID) : nullptr;
73   Возвращает SubData ? SubData->GetSequence() : nullptr
```

<a id="sym-1468489"></a>

## UE::MovieScene::FSharedPlaybackState::FindBoundObjects

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 77 · function

```
TArrayView<TWeakObjectPtr<>> UE::MovieScene::FSharedPlaybackState::FindBoundObjects(const FGuid & ObjectBindingID,FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 77–84

```
79 Если (FMovieSceneEvaluationState* EvaluationState = FindCapability<FMovieSceneEvaluationState>())
81   Возвращает EvaluationState->FindBoundObjects(ObjectBindingID, SequenceID, SharedThis(this))
83 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-1468490"></a>

## UE::MovieScene::FSharedPlaybackState::ClearObjectCaches

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 86 · function

```
void UE::MovieScene::FSharedPlaybackState::ClearObjectCaches()
```

AST · строки 86–92

```
88 Если (FMovieSceneEvaluationState* EvaluationState = FindCapability<FMovieSceneEvaluationState>())
90   Вызывает EvaluationState->ClearObjectCaches(SharedThis(this))
```

<a id="sym-1468491"></a>

## UE::MovieScene::FSharedPlaybackState::InvalidateCachedData

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSharedPlaybackState.cpp, строка 94 · function

```
void UE::MovieScene::FSharedPlaybackState::InvalidateCachedData()
```

AST · строки 94–98

```
96 Объявляет — UMovieSceneEntitySystemLinker* Linker = GetLinker();
97 Вызывает Capabilities.InvalidateCachedData(Linker)
```

<a id="sym-1468492"></a>

## UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::FSpawnTrackPreAnimatedTokenProducer

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 38 · function

```
UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::FSpawnTrackPreAnimatedTokenProducer(FMovieSceneEvaluationOperand InOperand,int32 InBindingIndex)
```

AST · строки 38–38

```
38 Инициализирует — : Operand(InOperand), BindingIndex(InBindingIndex)
38 Пустое тело функции.
```

<a id="sym-1468493"></a>

## UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::CacheExistingState

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 40 · function

```
IMovieScenePreAnimatedTokenPtr UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::CacheExistingState(UObject & Object) const
```

AST · строки 40–68

```
42 Операция — struct FToken : IMovieScenePreAnimatedToken { FMovieSceneEvaluationOperand OperandToDestroy; int32 BindingIndexToDestroy; FToken(FMovieSceneEvaluationOperand InOperand, int32 InBindingIndex) : OperandToDestroy(InOperand), BindingIndexToDestroy(InBindingIndex) {} virtual void RestoreState(UObject& Object, const UE::MovieScene::FRestoreStateParams& Params) override { TSharedPtr<const FSharedPlaybackState> PlaybackState = Params.GetTerminalPlaybackState(); if (!ensure(PlaybackState)) { return; } FMovieSceneSpawnRegister* SpawnRegister = PlaybackState->FindCapability<FMovieSceneSpawnRegister>(); if (SpawnRegister && !SpawnRegister->DestroySpawnedObject(OperandToDestroy.ObjectBindingID, OperandToDestroy.SequenceID, PlaybackState.ToSharedRef(), BindingIndexToDestroy)) { // This branch should only be taken for Externally owned spawnables that have been 'forgotten', // but still had RestoreState tokens generated for them (ie, in FSequencer, or if bRestoreState is enabled) // on a UMovieSceneSequencePlayer SpawnRegister->DestroyObjectDirectly(Object); } } }
67 Возвращает FToken(Operand, BindingIndex)
```

<a id="sym-1468494"></a>

## UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::CacheExistingState::FToken::FToken

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 46 · function

```
UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::CacheExistingState::FToken::FToken(FMovieSceneEvaluationOperand InOperand,int32 InBindingIndex)
```

AST · строки 46–46

```
46 Инициализирует — : OperandToDestroy(InOperand), BindingIndexToDestroy(InBindingIndex)
46 Пустое тело функции.
```

<a id="sym-1468495"></a>

## UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::CacheExistingState::FToken::RestoreState

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 48 · function

```
void UE::MovieScene::FSpawnTrackPreAnimatedTokenProducer::CacheExistingState::FToken::RestoreState(UObject & Object,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 48–64

```
50 Объявляет — TSharedPtr<const FSharedPlaybackState> PlaybackState = Params.GetTerminalPlaybackState();
51 Если (!ensure(PlaybackState))
53   Завершает вызов без значения
56 Объявляет — FMovieSceneSpawnRegister* SpawnRegister = PlaybackState->FindCapability<FMovieSceneSpawnRegister>();
57 Если (SpawnRegister && !SpawnRegister->DestroySpawnedObject(OperandToDestroy.ObjectBindingID, OperandToDestroy.SequenceID, PlaybackState.ToSharedRef(), BindingIndexToDestroy))
62   Вызывает SpawnRegister->DestroyObjectDirectly(Object)
```

<a id="sym-1468496"></a>

## UMovieSceneSpawnablesSystem::UMovieSceneSpawnablesSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 79 · function

```
UMovieSceneSpawnablesSystem::UMovieSceneSpawnablesSystem(const FObjectInitializer & ObjInit)
```

AST · строки 79–84

```
80 Инициализирует — : Super(ObjInit)
82 Записывает в Phase значение UE::MovieScene::ESystemPhase::Spawn
83 Записывает в RelevantComponent значение UE::MovieScene::FBuiltInComponentTypes::Get()->SpawnableBinding
```

<a id="sym-1468497"></a>

## UMovieSceneSpawnablesSystem::GetAnimTypeID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 86 · function

```
FMovieSceneAnimTypeID UMovieSceneSpawnablesSystem::GetAnimTypeID()
```

AST · строки 86–89

```
88 Возвращает UE::MovieScene::SpawnableAnimTypeID
```

<a id="sym-1468498"></a>

## UMovieSceneSpawnablesSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 91 · function

```
void UMovieSceneSpawnablesSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST с фрагментами · строки 91–330

```
93 Объявляет — using namespace UE::MovieScene;
95 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_SpawnablesSystem)
97 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
98 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
101 Если (InstanceRegistry->HasInvalidatedBindings())
103   Объявляет — TArray<FMovieSceneEntityID> StaleSpawnables;
105   Объявляет — auto GatherStaleSpawnables = [InstanceRegistry, &StaleSpawnables](FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& InObjectBindingID) { if (InstanceRegistry->IsBindingInvalidated(InObjectBindingID, InstanceHandle)) { StaleSpawnables.Add(EntityID); } };
114   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->SpawnableBinding) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, GatherStaleSpawnables)
121   Перебор — for (FMovieSceneEntityID Entity : StaleSpawnables)
124     Вызывает Linker->EntityManager.AddComponent(Entity, BuiltInComponents->Tags.NeedsLink)
125     Вызывает Linker->EntityManager.AddComponent(Entity, BuiltInComponents->Tags.NeedsUnlink, EEntityRecursion::Children)
130 Объявляет — TArray<TTuple<FGuid, int32, FMovieSceneSequenceID, FInstanceHandle>> DestroyedObjects;
131 Объявляет — auto DestroyOldSpawnables = [this, &DestroyedObjects, InstanceRegistry](FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& SpawnableObjectID) { SCOPE_CYCLE_COUNTER(MovieSceneEval_DestroySpawnables) if (ensure(InstanceRegistry->IsHandleValid(InstanceHandle))) { const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle); TSharedRef<FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState(); const UMovieSceneSequence* Sequence = nullptr; // Prefer getting the Sequence from the evaluation state if possible. // This is because if a sub section has just been destroyed, the sequence will be recompiled and the hierarchy (used by SharedPlaybackState) is not reliable for finding the Sequence asset. if (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>()) { Sequence = EvaluationState->FindSequence(Instance.GetSequenceID()); } else { SharedPlaybackState->GetSequence(Instance.GetSequenceID()); } if (Sequence) { if (Linker->EntityManager.HasComponent(EntityID, FBuiltInComponentTypes::Get()->Tags.OldStyleSpawnable)) { if (FMovieSceneSpawnable* Spawnable = Sequence->GetMovieScene()->FindSpawnable(SpawnableObjectID)) { // If the sequence instance has finished and it is a sub sequence, we do not destroy the spawnable // if it is owned by the root sequence or externally. These will get destroyed or forgotten by the player when it ends if (Instance.HasFinished() && Instance.IsSubSequence()) { if (Spawnable->GetSpawnOwnership() != ESpawnOwnership::InnerSequence) { return; } } DestroyedObjects.Emplace(SpawnableObjectID, 0, Instance.GetSequenceID(), InstanceHandle); } } else if (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { for (int32 Index = 0; Index < BindingReferences->GetReferences(SpawnableObjectID).Num(); ++Index) { if (const UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(SpawnableObjectID, Index)) { if (const UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState)) { // If the sequence instance has finished and it is a sub sequence, we do not destroy the spawnable // if it is owned by the root sequence or externally. These will get destroyed or forgotten by the player when it ends if (Instance.HasFinished() && Instance.IsSubSequence()) { if (SpawnableBinding->SpawnOwnership != ESpawnOwnership::InnerSequence) { return; } } DestroyedObjects.Emplace(SpawnableObjectID, Index, Instance.GetSequenceID(), InstanceHandle); } } } } } } };
201 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->SpawnableBinding) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, DestroyOldSpawnables)
208 Объявляет — auto DoDestroy = [this, &DestroyedObjects, InstanceRegistry]() { for (TTuple<FGuid, int32, FMovieSceneSequenceID, FInstanceHandle> Tuple : DestroyedObjects) { // Have to check whether the player is still valid because there is a possibility it got cleaned up if (InstanceRegistry->IsHandleValid(Tuple.Get<3>())) { TSharedRef<const FSharedPlaybackState> SharedPlaybackState = InstanceRegistry->GetInstance(Tuple.Get<3>()).GetSharedPlaybackState(); if (FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>()) { SpawnRegister->DestroySpawnedObject(Tuple.Get<0>(), Tuple.Get<2>(), SharedPlaybackState, Tuple.Get<1>()); } } } DestroyedObjects.Empty(); };
225 Вызывает DoDestroy()
229 Объявляет — auto SpawnNewObjects = [this, &DestroyOldSpawnables, InstanceRegistry](FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& SpawnableBindingID) { SCOPE_CYCLE_COUNTER(MovieSceneEval_SpawnSpawnables) const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle); TSharedRef<FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState(); FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>(); if (!SpawnRegister) { return; } FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID(); const FMovieSceneEvaluationOperand SpawnableOperand(SequenceID, SpawnableBindingID); IStaticBindingOverridesPlaybackCapability* StaticOverrides = SharedPlaybackState->FindCapability<IStaticBindingOverridesPlaybackCapability>(); if (StaticOverrides && StaticOverrides->GetBindingOverride(SpawnableOperand)) { // Don't do anything if this operand was overriden... someone else will take care of it (either another spawn track, or
			// some possessable).
			return;
		}

		UObject* ExistingSpawnedObject = SpawnRegister->FindSpawnedObject(SpawnableBindingID, SequenceID).Get();

		FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>();
		if (State && !State->GetBindingActivation(SpawnableBindingID, SequenceID))
		{
			// If the binding is currently inactive, don't spawn the object. // We may have existing spawned objects, in which case we need to destory them DestroyOldSpawnables(EntityID, InstanceHandle, SpawnableBindingID); return; } // Check whether the binding is overridden - if it is we cannot spawn a new object if (IMovieScenePlaybackClient* DynamicOverrides = SharedPlaybackState->FindCapability<IMovieScenePlaybackClient>()) { TArray<UObject*, TInlineAllocator<1>> FoundObjects; bool bUseDefaultBinding = DynamicOverrides->RetrieveBindingOverrides(SpawnableBindingID, SequenceID, FoundObjects); if (!bUseDefaultBinding) { // If the binding has been overridden, then the binding is new and we need to destroy any spawned objects that may exist DestroyOldSpawnables(EntityID, InstanceHandle, SpawnableBindingID); // This spawnable is overridden so don't try and spawn anything
				return;
			}
		}

		// At this point we've decided that we should have a spawned object const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(SequenceID); if (!Sequence) { return; } auto SpawnObject = [&SpawnRegister, &SpawnableBindingID, &Sequence, &SequenceID, &SharedPlaybackState](int BindingIndex) { UObject* SpawnedObject = SpawnRegister->SpawnObject(SpawnableBindingID, *Sequence->GetMovieScene(), SequenceID, SharedPlaybackState, BindingIndex); IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState); if (SpawnedObject) { FMovieSceneEvaluationOperand Operand(SequenceID, SpawnableBindingID); if (Player) { Player->OnObjectSpawned(SpawnedObject, Operand); } FMovieSceneInstancePreAnimatedState& PreAnimatedState = SharedPlaybackState->GetPreAnimatedState(); PreAnimatedState.SavePreAnimatedState(*SpawnedObject, SpawnableAnimTypeID, FSpawnTrackPreAnimatedTokenProducer(Operand, BindingIndex)); } return SpawnedObject; }; // If we have an old-style spawnable, we can just spawn a single object, otherwise we need to check our binding references to see if we need to spawn multiple if (Linker->EntityManager.HasComponent(EntityID, FBuiltInComponentTypes::Get()->Tags.OldStyleSpawnable)) { SpawnObject(0); } else if (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences()) { for (int32 Index = 0; Index < BindingReferences->GetReferences(SpawnableBindingID).Num(); ++Index) { SpawnObject(Index); } } InstanceRegistry->InvalidateObjectBinding(SpawnableBindingID, InstanceHandle); };
321 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->SpawnableBinding) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, SpawnNewObjects)
329 Вызывает DoDestroy()
```

<a id="sym-1468499"></a>

## UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 106 · function

```
UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640102(FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& InObjectBindingID)
```

Лямбда AST · строки 106–111

```
105 Захват лямбды — [InstanceRegistry, &StaleSpawnables]
107 Если (InstanceRegistry->IsBindingInvalidated(InObjectBindingID, InstanceHandle))
109   Вызывает StaleSpawnables.Add(EntityID)
```

<a id="sym-1468500"></a>

## UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 132 · function

```
UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640202(FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& SpawnableObjectID)
```

Лямбда AST с фрагментами · строки 132–194

```
131 Захват лямбды — [this, &DestroyedObjects, InstanceRegistry]
133 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_DestroySpawnables)
135 Если (ensure(InstanceRegistry->IsHandleValid(InstanceHandle)))
137   Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle);
138   Объявляет — TSharedRef<FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
140   Объявляет — const UMovieSceneSequence* Sequence = nullptr;
143   Если (FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>())
145     Записывает в Sequence значение EvaluationState->FindSequence(Instance.GetSequenceID())
147   Иначе
149     Вызывает SharedPlaybackState->GetSequence(Instance.GetSequenceID())
151   Если (Sequence)
153     Если (Linker->EntityManager.HasComponent(EntityID, FBuiltInComponentTypes::Get()->Tags.OldStyleSpawnable))
155       Если (FMovieSceneSpawnable* Spawnable = Sequence->GetMovieScene()->FindSpawnable(SpawnableObjectID))
159         Если (Instance.HasFinished() && Instance.IsSubSequence())
161           Если (Spawnable->GetSpawnOwnership() != ESpawnOwnership::InnerSequence)
163             Завершает вызов без значения
167         Вызывает DestroyedObjects.Emplace(SpawnableObjectID, 0, Instance.GetSequenceID(), InstanceHandle)
170     Иначе
170       Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
172         Цикл — for (int32 Index = 0; Index < BindingReferences->GetReferences(SpawnableObjectID).Num(); ++Index)
174           Если (const UMovieSceneCustomBinding* CustomBinding = BindingReferences->GetCustomBinding(SpawnableObjectID, Index))
176             Если (const UMovieSceneSpawnableBindingBase* SpawnableBinding = CustomBinding->AsSpawnable(SharedPlaybackState))
180               Если (Instance.HasFinished() && Instance.IsSubSequence())
182                 Если (SpawnableBinding->SpawnOwnership != ESpawnOwnership::InnerSequence)
184                   Завершает вызов без значения
187               Вызывает DestroyedObjects.Emplace(SpawnableObjectID, Index, Instance.GetSequenceID(), InstanceHandle)
```

<a id="sym-1468501"></a>

## UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640302

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 208 · function

```
UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640302()
```

Лямбда AST · строки 208–223

```
208 Захват лямбды — [this, &DestroyedObjects, InstanceRegistry]
210 Перебор — for (TTuple<FGuid, int32, FMovieSceneSequenceID, FInstanceHandle> Tuple : DestroyedObjects)
213   Если (InstanceRegistry->IsHandleValid(Tuple.Get<3>()))
215     Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = InstanceRegistry->GetInstance(Tuple.Get<3>()).GetSharedPlaybackState();
216     Если (FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>())
218       Вызывает SpawnRegister->DestroySpawnedObject(Tuple.Get<0>(), Tuple.Get<2>(), SharedPlaybackState, Tuple.Get<1>())
222 Вызывает DestroyedObjects.Empty()
```

<a id="sym-1468502"></a>

## UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640402

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 230 · function

```
UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640402(FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& SpawnableBindingID)
```

Лямбда AST с фрагментами · строки 230–319

```
229 Захват лямбды — [this, &DestroyOldSpawnables, InstanceRegistry]
231 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(MovieSceneEval_SpawnSpawnables) const
233 Объявляет — FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle);
235 Объявляет — TSharedRef<FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState();
236 Объявляет — FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>();
237 Если (!SpawnRegister)
239   Завершает вызов без значения
242 Объявляет — FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID();
243 Объявляет — const FMovieSceneEvaluationOperand SpawnableOperand(SequenceID, SpawnableBindingID);
244 Объявляет — IStaticBindingOverridesPlaybackCapability* StaticOverrides = SharedPlaybackState->FindCapability<IStaticBindingOverridesPlaybackCapability>();
245 Если (StaticOverrides && StaticOverrides->GetBindingOverride(SpawnableOperand))
249   Завершает вызов без значения
252 Объявляет — UObject* ExistingSpawnedObject = SpawnRegister->FindSpawnedObject(SpawnableBindingID, SequenceID).Get();
254 Объявляет — FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>();
255 Если (State && !State->GetBindingActivation(SpawnableBindingID, SequenceID))
260   Вызывает DestroyOldSpawnables(EntityID, InstanceHandle, SpawnableBindingID)
261   Завершает вызов без значения
265 Если (IMovieScenePlaybackClient* DynamicOverrides = SharedPlaybackState->FindCapability<IMovieScenePlaybackClient>())
267   Объявляет — TArray<UObject*, TInlineAllocator<1>> FoundObjects;
268   Объявляет — bool bUseDefaultBinding = DynamicOverrides->RetrieveBindingOverrides(SpawnableBindingID, SequenceID, FoundObjects);
269   Если (!bUseDefaultBinding)
272     Вызывает DestroyOldSpawnables(EntityID, InstanceHandle, SpawnableBindingID)
275     Завершает вызов без значения
280 Объявляет — const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(SequenceID);
281 Если (!Sequence)
283   Завершает вызов без значения
286 Объявляет — auto SpawnObject = [&SpawnRegister, &SpawnableBindingID, &Sequence, &SequenceID, &SharedPlaybackState](int BindingIndex) { UObject* SpawnedObject = SpawnRegister->SpawnObject(SpawnableBindingID, *Sequence->GetMovieScene(), SequenceID, SharedPlaybackState, BindingIndex); IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState); if (SpawnedObject) { FMovieSceneEvaluationOperand Operand(SequenceID, SpawnableBindingID); if (Player) { Player->OnObjectSpawned(SpawnedObject, Operand); } FMovieSceneInstancePreAnimatedState& PreAnimatedState = SharedPlaybackState->GetPreAnimatedState(); PreAnimatedState.SavePreAnimatedState(*SpawnedObject, SpawnableAnimTypeID, FSpawnTrackPreAnimatedTokenProducer(Operand, BindingIndex)); } return SpawnedObject; };
306 Если (Linker->EntityManager.HasComponent(EntityID, FBuiltInComponentTypes::Get()->Tags.OldStyleSpawnable))
308   Вызывает SpawnObject(0)
310 Иначе
310   Если (const FMovieSceneBindingReferences* BindingReferences = Sequence->GetBindingReferences())
312     Цикл — for (int32 Index = 0; Index < BindingReferences->GetReferences(SpawnableBindingID).Num(); ++Index)
314       Вызывает SpawnObject(Index)
318 Вызывает InstanceRegistry->InvalidateObjectBinding(SpawnableBindingID, InstanceHandle)
```

<a id="sym-1468503"></a>

## UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640402::__anon03ecfe640502

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSpawnablesSystem.cpp, строка 287 · function

```
UMovieSceneSpawnablesSystem::OnRun::__anon03ecfe640402::__anon03ecfe640502(int BindingIndex)
```

Лямбда AST · строки 287–303

```
286 Захват лямбды — [&SpawnRegister, &SpawnableBindingID, &Sequence, &SequenceID, &SharedPlaybackState]
288 Объявляет — UObject* SpawnedObject = SpawnRegister->SpawnObject(SpawnableBindingID, *Sequence->GetMovieScene(), SequenceID, SharedPlaybackState, BindingIndex);
289 Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
290 Если (SpawnedObject)
292   Объявляет — FMovieSceneEvaluationOperand Operand(SequenceID, SpawnableBindingID);
294   Если (Player)
296     Вызывает Player->OnObjectSpawned(SpawnedObject, Operand)
299   Объявляет — FMovieSceneInstancePreAnimatedState& PreAnimatedState = SharedPlaybackState->GetPreAnimatedState();
300   Вызывает PreAnimatedState.SavePreAnimatedState(*SpawnedObject, SpawnableAnimTypeID, FSpawnTrackPreAnimatedTokenProducer(Operand, BindingIndex))
302 Возвращает SpawnedObject
```

<a id="sym-1468504"></a>

## DEFINE_STAT

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 9 · prototype

```
DEFINE_STAT(MovieSceneEval_SystemDependencyCost)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1468505"></a>

## UE::MovieScene::FSystemTaskPrerequisites::FilterByComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 25 · function

```
void UE::MovieScene::FSystemTaskPrerequisites::FilterByComponent(FGraphEventArray & OutArray,std::initializer_list<FComponentTypeID> ComponentTypes) const
```

AST · строки 25–34

```
27 Перебор — for (const FPrerequisite& Prereq : Prereqs)
29   Если (Algo::Find(ComponentTypes, Prereq.ComponentType) != nullptr)
31     Вызывает OutArray.Add(Prereq.GraphEvent)
```

<a id="sym-1468506"></a>

## UE::MovieScene::FSystemTaskPrerequisites::AddComponentTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 36 · function

```
void UE::MovieScene::FSystemTaskPrerequisites::AddComponentTask(FComponentTypeID ComponentType,const FGraphEventRef & InNewTask)
```

Передаёт управление Prereqs.Add с аргументами FPrerequisite{ InNewTask, ComponentType }. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Prereqs.Add(FPrerequisite{ InNewTask, ComponentType })
```

<a id="sym-1468507"></a>

## UE::MovieScene::FSystemTaskPrerequisites::Consume

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 41 · function

```
void UE::MovieScene::FSystemTaskPrerequisites::Consume(const FSystemTaskPrerequisites & Other)
```

AST · строки 41–45

```
43 Вызывает Prereqs.Append(Other.Prereqs)
44 Вызывает AllTasks.Reset()
```

<a id="sym-1468508"></a>

## UE::MovieScene::FSystemSubsequentTasks::FSystemSubsequentTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 49 · function

```
UE::MovieScene::FSystemSubsequentTasks::FSystemSubsequentTasks(FMovieSceneEntitySystemGraph * InGraph,FGraphEventArray * InAllTasks,EEntityThreadingModel InThreadingModel)
```

AST · строки 49–53

```
50 Инициализирует — : Graph(InGraph) , AllTasks(InAllTasks) , ThreadingModel(InThreadingModel)
53 Пустое тело функции.
```

<a id="sym-1468509"></a>

## UE::MovieScene::FSystemSubsequentTasks::ResetNode

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 55 · function

```
void UE::MovieScene::FSystemSubsequentTasks::ResetNode(uint16 InNodeID)
```

AST · строки 55–70

```
57 Если (ThreadingModel == EEntityThreadingModel::NoThreading && GIgnoreDependenciesWhenNotThreading)
59   Завершает вызов без значения
63 Записывает в Subsequents значение Graph->Nodes.Array[InNodeID].SubsequentTasks
64 Записывает в NodeID значение InNodeID
66 Если (Subsequents)
68   Вызывает Subsequents->Empty()
```

<a id="sym-1468510"></a>

## UE::MovieScene::FSystemSubsequentTasks::AddRootTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 72 · function

```
void UE::MovieScene::FSystemSubsequentTasks::AddRootTask(FGraphEventRef RootTask)
```

AST с фрагментами · строки 72–91

```
74 Если (ThreadingModel == EEntityThreadingModel::NoThreading && GIgnoreDependenciesWhenNotThreading)
76   Завершает вызов без значения
79 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_SystemDependencyCost)
80 Если (RootTask)
82   Если (!Subsequents)
84     Записывает в Subsequents значение MakeShared<FSystemTaskPrerequisites>()
85     Записывает в Graph->Nodes.Array[NodeID].SubsequentTasks значение Subsequents
87   Вызывает Subsequents->AddRootTask(RootTask)
89   Вызывает AllTasks->Add(RootTask)
```

<a id="sym-1468511"></a>

## UE::MovieScene::FSystemSubsequentTasks::AddComponentTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneSystemTaskDependencies.cpp, строка 93 · function

```
void UE::MovieScene::FSystemSubsequentTasks::AddComponentTask(UE::MovieScene::FComponentTypeID ComponentType,FGraphEventRef ComponentTask)
```

AST с фрагментами · строки 93–113

```
95 Если (ThreadingModel == EEntityThreadingModel::NoThreading && GIgnoreDependenciesWhenNotThreading)
97   Завершает вызов без значения
100 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_SystemDependencyCost)
102 Если (ComponentTask)
104   Если (!Subsequents)
106     Записывает в Subsequents значение MakeShared<FSystemTaskPrerequisites>()
107     Записывает в Graph->Nodes.Array[NodeID].SubsequentTasks значение Subsequents
110   Вызывает Subsequents->AddComponentTask(ComponentType, ComponentTask)
111   Вызывает AllTasks->Add(ComponentTask)
```

<a id="sym-1468512"></a>

## UE::MovieScene::FTaskExecutionFlags::FTaskExecutionFlags

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 26 · function

```
UE::MovieScene::FTaskExecutionFlags::FTaskExecutionFlags()
```

Выполняет присваивание bCanInlineSubsequents из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в bCanInlineSubsequents значение true
```

<a id="sym-1468513"></a>

## UE::MovieScene::FScheduledTask::FScheduledTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 38 · function

```
UE::MovieScene::FScheduledTask::FScheduledTask(FEntityAllocationWriteContext InWriteContextOffset)
```

AST · строки 38–45

```
39 Инициализирует — : StatId(GET_STATID(MovieSceneEval_AnonymousTask)) , WriteContextOffset(InWriteContextOffset) , TaskFunctionType(FScheduledTaskFuncionPtr::EType::None)
43 Записывает в bForceGameThread значение false
44 Записывает в bForceInline значение false
```

<a id="sym-1468514"></a>

## UE::MovieScene::FScheduledTask::FScheduledTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 47 · function

```
UE::MovieScene::FScheduledTask::FScheduledTask(FScheduledTask && InTask)
```

Границы Ctags · строки 47–66

```
64 Записывает в bForceGameThread значение InTask.bForceGameThread
65 Записывает в bForceInline значение InTask.bForceInline
```

<a id="sym-1468515"></a>

## UE::MovieScene::FScheduledTask::~FScheduledTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 68 · function

```
UE::MovieScene::FScheduledTask::~FScheduledTask()
```

AST · строки 68–69

```
69 Пустое тело функции.
```

<a id="sym-1468516"></a>

## UE::MovieScene::FScheduledTask::SetFunction

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 71 · function

```
void UE::MovieScene::FScheduledTask::SetFunction(TaskFunctionPtr InFunction)
```

AST · строки 71–80

```
73 Выбор ветви — switch (InFunction.GetIndex())
75   Ветка 0
75     Записывает в TaskFunctionType значение TaskFunction.Assign(InFunction.Get<UnboundTaskFunctionPtr>())
75     Выходит из ближайшего цикла или switch — break;
76   Ветка 1
76     Записывает в TaskFunctionType значение TaskFunction.Assign(InFunction.Get<AllocationFunctionPtr>())
76     Выходит из ближайшего цикла или switch — break;
77   Ветка 2
77     Записывает в TaskFunctionType значение TaskFunction.Assign(InFunction.Get<AllocationItemFunctionPtr>())
77     Выходит из ближайшего цикла или switch — break;
78   Ветка 3
78     Записывает в TaskFunctionType значение TaskFunction.Assign(InFunction.Get<PreLockedAllocationItemFunctionPtr>())
78     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468517"></a>

## UE::MovieScene::FScheduledTask::Run

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 82 · function

```
void UE::MovieScene::FScheduledTask::Run(const FEntitySystemScheduler * Scheduler,FTaskExecutionFlags InFlags) const
```

AST · строки 82–161

```
84 Если (TaskFunctionType != FScheduledTaskFuncionPtr::EType::None)
86   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
88     Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Running task \"%ls\"", *DebugName)
90     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*DebugName)
93   Ветка препроцессора — #if STATS || ENABLE_STATNAMEDEVENTS
94     Объявляет — FScopeCycleCounter Scope(StatId);
96   Объявляет — FEntityAllocationWriteContext ThisWriteContext = Scheduler->GetWriteContextOffset().Add(WriteContextOffset);
98   Выбор ветви — switch(TaskFunctionType)
100     Ветка FScheduledTaskFuncionPtr::EType::Unbound
101       Вызывает (TaskFunction.UnboundTask)(TaskContext.Get(), ThisWriteContext)
102       Выходит из ближайшего цикла или switch — break;
103     Ветка FScheduledTaskFuncionPtr::EType::AllocationPtr
105       Вызывает check(LockedComponentData.AllocationIndex != MAX_uint16)
107       Объявляет — FEntityAllocationProxy Allocation = FEntityAllocationProxy::MakeInstance(Scheduler->GetEntityManager(), LockedComponentData.AllocationIndex);
108       Вызывает (TaskFunction.Allocation)(Allocation, TaskContext.Get(), ThisWriteContext)
110       Выходит из ближайшего цикла или switch — break;
111     Ветка FScheduledTaskFuncionPtr::EType::AllocationItem
113       Вызывает check(LockedComponentData.AllocationIndex != MAX_uint16)
114       Объявляет — FEntityAllocationProxy Allocation = FEntityAllocationProxy::MakeInstance(Scheduler->GetEntityManager(), LockedComponentData.AllocationIndex);
115       Вызывает (TaskFunction.AllocationItem)(Allocation, TaskContext.Get(), ThisWriteContext)
117       Выходит из ближайшего цикла или switch — break;
118     Ветка FScheduledTaskFuncionPtr::EType::PreLockedAllocationItem
120       Вызывает check(LockedComponentData.AllocationIndex != MAX_uint16)
121       Объявляет — FEntityAllocationProxy Allocation = FEntityAllocationProxy::MakeInstance(Scheduler->GetEntityManager(), LockedComponentData.AllocationIndex);
123       Объявляет — TArrayView<const FPreLockedDataPtr> PreLockedData(LockedComponentData.PreLockedComponentData);
124       Вызывает (TaskFunction.PreLockedAllocationItem)(Allocation, PreLockedData, TaskContext.Get(), ThisWriteContext)
126       Выходит из ближайшего цикла или switch — break;
133 Если (NumChildren > 0)
141   Вызывает ChildCompleteCount.Add(Scheduler->GetEntityManager()->GetThreadingModel(), 1)
143   Объявляет — const FScheduledTask* Children = this + 1;
144   Цикл — for (uint16 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
146     Вызывает Scheduler->PrerequisiteCompleted(&Children[ChildIndex], nullptr)
150   Объявляет — const int32 PreviousCompleteCount = ChildCompleteCount.Sub(Scheduler->GetEntityManager()->GetThreadingModel(), 1);
151   Если (PreviousCompleteCount == 1)
153     Вызывает Scheduler->CompleteTask(this, InFlags)
156 Иначе
158   Вызывает checkSlow(ChildCompleteCount.Load(Scheduler->GetEntityManager()->GetThreadingModel()) == 0)
159   Вызывает Scheduler->CompleteTask(this, InFlags)
```

<a id="sym-1468518"></a>

## UE::MovieScene::FEntitySystemScheduler::FEntitySystemScheduler

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 163 · function

```
UE::MovieScene::FEntitySystemScheduler::FEntitySystemScheduler(FEntityManager * InEntityManager)
```

AST · строки 163–166

```
164 Инициализирует — : EntityManager(InEntityManager)
165 Пустое тело функции.
```

<a id="sym-1468519"></a>

## UE::MovieScene::FEntitySystemScheduler::~FEntitySystemScheduler

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 168 · function

```
UE::MovieScene::FEntitySystemScheduler::~FEntitySystemScheduler()
```

Передаёт управление check с аргументами !GameThreadSignal. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает check(!GameThreadSignal)
```

<a id="sym-1468520"></a>

## UE::MovieScene::FEntitySystemScheduler::IsCustomSchedulingEnabled

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 173 · function

```
bool UE::MovieScene::FEntitySystemScheduler::IsCustomSchedulingEnabled()
```

AST · строки 173–176

```
175 Возвращает GSequencerCustomTaskScheduling
```

<a id="sym-1468521"></a>

## UE::MovieScene::FEntitySystemScheduler::CreateForkedAllocationTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 178 · function

```
FTaskID UE::MovieScene::FEntitySystemScheduler::CreateForkedAllocationTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction,TFunctionRef<void (FEntityAllocationIteratorItem,TArray<FPreLockedDataPtr> &)> InPreLockFunc,const FEntityComponentFilter & Filter,const FComponentMask & ReadDeps,const FComponentMask & WriteDeps)
```

AST с фрагментами · строки 178–326

```
180 Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
181 Вызывает WriteContext.Subtract(WriteContextBase)
183 Объявляет — const int32 StartingNumTasks = Tasks.Num();
186 Вызывает ensure(FComponentMask::BitwiseAND(ReadDeps, WriteDeps, EBitwiseOperatorFlags::MinSize).NumComponents() == 0)
188 Объявляет — FTaskID LastTaskID, ParentTaskID;
190 Перебор — for (FEntityAllocationIteratorItem Allocation : EntityManager->Iterate(&Filter))
193   Если (!ParentTaskID)
195     Записывает в ParentTaskID значение FTaskID(Tasks.Emplace(WriteContext))
197     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
198       Объявляет — TStringBuilder<128> ParentTaskName;
199       Обновляет ParentTaskName операцией += с TEXT("Parent task for ")
200       Обновляет ParentTaskName операцией += с InParams.DebugName
201       Если (InParams.DebugName)
203         Обновляет ParentTaskName операцией += с InParams.DebugName
205       Ветка препроцессора — #if STATS
206         Операция — else { InParams.StatId.GetName().ToString(ParentTaskName); }
212     Записывает в Tasks[ParentTaskID.Index].bForceInline значение true
213     Записывает в Tasks[ParentTaskID.Index].bForceGameThread значение false
216     Если (CurrentPrerequisites)
218       Если (InParams.bForceConsumeUpstream)
220         Перебор — for (int32 SystemPrereq : CurrentPrerequisites->SystemWidePrerequisites)
222           Вызывает AddPrerequisite(FTaskID(SystemPrereq), ParentTaskID)
226       Перебор — for (int32 SystemPrereq : CurrentPrerequisites->ForcedSystemWidePrerequisites)
228         Вызывает AddPrerequisite(FTaskID(SystemPrereq), ParentTaskID)
232     Вызывает CurrentSubsequents.SystemWidePrerequisites.SetBit(ParentTaskID.Index)
233     Если (InParams.bForcePropagateDownstream)
235       Вызывает CurrentSubsequents.ForcedSystemWidePrerequisites.SetBit(ParentTaskID.Index)
239   Объявляет — const int32 AllocationIndex = Allocation.GetAllocationIndex();
242   Объявляет — const int32 AllocationTask = Tasks.Num();
243   Объявляет — const FTaskID ThisTask(AllocationTask);
245   Объявляет — FScheduledTask::FLockedComponentData LockedComponentData;
246   Записывает в LockedComponentData.AllocationIndex значение static_cast<uint16>(AllocationIndex)
248   Вызывает InPreLockFunc(Allocation, LockedComponentData.PreLockedComponentData)
252   Объявляет — const int32 ChildTaskIndex = Tasks.Num();
253   Объявляет — FScheduledTask& NewTask = Tasks.Emplace_GetRef(WriteContext);
254   Вызывает NewTask.SetFunction(InTaskFunction)
255   Записывает в NewTask.StatId значение InParams.StatId
256   Записывает в NewTask.Parent значение FTaskID(ParentTaskID.Index)
257   Записывает в NewTask.TaskContext значение InTaskContext
258   Записывает в NewTask.bForceGameThread значение InParams.bForceGameThread
259   Записывает в NewTask.NumPrerequisites значение 1
260   Записывает в NewTask.LockedComponentData значение MoveTemp(LockedComponentData)
261   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
262     Если (InParams.DebugName)
264       Записывает в NewTask.DebugName значение InParams.DebugName
266     Ветка препроцессора — #if STATS
267       Операция — else { NewTask.DebugName = InParams.StatId.GetName().ToString(); }
274   Операция — ++Tasks[ParentTaskID.Index].NumChildren
281   Цикл — for (FComponentMaskIterator It = ReadDeps.Iterate(); It; ++It)
283     Объявляет — FComponentTypeID Type = FComponentTypeID::FromBitIndex(It.GetIndex());
286     Объявляет — FComponentDependencies& Dependencies = ComponentDepedenciesByAllocation.FindOrAdd(MakeTuple(AllocationIndex, Type));
287     Если (Dependencies.WriteTask)
289       Вызывает AddPrerequisite(Dependencies.WriteTask, ThisTask)
292     Вызывает Dependencies.ReadTasks.SetBit(ThisTask.Index)
296   Цикл — for (FComponentMaskIterator It = WriteDeps.Iterate(); It; ++It)
298     Объявляет — FComponentTypeID Type = FComponentTypeID::FromBitIndex(It.GetIndex());
300     Объявляет — FComponentDependencies& Dependencies = ComponentDepedenciesByAllocation.FindOrAdd(MakeTuple(AllocationIndex, Type));
301     Перебор — for (int32 Dep : Dependencies.ReadTasks)
303       Вызывает AddPrerequisite(FTaskID(Dep), ThisTask)
305     Если (Dependencies.WriteTask)
307       Вызывает AddPrerequisite(Dependencies.WriteTask, ThisTask)
310     Записывает в Dependencies.ReadTasks значение FTaskBitSet()
311     Записывает в Dependencies.WriteTask значение ThisTask
315   Если (InParams.bSerialTasks && LastTaskID)
317     Вызывает AddPrerequisite(LastTaskID, ThisTask)
320   Записывает в LastTaskID значение ThisTask
323 Вызывает check(!ParentTaskID || ParentTaskID.Index + Tasks[ParentTaskID.Index].NumChildren == Tasks.Num()-1)
325 Возвращает ParentTaskID
```

<a id="sym-1468522"></a>

## UE::MovieScene::FEntitySystemScheduler::AddPrerequisite

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 328 · function

```
void UE::MovieScene::FEntitySystemScheduler::AddPrerequisite(FTaskID Prerequisite,FTaskID Subsequent)
```

AST · строки 328–338

```
333 Если (Prerequisite && Subsequent && Prerequisite.Index != Subsequent.Index && !Tasks[Prerequisite.Index].ComputedSubsequents.IsBitSet(Subsequent.Index))
335   Вызывает Tasks[Prerequisite.Index].ComputedSubsequents.SetBit(Subsequent.Index)
336   Обновляет Tasks[Subsequent.Index].NumPrerequisites операцией += с 1
```

<a id="sym-1468523"></a>

## UE::MovieScene::FEntitySystemScheduler::AddChildFront

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 340 · function

```
void UE::MovieScene::FEntitySystemScheduler::AddChildFront(FTaskID Parent,FTaskID Child)
```

AST · строки 340–361

```
342 Если (Parent && Child && ensure(Child.Index > Parent.Index && Child.Index == Parent.Index + Tasks[Parent.Index].NumChildren + 1))
345   Вызывает check(!Tasks[Parent.Index].ComputedSubsequents.IsBitSet(Child.Index) && !Tasks[Child.Index].ComputedSubsequents.IsBitSet(Parent.Index))
348   Объявляет — const int32 FirstChild = Parent.Index+1;
349   Объявляет — const int32 ChildrenEnd = FirstChild + Tasks[Parent.Index].NumChildren;
350   Цикл — for (int32 ChildIndex = FirstChild; ChildIndex < ChildrenEnd; ++ChildIndex)
352     Вызывает AddPrerequisite(Child, FTaskID(ChildIndex))
355   Операция — ++Tasks[Parent.Index].NumChildren
358   Обновляет Tasks[Child.Index].NumPrerequisites операцией += с 1
359   Записывает в Tasks[Child.Index].Parent значение Parent
```

<a id="sym-1468524"></a>

## UE::MovieScene::FEntitySystemScheduler::AddChildBack

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 363 · function

```
void UE::MovieScene::FEntitySystemScheduler::AddChildBack(FTaskID Parent,FTaskID Child)
```

AST · строки 363–385

```
366 Если (Parent && Child && ensure(Child.Index > Parent.Index && Child.Index == Parent.Index + Tasks[Parent.Index].NumChildren + 1))
369   Вызывает check(!Tasks[Parent.Index].ComputedSubsequents.IsBitSet(Child.Index) && !Tasks[Child.Index].ComputedSubsequents.IsBitSet(Parent.Index))
372   Объявляет — const int32 FirstChild = Parent.Index+1;
373   Объявляет — const int32 ChildrenEnd = FirstChild + Tasks[Parent.Index].NumChildren;
374   Цикл — for (int32 ChildIndex = FirstChild; ChildIndex < ChildrenEnd; ++ChildIndex)
376     Вызывает AddPrerequisite(FTaskID(ChildIndex), Child)
379   Операция — ++Tasks[Parent.Index].NumChildren
382   Обновляет Tasks[Child.Index].NumPrerequisites операцией += с 1
383   Записывает в Tasks[Child.Index].Parent значение Parent
```

<a id="sym-1468525"></a>

## UE::MovieScene::FEntitySystemScheduler::AddTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 387 · function

```
FTaskID UE::MovieScene::FEntitySystemScheduler::AddTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction)
```

AST · строки 387–429

```
389 Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
390 Вызывает WriteContext.Subtract(WriteContextBase)
392 Объявляет — const int32 TaskIndex = Tasks.Num();
393 Объявляет — FScheduledTask& NewTask = Tasks.Emplace_GetRef(WriteContext);
395 Вызывает NewTask.SetFunction(InTaskFunction)
396 Записывает в NewTask.TaskContext значение InTaskContext
397 Записывает в NewTask.StatId значение InParams.StatId
398 Записывает в NewTask.bForceGameThread значение InParams.bForceGameThread
399 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
400   Записывает в NewTask.DebugName значение InParams.DebugName
403 Объявляет — FTaskID ThisTask(TaskIndex);
406 Если (CurrentPrerequisites)
408   Если (InParams.bForceConsumeUpstream)
410     Перебор — for (int32 SystemPrereq : CurrentPrerequisites->SystemWidePrerequisites)
412       Вызывает AddPrerequisite(FTaskID(SystemPrereq), ThisTask)
416   Перебор — for (int32 SystemPrereq : CurrentPrerequisites->ForcedSystemWidePrerequisites)
418     Вызывает AddPrerequisite(FTaskID(SystemPrereq), ThisTask)
422 Вызывает CurrentSubsequents.SystemWidePrerequisites.SetBit(TaskIndex)
423 Если (InParams.bForcePropagateDownstream)
425   Вызывает CurrentSubsequents.ForcedSystemWidePrerequisites.SetBit(TaskIndex)
428 Возвращает ThisTask
```

<a id="sym-1468526"></a>

## UE::MovieScene::FEntitySystemScheduler::AddNullTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 431 · function

```
FTaskID UE::MovieScene::FEntitySystemScheduler::AddNullTask()
```

AST · строки 431–439

```
433 Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
434 Вызывает WriteContext.Subtract(WriteContextBase)
436 Объявляет — const int32 TaskIndex = Tasks.Num();
437 Объявляет — FScheduledTask& NewTask = Tasks.Emplace_GetRef(WriteContext);
438 Возвращает FTaskID(TaskIndex)
```

<a id="sym-1468527"></a>

## UE::MovieScene::FEntitySystemScheduler::ShuffleTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 441 · function

```
void UE::MovieScene::FEntitySystemScheduler::ShuffleTasks()
```

AST · строки 441–513

```
443 Объявляет — TArray<int32> RemainingIndices;
446 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
448   Вызывает RemainingIndices.Emplace(Index)
449   Обновляет Index операцией += с Tasks[Index].NumChildren
452 Вызывает Algo::RandomShuffle(RemainingIndices)
454 Объявляет — TArray<int32> ReverseShuffledIndices;
455 Вызывает ReverseShuffledIndices.SetNum(Tasks.Num())
456 Цикл — for (int32 Index = 0, ShuffledIndex = 0; Index < RemainingIndices.Num(); ++Index)
458   Объявляет — int32 TaskIndex = RemainingIndices[Index];
460   Записывает в ReverseShuffledIndices[ShuffledIndex] значение TaskIndex
462   Объявляет — const int32 ShuffeldChildStart = ShuffledIndex + 1;
463   Объявляет — const int32 UnshuffeldChildStart = TaskIndex + 1;
465   Объявляет — const int32 NumChildren = Tasks[TaskIndex].NumChildren;
467   Обновляет ShuffledIndex операцией += с 1 + NumChildren
468   Цикл — for (int32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
470     Записывает в ReverseShuffledIndices[ShuffeldChildStart + ChildIndex] значение UnshuffeldChildStart + ChildIndex
474 Объявляет — TArray<int32> ShuffledIndices;
475 Вызывает ShuffledIndices.SetNum(Tasks.Num())
476 Цикл — for (int32 Index = 0; Index < ReverseShuffledIndices.Num(); ++Index)
478   Объявляет — const int32 OriginalTaskIndex = ReverseShuffledIndices[Index];
479   Записывает в ShuffledIndices[OriginalTaskIndex] значение Index
482 Объявляет — auto RedirectMask = [&ShuffledIndices](FTaskBitSet& InOutBitSet) { FTaskBitSet NewBits; for (int32 Index : InOutBitSet) { NewBits.SetBit(ShuffledIndices[Index]); } Swap(InOutBitSet, NewBits); };
492 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
494   Объявляет — FScheduledTask& Task = Tasks[Index];
496   Если (Task.Parent)
498     Записывает в Task.Parent значение FTaskID(ShuffledIndices[Task.Parent.Index])
501   Вызывает RedirectMask(Task.ComputedSubsequents)
504 Вызывает RedirectMask(InitialTasks)
506 Объявляет — TArray<FScheduledTask> OldTasks;
507 Вызывает Swap(Tasks, OldTasks)
509 Цикл — for (int32 Index = 0; Index < OldTasks.Num(); ++Index)
511   Вызывает Tasks.Emplace(MoveTemp(OldTasks[ReverseShuffledIndices[Index]]))
```

<a id="sym-1468528"></a>

## UE::MovieScene::FEntitySystemScheduler::ShuffleTasks::__anon47cda5c10102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 483 · function

```
UE::MovieScene::FEntitySystemScheduler::ShuffleTasks::__anon47cda5c10102(FTaskBitSet& InOutBitSet)
```

Лямбда AST · строки 483–490

```
482 Захват лямбды — [&ShuffledIndices]
484 Объявляет — FTaskBitSet NewBits;
485 Перебор — for (int32 Index : InOutBitSet)
487   Вызывает NewBits.SetBit(ShuffledIndices[Index])
489 Вызывает Swap(InOutBitSet, NewBits)
```

<a id="sym-1468529"></a>

## UE::MovieScene::FEntitySystemScheduler::ExecuteTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 515 · function

```
void UE::MovieScene::FEntitySystemScheduler::ExecuteTasks()
```

AST · строки 515–632

```
517 Если (!Tasks.Num())
519   Завершает вызов без значения
522 Объявляет — const EEntityThreadingModel ThreadingModelToUse = EntityManager->GetThreadingModel();
524 Объявляет — const int32 PreviousNumRemaining = NumTasksRemaining.Exchange(ThreadingModelToUse, Tasks.Num());
525 Вызывает check(PreviousNumRemaining == 0)
527 Записывает в ThreadingModel значение ThreadingModelToUse
529 Вызывает check(!AutoRTFM::IsTransactional() || (EEntityThreadingModel::NoThreading == ThreadingModel))
531 Записывает в WriteContextBase значение FEntityAllocationWriteContext(*EntityManager)
535 Если (ThreadingModel == EEntityThreadingModel::NoThreading)
537   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Run Scheduled Tasks")
538   Перебор — for (int32 Index : InitialTasks)
540     Вызывает Tasks[Index].Run(this, FTaskExecutionFlags())
543   Вызывает check(NumTasksRemaining.Load(ThreadingModel) == 0)
544   Вызывает EntityManager->IncrementSystemSerial(SystemSerialIncrement)
545   Завершает вызов без значения
553 Вызывает check(!GameThreadSignal)
554 Записывает в GameThreadSignal значение FPlatformProcess::GetSynchEventFromPool()
557 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Dispatch Scheduled Tasks")
559 Объявляет — int32 NumInitialTasks = 0;
560 Перебор — for (int32 Index : InitialTasks)
565   Если (Tasks[Index].bForceGameThread)
567     Вызывает GameThreadTaskList.Push(const_cast<FScheduledTask*>(&Tasks[Index]))
569   Иначе
569     Если (GameThreadTaskList.IsEmpty())
571       Вызывает GameThreadTaskList.Push(const_cast<FScheduledTask*>(&Tasks[Index]))
573     Иначе
575       Вызывает UE::Tasks::Launch(TEXT("MovieSceneTask"), [this, Index](){ this->Tasks[Index].Run(this, FTaskExecutionFlags()); }, UE::Tasks::ETaskPriority::High)
580   Операция — ++NumInitialTasks
583 Вызывает ensure(NumInitialTasks != 0)
586 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Wait For Scheduled Tasks")
587 Цикл — for(;;)
589   Цикл с условием — while (const FScheduledTask* Task = GameThreadTaskList.Pop())
591     Вызывает Task->Run(this, FTaskExecutionFlags())
605   Объявляет — const int32 RemainingCount = NumTasksRemaining.Load(ThreadingModel);
606   Если (RemainingCount == -1)
608     Выходит из ближайшего цикла или switch — break;
610   Иначе
610     Если (RemainingCount == 0)
615       Цикл с условием — while (NumTasksRemaining.Load(ThreadingModel) != -1)
615         Операция — ;
616       Выходит из ближайшего цикла или switch — break;
619   Вызывает GameThreadSignal->Wait()
622 Вызывает check(NumTasksRemaining.Load(ThreadingModel) == -1)
623 Вызывает EntityManager->IncrementSystemSerial(SystemSerialIncrement)
625 Вызывает NumTasksRemaining.Exchange(ThreadingModel, 0)
629 Вызывает check(GameThreadSignal)
630 Вызывает FPlatformProcess::ReturnSynchEventToPool(GameThreadSignal)
631 Записывает в GameThreadSignal значение nullptr
```

<a id="sym-1468530"></a>

## UE::MovieScene::FEntitySystemScheduler::ExecuteTasks::__anon47cda5c10202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 575 · function

```
UE::MovieScene::FEntitySystemScheduler::ExecuteTasks::__anon47cda5c10202()
```

Лямбда AST · строки 575–577

```
575 Захват лямбды — [this, Index]
576 Вызывает this->Tasks[Index].Run(this, FTaskExecutionFlags())
```

<a id="sym-1468531"></a>

## UE::MovieScene::FEntitySystemScheduler::CompleteTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 634 · function

```
void UE::MovieScene::FEntitySystemScheduler::CompleteTask(const FScheduledTask * Task,FTaskExecutionFlags InFlags) const
```

AST · строки 634–669

```
637 Объявляет — const int32 PreviousWaitCount = Task->WaitCount.Exchange(ThreadingModel, Task->NumPrerequisites);
638 Объявляет — const int32 PreviousChildCount = Task->ChildCompleteCount.Exchange(ThreadingModel, Task->NumChildren);
640 Вызывает checkSlow(PreviousWaitCount == 0 && PreviousChildCount == 0)
642 Объявляет — int32 FirstInlineIndex = INDEX_NONE;
643 Перебор — for (int32 Index : Task->ComputedSubsequents)
645   Вызывает PrerequisiteCompleted(FTaskID(Index), InFlags.bCanInlineSubsequents ? &FirstInlineIndex : nullptr)
649 Если (Task->Parent)
651   Объявляет — const FScheduledTask* Parent = &Tasks[Task->Parent.Index];
652   Объявляет — const int32 PreviousCompleteCount = Parent->ChildCompleteCount.Sub(ThreadingModel, 1);
653   Если (PreviousCompleteCount == 1)
655     Вызывает CompleteTask(Parent, InFlags)
659 Если (FirstInlineIndex != INDEX_NONE)
661   Вызывает Tasks[FirstInlineIndex].Run(this, FTaskExecutionFlags())
664 Объявляет — const int32 PreviousNumRemaining = NumTasksRemaining.Sub(ThreadingModel, 1);
665 Если (PreviousNumRemaining == 1)
667   Вызывает OnAllTasksFinished()
```

<a id="sym-1468532"></a>

## UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 671 · function

```
void UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted(FTaskID TaskID,int32 * OptRunInlineIndex) const
```

Передаёт управление PrerequisiteCompleted с аргументами &Tasks[TaskID.Index], OptRunInlineIndex. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает PrerequisiteCompleted(&Tasks[TaskID.Index], OptRunInlineIndex)
```

<a id="sym-1468533"></a>

## UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 676 · function

```
void UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted(const FScheduledTask * Task,int32 * OptRunInlineIndex) const
```

AST · строки 676–732

```
679 Вызывает check((ThreadingModel == EEntityThreadingModel::NoThreading) || (GameThreadSignal != nullptr))
681 Объявляет — int32 PreviousWaitCount = Task->WaitCount.Sub(ThreadingModel, 1);
682 Если (PreviousWaitCount <= 1)
684   Если (PreviousWaitCount <= 0)
687     Вызывает ensureMsgf(false, TEXT("Sequencer Task Prerequisite Count underflow!"))
688     Если (GameThreadSignal)
691       Вызывает GameThreadSignal->Trigger()
694   Иначе
694     Если (ThreadingModel == EEntityThreadingModel::NoThreading)
696       Вызывает Task->Run(this, FTaskExecutionFlags())
698     Иначе
698       Если (Task->bForceInline)
700         Объявляет — FTaskExecutionFlags Flags;
703         Записывает в Flags.bCanInlineSubsequents значение false
705         Вызывает Task->Run(this, Flags)
707       Иначе
707         Если (Task->bForceGameThread)
712           Вызывает GameThreadTaskList.Push(const_cast<FScheduledTask*>(Task))
713           Вызывает GameThreadSignal->Trigger()
715         Иначе
715           Если (OptRunInlineIndex && *OptRunInlineIndex == INDEX_NONE)
717             Объявляет — const int32 TaskIndex = (Task - Tasks.GetData());
718             Записывает в *OptRunInlineIndex значение TaskIndex
720           Иначе
720             Если (GameThreadTaskList.IsEmpty())
722               Вызывает GameThreadTaskList.Push(const_cast<FScheduledTask*>(Task))
723               Вызывает GameThreadSignal->Trigger()
725             Иначе
727               Вызывает UE::Tasks::Launch(TEXT("MovieSceneTask"), [this, Task](){ Task->Run(this, FTaskExecutionFlags()); }, UE::Tasks::ETaskPriority::High)
```

<a id="sym-1468534"></a>

## UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted::__anon47cda5c10302

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 727 · function

```
UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted::__anon47cda5c10302()
```

Лямбда AST · строки 727–729

```
727 Захват лямбды — [this, Task]
728 Вызывает Task->Run(this, FTaskExecutionFlags())
```

<a id="sym-1468535"></a>

## UE::MovieScene::FEntitySystemScheduler::OnAllTasksFinished

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 734 · function

```
void UE::MovieScene::FEntitySystemScheduler::OnAllTasksFinished() const
```

AST · строки 734–741

```
736 Если (ThreadingModel != EEntityThreadingModel::NoThreading)
738   Вызывает GameThreadSignal->Trigger()
739   Вызывает NumTasksRemaining.Sub(ThreadingModel, 1)
```

<a id="sym-1468536"></a>

## UE::MovieScene::FEntitySystemScheduler::HasAnyTasksToPropagateDownstream

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 743 · function

```
bool UE::MovieScene::FEntitySystemScheduler::HasAnyTasksToPropagateDownstream() const
```

AST · строки 743–747

```
745 Возвращает CurrentSubsequents.SystemWidePrerequisites.CountSetBits() != 0 || CurrentSubsequents.ForcedSystemWidePrerequisites.CountSetBits() != 0
```

<a id="sym-1468537"></a>

## UE::MovieScene::FEntitySystemScheduler::BeginConstruction

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 749 · function

```
void UE::MovieScene::FEntitySystemScheduler::BeginConstruction()
```

AST · строки 749–756

```
751 Записывает в WriteContextBase значение FEntityAllocationWriteContext(*EntityManager)
752 Записывает в SystemSerialIncrement значение EntityManager->GetSystemSerial()
754 Вызывает Tasks.Reset()
755 Записывает в InitialTasks значение FTaskBitSet()
```

<a id="sym-1468538"></a>

## UE::MovieScene::FEntitySystemScheduler::BeginSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 758 · function

```
void UE::MovieScene::FEntitySystemScheduler::BeginSystem(uint16 NodeID)
```

AST · строки 758–762

```
760 Вызывает CurrentSubsequents.Reset()
761 Записывает в CurrentPrerequisites значение AllPrerequisites.Find(NodeID)
```

<a id="sym-1468539"></a>

## UE::MovieScene::FEntitySystemScheduler::PropagatePrerequisite

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 764 · function

```
void UE::MovieScene::FEntitySystemScheduler::PropagatePrerequisite(uint16 ToNodeID)
```

AST · строки 764–769

```
766 Объявляет — FTaskPrerequisiteCache& DownstreamPrerequisites = AllPrerequisites.FindOrAdd(ToNodeID);
767 Обновляет DownstreamPrerequisites.SystemWidePrerequisites операцией |= с CurrentSubsequents.SystemWidePrerequisites
768 Обновляет DownstreamPrerequisites.ForcedSystemWidePrerequisites операцией |= с CurrentSubsequents.ForcedSystemWidePrerequisites
```

<a id="sym-1468540"></a>

## UE::MovieScene::FEntitySystemScheduler::EndSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 771 · function

```
void UE::MovieScene::FEntitySystemScheduler::EndSystem(uint16 NodeID)
```

AST · строки 771–774

```
772 Пустое тело функции.
```

<a id="sym-1468541"></a>

## UE::MovieScene::FEntitySystemScheduler::EndConstruction

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 776 · function

```
void UE::MovieScene::FEntitySystemScheduler::EndConstruction()
```

AST · строки 776–818

```
780 Объявляет — const uint64 CurrentSerial = EntityManager->GetSystemSerial();
781 Если (SystemSerialIncrement <= CurrentSerial)
783   Записывает в SystemSerialIncrement значение CurrentSerial - SystemSerialIncrement
785 Иначе
787   Записывает в SystemSerialIncrement значение 0
790 Вызывает Tasks.Shrink()
792 Вызывает AllPrerequisites.Empty()
793 Вызывает ComponentDepedenciesByAllocation.Empty()
795 Вызывает CurrentSubsequents.Reset()
796 Записывает в CurrentPrerequisites значение nullptr
798 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
800   Объявляет — FScheduledTask& Task = Tasks[Index];
801   Вызывает Task.WaitCount.Exchange(ThreadingModel, Task.NumPrerequisites)
802   Вызывает Task.ChildCompleteCount.Exchange(ThreadingModel, Task.NumChildren)
804   Если (Task.NumPrerequisites == 0)
806     Вызывает InitialTasks.SetBit(Index)
810 Ветка препроцессора — #if WITH_AUTOMATION_TESTS && (!UE_BUILD_SHIPPING && !UE_BUILD_TEST)
811   Если (GIsAutomationTesting)
813     Вызывает ShuffleTasks()
817 Вызывает UE_LOGF(LogMovieSceneECS, VeryVerbose, "Finalized building task graph:\n %ls", *ToString())
```

<a id="sym-1468542"></a>

## UE::MovieScene::FEntitySystemScheduler::ToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.cpp, строка 820 · function

```
FString UE::MovieScene::FEntitySystemScheduler::ToString() const
```

AST · строки 820–905

```
822 Объявляет — TStringBuilder<1024> GraphString;
823 Обновляет GraphString операцией += с TEXT("\ndigraph FEntitySystemScheduler {\n")
824 Обновляет GraphString операцией += с TEXT("\trankdir=\"LR\"\n")
825 Обновляет GraphString операцией += с TEXT("\tcompound=true\n")
826 Обновляет GraphString операцией += с TEXT("\tnode [shape=record,height=.1];\n")
828 Объявляет — TBitArray<> ParentTasks(false, Tasks.Num());
829 Объявляет — TBitArray<> ChildTasks(false, Tasks.Num());
831 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
833   Объявляет — const FScheduledTask& Task = Tasks[Index];
834   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
835     Объявляет — const TCHAR* DebugName = *Task.DebugName;
836     Ветка препроцессора — #else
837       Объявляет — const TCHAR* DebugName = TEXT("");
839   Объявляет — FString SanitizedName(DebugName);
840   Вызывает SanitizedName.ReplaceCharInline('<', ' ')
841   Вызывает SanitizedName.ReplaceCharInline('>', ' ')
843   Если (Task.NumChildren != 0)
845     Записывает в ParentTasks[Index] значение true
846     Вызывает GraphString.Appendf(TEXT("\tsubgraph cluster_%d{ \n\t label=\"Parent Task %d: %s\";\n"), Index, Index, *SanitizedName)
847     Вызывает GraphString.Appendf(TEXT("\t\ttask_%d[label=\"[All Children]\" style=invis];\n"), Index)
849     Объявляет — const int32 FirstChild = Index+1;
850     Цикл — for (int32 ChildIndex = FirstChild; ChildIndex < FirstChild + Task.NumChildren; ++ChildIndex)
852       Записывает в ChildTasks[ChildIndex] значение true
853       Вызывает GraphString.Appendf(TEXT("\t\ttask_%d;\n"), ChildIndex)
855     Вызывает GraphString.Append(TEXT("\t}\n"))
857   Иначе
859     Вызывает GraphString.Appendf(TEXT("\ttask_%d[label=\"Task %d: %s (%d prerequisites)\"];\n"), Index, Index, *SanitizedName, Task.NumPrerequisites)
864 Обновляет GraphString операцией += с TEXT("\n\n")
867 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
869   Объявляет — const FScheduledTask& Task = Tasks[Index];
871   Объявляет — FString Color = FLinearColor::MakeRandomColor().ToFColorSRGB().ToHex();
873   Если (ParentTasks[Index])
875     Перебор — for (int32 SubsequentIndex : Task.ComputedSubsequents)
877       Если (ParentTasks[SubsequentIndex])
879         Вызывает GraphString.Appendf(TEXT("\ttask_%d -> task_%d [ltail=cluster_%d, lhead=cluster_%d, color=\"#%s\"];\n"), Index, SubsequentIndex, Index, SubsequentIndex, *Color)
881       Иначе
883         Вызывает GraphString.Appendf(TEXT("\ttask_%d -> task_%d [ltail=cluster_%d, color=\"#%s\"];\n"), Index, SubsequentIndex, Index, *Color)
888   Иначе
890     Перебор — for (int32 SubsequentIndex : Task.ComputedSubsequents)
892       Если (ParentTasks[SubsequentIndex])
894         Вызывает GraphString.Appendf(TEXT("\ttask_%d -> task_%d [lhead=cluster_%d, color=\"#%s\"];\n"), Index, SubsequentIndex, SubsequentIndex, *Color)
896       Иначе
898         Вызывает GraphString.Appendf(TEXT("\ttask_%d -> task_%d [color=\"#%s\"];\n"), Index, SubsequentIndex, *Color)
903 Обновляет GraphString операцией += с TEXT("}\n")
904 Возвращает GraphString.ToString()
```

<a id="sym-1468543"></a>

## UE::MovieScene::FTaskPrerequisiteCache::Reset

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 44 · function

```
void UE::MovieScene::FTaskPrerequisiteCache::Reset()
```

AST · строки 44–48

```
46 Записывает в SystemWidePrerequisites значение FTaskBitSet()
47 Записывает в ForcedSystemWidePrerequisites значение FTaskBitSet()
```

<a id="sym-1468544"></a>

## UE::MovieScene::FScheduledTaskFuncionPtr::Assign

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 62 · function

```
EType UE::MovieScene::FScheduledTaskFuncionPtr::Assign(UnboundTaskFunctionPtr InUnboundTask)
```

AST · строки 62–66

```
64 Записывает в UnboundTask значение InUnboundTask
65 Возвращает EType::Unbound
```

<a id="sym-1468545"></a>

## UE::MovieScene::FScheduledTaskFuncionPtr::Assign

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 67 · function

```
EType UE::MovieScene::FScheduledTaskFuncionPtr::Assign(AllocationFunctionPtr InAllocation)
```

AST · строки 67–71

```
69 Записывает в Allocation значение InAllocation
70 Возвращает EType::AllocationPtr
```

<a id="sym-1468546"></a>

## UE::MovieScene::FScheduledTaskFuncionPtr::Assign

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 72 · function

```
EType UE::MovieScene::FScheduledTaskFuncionPtr::Assign(AllocationItemFunctionPtr InAllocationItem)
```

AST · строки 72–76

```
74 Записывает в AllocationItem значение InAllocationItem
75 Возвращает EType::AllocationItem
```

<a id="sym-1468547"></a>

## UE::MovieScene::FScheduledTaskFuncionPtr::Assign

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 77 · function

```
EType UE::MovieScene::FScheduledTaskFuncionPtr::Assign(PreLockedAllocationItemFunctionPtr InPreLockedAllocationItem)
```

AST · строки 77–81

```
79 Записывает в PreLockedAllocationItem значение InPreLockedAllocationItem
80 Возвращает EType::PreLockedAllocationItem
```

<a id="sym-1468548"></a>

## UE::MovieScene::FScheduledTask::FScheduledTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 100 · prototype

```
UE::MovieScene::FScheduledTask::FScheduledTask(FEntityAllocationWriteContext InWriteContextOffset)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468513)

Комментарий исходника

```
Construct a new task from a write context. The write context is used as an additive offset from the base write context at when tasks are first dispatched.
```

<a id="sym-1468549"></a>

## UE::MovieScene::FScheduledTask::~FScheduledTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 101 · prototype

```
UE::MovieScene::FScheduledTask::~FScheduledTask()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468515)

<a id="sym-1468550"></a>

## UE::MovieScene::FScheduledTask::FScheduledTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 104 · prototype

```
UE::MovieScene::FScheduledTask::FScheduledTask(FScheduledTask && InTask)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468514)

Комментарий исходника

```
Move constructor used when shuffling tasks
```

<a id="sym-1468551"></a>

## UE::MovieScene::FScheduledTask::Run

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 117 · prototype

```
void UE::MovieScene::FScheduledTask::Run(const FEntitySystemScheduler * Scheduler,FTaskExecutionFlags InFlags) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468517)

Комментарий исходника

```
Run this task immediately and signal any subsequent tasks to run if necessary
```

<a id="sym-1468552"></a>

## UE::MovieScene::FScheduledTask::SetFunction

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 122 · prototype

```
void UE::MovieScene::FScheduledTask::SetFunction(TaskFunctionPtr InFunction)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468516)

Комментарий исходника

```
Assign this task's function
```

<a id="sym-1468553"></a>

## UE::MovieScene::FEntitySystemScheduler::FEntitySystemScheduler

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 177 · prototype

```
UE::MovieScene::FEntitySystemScheduler::FEntitySystemScheduler(FEntityManager * InEntityManager)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468518)

Комментарий исходника

```
Construction from an entity manager pointer that must outlive the instance of this class
```

<a id="sym-1468554"></a>

## UE::MovieScene::FEntitySystemScheduler::~FEntitySystemScheduler

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 179 · prototype

```
UE::MovieScene::FEntitySystemScheduler::~FEntitySystemScheduler()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468519)

<a id="sym-1468555"></a>

## UE::MovieScene::FEntitySystemScheduler::IsCustomSchedulingEnabled

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 184 · prototype

```
bool UE::MovieScene::FEntitySystemScheduler::IsCustomSchedulingEnabled()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468520)

Комментарий исходника

```
Check whether custom task scheduling is enabled based on the state of the Sequencer.CustomTaskScheduling console variable
```

<a id="sym-1468556"></a>

## UE::MovieScene::FEntitySystemScheduler::BeginConstruction

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 191 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::BeginConstruction()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468537)

Комментарий исходника

```
Reset this task scheduler to its default state ready to start rebuilding its task graph
```

<a id="sym-1468557"></a>

## UE::MovieScene::FEntitySystemScheduler::BeginSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 196 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::BeginSystem(uint16 NodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468538)

Комментарий исходника

```
Begin construction of tasks for a system with the specified unique Node ID. Only one system at a time is supported. Must call EndSystem with the same ID before the next system can begin.
```

<a id="sym-1468558"></a>

## UE::MovieScene::FEntitySystemScheduler::HasAnyTasksToPropagateDownstream

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 201 · prototype

```
bool UE::MovieScene::FEntitySystemScheduler::HasAnyTasksToPropagateDownstream() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468536)

Комментарий исходника

```
Check whether the currently open node has produced any tasks that need to be propagated to downstream system dependencies
```

<a id="sym-1468559"></a>

## UE::MovieScene::FEntitySystemScheduler::PropagatePrerequisite

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 207 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::PropagatePrerequisite(uint16 ToNodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468539)

Комментарий исходника

```
Propagate the outputs of this system to the specified downstream node as prerequisites for (optional) consumption when it is built.
Normally systems do not depend on the outputs of other systems other than strict read/write ordering on components, unless there is a strict system dependency
```

<a id="sym-1468560"></a>

## UE::MovieScene::FEntitySystemScheduler::EndSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 212 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::EndSystem(uint16 NodeID)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468540)

Комментарий исходника

```
Begin construction of tasks for a system with the specified unique Node ID
```

<a id="sym-1468561"></a>

## UE::MovieScene::FEntitySystemScheduler::EndConstruction

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 217 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::EndConstruction()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468541)

Комментарий исходника

```
Complete construction of the task graph and clean up transient data
```

<a id="sym-1468562"></a>

## UE::MovieScene::FEntitySystemScheduler::AddTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 230 · function

```
FTaskID UE::MovieScene::FEntitySystemScheduler::AddTask(const FTaskParams & InParams,TaskArgTypes &&...Args)
```

AST · строки 230–242

```
232 Операция — struct FExecute { static void Execute(const ITaskContext* Context, FEntityAllocationWriteContext WriteContext) { static_cast<const TaskType*>(Context)->Run(WriteContext); } }
240 Объявляет — TaskFunctionPtr Function(TInPlaceType<UnboundTaskFunctionPtr>(), FExecute::Execute);
241 Возвращает AddTask(InParams, MakeShared<TaskType>(Forward<TaskArgTypes>(Args)...), Function)
```

<a id="sym-1468563"></a>

## UE::MovieScene::FEntitySystemScheduler::AddTask::FExecute::Execute

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 234 · function

```
void UE::MovieScene::FEntitySystemScheduler::AddTask::FExecute::Execute(const ITaskContext * Context,FEntityAllocationWriteContext WriteContext)
```

AST · строки 234–237

```
236 Вызывает static_cast<const TaskType*>(Context)->Run(WriteContext)
```

<a id="sym-1468564"></a>

## UE::MovieScene::FEntitySystemScheduler::AddNullTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 247 · prototype

```
FTaskID UE::MovieScene::FEntitySystemScheduler::AddNullTask()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468526)

Комментарий исходника

```
Add a 'null' task that can be used to join many tasks into a single dependency
```

<a id="sym-1468565"></a>

## UE::MovieScene::FEntitySystemScheduler::AddTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 252 · prototype

```
FTaskID UE::MovieScene::FEntitySystemScheduler::AddTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468525)

Комментарий исходника

```
Add an anonymous unbound task for doing non-ecs work
```

<a id="sym-1468566"></a>

## UE::MovieScene::FEntitySystemScheduler::CreateForkedAllocationTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 257 · prototype

```
FTaskID UE::MovieScene::FEntitySystemScheduler::CreateForkedAllocationTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction,TFunctionRef<void (FEntityAllocationIteratorItem,TArray<FPreLockedDataPtr> &)> InPreLockFunc,const FEntityComponentFilter & Filter,const FComponentMask & ReadDeps,const FComponentMask & WriteDeps)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468521)

Комментарий исходника

```
Create one task for each of the entity allocations that match the specified filter
```

<a id="sym-1468567"></a>

## UE::MovieScene::FEntitySystemScheduler::AddPrerequisite

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 262 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::AddPrerequisite(FTaskID Prerequisite,FTaskID Subsequent)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468522)

Комментарий исходника

```
Define a prerequisite for the given task
```

<a id="sym-1468568"></a>

## UE::MovieScene::FEntitySystemScheduler::AddChildBack

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 267 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::AddChildBack(FTaskID Parent,FTaskID Child)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468524)

Комментарий исходника

```
Add a child to the front of a previously created 'forked' task. Used for defining 'PreTask' work
```

<a id="sym-1468569"></a>

## UE::MovieScene::FEntitySystemScheduler::AddChildFront

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 272 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::AddChildFront(FTaskID Parent,FTaskID Child)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468523)

Комментарий исходника

```
Add a child to the back of a previously created 'forked' task. Used for defining 'PostTask' work
```

<a id="sym-1468570"></a>

## UE::MovieScene::FEntitySystemScheduler::ShuffleTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 277 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::ShuffleTasks()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468527)

Комментарий исходника

```
(Debug only) Shuffle the task buffer to test determinism regardless of construction order
```

<a id="sym-1468571"></a>

## UE::MovieScene::FEntitySystemScheduler::GetEntityManager

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 285 · function

```
const FEntityManager * UE::MovieScene::FEntitySystemScheduler::GetEntityManager() const
```

AST · строки 285–288

```
287 Возвращает EntityManager
```

<a id="sym-1468572"></a>

## UE::MovieScene::FEntitySystemScheduler::GetWriteContextOffset

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 290 · function

```
FEntityAllocationWriteContext UE::MovieScene::FEntitySystemScheduler::GetWriteContextOffset() const
```

AST · строки 290–293

```
292 Возвращает WriteContextBase
```

<a id="sym-1468573"></a>

## UE::MovieScene::FEntitySystemScheduler::ExecuteTasks

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 298 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::ExecuteTasks()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468529)

Комментарий исходника

```
Execute all tasks as soon as possible, waiting for the result
```

<a id="sym-1468574"></a>

## UE::MovieScene::FEntitySystemScheduler::CompleteTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 303 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::CompleteTask(const FScheduledTask * Task,FTaskExecutionFlags InFlags) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468531)

Комментарий исходника

```
Called when a task has been completed
```

<a id="sym-1468575"></a>

## UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 312 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted(FTaskID TaskID,int32 * OptRunInlineIndex) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468532)

Комментарий исходника

```
Called when a task that was defined as a prerequisite for TaskID has been completed.
If this was the last remaining prerequisite, the task will be scheduled

@param TaskID               The subsequent task that may be ready to be scheduled
@param OptRunInlineIndex    (Optional) When non-null, can be assigned a new task to run inline after this function call to avoid scheduling overhead
```

<a id="sym-1468576"></a>

## UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 313 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::PrerequisiteCompleted(const FScheduledTask * Task,int32 * OptRunInlineIndex) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468533)

<a id="sym-1468577"></a>

## UE::MovieScene::FEntitySystemScheduler::OnAllTasksFinished

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 318 · prototype

```
void UE::MovieScene::FEntitySystemScheduler::OnAllTasksFinished() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468535)

Комментарий исходника

```
Called when all tasks have been completed
```

<a id="sym-1468578"></a>

## UE::MovieScene::FEntitySystemScheduler::ToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneTaskScheduler.h, строка 324 · prototype

```
FString UE::MovieScene::FEntitySystemScheduler::ToString() const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468542)

<a id="sym-1468579"></a>

## UMovieSceneTrackInstance::Initialize

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstance.cpp, строка 12 · function

```
void UMovieSceneTrackInstance::Initialize(UObject * InAnimatedObject,UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 12–22

```
16 Записывает в WeakAnimatedObject значение InAnimatedObject
17 Записывает в bIsRootTrackInstance значение (InAnimatedObject == nullptr)
19 Записывает в PrivateLinker значение InLinker
21 Вызывает OnInitialize()
```

<a id="sym-1468580"></a>

## UMovieSceneTrackInstance::Animate

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstance.cpp, строка 24 · function

```
void UMovieSceneTrackInstance::Animate()
```

Передаёт управление OnAnimate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает OnAnimate()
```

<a id="sym-1468581"></a>

## UMovieSceneTrackInstance::Destroy

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstance.cpp, строка 29 · function

```
void UMovieSceneTrackInstance::Destroy()
```

AST · строки 29–52

```
31 Объявляет — using namespace UE::MovieScene;
33 Если (bIsRootTrackInstance || !UE::MovieScene::FBuiltInComponentTypes::IsBoundObjectGarbage(WeakAnimatedObject.Get()))
35   Вызывает OnDestroyed()
38 Объявляет — FPreAnimatedTrackInstanceInputCaptureSources* InputMetaData = PrivateLinker->PreAnimatedState.GetTrackInstanceInputMetaData();
39 Если (InputMetaData)
41   Перебор — for (const FMovieSceneTrackInstanceInput& Input : Inputs)
43     Вызывает InputMetaData->StopTrackingCaptureSource(Input)
47 Объявляет — FPreAnimatedTrackInstanceCaptureSources* TrackInstanceMetaData = PrivateLinker->PreAnimatedState.GetTrackInstanceMetaData();
48 Если (TrackInstanceMetaData)
50   Вызывает TrackInstanceMetaData->StopTrackingCaptureSource(this)
```

<a id="sym-1468582"></a>

## UMovieSceneTrackInstance::UpdateInputs

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstance.cpp, строка 54 · function

```
void UMovieSceneTrackInstance::UpdateInputs(TArray<FMovieSceneTrackInstanceInput> && InNewInputs)
```

AST · строки 54–162

```
56 Объявляет — using namespace UE::MovieScene;
58 Вызывает Algo::Sort(InNewInputs)
62 Если (Inputs == InNewInputs)
65   Вызывает OnBeginUpdateInputs()
66   Вызывает OnEndUpdateInputs()
67   Завершает вызов без значения
70 Объявляет — FPreAnimatedTrackInstanceInputCaptureSources* InputMetaData = PrivateLinker->PreAnimatedState.GetTrackInstanceInputMetaData();
73 Вызывает OnBeginUpdateInputs()
75 Объявляет — int32 OldIndex = 0;
76 Объявляет — int32 NewIndex = 0;
78 Объявляет — const int32 OldNum = Inputs.Num();
79 Объявляет — const int32 NewNum = InNewInputs.Num();
81 Объявляет — TArray<int32> StopTrackingIndices;
83 Цикл — for ( ; OldIndex < OldNum || NewIndex < NewNum; )
85   Цикл с условием — while (OldIndex < OldNum && NewIndex < NewNum && Inputs[OldIndex].IsSameInput(InNewInputs[NewIndex]))
87     Если (!InNewInputs[NewIndex].bInputHasBeenProcessed)
91       Вызывает OnInputRemoved(Inputs[OldIndex])
95       Если (InputMetaData)
97         Вызывает InputMetaData->StopTrackingCaptureSource(Inputs[OldIndex])
100       Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PrivateLinker, InNewInputs[NewIndex]);
102       Записывает в InNewInputs[NewIndex].bInputHasBeenProcessed значение true
103       Вызывает OnInputAdded(InNewInputs[NewIndex])
106     Операция — ++OldIndex
107     Операция — ++NewIndex
110   Если (OldIndex >= OldNum && NewIndex >= NewNum)
112     Выходит из ближайшего цикла или switch — break;
114   Иначе
114     Если (OldIndex < OldNum && NewIndex < NewNum)
116       Если (Inputs[OldIndex].Section < InNewInputs[NewIndex].Section)
119         Вызывает OnInputRemoved(Inputs[OldIndex])
120         Вызывает StopTrackingIndices.Add(OldIndex)
121         Операция — ++OldIndex
123       Иначе
126         Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PrivateLinker, InNewInputs[NewIndex]);
128         Записывает в InNewInputs[NewIndex].bInputHasBeenProcessed значение true
129         Вызывает OnInputAdded(InNewInputs[NewIndex])
130         Операция — ++NewIndex
133     Иначе
133       Если (OldIndex < OldNum)
136         Вызывает OnInputRemoved(Inputs[OldIndex])
137         Вызывает StopTrackingIndices.Add(OldIndex)
138         Операция — ++OldIndex
140       Иначе
140         Если (ensure(NewIndex < NewNum))
143           Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(PrivateLinker, InNewInputs[NewIndex]);
145           Записывает в InNewInputs[NewIndex].bInputHasBeenProcessed значение true
146           Вызывает OnInputAdded(InNewInputs[NewIndex])
147           Операция — ++NewIndex
151 Если (InputMetaData)
153   Перебор — for (int32 Index : StopTrackingIndices)
155     Вызывает InputMetaData->StopTrackingCaptureSource(Inputs[Index])
159 Вызывает Swap(Inputs, InNewInputs)
161 Вызывает OnEndUpdateInputs()
```

<a id="sym-1468583"></a>

## UMovieSceneTrackInstance::GetWorld

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstance.cpp, строка 164 · function

```
UWorld * UMovieSceneTrackInstance::GetWorld() const
```

AST · строки 164–168

```
166 Объявляет — UObject* AnimatedObject = WeakAnimatedObject.Get();
167 Возвращает AnimatedObject ? AnimatedObject->GetWorld() : Super::GetWorld()
```

<a id="sym-1468584"></a>

## UE::MovieScene::FTrackInstanceInputComponentInitializer::FTrackInstanceInputComponentInitializer

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 30 · function

```
UE::MovieScene::FTrackInstanceInputComponentInitializer::FTrackInstanceInputComponentInitializer(UMovieSceneTrackInstanceInstantiator * InInstantiator)
```

AST · строки 30–33

```
31 Инициализирует — : TChildEntityInitializer<FMovieSceneTrackInstanceComponent, FTrackInstanceInputComponent>(FBuiltInComponentTypes::Get()->TrackInstance, FBuiltInComponentTypes::Get()->TrackInstanceInput) , Instantiator(InInstantiator)
33 Пустое тело функции.
```

<a id="sym-1468585"></a>

## UE::MovieScene::FTrackInstanceInputComponentInitializer::Run

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 35 · function

```
void UE::MovieScene::FTrackInstanceInputComponentInitializer::Run(const FEntityRange & ChildRange,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets)
```

AST · строки 35–64

```
37 Вызывает check(ParentAllocationOffsets.Num() == ChildRange.Num)
39 Объявляет — FEntityAllocationWriteContext FreshWriteContext = FEntityAllocationWriteContext::NewAllocation();
41 Объявляет — TComponentReader<FMovieSceneTrackInstanceComponent> TrackInstances = ParentAllocation->ReadComponents(GetParentComponent());
42 Объявляет — TComponentWriter<FTrackInstanceInputComponent> Inputs = ChildRange.Allocation->WriteComponents(GetChildComponent(), FreshWriteContext);
43 Объявляет — TOptionalComponentReader<UObject*> BoundObjects = ChildRange.Allocation->TryReadComponents(FBuiltInComponentTypes::Get()->BoundObject);
45 Если (BoundObjects)
47   Цикл — for (int32 Index = 0; Index < ChildRange.Num; ++Index)
49     Объявляет — const int32 ParentIndex = ParentAllocationOffsets[Index];
50     Объявляет — const int32 ChildIndex = ChildRange.ComponentStartOffset + Index;
53     Записывает в Inputs[ChildIndex].OutputIndex значение Instantiator->MakeOutput(BoundObjects[ChildIndex], TrackInstances[ParentIndex].TrackInstanceClass)
56 Иначе
56   Цикл — for (int32 Index = 0; Index < ChildRange.Num; ++Index)
58     Объявляет — const int32 ParentIndex = ParentAllocationOffsets[Index];
59     Объявляет — const int32 ChildIndex = ChildRange.ComponentStartOffset + Index;
62     Записывает в Inputs[ChildIndex].OutputIndex значение Instantiator->MakeOutput(nullptr, TrackInstances[ParentIndex].TrackInstanceClass)
```

<a id="sym-1468586"></a>

## UMovieSceneTrackInstanceInstantiator::UMovieSceneTrackInstanceInstantiator

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 72 · function

```
UMovieSceneTrackInstanceInstantiator::UMovieSceneTrackInstanceInstantiator(const FObjectInitializer & ObjInit)
```

AST · строки 72–82

```
73 Инициализирует — : Super(ObjInit)
75 Объявляет — using namespace UE::MovieScene;
77 Если (HasAnyFlags(RF_ClassDefaultObject))
79   Вызывает DefineImplicitPrerequisite(UMovieSceneRootInstantiatorSystem::StaticClass(), GetClass())
80   Вызывает DefineComponentConsumer(GetClass(), FBuiltInComponentTypes::Get()->BoundObject)
```

<a id="sym-1468587"></a>

## UMovieSceneTrackInstanceInstantiator::Serialize

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 84 · function

```
void UMovieSceneTrackInstanceInstantiator::Serialize(FArchive & Ar)
```

AST · строки 84–97

```
86 Вызывает Super::Serialize(Ar)
88 Если (!Ar.IsLoading())
90   Перебор — for (FMovieSceneTrackInstanceEntry& Entry : TrackInstances)
92     Вызывает FMovieSceneTrackInstanceEntry::StaticStruct()->SerializeItem(Ar, &Entry, nullptr)
95   Операция — Ar << BoundObjectToInstances
```

<a id="sym-1468588"></a>

## UMovieSceneTrackInstanceInstantiator::AddReferencedObjects

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 99 · function

```
void UMovieSceneTrackInstanceInstantiator::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 99–115

```
101 Вызывает Super::AddReferencedObjects(InThis, Collector)
103 Объявляет — UMovieSceneTrackInstanceInstantiator* This = CastChecked<UMovieSceneTrackInstanceInstantiator>(InThis);
105 Перебор — for (FMovieSceneTrackInstanceEntry& Entry : This->TrackInstances)
107   Вызывает Collector.AddReferencedObject(Entry.BoundObject, This)
108   Вызывает Collector.AddReferencedObject(Entry.TrackInstance, This)
111 Перебор — for (auto& Pair : This->BoundObjectToInstances)
113   Вызывает Collector.AddReferencedObject(Pair.Key, This)
```

<a id="sym-1468589"></a>

## UMovieSceneTrackInstanceInstantiator::MakeOutput

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 117 · function

```
int32 UMovieSceneTrackInstanceInstantiator::MakeOutput(UObject * BoundObject,UClass * TrackInstanceClass)
```

AST · строки 117–140

```
119 Цикл — for (auto It = BoundObjectToInstances.CreateConstKeyIterator(BoundObject); It; ++It)
121   Объявляет — const int32 AnimatorIndex = It.Value();
122   Если (TrackInstances[AnimatorIndex].TrackInstance->GetClass() == TrackInstanceClass)
124     Вызывает InvalidatedOutputs.PadToNum(AnimatorIndex + 1, false)
125     Записывает в InvalidatedOutputs[AnimatorIndex] значение true
126     Возвращает AnimatorIndex
130 Объявляет — FMovieSceneTrackInstanceEntry NewEntry;
131 Записывает в NewEntry.BoundObject значение BoundObject
132 Записывает в NewEntry.TrackInstance значение NewObject<UMovieSceneTrackInstance>(this, TrackInstanceClass)
133 Вызывает NewEntry.TrackInstance->Initialize(BoundObject, Linker)
135 Объявляет — const int32 NewAnimatorIndex = TrackInstances.Add(NewEntry);
136 Вызывает BoundObjectToInstances.Add(BoundObject, NewAnimatorIndex)
137 Вызывает InvalidatedOutputs.PadToNum(NewAnimatorIndex + 1, false)
138 Записывает в InvalidatedOutputs[NewAnimatorIndex] значение true
139 Возвращает NewAnimatorIndex
```

<a id="sym-1468590"></a>

## UMovieSceneTrackInstanceInstantiator::OnLink

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 142 · function

```
void UMovieSceneTrackInstanceInstantiator::OnLink()
```

AST · строки 142–147

```
144 Объявляет — using namespace UE::MovieScene;
146 Записывает в ChildInitializerIndex значение Linker->EntityManager.DefineInstancedChildInitializer(FTrackInstanceInputComponentInitializer(this))
```

<a id="sym-1468591"></a>

## UMovieSceneTrackInstanceInstantiator::OnUnlink

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 149 · function

```
void UMovieSceneTrackInstanceInstantiator::OnUnlink()
```

Передаёт управление Linker->EntityManager.DestroyInstancedChildInitializer с аргументами ChildInitializerIndex. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает Linker->EntityManager.DestroyInstancedChildInitializer(ChildInitializerIndex)
```

<a id="sym-1468592"></a>

## UMovieSceneTrackInstanceInstantiator::OnTagGarbage

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 154 · function

```
void UMovieSceneTrackInstanceInstantiator::OnTagGarbage()
```

AST · строки 154–180

```
156 Объявляет — using namespace UE::MovieScene;
158 Объявляет — TArray<FMovieSceneEntityID> Garbage;
160 Объявляет — auto FindGarbage = [this, &Garbage](FMovieSceneEntityID EntityID, FTrackInstanceInputComponent InputComponent) { if (FBuiltInComponentTypes::IsBoundObjectGarbage(InputComponent.Section)) { Garbage.Add(EntityID); this->InvalidatedOutputs.PadToNum(InputComponent.OutputIndex + 1, false); this->InvalidatedOutputs[InputComponent.OutputIndex] = true; } };
170 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(FBuiltInComponentTypes::Get()->TrackInstanceInput) .Iterate_PerEntity(&Linker->EntityManager, FindGarbage)
175 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
176 Перебор — for (FMovieSceneEntityID ID : Garbage)
178   Вызывает Linker->EntityManager.AddComponent(ID, BuiltInComponents->Tags.NeedsUnlink, EEntityRecursion::Full)
```

<a id="sym-1468593"></a>

## UMovieSceneTrackInstanceInstantiator::OnTagGarbage::__anon8e0931970102

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 161 · function

```
UMovieSceneTrackInstanceInstantiator::OnTagGarbage::__anon8e0931970102(FMovieSceneEntityID EntityID, FTrackInstanceInputComponent InputComponent)
```

Лямбда AST · строки 161–168

```
160 Захват лямбды — [this, &Garbage]
162 Если (FBuiltInComponentTypes::IsBoundObjectGarbage(InputComponent.Section))
164   Вызывает Garbage.Add(EntityID)
165   Вызывает this->InvalidatedOutputs.PadToNum(InputComponent.OutputIndex + 1, false)
166   Записывает в this->InvalidatedOutputs[InputComponent.OutputIndex] значение true
```

<a id="sym-1468594"></a>

## UMovieSceneTrackInstanceInstantiator::OnCleanTaggedGarbage

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 182 · function

```
void UMovieSceneTrackInstanceInstantiator::OnCleanTaggedGarbage()
```

AST · строки 182–202

```
184 Объявляет — using namespace UE::MovieScene;
189 Объявляет — auto DoCleanTaggedGarbage = [this](FMovieSceneEntityID EntityID, FTrackInstanceInputComponent InputComponent) { this->InvalidatedOutputs.PadToNum(InputComponent.OutputIndex + 1, false); this->InvalidatedOutputs[InputComponent.OutputIndex] = true; };
195 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
197 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(FBuiltInComponentTypes::Get()->TrackInstanceInput) .FilterAny({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, DoCleanTaggedGarbage)
```

<a id="sym-1468595"></a>

## UMovieSceneTrackInstanceInstantiator::OnCleanTaggedGarbage::__anon8e0931970202

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 190 · function

```
UMovieSceneTrackInstanceInstantiator::OnCleanTaggedGarbage::__anon8e0931970202(FMovieSceneEntityID EntityID, FTrackInstanceInputComponent InputComponent)
```

Лямбда AST · строки 190–193

```
189 Захват лямбды — [this]
191 Вызывает this->InvalidatedOutputs.PadToNum(InputComponent.OutputIndex + 1, false)
192 Записывает в this->InvalidatedOutputs[InputComponent.OutputIndex] значение true
```

<a id="sym-1468596"></a>

## UMovieSceneTrackInstanceInstantiator::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 204 · function

```
void UMovieSceneTrackInstanceInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 204–280

```
206 Объявляет — using namespace UE::MovieScene;
208 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
210 Объявляет — auto InvalidateOutputs = [this](FTrackInstanceInputComponent InputComponent) { this->InvalidatedOutputs.PadToNum(InputComponent.OutputIndex + 1, false); this->InvalidatedOutputs[InputComponent.OutputIndex] = true; };
215 Вызывает FEntityTaskBuilder().Read(BuiltInComponents->TrackInstanceInput).FilterAny({ BuiltInComponents->Tags.NeedsUnlink, BuiltInComponents->Tags.NeedsLink }).Iterate_PerEntity(&Linker->EntityManager, InvalidateOutputs)
218 Если (InvalidatedOutputs.Find(true) == INDEX_NONE)
220   Завершает вызов без значения
224 Объявляет — TSortedMap<int32, TArray<FMovieSceneTrackInstanceInput> > NewInputs;
226 Объявляет — auto ReLinkInputs = [this, &NewInputs, BuiltInComponents](FEntityAllocationIteratorItem Item, const FInstanceHandle* SourceInstances, const FTrackInstanceInputComponent* InputComponents) { const int32 Num = Item.GetAllocation()->Num(); // If the input does not have the NeedsLink tag, it has already been processed, so doesn't need removing and re-adding const bool bInputHasBeenProcessed = !Item.GetAllocationType().Contains(BuiltInComponents->Tags.NeedsLink); for (int32 Index = 0; Index < Num; ++Index) { const int32 OutputIndex = InputComponents[Index].OutputIndex; FMovieSceneTrackInstanceInput NewInput{ InputComponents[Index].Section, SourceInstances[Index], bInputHasBeenProcessed }; if (this->InvalidatedOutputs.IsValidIndex(OutputIndex) && this->InvalidatedOutputs[OutputIndex] == true) { NewInputs.FindOrAdd(OutputIndex).Add(NewInput); } } };
245 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->TrackInstanceInput) .FilterNone({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerAllocation(&Linker->EntityManager, ReLinkInputs)
253 Перебор — for (TTuple< int32, TArray<FMovieSceneTrackInstanceInput> >& NewInput : NewInputs)
255   Объявляет — const int32 ThisIndex = NewInput.Key;
258   Записывает в InvalidatedOutputs[ThisIndex] значение false
261   Вызывает check(NewInput.Value.Num() != 0)
263   Вызывает TrackInstances[ThisIndex].TrackInstance->UpdateInputs(MoveTemp(NewInput.Value))
266 Цикл — for (TConstSetBitIterator<> SetBits(InvalidatedOutputs); SetBits; ++SetBits)
269   Объявляет — const int32 DestroyIndex = SetBits.GetIndex();
271   Объявляет — FMovieSceneTrackInstanceEntry& Entry = TrackInstances[DestroyIndex];
272   Вызывает Entry.TrackInstance->Destroy()
275   Вызывает BoundObjectToInstances.Remove(Entry.BoundObject, DestroyIndex)
276   Вызывает TrackInstances.RemoveAt(DestroyIndex)
279 Вызывает InvalidatedOutputs.Reset()
```

<a id="sym-1468597"></a>

## UMovieSceneTrackInstanceInstantiator::OnRun::__anon8e0931970302

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 211 · function

```
UMovieSceneTrackInstanceInstantiator::OnRun::__anon8e0931970302(FTrackInstanceInputComponent InputComponent)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [this]
212 Вызывает this->InvalidatedOutputs.PadToNum(InputComponent.OutputIndex + 1, false)
213 Записывает в this->InvalidatedOutputs[InputComponent.OutputIndex] значение true
```

<a id="sym-1468598"></a>

## UMovieSceneTrackInstanceInstantiator::OnRun::__anon8e0931970402

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 227 · function

```
UMovieSceneTrackInstanceInstantiator::OnRun::__anon8e0931970402(FEntityAllocationIteratorItem Item, const FInstanceHandle* SourceInstances, const FTrackInstanceInputComponent* InputComponents)
```

Лямбда AST · строки 227–244

```
226 Захват лямбды — [this, &NewInputs, BuiltInComponents]
228 Объявляет — const int32 Num = Item.GetAllocation()->Num();
231 Объявляет — const bool bInputHasBeenProcessed = !Item.GetAllocationType().Contains(BuiltInComponents->Tags.NeedsLink);
233 Цикл — for (int32 Index = 0; Index < Num; ++Index)
235   Объявляет — const int32 OutputIndex = InputComponents[Index].OutputIndex;
237   Объявляет — FMovieSceneTrackInstanceInput NewInput{ InputComponents[Index].Section, SourceInstances[Index], bInputHasBeenProcessed };
238   Если (this->InvalidatedOutputs.IsValidIndex(OutputIndex) && this->InvalidatedOutputs[OutputIndex] == true)
240     Вызывает NewInputs.FindOrAdd(OutputIndex).Add(NewInput)
```

<a id="sym-1468599"></a>

## UMovieSceneTrackInstanceSystem::UMovieSceneTrackInstanceSystem

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 282 · function

```
UMovieSceneTrackInstanceSystem::UMovieSceneTrackInstanceSystem(const FObjectInitializer & ObjInit)
```

AST · строки 282–287

```
283 Инициализирует — : Super(ObjInit)
285 Записывает в Phase значение UE::MovieScene::ESystemPhase::Scheduling
286 Записывает в RelevantComponent значение UE::MovieScene::FBuiltInComponentTypes::Get()->TrackInstance
```

<a id="sym-1468600"></a>

## UMovieSceneTrackInstanceSystem::OnLink

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 289 · function

```
void UMovieSceneTrackInstanceSystem::OnLink()
```

AST · строки 289–293

```
291 Записывает в Instantiator значение Linker->LinkSystem<UMovieSceneTrackInstanceInstantiator>()
292 Вызывает Linker->SystemGraph.AddReference(this, Instantiator)
```

<a id="sym-1468601"></a>

## UMovieSceneTrackInstanceSystem::OnSchedulePersistentTasks

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 295 · function

```
void UMovieSceneTrackInstanceSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 295–302

```
297 Объявляет — using namespace UE::MovieScene;
298 Если (this->Instantiator->GetTrackInstances().Num() != 0)
300   Вызывает TaskScheduler->AddMemberFunctionTask(FTaskParams(TEXT("Evaluate Track Instances")).ForceGameThread(), this, &UMovieSceneTrackInstanceSystem::EvaluateAllInstances)
```

<a id="sym-1468602"></a>

## UMovieSceneTrackInstanceSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 304 · function

```
void UMovieSceneTrackInstanceSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST с фрагментами · строки 304–322

```
306 Объявляет — using namespace UE::MovieScene;
308 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_GenericTrackInstances)
310 Если (this->Instantiator->GetTrackInstances().Num() != 0)
312   Если (Linker->EntityManager.GetThreadingModel() == EEntityThreadingModel::NoThreading)
314     Вызывает this->EvaluateAllInstances()
316   Иначе
318     Объявляет — FGraphEventRef Task = FFunctionGraphTask::CreateAndDispatchWhenReady([this]{ this->EvaluateAllInstances(); }, GET_STATID(MovieSceneEval_GenericTrackInstanceTask), InPrerequisites.All(), Linker->EntityManager.GetGatherThread());
319     Вызывает Subsequents.AddRootTask(Task)
```

<a id="sym-1468603"></a>

## UMovieSceneTrackInstanceSystem::OnRun::__anon8e0931970502

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 318 · function

```
UMovieSceneTrackInstanceSystem::OnRun::__anon8e0931970502
```

Лямбда AST · строки 318–318

```
318 Захват лямбды — [this]
318 Вызывает this->EvaluateAllInstances()
```

<a id="sym-1468604"></a>

## UMovieSceneTrackInstanceSystem::EvaluateAllInstances

Source/Runtime/MovieScene/Private/EntitySystem/TrackInstance/MovieSceneTrackInstanceSystem.cpp, строка 324 · function

```
void UMovieSceneTrackInstanceSystem::EvaluateAllInstances()
```

AST · строки 324–333

```
326 Перебор — for (const FMovieSceneTrackInstanceEntry& Entry : this->Instantiator->GetTrackInstances())
328   Если (ensure(Entry.TrackInstance))
330     Вызывает Entry.TrackInstance->Animate()
```

<a id="sym-1468605"></a>

## FMovieSceneAccumulatedBlendState::Consolidate

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneAccumulatedBlendState.cpp, строка 6 · function

```
void FMovieSceneAccumulatedBlendState::Consolidate(TMap<FMovieSceneBlendingKey,FActuatorTokenStackPtr> & InOutBlendState,FMovieSceneEvaluationOperand InOperand,IMovieScenePlayer & Player)
```

AST · строки 6–33

```
8 Если (TokensToBlend.Num() == 0)
10   Завершает вызов без значения
13 Если (InOperand.ObjectBindingID.IsValid())
15   Перебор — for (TWeakObjectPtr<> WeakObj : Player.FindBoundObjects(InOperand))
17     Если (UObject* Obj = WeakObj.Get())
19       Перебор — for (TInlineValue<FTokenEntry, 128>& Token : TokensToBlend)
21         Объявляет — FMovieSceneBlendingKey Key = { Obj, Token->GetActuatorID() };
23         Вызывает Token->Consolidate(InOutBlendState.FindOrAdd(Key))
28 Иначе
31   Вызывает Consolidate(InOutBlendState)
```

<a id="sym-1468606"></a>

## FMovieSceneAccumulatedBlendState::Consolidate

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneAccumulatedBlendState.cpp, строка 35 · function

```
void FMovieSceneAccumulatedBlendState::Consolidate(TMap<FMovieSceneBlendingKey,FActuatorTokenStackPtr> & InOutBlendState)
```

AST · строки 35–43

```
37 Перебор — for (TInlineValue<FTokenEntry, 128>& Token : TokensToBlend)
39   Объявляет — FMovieSceneBlendingKey Key = { nullptr, Token->GetActuatorID() };
41   Вызывает Token->Consolidate(InOutBlendState.FindOrAdd(Key))
```

<a id="sym-1468607"></a>

## FMovieSceneBlendTypeField::FMovieSceneBlendTypeField

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 16 · function

```
FMovieSceneBlendTypeField::FMovieSceneBlendTypeField()
```

AST · строки 16–19

```
17 Инициализирует — : BlendTypeField((EMovieSceneBlendType)0)
18 Пустое тело функции.
```

<a id="sym-1468608"></a>

## FMovieSceneBlendTypeField::All

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 21 · function

```
FMovieSceneBlendTypeField FMovieSceneBlendTypeField::All()
```

AST · строки 21–27

```
23 Объявляет — FMovieSceneBlendTypeField New;
24 Вызывает New.Add(EMovieSceneBlendType::Absolute, EMovieSceneBlendType::Additive, EMovieSceneBlendType::Relative, EMovieSceneBlendType::AdditiveFromBase, EMovieSceneBlendType::Override)
26 Возвращает New
```

<a id="sym-1468609"></a>

## FMovieSceneBlendTypeField::None

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 29 · function

```
FMovieSceneBlendTypeField FMovieSceneBlendTypeField::None()
```

AST · строки 29–33

```
31 Объявляет — FMovieSceneBlendTypeField New;
32 Возвращает New
```

<a id="sym-1468610"></a>

## FMovieSceneBlendTypeField::Add

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 35 · function

```
void FMovieSceneBlendTypeField::Add(EMovieSceneBlendType Type)
```

AST · строки 35–39

```
37 Объявляет — using namespace UE::MovieScene;
38 Обновляет BlendTypeField операцией |= с Type
```

<a id="sym-1468611"></a>

## FMovieSceneBlendTypeField::Add

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 41 · function

```
void FMovieSceneBlendTypeField::Add(FMovieSceneBlendTypeField Field)
```

AST · строки 41–45

```
43 Объявляет — using namespace UE::MovieScene;
44 Обновляет BlendTypeField операцией |= с Field.BlendTypeField
```

<a id="sym-1468612"></a>

## FMovieSceneBlendTypeField::Remove

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 47 · function

```
void FMovieSceneBlendTypeField::Remove(EMovieSceneBlendType Type)
```

AST · строки 47–51

```
49 Объявляет — using namespace UE::MovieScene;
50 Обновляет BlendTypeField операцией |= с Type
```

<a id="sym-1468613"></a>

## FMovieSceneBlendTypeField::Remove

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 53 · function

```
void FMovieSceneBlendTypeField::Remove(FMovieSceneBlendTypeField Field)
```

AST · строки 53–57

```
55 Объявляет — using namespace UE::MovieScene;
56 Обновляет BlendTypeField операцией &= с ~Field.BlendTypeField
```

<a id="sym-1468614"></a>

## FMovieSceneBlendTypeField::Invert

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 59 · function

```
FMovieSceneBlendTypeField FMovieSceneBlendTypeField::Invert() const
```

AST · строки 59–63

```
61 Объявляет — using namespace UE::MovieScene;
62 Возвращает FMovieSceneBlendTypeField(~BlendTypeField)
```

<a id="sym-1468615"></a>

## FMovieSceneBlendTypeField::Contains

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 65 · function

```
bool FMovieSceneBlendTypeField::Contains(EMovieSceneBlendType InBlendType) const
```

Возвращает результат EnumHasAnyFlags с аргументами BlendTypeField, InBlendType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает EnumHasAnyFlags(BlendTypeField, InBlendType)
```

<a id="sym-1468616"></a>

## FMovieSceneBlendTypeField::Num

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 70 · function

```
int32 FMovieSceneBlendTypeField::Num() const
```

AST · строки 70–78

```
72 Возвращает (Contains(EMovieSceneBlendType::Absolute) ? 1 : 0) + (Contains(EMovieSceneBlendType::Relative) ? 1 : 0) + (Contains(EMovieSceneBlendType::Additive) ? 1 : 0) + (Contains(EMovieSceneBlendType::AdditiveFromBase) ? 1 : 0) + (Contains(EMovieSceneBlendType::Override) ? 1 : 0)
```

<a id="sym-1468617"></a>

## FMovieSceneBlendTypeFieldIterator::IterateToNext

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 81 · function

```
void FMovieSceneBlendTypeFieldIterator::IterateToNext()
```

AST · строки 81–87

```
83 Тело цикла — do
85   Операция — ++Offset
83 Условие продолжения — (*this && !Field.Contains(EMovieSceneBlendType(1 << Offset)))
```

<a id="sym-1468618"></a>

## FMovieSceneBlendTypeFieldIterator::operator *

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 89 · function

```
EMovieSceneBlendType FMovieSceneBlendTypeFieldIterator::operator *()
```

Возвращает результат EMovieSceneBlendType с аргументами 1 << Offset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает EMovieSceneBlendType(1 << Offset)
```

<a id="sym-1468619"></a>

## begin

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 94 · function

```
FMovieSceneBlendTypeFieldIterator begin(const FMovieSceneBlendTypeField & InField)
```

AST · строки 94–101

```
96 Объявляет — FMovieSceneBlendTypeFieldIterator It;
97 Записывает в It.Field значение InField
98 Записывает в It.Offset значение -1
99 Вызывает It.IterateToNext()
100 Возвращает It
```

<a id="sym-1468620"></a>

## end

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendType.cpp, строка 103 · function

```
FMovieSceneBlendTypeFieldIterator end(const FMovieSceneBlendTypeField & InField)
```

AST · строки 103–109

```
105 Объявляет — FMovieSceneBlendTypeFieldIterator It;
106 Записывает в It.Field значение InField
107 Записывает в It.Offset значение FMovieSceneBlendTypeFieldIterator::MaxValidOffset() + 1
108 Возвращает It
```

<a id="sym-1468621"></a>

## GetInitialValueTypeID

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendingAccumulator.cpp, строка 6 · function

```
FMovieSceneAnimTypeID GetInitialValueTypeID()
```

AST · строки 6–10

```
8 Объявляет — static FMovieSceneAnimTypeID ID = FMovieSceneAnimTypeID::Unique();
9 Возвращает ID
```

<a id="sym-1468622"></a>

## FMovieSceneBlendingAccumulator::Apply

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendingAccumulator.cpp, строка 13 · function

```
void FMovieSceneBlendingAccumulator::Apply(const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player)
```

AST · строки 13–39

```
15 Объявляет — TMap<FMovieSceneBlendingKey, FActuatorTokenStackPtr> BlendState;
16 Вызывает BlendState.Reserve(128)
18 Вызывает UnboundBlendState.Consolidate(BlendState, FMovieSceneEvaluationOperand(), Player)
19 Перебор — for (TTuple<FMovieSceneEvaluationOperand, FMovieSceneAccumulatedBlendState>& Pair : OperandToBlendState)
21   Вызывает Pair.Value.Consolidate(BlendState, Pair.Key, Player)
24 Перебор — for (TTuple<FMovieSceneBlendingKey, FActuatorTokenStackPtr>& Pair : BlendState)
26   Объявляет — IBlendableTokenStack* TokenStack = Pair.Value.GetPtr();
28   Объявляет — UObject* Object = Pair.Key.ObjectPtr;
29   Объявляет — FMovieSceneBlendingActuatorID ActuatorType = Pair.Key.ActuatorType;
31   Вызывает TokenStack->ComputeAndActuate(Object, *this, ActuatorType, Context, PersistentData, Player)
34 Вызывает UnboundBlendState.Reset()
35 Перебор — for (TTuple<FMovieSceneEvaluationOperand, FMovieSceneAccumulatedBlendState>& Pair : OperandToBlendState)
37   Вызывает Pair.Value.Reset()
```

<a id="sym-1468623"></a>

## FMovieSceneBlendingAccumulator::Interrogate

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneBlendingAccumulator.cpp, строка 41 · function

```
void FMovieSceneBlendingAccumulator::Interrogate(const FMovieSceneContext & Context,FMovieSceneInterrogationData & InterrogationData,UObject * AnimatedObject)
```

AST · строки 41–66

```
44 Объявляет — TMap<FMovieSceneBlendingKey, FActuatorTokenStackPtr> BlendState;
46 Вызывает UnboundBlendState.Consolidate(BlendState)
47 Перебор — for (TTuple<FMovieSceneEvaluationOperand, FMovieSceneAccumulatedBlendState>& Pair : OperandToBlendState)
49   Вызывает Pair.Value.Consolidate(BlendState)
53 Перебор — for (TTuple<FMovieSceneBlendingKey, FActuatorTokenStackPtr>& Pair : BlendState)
55   Объявляет — IBlendableTokenStack* TokenStack = Pair.Value.GetPtr();
56   Объявляет — FMovieSceneBlendingActuatorID ActuatorType = Pair.Key.ActuatorType;
58   Вызывает TokenStack->Interrogate(AnimatedObject, InterrogationData, *this, ActuatorType, Context)
61 Вызывает UnboundBlendState.Reset()
62 Перебор — for (auto& Pair : OperandToBlendState)
64   Вызывает Pair.Value.Reset()
```

<a id="sym-1468624"></a>

## FMovieSceneRemoveInitialValueToken::FMovieSceneRemoveInitialValueToken

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 8 · function

```
FMovieSceneRemoveInitialValueToken::FMovieSceneRemoveInitialValueToken(TWeakPtr<IMovieSceneBlendingActuator> InWeakActuator)
```

AST · строки 8–10

```
9 Инициализирует — : WeakActuator(InWeakActuator)
10 Пустое тело функции.
```

<a id="sym-1468625"></a>

## FMovieSceneRemoveInitialValueToken::RestoreState

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 12 · function

```
void FMovieSceneRemoveInitialValueToken::RestoreState(UObject & Object,const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 12–19

```
14 Объявляет — TSharedPtr<IMovieSceneBlendingActuator> Store = WeakActuator.Pin();
15 Если (Store.IsValid())
17   Вызывает Store->RemoveInitialValueForObject(FObjectKey(&Object))
```

<a id="sym-1468626"></a>

## FMovieSceneRemoveInitialGlobalValueToken::FMovieSceneRemoveInitialGlobalValueToken

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 28 · function

```
FMovieSceneRemoveInitialGlobalValueToken::FMovieSceneRemoveInitialGlobalValueToken(TWeakPtr<IMovieSceneBlendingActuator> InWeakActuator)
```

AST · строки 28–30

```
29 Инициализирует — : WeakActuator(InWeakActuator)
30 Пустое тело функции.
```

<a id="sym-1468627"></a>

## FMovieSceneRemoveInitialGlobalValueToken::RestoreState

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 32 · function

```
void FMovieSceneRemoveInitialGlobalValueToken::RestoreState(const UE::MovieScene::FRestoreStateParams & Params)
```

AST · строки 32–39

```
34 Объявляет — TSharedPtr<IMovieSceneBlendingActuator> Store = WeakActuator.Pin();
35 Если (Store.IsValid())
37   Вызывает Store->RemoveInitialValueForObject(FObjectKey())
```

<a id="sym-1468628"></a>

## FMovieSceneRemoveInitialValueTokenProducer::FMovieSceneRemoveInitialValueTokenProducer

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 46 · function

```
FMovieSceneRemoveInitialValueTokenProducer::FMovieSceneRemoveInitialValueTokenProducer(TWeakPtr<IMovieSceneBlendingActuator> InWeakActuator)
```

AST · строки 46–49

```
47 Инициализирует — : WeakActuator(InWeakActuator)
48 Пустое тело функции.
```

<a id="sym-1468629"></a>

## FMovieSceneRemoveInitialValueTokenProducer::~FMovieSceneRemoveInitialValueTokenProducer

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 51 · prototype

```
FMovieSceneRemoveInitialValueTokenProducer::~FMovieSceneRemoveInitialValueTokenProducer()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468630"></a>

## FMovieSceneRemoveInitialValueTokenProducer::CacheExistingState

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 53 · function

```
IMovieScenePreAnimatedTokenPtr FMovieSceneRemoveInitialValueTokenProducer::CacheExistingState(UObject & Object) const
```

Возвращает результат FMovieSceneRemoveInitialValueToken с аргументами WeakActuator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FMovieSceneRemoveInitialValueToken(WeakActuator)
```

<a id="sym-1468631"></a>

## FMovieSceneRemoveInitialGlobalValueTokenProducer::FMovieSceneRemoveInitialGlobalValueTokenProducer

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 58 · function

```
FMovieSceneRemoveInitialGlobalValueTokenProducer::FMovieSceneRemoveInitialGlobalValueTokenProducer(TWeakPtr<IMovieSceneBlendingActuator> InWeakActuator)
```

AST · строки 58–61

```
59 Инициализирует — : WeakActuator(InWeakActuator)
60 Пустое тело функции.
```

<a id="sym-1468632"></a>

## FMovieSceneRemoveInitialGlobalValueTokenProducer::~FMovieSceneRemoveInitialGlobalValueTokenProducer

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 63 · prototype

```
FMovieSceneRemoveInitialGlobalValueTokenProducer::~FMovieSceneRemoveInitialGlobalValueTokenProducer()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468633"></a>

## FMovieSceneRemoveInitialGlobalValueTokenProducer::CacheExistingState

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneInitialValueStore.cpp, строка 65 · function

```
IMovieScenePreAnimatedGlobalTokenPtr FMovieSceneRemoveInitialGlobalValueTokenProducer::CacheExistingState() const
```

Возвращает результат FMovieSceneRemoveInitialGlobalValueToken с аргументами WeakActuator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FMovieSceneRemoveInitialGlobalValueToken(WeakActuator)
```

<a id="sym-1468634"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 5 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 5–5

```
5 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
5 Возвращает TypeID
```

<a id="sym-1468635"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 6 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 6–6

```
6 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
6 Возвращает TypeID
```

<a id="sym-1468636"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 7 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 7–7

```
7 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
7 Возвращает TypeID
```

<a id="sym-1468637"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 8 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 8–8

```
8 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
8 Возвращает TypeID
```

<a id="sym-1468638"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 9 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 9–9

```
9 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
9 Возвращает TypeID
```

<a id="sym-1468639"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 10 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 10–10

```
10 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
10 Возвращает TypeID
```

<a id="sym-1468640"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 11 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 11–11

```
11 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
11 Возвращает TypeID
```

<a id="sym-1468641"></a>

## GetBlendingDataType

Source/Runtime/MovieScene/Private/Evaluation/Blending/MovieSceneMultiChannelBlending.cpp, строка 12 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 12–12

```
12 Объявляет — static FMovieSceneAnimTypeID TypeId = FMovieSceneAnimTypeID::Unique();
12 Возвращает TypeId
```

<a id="sym-1468642"></a>

## UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/Evaluation/EventTriggerControlPlaybackCapability.cpp, строка 8 · function

```
UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FEventTriggerControlPlaybackCapability)
```

Границы Ctags · строки 8–18

```
12 Если (DisableEventTriggersUntilTime.IsSet())
14   Записывает в OutDisabledUntilTime значение DisableEventTriggersUntilTime.GetValue()
15   Возвращает true
17 Возвращает false
```

<a id="sym-1468643"></a>

## FMovieSceneTimeController_Custom::FMovieSceneTimeController_Custom

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneCustomClockSource.cpp, строка 10 · function

```
FMovieSceneTimeController_Custom::FMovieSceneTimeController_Custom(const FSoftObjectPath & InObjectPath,TWeakObjectPtr<> InWeakPlaybackContext)
```

AST · строки 10–29

```
11 Инициализирует — : WeakPlaybackContext(InWeakPlaybackContext) , InterfacePtr(nullptr) , ObjectPath(InObjectPath)
15 Ветка препроцессора — #if WITH_EDITOR
16   Объявляет — UObject* PlaybackContext = WeakPlaybackContext.Get();
18   Объявляет — UPackage* Package = PlaybackContext ? PlaybackContext->GetOutermost() : nullptr;
19   Если (Package && Package->GetPIEInstanceID() != INDEX_NONE)
21     Если (!ObjectPath.FixupForPIE(Package->GetPIEInstanceID()))
28 Вызывает ResolveInterfacePtr()
```

<a id="sym-1468644"></a>

## FMovieSceneTimeController_Custom::OnTick

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneCustomClockSource.cpp, строка 31 · function

```
void FMovieSceneTimeController_Custom::OnTick(float DeltaSeconds,float InPlayRate)
```

AST · строки 31–42

```
33 Если (WeakObject.IsStale())
35   Вызывает ResolveInterfacePtr()
38 Если (WeakObject.IsValid())
40   Вызывает InterfacePtr->OnTick(DeltaSeconds, InPlayRate)
```

<a id="sym-1468645"></a>

## FMovieSceneTimeController_Custom::OnStartPlaying

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneCustomClockSource.cpp, строка 44 · function

```
void FMovieSceneTimeController_Custom::OnStartPlaying(const FQualifiedFrameTime & InStartTime)
```

AST · строки 44–55

```
46 Если (WeakObject.IsStale())
48   Вызывает ResolveInterfacePtr()
51 Если (WeakObject.IsValid())
53   Вызывает InterfacePtr->OnStartPlaying(InStartTime)
```

<a id="sym-1468646"></a>

## FMovieSceneTimeController_Custom::OnStopPlaying

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneCustomClockSource.cpp, строка 57 · function

```
void FMovieSceneTimeController_Custom::OnStopPlaying(const FQualifiedFrameTime & InStopTime)
```

AST · строки 57–68

```
59 Если (WeakObject.IsStale())
61   Вызывает ResolveInterfacePtr()
64 Если (WeakObject.IsValid())
66   Вызывает InterfacePtr->OnStopPlaying(InStopTime)
```

<a id="sym-1468647"></a>

## FMovieSceneTimeController_Custom::OnRequestCurrentTime

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneCustomClockSource.cpp, строка 70 · function

```
FFrameTime FMovieSceneTimeController_Custom::OnRequestCurrentTime(const FQualifiedFrameTime & InCurrentTime,float InPlayRate)
```

AST · строки 70–83

```
72 Если (WeakObject.IsStale())
74   Вызывает ResolveInterfacePtr()
77 Если (WeakObject.IsValid())
79   Возвращает InterfacePtr->OnRequestCurrentTime(InCurrentTime, InPlayRate)
82 Возвращает InCurrentTime.Time
```

<a id="sym-1468648"></a>

## FMovieSceneTimeController_Custom::ResolveInterfacePtr

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneCustomClockSource.cpp, строка 85 · function

```
void FMovieSceneTimeController_Custom::ResolveInterfacePtr()
```

AST · строки 85–112

```
87 Записывает в WeakObject значение nullptr
88 Записывает в InterfacePtr значение nullptr
90 Если (UObject* ResolvedClockSource = ObjectPath.ResolveObject())
92   Объявляет — const bool bObjectHasCompatibleInterface = ResolvedClockSource->GetClass()->ImplementsInterface(UMovieSceneCustomClockSource::StaticClass());
93   Если (bObjectHasCompatibleInterface)
95     Записывает в WeakObject значение ResolvedClockSource
96     Записывает в InterfacePtr значение static_cast<IMovieSceneCustomClockSource*>(ResolvedClockSource->GetInterfaceAddress(UMovieSceneCustomClockSource::StaticClass()))
97     Завершает вызов без значения
100   Если (AActor* AsActor = Cast<AActor>(ResolvedClockSource))
102     Объявляет — TArray<UActorComponent*> ClockSources = AsActor->GetComponentsByInterface(UMovieSceneCustomClockSource::StaticClass());
103     Если (ClockSources.Num() == 0)
105       Завершает вызов без значения
108     Записывает в WeakObject значение ClockSources[0]
109     Записывает в InterfacePtr значение static_cast<IMovieSceneCustomClockSource*>(ClockSources[0]->GetInterfaceAddress(UMovieSceneCustomClockSource::StaticClass()))
```

<a id="sym-1468649"></a>

## IMovieSceneEvaluationHook::Begin

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneEvaluationHook.cpp, строка 9 · function

```
void IMovieSceneEvaluationHook::Begin(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST с фрагментами · строки 9–14

```
11 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Begin(UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState), Params);
13 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1468650"></a>

## IMovieSceneEvaluationHook::Update

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneEvaluationHook.cpp, строка 16 · function

```
void IMovieSceneEvaluationHook::Update(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST с фрагментами · строки 16–21

```
18 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Update(UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState), Params);
20 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1468651"></a>

## IMovieSceneEvaluationHook::End

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneEvaluationHook.cpp, строка 23 · function

```
void IMovieSceneEvaluationHook::End(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST с фрагментами · строки 23–28

```
25 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS End(UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState), Params);
27 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1468652"></a>

## IMovieSceneEvaluationHook::Trigger

Source/Runtime/MovieScene/Private/Evaluation/IMovieSceneEvaluationHook.cpp, строка 30 · function

```
void IMovieSceneEvaluationHook::Trigger(TSharedRef<FSharedPlaybackState> SharedPlaybackState,const UE::MovieScene::FEvaluationHookParams & Params) const
```

AST с фрагментами · строки 30–35

```
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Trigger(UE::MovieScene::FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState), Params);
34 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1468653"></a>

## UE::MovieScene::FPlaybackCapabilityID::Register

Source/Runtime/MovieScene/Private/Evaluation/IMovieScenePlaybackCapability.cpp, строка 11 · function

```
FPlaybackCapabilityID UE::MovieScene::FPlaybackCapabilityID::Register(const TCHAR * InDebugName)
```

AST · строки 11–14

```
13 Возвращает FPlaybackCapabilityIDRegistry::Get()->RegisterNewID(InDebugName)
```

<a id="sym-1468654"></a>

## UE::MovieScene::FPlaybackCapabilityIDRegistry::Get

Source/Runtime/MovieScene/Private/Evaluation/IMovieScenePlaybackCapability.cpp, строка 16 · function

```
FPlaybackCapabilityIDRegistry * UE::MovieScene::FPlaybackCapabilityIDRegistry::Get()
```

AST · строки 16–20

```
18 Объявляет — static FPlaybackCapabilityIDRegistry Instance;
19 Возвращает &Instance
```

<a id="sym-1468655"></a>

## UE::MovieScene::FPlaybackCapabilityIDRegistry::RegisterNewID

Source/Runtime/MovieScene/Private/Evaluation/IMovieScenePlaybackCapability.cpp, строка 22 · function

```
FPlaybackCapabilityID UE::MovieScene::FPlaybackCapabilityIDRegistry::RegisterNewID(const TCHAR * InDebugName)
```

AST · строки 22–34

```
24 Объявляет — FPlaybackCapabilityIDInfo NewInfo;
25 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
26   Записывает в NewInfo.DebugName значение InDebugName
28 Объявляет — const int32 NewID = Infos.Add(MoveTemp(NewInfo));
31 Вызывает checkf((size_t)NewID < sizeof(uint32) * CHAR_BIT, TEXT("Exceeded the maximum possible amount of playback capabilities!"))
33 Возвращает FPlaybackCapabilityID{ NewID }
```

<a id="sym-1468656"></a>

## FDelayedPreAnimatedStateRestore::FDelayedPreAnimatedStateRestore

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 26 · function

```
FDelayedPreAnimatedStateRestore::FDelayedPreAnimatedStateRestore(IMovieScenePlayer & InPlayer)
```

AST · строки 26–28

```
27 Инициализирует — : Player(InPlayer)
28 Пустое тело функции.
```

<a id="sym-1468657"></a>

## FDelayedPreAnimatedStateRestore::~FDelayedPreAnimatedStateRestore

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 30 · function

```
FDelayedPreAnimatedStateRestore::~FDelayedPreAnimatedStateRestore()
```

Передаёт управление RestoreNow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает RestoreNow()
```

<a id="sym-1468658"></a>

## FDelayedPreAnimatedStateRestore::Add

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 35 · function

```
void FDelayedPreAnimatedStateRestore::Add(FMovieSceneEvaluationKey Key)
```

Передаёт управление KeysToRestore.Add с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает KeysToRestore.Add(Key)
```

<a id="sym-1468659"></a>

## FDelayedPreAnimatedStateRestore::RestoreNow

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 40 · function

```
void FDelayedPreAnimatedStateRestore::RestoreNow()
```

AST · строки 40–55

```
42 Объявляет — using namespace UE::MovieScene;
44 Объявляет — UMovieSceneEntitySystemLinker* Linker = Player.GetSharedPlaybackState()->GetLinker();
45 Объявляет — FPreAnimatedTemplateCaptureSources* TemplateMetaData = Linker->PreAnimatedState.GetTemplateMetaData();
46 Если (TemplateMetaData)
48   Объявляет — const FRootInstanceHandle RootInstanceHandle = Player.GetEvaluationTemplate().GetRootInstanceHandle();
49   Перебор — for (FMovieSceneEvaluationKey Key : KeysToRestore)
51     Вызывает TemplateMetaData->StopTrackingCaptureSource(Key, RootInstanceHandle)
54 Вызывает KeysToRestore.Reset()
```

<a id="sym-1468660"></a>

## FMovieSceneTrackEvaluator::FMovieSceneTrackEvaluator

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 65 · function

```
FMovieSceneTrackEvaluator::FMovieSceneTrackEvaluator(UMovieSceneSequence * InRootSequence,FMovieSceneCompiledDataID InRootCompiledDataID,UMovieSceneCompiledDataManager * InCompiledDataManager)
```

AST · строки 65–72

```
66 Инициализирует — : RootSequence(InRootSequence) , RootCompiledDataID(InRootCompiledDataID) , RootID(MovieSceneSequenceID::Root) , CompiledDataManager(InCompiledDataManager)
71 Записывает в CachedReallocationVersion значение 0
```

<a id="sym-1468661"></a>

## FMovieSceneTrackEvaluator::~FMovieSceneTrackEvaluator

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 74 · function

```
FMovieSceneTrackEvaluator::~FMovieSceneTrackEvaluator()
```

AST · строки 74–81

```
76 Объявляет — const bool bHasFinished = (GExitPurge || ThisFrameMetaData.ActiveEntities.Num() == 0);
77 Если (!bHasFinished)
79   Вызывает UE_LOGF(LogMovieSceneECS, Verbose, "Evaluator instance being torn down without calling Finish (ThisFrameMetaData has data)")
```

<a id="sym-1468662"></a>

## FMovieSceneTrackEvaluator::AddReferencedObjects

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 83 · function

```
void FMovieSceneTrackEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CompiledDataManager. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Collector.AddReferencedObject(CompiledDataManager)
```

<a id="sym-1468663"></a>

## FMovieSceneTrackEvaluator::Finish

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 88 · function

```
void FMovieSceneTrackEvaluator::Finish(IMovieScenePlayer & Player)
```

AST · строки 88–95

```
90 Вызывает Swap(ThisFrameMetaData, LastFrameMetaData)
91 Вызывает ThisFrameMetaData.Reset()
93 Вызывает ConstructEvaluationPtrCache()
94 Вызывает CallSetupTearDown(Player)
```

<a id="sym-1468664"></a>

## FMovieSceneTrackEvaluator::Evaluate

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 97 · function

```
void FMovieSceneTrackEvaluator::Evaluate(FMovieSceneContext Context,IMovieScenePlayer & Player,FMovieSceneSequenceID InOverrideRootID)
```

AST · строки 97–147

```
99 Вызывает SCOPE_CYCLE_COUNTER(MovieSceneEval_TrackEvaluator)
101 Вызывает Swap(ThisFrameMetaData, LastFrameMetaData)
102 Вызывает ThisFrameMetaData.Reset()
104 Вызывает ConstructEvaluationPtrCache()
106 Если (RootID != InOverrideRootID)
109   Вызывает CallSetupTearDown(Player)
110   Вызывает LastFrameMetaData.Reset()
113 Объявляет — UMovieSceneSequence* OverrideRootSequence = GetSequence(InOverrideRootID);
114 Если (!OverrideRootSequence)
116   Вызывает CallSetupTearDown(Player)
117   Завершает вызов без значения
120 Вызывает SCOPE_CYCLE_UOBJECT(ContextScope, OverrideRootSequence)
122 Объявляет — const FMovieSceneEvaluationGroup* GroupToEvaluate = SetupFrame(OverrideRootSequence, InOverrideRootID, Context);
123 Если (!GroupToEvaluate)
125   Вызывает CallSetupTearDown(Player)
126   Завершает вызов без значения
130 Объявляет — FDelayedPreAnimatedStateRestore DelayedRestore(Player);
134 Вызывает CallSetupTearDown(Player, &DelayedRestore)
137 Если (FMovieSceneEvaluationState* State = Player.GetEvaluationState())
139   Вызывает State->InvalidateExpiredObjects()
143 Вызывает EvaluateGroup(*GroupToEvaluate, Context, Player)
146 Вызывает ExecutionTokens.Apply(Context, Player)
```

<a id="sym-1468665"></a>

## FMovieSceneTrackEvaluator::ConstructEvaluationPtrCache

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 149 · function

```
void FMovieSceneTrackEvaluator::ConstructEvaluationPtrCache()
```

AST · строки 149–180

```
152 Объявляет — const uint32 CurrentReallocationVersion = CompiledDataManager->GetReallocationVersion();
153 Если (CachedPtrs.Num() == 0 || CurrentReallocationVersion > CachedReallocationVersion)
155   Вызывает check(CompiledDataManager)
157   Объявляет — const FMovieSceneSequenceHierarchy* RootHierarchy = CompiledDataManager->FindHierarchy(RootCompiledDataID);
158   Если (RootHierarchy)
161     Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : RootHierarchy->AllSubSequenceData())
163       Объявляет — UMovieSceneSequence* SubSequence = Pair.Value.GetSequence();
164       Объявляет — FMovieSceneCompiledDataID SubDataID = CompiledDataManager->FindDataID(SubSequence);
165       Объявляет — const FMovieSceneEvaluationTemplate* SubTemplate = CompiledDataManager->FindTrackTemplate(SubDataID);
166       Если (SubTemplate)
168         Вызывает CachedPtrs.Add(Pair.Key, FCachedPtrs{ SubSequence, SubTemplate, &Pair.Value })
174   Объявляет — const FMovieSceneEvaluationTemplate* RootTemplate = CompiledDataManager->FindTrackTemplate(RootCompiledDataID);
175   Если (RootTemplate)
177     Вызывает CachedPtrs.Add(MovieSceneSequenceID::Root, FCachedPtrs{ RootSequence.Get(), RootTemplate, nullptr })
```

<a id="sym-1468666"></a>

## FMovieSceneTrackEvaluator::SetupFrame

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 182 · function

```
const FMovieSceneEvaluationGroup * FMovieSceneTrackEvaluator::SetupFrame(UMovieSceneSequence * OverrideRootSequence,FMovieSceneSequenceID InOverrideRootID,FMovieSceneContext Context)
```

AST · строки 182–226

```
184 Объявляет — const FMovieSceneSequenceHierarchy* RootHierarchy = CompiledDataManager->FindHierarchy(RootCompiledDataID);
185 Вызывает check(OverrideRootSequence)
187 Записывает в RootID значение InOverrideRootID
188 Вызывает RootOverridePath.Reset(InOverrideRootID, RootHierarchy)
190 Объявляет — const FMovieSceneEvaluationField* OverrideRootField = nullptr;
191 Объявляет — FFrameTime RootTime = Context.GetEvaluationFieldTime();
193 Если (InOverrideRootID == MovieSceneSequenceID::Root)
195   Записывает в OverrideRootField значение CompiledDataManager->FindTrackTemplateField(RootCompiledDataID)
197 Иначе
199   Вызывает check(RootHierarchy)
202   Объявляет — FMovieSceneCompiledDataID OverrideRootDataID = CompiledDataManager->FindDataID(OverrideRootSequence);
203   Записывает в OverrideRootField значение CompiledDataManager->FindTrackTemplateField(OverrideRootDataID)
204   Если (const FMovieSceneSubSequenceData* OverrideSubData = RootHierarchy->FindSubData(InOverrideRootID))
206     Обновляет RootTime операцией *= с OverrideSubData->RootToSequenceTransform
210 Если (OverrideRootField == nullptr)
212   Возвращает nullptr
217 Объявляет — const int32 TemplateFieldIndex = OverrideRootField->GetSegmentFromTime(RootTime.FloorToFrame());
218 Если (TemplateFieldIndex != INDEX_NONE)
221   Записывает в ThisFrameMetaData значение OverrideRootField->GetMetaData(TemplateFieldIndex)
222   Возвращает &OverrideRootField->GetGroup(TemplateFieldIndex)
225 Возвращает nullptr
```

<a id="sym-1468667"></a>

## FMovieSceneTrackEvaluator::EvaluateGroup

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 228 · function

```
void FMovieSceneTrackEvaluator::EvaluateGroup(const FMovieSceneEvaluationGroup & Group,const FMovieSceneContext & RootContext,IMovieScenePlayer & Player)
```

AST · строки 228–334

```
230 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_EvaluateGroup)
232 Объявляет — FPersistentEvaluationData PersistentDataProxy(Player);
234 Объявляет — FMovieSceneEvaluationOperand Operand;
236 Объявляет — FMovieSceneContext Context = RootContext;
237 Объявляет — FMovieSceneContext SubContext = Context;
239 Объявляет — int32 TrackIndex = 0;
240 Объявляет — const FMovieSceneFieldEntry_ChildTemplate* Templates = Group.SectionLUT.GetData();
242 Перебор — for (const FMovieSceneEvaluationGroupLUTIndex& Index : Group.LUTIndices)
244   Объявляет — const int32 LastInitTrack = TrackIndex + Index.NumInitPtrs;
247   Цикл — for ( ; TrackIndex < LastInitTrack; ++TrackIndex)
249     Объявляет — FMovieSceneFieldEntry_EvaluationTrack TrackEntry = Group.TrackLUT[TrackIndex];
250     Объявляет — FMovieSceneEvaluationFieldTrackPtr TrackPtr = TrackEntry.TrackPtr;
253     Записывает в TrackPtr.SequenceID значение RootOverridePath.ResolveChildSequenceID(TrackPtr.SequenceID)
255     Объявляет — const FCachedPtrs& EvalPtrs = CachedPtrs.FindChecked(TrackPtr.SequenceID);
256     Объявляет — const FMovieSceneEvaluationTrack* Track = EvalPtrs.Template->FindTrack(TrackPtr.TrackIdentifier);
258     Если (Track)
260       Записывает в Operand.ObjectBindingID значение Track->GetObjectBindingID()
261       Записывает в Operand.SequenceID значение TrackPtr.SequenceID
263       Объявляет — FMovieSceneEvaluationKey TrackKey(TrackPtr.SequenceID, TrackPtr.TrackIdentifier);
265       Вызывает PersistentDataProxy.SetTrackKey(TrackKey)
266       Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(&Player.PreAnimatedState, TrackKey, false);
268       Записывает в SubContext значение Context
269       Если (EvalPtrs.SubData)
271         Записывает в SubContext значение Context.Transform(EvalPtrs.SubData->RootToSequenceTransform, EvalPtrs.SubData->TickResolution)
274         Вызывает SubContext.ReportOuterSectionRanges(EvalPtrs.SubData->PreRollRange.Value, EvalPtrs.SubData->PostRollRange.Value)
275         Вызывает SubContext.SetHierarchicalBias(EvalPtrs.SubData->HierarchicalBias)
278       Объявляет — TArrayView<const FMovieSceneFieldEntry_ChildTemplate> ChildTemplates(Templates, TrackEntry.NumChildren);
279       Вызывает Track->Initialize(ChildTemplates, Operand, SubContext, PersistentDataProxy, Player)
282     Обновляет Templates операцией += с TrackEntry.NumChildren
286   Объявляет — const int32 LastEvalTrack = TrackIndex + Index.NumEvalPtrs;
287   Цикл — for (; TrackIndex < LastEvalTrack; ++TrackIndex)
289     Объявляет — FMovieSceneFieldEntry_EvaluationTrack TrackEntry = Group.TrackLUT[TrackIndex];
290     Объявляет — FMovieSceneEvaluationFieldTrackPtr TrackPtr = TrackEntry.TrackPtr;
293     Записывает в TrackPtr.SequenceID значение RootOverridePath.ResolveChildSequenceID(TrackPtr.SequenceID)
295     Объявляет — const FCachedPtrs& EvalPtrs = CachedPtrs.FindChecked(TrackPtr.SequenceID);
296     Объявляет — const FMovieSceneEvaluationTrack* Track = EvalPtrs.Template->FindTrack(TrackPtr.TrackIdentifier);
298     Если (Track)
300       Записывает в Operand.ObjectBindingID значение Track->GetObjectBindingID()
301       Записывает в Operand.SequenceID значение TrackPtr.SequenceID
303       Объявляет — FMovieSceneEvaluationKey TrackKey(TrackPtr.SequenceID, TrackPtr.TrackIdentifier);
305       Вызывает PersistentDataProxy.SetTrackKey(TrackKey)
307       Вызывает ExecutionTokens.SetOperand(Operand)
308       Вызывает ExecutionTokens.SetCurrentScope(FMovieSceneEvaluationScope(TrackKey, EMovieSceneCompletionMode::KeepState))
310       Записывает в SubContext значение Context
311       Если (EvalPtrs.SubData)
313         Записывает в SubContext значение Context.Transform(EvalPtrs.SubData->RootToSequenceTransform, EvalPtrs.SubData->TickResolution)
316         Вызывает SubContext.ReportOuterSectionRanges(EvalPtrs.SubData->PreRollRange.Value, EvalPtrs.SubData->PostRollRange.Value)
317         Вызывает SubContext.SetHierarchicalBias(EvalPtrs.SubData->HierarchicalBias)
320       Объявляет — TArrayView<const FMovieSceneFieldEntry_ChildTemplate> ChildTemplates(Templates, TrackEntry.NumChildren);
321       Вызывает Track->Evaluate( ChildTemplates, Operand, SubContext, PersistentDataProxy, ExecutionTokens)
329     Обновляет Templates операцией += с TrackEntry.NumChildren
332   Вызывает ExecutionTokens.Apply(Context, Player)
```

<a id="sym-1468668"></a>

## FMovieSceneTrackEvaluator::CallSetupTearDown

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 336 · function

```
void FMovieSceneTrackEvaluator::CallSetupTearDown(IMovieScenePlayer & Player,FDelayedPreAnimatedStateRestore * DelayedRestore)
```

AST · строки 336–428

```
338 Объявляет — using namespace UE::MovieScene;
340 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_CallSetupTearDown)
342 Объявляет — UMovieSceneEntitySystemLinker* Linker = Player.GetEvaluationTemplate().GetEntitySystemLinker();
343 Объявляет — FPreAnimatedTemplateCaptureSources* TemplateMetaData = Linker->PreAnimatedState.GetTemplateMetaData();
344 Объявляет — const FRootInstanceHandle RootInstanceHandle = Player.GetEvaluationTemplate().GetRootInstanceHandle();
346 Объявляет — FPersistentEvaluationData PersistentDataProxy(Player);
348 Объявляет — TArray<FMovieSceneOrderedEvaluationKey> ExpiredEntities;
349 Объявляет — TArray<FMovieSceneOrderedEvaluationKey> NewEntities;
350 Вызывает ThisFrameMetaData.DiffEntities(LastFrameMetaData, &NewEntities, &ExpiredEntities)
352 Перебор — for (const FMovieSceneOrderedEvaluationKey& OrderedKey : ExpiredEntities)
354   Объявляет — FMovieSceneEvaluationKey Key = OrderedKey.Key;
357   Записывает в Key.SequenceID значение RootOverridePath.ResolveChildSequenceID(Key.SequenceID)
359   Объявляет — const FCachedPtrs* EvalPtrs = CachedPtrs.Find(Key.SequenceID);
360   Если (EvalPtrs)
362     Объявляет — const FMovieSceneEvaluationTrack* Track = EvalPtrs->Template->FindTrack(Key.TrackIdentifier);
363     Объявляет — const bool bStaleTrack = EvalPtrs->Template->IsTrackStale(Key.TrackIdentifier);
366     Вызывает PersistentDataProxy.SetTrackKey(Key.AsTrack())
368     Если (Key.SectionIndex == uint32(-1))
370       Если (Track)
372         Вызывает Track->OnEndEvaluation(PersistentDataProxy, Player)
375       Вызывает PersistentDataProxy.ResetTrackData()
377     Иначе
377       Если (Track && Track->HasChildTemplate(Key.SectionIndex))
379         Вызывает PersistentDataProxy.SetSectionKey(Key)
380         Вызывает Track->GetChildTemplate(Key.SectionIndex).OnEndEvaluation(PersistentDataProxy, Player)
382         Вызывает PersistentDataProxy.ResetSectionData()
385     Если (bStaleTrack && DelayedRestore)
387       Вызывает DelayedRestore->Add(Key)
389     Иначе
389       Если (TemplateMetaData)
391         Вызывает TemplateMetaData->StopTrackingCaptureSource(Key, RootInstanceHandle)
394   Иначе
394     Если (TemplateMetaData)
399       Вызывает TemplateMetaData->StopTrackingCaptureSource(Key, RootInstanceHandle)
403 Перебор — for (const FMovieSceneOrderedEvaluationKey& OrderedKey : NewEntities)
405   Объявляет — FMovieSceneEvaluationKey Key = OrderedKey.Key;
408   Записывает в Key.SequenceID значение RootOverridePath.ResolveChildSequenceID(Key.SequenceID)
410   Объявляет — const FCachedPtrs& EvalPtrs = CachedPtrs.FindChecked(Key.SequenceID);
411   Объявляет — const FMovieSceneEvaluationTrack* Track = EvalPtrs.Template->FindTrack(Key.TrackIdentifier);
413   Если (Track)
415     Вызывает PersistentDataProxy.SetTrackKey(Key.AsTrack())
417     Если (Key.SectionIndex == uint32(-1))
419       Вызывает Track->OnBeginEvaluation(PersistentDataProxy, Player)
421     Иначе
423       Вызывает PersistentDataProxy.SetSectionKey(Key)
424       Вызывает Track->GetChildTemplate(Key.SectionIndex).OnBeginEvaluation(PersistentDataProxy, Player)
```

<a id="sym-1468669"></a>

## FMovieSceneTrackEvaluator::InvalidateCachedData

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 430 · function

```
void FMovieSceneTrackEvaluator::InvalidateCachedData()
```

AST · строки 430–434

```
432 Вызывает CachedPtrs.Empty()
433 Записывает в CachedReallocationVersion значение 0
```

<a id="sym-1468670"></a>

## FMovieSceneTrackEvaluator::CopyActuators

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 436 · function

```
void FMovieSceneTrackEvaluator::CopyActuators(FMovieSceneBlendingAccumulator & Accumulator) const
```

AST · строки 436–439

```
438 Записывает в Accumulator.Actuators значение ExecutionTokens.GetBlendingAccumulator().Actuators
```

<a id="sym-1468671"></a>

## FMovieSceneTrackEvaluator::GetSequence

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.cpp, строка 441 · function

```
UMovieSceneSequence * FMovieSceneTrackEvaluator::GetSequence(FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 441–456

```
443 Объявляет — UMovieSceneSequence* RootSequencePtr = RootSequence.Get();
444 Если (!RootSequencePtr)
446   Возвращает nullptr
448 Иначе
448   Если (SequenceID == MovieSceneSequenceID::Root)
450     Возвращает RootSequencePtr
453 Объявляет — const FMovieSceneSequenceHierarchy* RootHierarchy = CompiledDataManager->FindHierarchy(RootCompiledDataID);
454 Объявляет — const FMovieSceneSubSequenceData* SubData = RootHierarchy ? RootHierarchy->FindSubData(SequenceID) : nullptr;
455 Возвращает SubData ? SubData->GetSequence() : nullptr
```

<a id="sym-1468672"></a>

## FMovieSceneTrackEvaluator::FMovieSceneTrackEvaluator

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 31 · prototype

```
FMovieSceneTrackEvaluator::FMovieSceneTrackEvaluator(UMovieSceneSequence * InRootSequence,FMovieSceneCompiledDataID InRootCompiledDataID,UMovieSceneCompiledDataManager * InCompiledDataManager)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468660)

<a id="sym-1468673"></a>

## FMovieSceneTrackEvaluator::~FMovieSceneTrackEvaluator

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 32 · prototype

```
FMovieSceneTrackEvaluator::~FMovieSceneTrackEvaluator()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468661)

<a id="sym-1468674"></a>

## FMovieSceneTrackEvaluator::Evaluate

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 41 · prototype

```
void FMovieSceneTrackEvaluator::Evaluate(FMovieSceneContext Context,IMovieScenePlayer & Player,FMovieSceneSequenceID OverrideRootID=MovieSceneSequenceID::Root)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468664)

Комментарий исходника

```
Evaluate this sequence

@param Context				Evaluation context containing the time (or range) to evaluate
@param Player				The player responsible for playback
@param OverrideRootID		The ID of the sequence from which to evaluate.
```

<a id="sym-1468675"></a>

## FMovieSceneTrackEvaluator::Finish

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 48 · prototype

```
void FMovieSceneTrackEvaluator::Finish(IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468663)

Комментарий исходника

```
Indicate that we're not going to evaluate this instance again, and that we should tear down any current state

@param Player				The player responsible for playback
```

<a id="sym-1468676"></a>

## FMovieSceneTrackEvaluator::InvalidateCachedData

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 50 · prototype

```
void FMovieSceneTrackEvaluator::InvalidateCachedData()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468669)

<a id="sym-1468677"></a>

## FMovieSceneTrackEvaluator::GetSequence

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 60 · prototype

```
UMovieSceneSequence * FMovieSceneTrackEvaluator::GetSequence(FMovieSceneSequenceIDRef SequenceID) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468671)

Комментарий исходника

```
Attempt to locate the underlying sequence given a sequence ID

@param SequenceID 			ID of the sequence to locate
@return The sequence, or nullptr if the ID was not found
```

<a id="sym-1468678"></a>

## FMovieSceneTrackEvaluator::GetThisFrameMetaData

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 65 · function

```
const FMovieSceneEvaluationMetaData & FMovieSceneTrackEvaluator::GetThisFrameMetaData() const
```

Границы Ctags · строки 65–68

```
67 Возвращает ThisFrameMetaData
```

<a id="sym-1468679"></a>

## FMovieSceneTrackEvaluator::CopyActuators

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 75 · prototype

```
void FMovieSceneTrackEvaluator::CopyActuators(FMovieSceneBlendingAccumulator & Accumulator) const
```

[Разбор связанной реализации](symbols-1469.md#sym-1468670)

Комментарий исходника

```
Copy any actuators from this template instance into the specified accumulator

@param Accumulator 			The accumulator to copy actuators into
```

<a id="sym-1468680"></a>

## FMovieSceneTrackEvaluator::SetupFrame

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 87 · prototype

```
const FMovieSceneEvaluationGroup * FMovieSceneTrackEvaluator::SetupFrame(UMovieSceneSequence * OverrideRootSequence,FMovieSceneSequenceID InOverrideRootID,FMovieSceneContext Context)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468666)

Комментарий исходника

```
Setup the current frame by finding or generating the necessary evaluation group and meta-data

@param OverrideRootSequence	Pointer to the sequence that is considered the root for this evaluation (that maps to InOverrideRootID)
@param OverrideRootID		The sequence ID of the currently considered root (normally MovieSceneSequenceID::Root unless Evaluate Sub-Sequences in Isolation is active)
@param Context				The evaluation context for this frame
@return The evaluation group within the root template's evaluation field to evaluate, or nullptr if none could be found or compiled
```

<a id="sym-1468681"></a>

## FMovieSceneTrackEvaluator::CallSetupTearDown

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 92 · prototype

```
void FMovieSceneTrackEvaluator::CallSetupTearDown(IMovieScenePlayer & Player,FDelayedPreAnimatedStateRestore * DelayedRestore=nullptr)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468668)

Комментарий исходника

```
Process entities that are newly evaluated, and those that are no longer being evaluated
```

<a id="sym-1468682"></a>

## FMovieSceneTrackEvaluator::EvaluateGroup

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 97 · prototype

```
void FMovieSceneTrackEvaluator::EvaluateGroup(const FMovieSceneEvaluationGroup & Group,const FMovieSceneContext & Context,IMovieScenePlayer & Player)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468667)

Комментарий исходника

```
Evaluate a particular group of a segment
```

<a id="sym-1468683"></a>

## FMovieSceneTrackEvaluator::ConstructEvaluationPtrCache

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 102 · prototype

```
void FMovieSceneTrackEvaluator::ConstructEvaluationPtrCache()
```

[Разбор связанной реализации](symbols-1469.md#sym-1468665)

Комментарий исходника

```
Construct all the template and sub-data ptrs required for this frame by combining all those needed last frame, with those needed this frame
```

<a id="sym-1468684"></a>

## FMovieSceneTrackEvaluator::AddReferencedObjects

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 104 · prototype

```
void FMovieSceneTrackEvaluator::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1469.md#sym-1468662)

<a id="sym-1468685"></a>

## FMovieSceneTrackEvaluator::GetReferencerName

Source/Runtime/MovieScene/Private/Evaluation/Instances/MovieSceneTrackEvaluator.h, строка 105 · function

```
FString FMovieSceneTrackEvaluator::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMovieSceneTrackEvaluator". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает TEXT("FMovieSceneTrackEvaluator")
```

<a id="sym-1468686"></a>

## LexToString

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneAnimTypeID.cpp, строка 5 · function

```
FString LexToString(const FMovieSceneAnimTypeID & AnimTypeID)
```

AST с фрагментами · строки 5–8

```
7 Возвращает FString::Printf(TEXT("%#010" UINT64_x_FMT), AnimTypeID.ID)
```

<a id="sym-1468687"></a>

## FMovieSceneAnimTypeID::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneAnimTypeID.cpp, строка 10 · function

```
uint64 FMovieSceneAnimTypeID::Initialize(uint64 * StaticPtr,uint32 Seed)
```

AST · строки 10–16

```
12 Объявляет — const uint64 NewHash = GenerateHash(StaticPtr, Seed);
14 Записывает в *StaticPtr значение NewHash
15 Возвращает NewHash
```

<a id="sym-1468688"></a>

## FMovieSceneAnimTypeID::GenerateHash

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneAnimTypeID.cpp, строка 18 · function

```
uint64 FMovieSceneAnimTypeID::GenerateHash(void * StaticPtr,uint32 Seed)
```

AST · строки 18–23

```
21 Объявляет — uint64 Address = (uint64)StaticPtr;
22 Возвращает (uint64(HashCombine(Address >> 32, Seed)) << 32) | (uint64)HashCombine(Address & 0xFFFFFFFF, Seed)
```

<a id="sym-1468689"></a>

## __anon03cfe1f90111::FUniqueTypeID::FUniqueTypeID

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneAnimTypeID.cpp, строка 30 · function

```
UE_AUTORTFM_ALWAYS_OPEN __anon03cfe1f90111::FUniqueTypeID::FUniqueTypeID()
```

AST · строки 30–33

```
32 Записывает в ID значение GenerateHash(&RunningCount, ++RunningCount)
```

<a id="sym-1468690"></a>

## FMovieSceneAnimTypeID::Unique

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneAnimTypeID.cpp, строка 37 · function

```
FMovieSceneAnimTypeID FMovieSceneAnimTypeID::Unique()
```

Возвращает результат FUniqueTypeID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FUniqueTypeID()
```

<a id="sym-1468691"></a>

## FMovieSceneAnimTypeID::Combine

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneAnimTypeID.cpp, строка 42 · function

```
FMovieSceneAnimTypeID FMovieSceneAnimTypeID::Combine(FMovieSceneAnimTypeID A,FMovieSceneAnimTypeID B)
```

AST · строки 42–48

```
44 Объявляет — FMovieSceneAnimTypeID Combined;
46 Записывает в Combined.ID значение (uint64(HashCombine(A.ID >> 32, B.ID >> 32)) << 32) | HashCombine((uint32)A.ID, (uint32)B.ID)
47 Возвращает Combined
```

<a id="sym-1468692"></a>

## FMovieSceneEvalTemplate::EvaluateEasing

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvalTemplate.cpp, строка 8 · function

```
float FMovieSceneEvalTemplate::EvaluateEasing(FFrameTime CurrentTime) const
```

AST · строки 8–11

```
10 Возвращает SourceSectionPtr.IsValid() ? SourceSectionPtr->EvaluateEasing(CurrentTime) : 1.f
```

<a id="sym-1468693"></a>

## FMovieSceneEvalTemplatePtr::Serialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvalTemplate.cpp, строка 13 · function

```
bool FMovieSceneEvalTemplatePtr::Serialize(FArchive & Ar)
```

AST · строки 13–17

```
15 Объявляет — bool bShouldWarn = !WITH_EDITORONLY_DATA;
16 Возвращает SerializeInlineValue(*this, Ar, bShouldWarn)
```

<a id="sym-1468694"></a>

## SerializeInlineValue

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvalTemplateSerializer.h, строка 15 · function

```
bool SerializeInlineValue(TInlineValue<T,N> & Impl,FArchive & Ar,bool bWarnOnError)
```

AST · строки 15–77

```
17 Вызывает Ar.UsingCustomVersion(FMovieSceneEvaluationCustomVersion::GUID)
19 Если (Ar.IsLoading())
21   Объявляет — FString TypeName;
22   Операция — Ar << TypeName
25   Если (TypeName.IsEmpty())
27     Возвращает true
31   Объявляет — UScriptStruct* Struct = FindObject<UScriptStruct>(nullptr, *TypeName);
32   Если (!Struct)
34     Если (bWarnOnError)
37       Вызывает UE_LOGF(LogMovieScene, Warning, "Unknown or invalid type (%ls) found in serialized data. This will no longer work.", *TypeName)
41     Объявляет — FMovieSceneEmptyStruct Empty;
42     Вызывает FMovieSceneEmptyStruct::StaticStruct()->SerializeItem(Ar, &Empty, nullptr)
43     Возвращает true
46   Объявляет — int32 StructSize = Struct->GetCppStructOps()->GetSize();
47   Объявляет — int32 StructAlignment = Struct->GetCppStructOps()->GetAlignment();
48   Объявляет — void* Allocation = Impl.Reserve(StructSize, StructAlignment);
50   Вызывает Struct->GetCppStructOps()->Construct(Allocation)
51   Вызывает Struct->SerializeItem(Ar, Allocation, nullptr)
53   Возвращает true
55 Иначе
55   Если (Ar.IsSaving())
57     Если (Impl.IsValid())
59       Объявляет — auto* ImplPtr = &Impl.GetValue();
60       Объявляет — UScriptStruct& Struct = ImplPtr->GetScriptStruct();
61       Объявляет — FString TypeName = Struct.GetPathName();
62       Операция — Ar << TypeName
64       Вызывает Struct.SerializeItem(Ar, ImplPtr, nullptr)
66     Иначе
69       Объявляет — FString Name;
70       Операция — Ar << Name
73     Возвращает true
76 Возвращает false
```

<a id="sym-1468695"></a>

## FMovieSceneEntityComponentFieldBuilder::FMovieSceneEntityComponentFieldBuilder

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 21 · function

```
FMovieSceneEntityComponentFieldBuilder::FMovieSceneEntityComponentFieldBuilder(FMovieSceneEntityComponentField * InField)
```

AST · строки 21–24

```
22 Инициализирует — : Field(InField) , SharedMetaDataIndex(Field->SharedMetaData.Emplace())
24 Пустое тело функции.
```

<a id="sym-1468696"></a>

## FMovieSceneEntityComponentFieldBuilder::~FMovieSceneEntityComponentFieldBuilder

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 26 · function

```
FMovieSceneEntityComponentFieldBuilder::~FMovieSceneEntityComponentFieldBuilder()
```

AST · строки 26–36

```
28 Объявляет — const bool bContainsValidEntities = Algo::AnyOf(KeyToFieldIndex, [](FKeyToIndex In) { return In.FieldIndex != INDEX_NONE; });
29 Если (!bContainsValidEntities)
31   Если (ensureMsgf(Field->SharedMetaData.Num() == SharedMetaDataIndex+1, TEXT("Additional shared meta-data has been added since this builder was constructed, recursive builders are not supported")))
33     Вызывает Field->SharedMetaData.RemoveAt(SharedMetaDataIndex, EAllowShrinking::No)
```

<a id="sym-1468697"></a>

## FMovieSceneEntityComponentFieldBuilder::~FMovieSceneEntityComponentFieldBuilder::__anon851461810102

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 28 · function

```
FMovieSceneEntityComponentFieldBuilder::~FMovieSceneEntityComponentFieldBuilder::__anon851461810102(FKeyToIndex In)
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — []
28 Возвращает In.FieldIndex != INDEX_NONE
```

<a id="sym-1468698"></a>

## FMovieSceneEntityComponentFieldBuilder::GetSharedMetaData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 38 · function

```
FMovieSceneEvaluationFieldSharedEntityMetaData & FMovieSceneEntityComponentFieldBuilder::GetSharedMetaData()
```

Возвращает результат индексирования Field->SharedMetaData значением SharedMetaDataIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Field->SharedMetaData.

Границы Ctags · строки 38–41

```
40 Возвращает Field->SharedMetaData[SharedMetaDataIndex]
```

<a id="sym-1468699"></a>

## FMovieSceneEntityComponentFieldBuilder::GetSharedMetaDataIndex

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 43 · function

```
int32 FMovieSceneEntityComponentFieldBuilder::GetSharedMetaDataIndex() const
```

AST · строки 43–46

```
45 Возвращает SharedMetaDataIndex
```

<a id="sym-1468700"></a>

## FMovieSceneEntityComponentFieldBuilder::FindOrAddEntity

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 48 · function

```
int32 FMovieSceneEntityComponentFieldBuilder::FindOrAddEntity(UObject * EntityOwner,uint32 EntityID)
```

AST · строки 48–59

```
50 Объявляет — FMovieSceneEvaluationFieldEntityKey Key = { EntityOwner, EntityID };
52 Объявляет — int32 LocalIndex = Algo::IndexOfBy(KeyToFieldIndex, Key, &FKeyToIndex::Key);
53 Если (LocalIndex != INDEX_NONE)
55   Возвращает LocalIndex
58 Возвращает KeyToFieldIndex.Add(FKeyToIndex{ Key, INDEX_NONE })
```

<a id="sym-1468701"></a>

## FMovieSceneEntityComponentFieldBuilder::AddMetaData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 61 · function

```
int32 FMovieSceneEntityComponentFieldBuilder::AddMetaData(const FMovieSceneEvaluationFieldEntityMetaData & InMetaData)
```

AST · строки 61–75

```
63 Если (InMetaData.IsRedundant())
65   Возвращает INDEX_NONE
68 Объявляет — int32 LocalIndex = Algo::IndexOfBy(MetaDataToFieldIndex, InMetaData, &FMetaDataToIndex::MetaData);
69 Если (LocalIndex == INDEX_NONE)
71   Записывает в LocalIndex значение MetaDataToFieldIndex.Add(FMetaDataToIndex{ InMetaData, INDEX_NONE })
74 Возвращает LocalIndex
```

<a id="sym-1468702"></a>

## FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 77 · function

```
void FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity(const TRange<FFrameNumber> & Range,UObject * EntityOwner,uint32 EntityID,int32 LocalMetaDataIndex)
```

AST · строки 77–80

```
79 Вызывает AddPersistentEntity(Range, FindOrAddEntity(EntityOwner, EntityID), LocalMetaDataIndex)
```

<a id="sym-1468703"></a>

## FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 82 · function

```
void FMovieSceneEntityComponentFieldBuilder::AddPersistentEntity(const TRange<FFrameNumber> & Range,int32 LocalIndex,int32 LocalMetaDataIndex)
```

AST · строки 82–89

```
84 Объявляет — FMovieSceneEvaluationFieldEntityTree::FEntityAndMetaDataIndex Data = { LocalEntityIndexToFieldIndex(LocalIndex), LocalMetaDataIndexToFieldIndex(LocalMetaDataIndex) };
88 Вызывает Field->PersistentEntityTree.SerializedData.AddUnique(Range, Data)
```

<a id="sym-1468704"></a>

## FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 91 · function

```
void FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity(const TRange<FFrameNumber> & OneShotRange,UObject * EntityOwner,uint32 EntityID,int32 LocalMetaDataIndex)
```

AST · строки 91–94

```
93 Вызывает AddOneShotEntity(OneShotRange, FindOrAddEntity(EntityOwner, EntityID), LocalMetaDataIndex)
```

<a id="sym-1468705"></a>

## FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 96 · function

```
void FMovieSceneEntityComponentFieldBuilder::AddOneShotEntity(const TRange<FFrameNumber> & OneShotRange,int32 LocalIndex,int32 LocalMetaDataIndex)
```

AST · строки 96–104

```
98 Объявляет — FMovieSceneEvaluationFieldEntityTree::FEntityAndMetaDataIndex Data = { LocalEntityIndexToFieldIndex(LocalIndex), LocalMetaDataIndexToFieldIndex(LocalMetaDataIndex) };
103 Вызывает Field->OneShotEntityTree.SerializedData.AddUnique(OneShotRange, Data)
```

<a id="sym-1468706"></a>

## FMovieSceneEntityComponentFieldBuilder::LocalEntityIndexToFieldIndex

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 106 · function

```
int32 FMovieSceneEntityComponentFieldBuilder::LocalEntityIndexToFieldIndex(int32 LocalIndex)
```

AST · строки 106–117

```
108 Вызывает checkf(KeyToFieldIndex.IsValidIndex(LocalIndex), TEXT("Invalid local entity index specified"))
110 Объявляет — FKeyToIndex& KeyToIndex = KeyToFieldIndex[LocalIndex];
111 Если (KeyToIndex.FieldIndex == INDEX_NONE)
113   Записывает в KeyToIndex.FieldIndex значение Field->Entities.Emplace(FMovieSceneEvaluationFieldEntity{ KeyToIndex.Key, SharedMetaDataIndex })
116 Возвращает KeyToIndex.FieldIndex
```

<a id="sym-1468707"></a>

## FMovieSceneEntityComponentFieldBuilder::LocalMetaDataIndexToFieldIndex

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 119 · function

```
int32 FMovieSceneEntityComponentFieldBuilder::LocalMetaDataIndexToFieldIndex(int32 LocalIndex)
```

AST · строки 119–135

```
121 Если (LocalIndex == INDEX_NONE)
123   Возвращает INDEX_NONE
126 Вызывает checkf(MetaDataToFieldIndex.IsValidIndex(LocalIndex), TEXT("Invalid local meta-data index specified"))
128 Объявляет — FMetaDataToIndex& MetaDataToIndex = MetaDataToFieldIndex[LocalIndex];
129 Если (MetaDataToIndex.FieldIndex == INDEX_NONE)
131   Записывает в MetaDataToIndex.FieldIndex значение Field->EntityMetaData.Emplace(MetaDataToIndex.MetaData)
134 Возвращает MetaDataToIndex.FieldIndex
```

<a id="sym-1468708"></a>

## FMovieSceneEntityComponentField::QueryPersistentEntities

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 137 · function

```
void FMovieSceneEntityComponentField::QueryPersistentEntities(FFrameNumber QueryTime,TRange<FFrameNumber> & OutRange,FMovieSceneEvaluationFieldEntitySet & OutEntities) const
```

AST · строки 137–150

```
139 Объявляет — FMovieSceneEvaluationTreeRangeIterator Iterator = PersistentEntityTree.SerializedData.IterateFromTime(QueryTime);
140 Вызывает check(Iterator)
142 Записывает в OutRange значение Iterator.Range()
143 Перебор — for (FMovieSceneEvaluationFieldEntityTree::FEntityAndMetaDataIndex Pair : PersistentEntityTree.SerializedData.GetAllData(Iterator.Node()))
145   Вызывает OutEntities.Add(FMovieSceneEvaluationFieldEntityQuery{ GetEntity(Pair.EntityIndex), Pair.MetaDataIndex })
```

<a id="sym-1468709"></a>

## FMovieSceneEntityComponentField::QueryPersistentEntities

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 152 · function

```
void FMovieSceneEntityComponentField::QueryPersistentEntities(FFrameNumber QueryTime,TFunctionRef<bool (const FMovieSceneEvaluationFieldEntityQuery &)> QueryCallback,TRange<FFrameNumber> & OutRange) const
```

AST · строки 152–170

```
154 Объявляет — FMovieSceneEvaluationTreeRangeIterator Iterator = PersistentEntityTree.SerializedData.IterateFromTime(QueryTime);
155 Вызывает check(Iterator)
157 Записывает в OutRange значение Iterator.Range()
158 Перебор — for (FMovieSceneEvaluationFieldEntityTree::FEntityAndMetaDataIndex Pair : PersistentEntityTree.SerializedData.GetAllData(Iterator.Node()))
160   Объявляет — FMovieSceneEvaluationFieldEntityQuery Query{ GetEntity(Pair.EntityIndex), Pair.MetaDataIndex };
165   Если (!QueryCallback(Query))
167     Завершает вызов без значения
```

<a id="sym-1468710"></a>

## FMovieSceneEntityComponentField::HasAnyOneShotEntities

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 172 · function

```
bool FMovieSceneEntityComponentField::HasAnyOneShotEntities() const
```

AST · строки 172–175

```
174 Возвращает !OneShotEntityTree.SerializedData.IsEmpty()
```

<a id="sym-1468711"></a>

## FMovieSceneEntityComponentField::QueryOneShotEntities

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 177 · function

```
void FMovieSceneEntityComponentField::QueryOneShotEntities(const TRange<FFrameNumber> & QueryRange,FMovieSceneEvaluationFieldEntitySet & OutEntities) const
```

AST · строки 177–192

```
179 Объявляет — FMovieSceneEvaluationTreeRangeIterator Iterator = OneShotEntityTree.SerializedData.IterateFromLowerBound(QueryRange.GetLowerBound());
180 Вызывает check(Iterator)
182 Цикл — for ( ; Iterator && QueryRange.Overlaps(Iterator.Range()); ++Iterator )
184   Перебор — for (FMovieSceneEvaluationFieldEntityTree::FEntityAndMetaDataIndex Pair : OneShotEntityTree.SerializedData.GetAllData(Iterator.Node()))
186     Вызывает OutEntities.Add(FMovieSceneEvaluationFieldEntityQuery{ GetEntity(Pair.EntityIndex), Pair.MetaDataIndex, })
```

<a id="sym-1468712"></a>

## FMovieSceneEvaluationField::GetSegmentFromTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 194 · function

```
int32 FMovieSceneEvaluationField::GetSegmentFromTime(FFrameNumber Time) const
```

AST · строки 194–207

```
198 Цикл — for (int32 Index = 0; Index < Ranges.Num(); ++Index)
200   Если (Ranges[Index].Value.Contains(Time))
202     Возвращает Index
206 Возвращает INDEX_NONE
```

<a id="sym-1468713"></a>

## FMovieSceneEvaluationField::OverlapRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 209 · function

```
TRange<int32> FMovieSceneEvaluationField::OverlapRange(const TRange<FFrameNumber> & Range) const
```

AST · строки 209–246

```
211 Если (Ranges.Num() == 0)
213   Возвращает TRange<int32>::Empty()
216 Объявляет — TArrayView<const FMovieSceneFrameRange> RangesToSearch(Ranges);
219 Объявляет — int32 StartIndex = Algo::UpperBoundBy(RangesToSearch, Range.GetLowerBound(), &FMovieSceneFrameRange::GetLowerBound, MovieSceneHelpers::SortLowerBounds);
222 Если (StartIndex > 0 && RangesToSearch[StartIndex-1].Value.Overlaps(Range))
224   Записывает в StartIndex значение StartIndex - 1
227 Если (StartIndex == RangesToSearch.Num())
229   Возвращает TRange<int32>::Empty()
234 Записывает в RangesToSearch значение RangesToSearch.Slice(StartIndex, RangesToSearch.Num() - StartIndex)
237 Объявляет — int32 Length = Range.GetUpperBound().IsOpen() ? RangesToSearch.Num() : Algo::UpperBoundBy(RangesToSearch, Range.GetUpperBound(), &FMovieSceneFrameRange::GetUpperBound, MovieSceneHelpers::SortUpperBounds);
240 Если (Length < RangesToSearch.Num() && RangesToSearch[Length].Value.Overlaps(Range))
242   Записывает в Length значение Length + 1
245 Возвращает Length > 0 ? TRange<int32>(StartIndex, StartIndex + Length) : TRange<int32>::Empty()
```

<a id="sym-1468714"></a>

## FMovieSceneEvaluationField::Invalidate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 248 · function

```
void FMovieSceneEvaluationField::Invalidate(const TRange<FFrameNumber> & Range)
```

AST · строки 248–261

```
250 Объявляет — TRange<int32> OverlappingRange = OverlapRange(Range);
251 Если (!OverlappingRange.IsEmpty())
253   Вызывает Ranges.RemoveAt(OverlappingRange.GetLowerBoundValue(), OverlappingRange.Size<int32>(), EAllowShrinking::No)
254   Вызывает Groups.RemoveAt(OverlappingRange.GetLowerBoundValue(), OverlappingRange.Size<int32>(), EAllowShrinking::No)
255   Вызывает MetaData.RemoveAt(OverlappingRange.GetLowerBoundValue(), OverlappingRange.Size<int32>(), EAllowShrinking::No)
257   Ветка препроцессора — #if WITH_EDITORONLY_DATA
258     Записывает в Signature значение FGuid::NewGuid()
```

<a id="sym-1468715"></a>

## FMovieSceneEvaluationField::Insert

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 263 · function

```
int32 FMovieSceneEvaluationField::Insert(const TRange<FFrameNumber> & InRange,FMovieSceneEvaluationGroup && InGroup,FMovieSceneEvaluationMetaData && InMetaData)
```

AST · строки 263–285

```
265 Объявляет — const int32 InsertIndex = Algo::UpperBoundBy(Ranges, InRange.GetLowerBound(), &FMovieSceneFrameRange::GetLowerBound, MovieSceneHelpers::SortLowerBounds);
267 Объявляет — const bool bOverlapping = (Ranges.IsValidIndex(InsertIndex ) && Ranges[InsertIndex ].Value.Overlaps(InRange)) || (Ranges.IsValidIndex(InsertIndex-1) && Ranges[InsertIndex-1].Value.Overlaps(InRange));
271 Если (!ensureAlwaysMsgf(!bOverlapping, TEXT("Attempting to insert an overlapping range into the evaluation field.")))
273   Возвращает INDEX_NONE
276 Вызывает Ranges.Insert(InRange, InsertIndex)
277 Вызывает MetaData.Insert(MoveTemp(InMetaData), InsertIndex)
278 Вызывает Groups.Insert(MoveTemp(InGroup), InsertIndex)
280 Ветка препроцессора — #if WITH_EDITORONLY_DATA
281   Записывает в Signature значение FGuid::NewGuid()
284 Возвращает InsertIndex
```

<a id="sym-1468716"></a>

## FMovieSceneEvaluationField::Add

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 287 · function

```
void FMovieSceneEvaluationField::Add(const TRange<FFrameNumber> & InRange,FMovieSceneEvaluationGroup && InGroup,FMovieSceneEvaluationMetaData && InMetaData)
```

AST · строки 287–299

```
289 Если (ensureAlwaysMsgf(!Ranges.Num() || !Ranges.Last().Value.Overlaps(InRange), TEXT("Attempting to add overlapping ranges to sequence evaluation field.")))
291   Вызывает Ranges.Add(InRange)
292   Вызывает MetaData.Add(MoveTemp(InMetaData))
293   Вызывает Groups.Add(MoveTemp(InGroup))
295   Ветка препроцессора — #if WITH_EDITORONLY_DATA
296     Записывает в Signature значение FGuid::NewGuid()
```

<a id="sym-1468717"></a>

## FMovieSceneEvaluationMetaData::DiffSequences

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 301 · function

```
void FMovieSceneEvaluationMetaData::DiffSequences(const FMovieSceneEvaluationMetaData & LastFrame,TArray<FMovieSceneSequenceID> * NewSequences,TArray<FMovieSceneSequenceID> * ExpiredSequences) const
```

AST · строки 301–361

```
304 Объявляет — auto ThisFrameIDs = ActiveSequences.CreateConstIterator();
305 Объявляет — auto LastFrameIDs = LastFrame.ActiveSequences.CreateConstIterator();
308 Цикл с условием — while (ThisFrameIDs && LastFrameIDs)
310   Объявляет — FMovieSceneSequenceID ThisID = *ThisFrameIDs;
311   Объявляет — FMovieSceneSequenceID LastID = *LastFrameIDs;
314   Если (ThisID == LastID)
316     Операция — ++ThisFrameIDs
317     Операция — ++LastFrameIDs
318     Переходит к следующей итерации — continue;
321   Если (LastID < ThisID)
324     Если (ExpiredSequences)
326       Вызывает ExpiredSequences->Add(LastID)
328     Операция — ++LastFrameIDs
330   Иначе
333     Если (NewSequences)
335       Вызывает NewSequences->Add(ThisID)
338     Операция — ++ThisFrameIDs
343 Если (ExpiredSequences)
345   Цикл с условием — while (LastFrameIDs)
347     Вызывает ExpiredSequences->Add(*LastFrameIDs)
348     Операция — ++LastFrameIDs
353 Если (NewSequences)
355   Цикл с условием — while (ThisFrameIDs)
357     Вызывает NewSequences->Add(*ThisFrameIDs)
358     Операция — ++ThisFrameIDs
```

<a id="sym-1468718"></a>

## FMovieSceneEvaluationMetaData::DiffEntities

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationField.cpp, строка 363 · function

```
void FMovieSceneEvaluationMetaData::DiffEntities(const FMovieSceneEvaluationMetaData & LastFrame,TArray<FMovieSceneOrderedEvaluationKey> * NewKeys,TArray<FMovieSceneOrderedEvaluationKey> * ExpiredKeys) const
```

AST · строки 363–427

```
366 Объявляет — auto ThisFrameKeys = ActiveEntities.CreateConstIterator();
367 Объявляет — auto LastFrameKeys = LastFrame.ActiveEntities.CreateConstIterator();
370 Цикл с условием — while (ThisFrameKeys && LastFrameKeys)
372   Объявляет — FMovieSceneOrderedEvaluationKey ThisKey = *ThisFrameKeys;
373   Объявляет — FMovieSceneOrderedEvaluationKey LastKey = *LastFrameKeys;
376   Если (ThisKey.Key == LastKey.Key)
378     Операция — ++ThisFrameKeys
379     Операция — ++LastFrameKeys
380     Переходит к следующей итерации — continue;
383   Если (LastKey.Key < ThisKey.Key)
386     Если (ExpiredKeys)
388       Вызывает ExpiredKeys->Add(LastKey)
390     Операция — ++LastFrameKeys
392   Иначе
395     Если (NewKeys)
397       Вызывает NewKeys->Add(ThisKey)
400     Операция — ++ThisFrameKeys
405 Если (ExpiredKeys)
407   Цикл с условием — while (LastFrameKeys)
409     Вызывает ExpiredKeys->Add(*LastFrameKeys)
410     Операция — ++LastFrameKeys
413   Вызывает Algo::SortBy(*ExpiredKeys, &FMovieSceneOrderedEvaluationKey::TearDownIndex)
417 Если (NewKeys)
419   Цикл с условием — while (ThisFrameKeys)
421     Вызывает NewKeys->Add(*ThisFrameKeys)
422     Операция — ++ThisFrameKeys
425   Вызывает Algo::SortBy(*NewKeys, &FMovieSceneOrderedEvaluationKey::SetupIndex)
```

<a id="sym-1468719"></a>

## UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 25 · function

```
IObjectBindingNotifyPlaybackCapability UE::MovieScene::UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(IStaticBindingOverridesPlaybackCapability)
```

Возвращает результат BindingOverrides.Find с аргументами InOperand. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–30

```
29 Возвращает BindingOverrides.Find(InOperand)
```

<a id="sym-1468720"></a>

## UE::MovieScene::FStaticBindingOverrides::AddBindingOverride

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 32 · function

```
void UE::MovieScene::FStaticBindingOverrides::AddBindingOverride(const FMovieSceneEvaluationOperand & InOperand,const FMovieSceneEvaluationOperand & InOverrideOperand)
```

Передаёт управление BindingOverrides.Add с аргументами InOperand, InOverrideOperand. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает BindingOverrides.Add(InOperand, InOverrideOperand)
```

<a id="sym-1468721"></a>

## UE::MovieScene::FStaticBindingOverrides::RemoveBindingOverride

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 37 · function

```
void UE::MovieScene::FStaticBindingOverrides::RemoveBindingOverride(const FMovieSceneEvaluationOperand & InOperand)
```

Передаёт управление BindingOverrides.Remove с аргументами InOperand. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает BindingOverrides.Remove(InOperand)
```

<a id="sym-1468722"></a>

## FMovieSceneSharedDataId::Allocate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 44 · function

```
FMovieSceneSharedDataId FMovieSceneSharedDataId::Allocate()
```

AST · строки 44–52

```
46 Объявляет — static uint32 Counter = 0;
48 Объявляет — FMovieSceneSharedDataId Value;
49 Записывает в Value.UniqueId значение ++Counter
50 Вызывает check(Counter != -1)
51 Возвращает Value
```

<a id="sym-1468723"></a>

## FMovieSceneObjectCache::FindBoundObjects

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 54 · function

```
TArrayView<TWeakObjectPtr<>> FMovieSceneObjectCache::FindBoundObjects(const FGuid & InBindingID,TSharedRef<const FSharedPlaybackState> InSharedPlaybackState)
```

AST с фрагментами · строки 54–79

```
56 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_FindBoundObjects)
59 Объявляет — FBoundObjects* Bindings = BoundObjects.Find(InBindingID);
60 Если (Bindings && Bindings->bUpToDate)
62   Возвращает TArrayView<TWeakObjectPtr<>>( Bindings->Objects.GetData(), Bindings->Objects.Num() )
69 Вызывает UpdateBindings(InBindingID, InSharedPlaybackState)
71 Записывает в Bindings значение BoundObjects.Find(InBindingID)
72 Если (Bindings)
74   Возвращает TArrayView<TWeakObjectPtr<>>(Bindings->Objects.GetData(), Bindings->Objects.Num())
78 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-1468724"></a>

## FMovieSceneObjectCache::IterateBoundObjects

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 81 · function

```
TArrayView<const TWeakObjectPtr<>> FMovieSceneObjectCache::IterateBoundObjects(const FGuid & InBindingID) const
```

AST с фрагментами · строки 81–96

```
83 Фрагмент с неоднозначным синтаксисом — MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_IterateBoundObjects) const
85 Объявляет — FBoundObjects* Bindings = BoundObjects.Find(InBindingID);
86 Если (Bindings && Bindings->bUpToDate)
88   Возвращает TArrayView<const TWeakObjectPtr<>>( Bindings->Objects.GetData(), Bindings->Objects.Num() )
95 Возвращает TArrayView<TWeakObjectPtr<>>()
```

<a id="sym-1468725"></a>

## FMovieSceneObjectCache::FindObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 98 · function

```
FGuid FMovieSceneObjectCache::FindObjectId(UObject & InObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 98–115

```
100 Объявляет — UMovieSceneSequence* Sequence = WeakSequence.Get();
101 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
102 Если (!MovieScene)
104   Возвращает FGuid()
107 Если (!bReentrantUpdate)
111   Вызывает Clear(SharedPlaybackState)
114 Возвращает FindCachedObjectId(InObject, SharedPlaybackState)
```

<a id="sym-1468726"></a>

## FMovieSceneObjectCache::FindCachedObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 117 · function

```
FGuid FMovieSceneObjectCache::FindCachedObjectId(UObject & InObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 117–149

```
119 Объявляет — UMovieSceneSequence* Sequence = WeakSequence.Get();
120 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
121 Если (!MovieScene)
123   Возвращает FGuid()
126 Объявляет — TWeakObjectPtr<> ObjectToFind(&InObject);
129 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
131   Объявляет — FGuid ThisGuid = MovieScene->GetPossessable(Index).GetGuid();
132   Если (FindBoundObjects(ThisGuid, SharedPlaybackState).Contains(ObjectToFind))
134     Возвращает ThisGuid
139 Цикл — for (int32 Index = 0; Index < MovieScene->GetSpawnableCount(); ++Index)
141   Объявляет — FGuid ThisGuid = MovieScene->GetSpawnable(Index).GetGuid();
142   Если (FindBoundObjects(ThisGuid, SharedPlaybackState).Contains(ObjectToFind))
144     Возвращает ThisGuid
148 Возвращает FGuid()
```

<a id="sym-1468727"></a>

## FMovieSceneObjectCache::FilterObjectBindings

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 151 · function

```
void FMovieSceneObjectCache::FilterObjectBindings(UObject * PredicateObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

AST · строки 151–191

```
153 Вызывает check(OutBindings)
155 Объявляет — TArray<FGuid, TInlineAllocator<8>> OutOfDateBindings;
156 Перебор — for (const TTuple<FGuid, FBoundObjects>& Pair : BoundObjects)
158   Если (Pair.Value.bUpToDate)
160     Перебор — for (TWeakObjectPtr<> WeakObject : Pair.Value.Objects)
162       Объявляет — UObject* Object = WeakObject.Get();
163       Если (Object && Object == PredicateObject)
165         Вызывает OutBindings->Add(UE::MovieScene::FFixedObjectBindingID(Pair.Key, SequenceID))
166         Выходит из ближайшего цикла или switch — break;
170   Иначе
172     Вызывает OutOfDateBindings.Add(Pair.Key)
176 Перебор — for (const FGuid& DirtyBinding : OutOfDateBindings)
178   Вызывает UpdateBindings(DirtyBinding, SharedPlaybackState)
180   Объявляет — const FBoundObjects& Bindings = BoundObjects.FindChecked(DirtyBinding);
181   Перебор — for (TWeakObjectPtr<> WeakObject : Bindings.Objects)
183     Объявляет — UObject* Object = WeakObject.Get();
184     Если (Object && Object == PredicateObject)
186       Вызывает OutBindings->Add(UE::MovieScene::FFixedObjectBindingID(DirtyBinding, SequenceID))
187       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468728"></a>

## FMovieSceneObjectCache::InvalidateExpiredObjects

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 193 · function

```
void FMovieSceneObjectCache::InvalidateExpiredObjects()
```

AST · строки 193–224

```
195 Перебор — for (auto& Pair : BoundObjects)
197   Если (!Pair.Value.bUpToDate)
199     Переходит к следующей итерации — continue;
202   Перебор — for (TWeakObjectPtr<>& Ptr : Pair.Value.Objects)
204     Если (!Ptr.Get())
206       Вызывает InvalidateInternal(Pair.Key)
207       Выходит из ближайшего цикла или switch — break;
212 Если (UMovieSceneSequence* Sequence = WeakSequence.Get())
214   Объявляет — TArray<FGuid> InvalidObjectIDs;
215   Вызывает Sequence->GatherExpiredObjects(*this, InvalidObjectIDs)
217   Перебор — for (const FGuid& ObjectID : InvalidObjectIDs)
219     Вызывает InvalidateInternal(ObjectID)
223 Вызывает UpdateSerialNumber()
```

<a id="sym-1468729"></a>

## FMovieSceneObjectCache::InvalidateIfValid

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 226 · function

```
void FMovieSceneObjectCache::InvalidateIfValid(const FGuid & InGuid)
```

AST · строки 226–233

```
228 Объявляет — const bool bInvalidated = InvalidateIfValidInternal(InGuid);
229 Если (bInvalidated)
231   Вызывает UpdateSerialNumber()
```

<a id="sym-1468730"></a>

## FMovieSceneObjectCache::GetBindingActivation

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 235 · function

```
bool FMovieSceneObjectCache::GetBindingActivation(const FGuid & InGuid) const
```

AST · строки 235–238

```
237 Возвращает !InactiveBindingIds.Contains(InGuid)
```

<a id="sym-1468731"></a>

## FMovieSceneObjectCache::SetBindingActivation

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 240 · function

```
void FMovieSceneObjectCache::SetBindingActivation(const FGuid & InGuid,bool bActive)
```

AST · строки 240–251

```
242 Если (bActive)
244   Вызывает InactiveBindingIds.Remove(InGuid)
246 Иначе
248   Вызывает InactiveBindingIds.Add(InGuid)
250 Вызывает InvalidateInternal(InGuid)
```

<a id="sym-1468732"></a>

## FMovieSceneObjectCache::InvalidateIfValidInternal

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 253 · function

```
bool FMovieSceneObjectCache::InvalidateIfValidInternal(const FGuid & InGuid)
```

AST · строки 253–277

```
256 Объявляет — FBoundObjects* Cache = BoundObjects.Find(InGuid);
258 Если (Cache && Cache->bUpToDate == true)
260   Записывает в Cache->bUpToDate значение false
262   Объявляет — auto* Children = ChildBindings.Find(InGuid);
263   Если (Children)
265     Перебор — for (const FGuid& Child : *Children)
267       Вызывает InvalidateIfValidInternal(Child)
271   Вызывает OnBindingInvalidated.Broadcast(InGuid)
273   Возвращает true
276 Возвращает false
```

<a id="sym-1468733"></a>

## FMovieSceneObjectCache::Invalidate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 279 · function

```
void FMovieSceneObjectCache::Invalidate(const FGuid & InGuid)
```

AST · строки 279–283

```
281 Вызывает InvalidateInternal(InGuid)
282 Вызывает UpdateSerialNumber()
```

<a id="sym-1468734"></a>

## FMovieSceneObjectCache::Invalidate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 285 · function

```
void FMovieSceneObjectCache::Invalidate(const FGuid & InGuid,FMovieSceneSequenceIDRef InSequenceID)
```

AST · строки 285–303

```
287 Если (InSequenceID == SequenceID)
289   Вызывает Invalidate(InGuid)
291 Иначе
293   Объявляет — FMovieSceneObjectBindingID BindingID(UE::MovieScene::FFixedObjectBindingID(InGuid, InSequenceID));
294   Если (FGuidArray* ReferencedGuids = ReverseMappedBindings.Find(BindingID))
296     Перебор — for (FGuid ReferencedGuid : *ReferencedGuids)
298       Вызывает Invalidate(ReferencedGuid)
300     Вызывает ReverseMappedBindings.Remove(BindingID)
```

<a id="sym-1468735"></a>

## FMovieSceneObjectCache::InvalidateInternal

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 305 · function

```
bool FMovieSceneObjectCache::InvalidateInternal(const FGuid & InGuid)
```

AST · строки 305–328

```
308 Объявляет — FBoundObjects* Cache = BoundObjects.Find(InGuid);
309 Если (Cache)
311   Записывает в Cache->bUpToDate значение false
313   Объявляет — auto* Children = ChildBindings.Find(InGuid);
314   Если (Children)
316     Перебор — for (const FGuid& Child : *Children)
318       Вызывает InvalidateInternal(Child)
325 Вызывает OnBindingInvalidated.Broadcast(InGuid)
327 Возвращает true
```

<a id="sym-1468736"></a>

## FMovieSceneObjectCache::Clear

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 330 · function

```
void FMovieSceneObjectCache::Clear(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 330–345

```
332 Объявляет — using namespace UE::MovieScene;
334 Вызывает BoundObjects.Reset()
335 Вызывает ChildBindings.Reset()
336 Вызывает ReverseMappedBindings.Reset()
338 Вызывает UpdateSerialNumber()
340 Если (IObjectBindingNotifyPlaybackCapability* Notify = SharedPlaybackState->FindCapability<IObjectBindingNotifyPlaybackCapability>())
342   Вызывает Notify->NotifyBindingsChanged()
344 Вызывает OnBindingInvalidated.Broadcast(FGuid())
```

<a id="sym-1468737"></a>

## FMovieSceneObjectCache::SetSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 348 · function

```
void FMovieSceneObjectCache::SetSequence(UMovieSceneSequence & InSequence,FMovieSceneSequenceIDRef InSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 348–357

```
350 Если (WeakSequence != &InSequence)
352   Вызывает Clear(SharedPlaybackState)
355 Записывает в WeakSequence значение &InSequence
356 Записывает в SequenceID значение InSequenceID
```

<a id="sym-1468738"></a>

## FMovieSceneObjectCache::UpdateBindings

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 359 · function

```
void FMovieSceneObjectCache::UpdateBindings(const FGuid & InGuid,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 359–573

```
361 Объявляет — using namespace UE::MovieScene;
363 Объявляет — TGuardValue<bool> ReentrancyGuard(bReentrantUpdate, true);
366 Объявляет — FBoundObjects* Bindings = &BoundObjects.FindOrAdd(InGuid);
367 Вызывает Bindings->Objects.Reset()
370 Вызывает UpdateSerialNumber()
372 Если (auto* Children = ChildBindings.Find(InGuid))
374   Перебор — for (const FGuid& Child : *Children)
376     Вызывает InvalidateIfValidInternal(Child)
381 Объявляет — UMovieSceneSequence* Sequence = WeakSequence.Get();
382 Если (!Sequence)
384   Завершает вызов без значения
388 Если (InactiveBindingIds.Contains(InGuid))
390   Завершает вызов без значения
396 Объявляет — const FMovieSceneEvaluationOperand Operand(SequenceID, InGuid);
397 Объявляет — FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>();
398 Объявляет — IStaticBindingOverridesPlaybackCapability* StaticOverrides = SharedPlaybackState->FindCapability<IStaticBindingOverridesPlaybackCapability>();
400 Если (const FMovieSceneEvaluationOperand* OverrideOperand = StaticOverrides ? StaticOverrides->GetBindingOverride(Operand) : nullptr)
402   Объявляет — const TArrayView<TWeakObjectPtr<>> OverrideBoundObjects = State->FindBoundObjects(*OverrideOperand, SharedPlaybackState);
403   Вызывает Bindings->Objects.Append(OverrideBoundObjects.GetData(), OverrideBoundObjects.Num())
405 Иначе
407   Объявляет — const bool bUseParentsAsContext = Sequence->AreParentContextsSignificant();
409   Объявляет — UObject* Context = SharedPlaybackState->GetPlaybackContext();
410   Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
412   Объявляет — const FMovieScenePossessable* Possessable = Sequence->GetMovieScene()->FindPossessable(InGuid);
413   Если (Possessable)
415     Объявляет — UObject* ResolutionContext = Context;
418     Если (Possessable->GetParent().IsValid())
420       Объявляет — TArrayView<TWeakObjectPtr<>> ParentBoundObjects = FindBoundObjects(Possessable->GetParent(), SharedPlaybackState);
422       Вызывает ChildBindings.FindOrAdd(Possessable->GetParent()).AddUnique(InGuid)
425       Записывает в Bindings значение BoundObjects.Find(InGuid)
426       Перебор — for (TWeakObjectPtr<> Parent : ParentBoundObjects)
428         Если (bUseParentsAsContext)
430           Записывает в ResolutionContext значение Parent.Get()
431           Если (!ResolutionContext)
433             Переходит к следующей итерации — continue;
437         Объявляет — TArray<UObject*, TInlineAllocator<1>> FoundObjects;
439         Если (Possessable->GetSpawnableObjectBindingID().IsValid())
441           Перебор — for (TWeakObjectPtr<> BoundObject : Possessable->GetSpawnableObjectBindingID().ResolveBoundObjects(SequenceID, SharedPlaybackState))
443             Если (BoundObject.IsValid())
445               Вызывает FoundObjects.Add(BoundObject.Get())
449         Иначе
451           Объявляет — UE::UniversalObjectLocator::FResolveParams ResolveParams(ResolutionContext);
452           Если (Player)
454             Вызывает Player->ResolveBoundObjects(ResolveParams, InGuid, SequenceID, *Sequence, FoundObjects)
456           Иначе
458             Вызывает Sequence->LocateBoundObjects(InGuid, ResolveParams, SharedPlaybackState, FoundObjects)
462         Записывает в Bindings значение BoundObjects.Find(InGuid)
463         Перебор — for (UObject* Object : FoundObjects)
465           Вызывает Bindings->Objects.Add(Object)
469     Иначе
471       Объявляет — TArray<UObject*, TInlineAllocator<1>> FoundObjects;
473       Если (Possessable->GetSpawnableObjectBindingID().IsValid())
477         Объявляет — FMovieSceneObjectBindingID SpawnableFixedBindingID = Possessable->GetSpawnableObjectBindingID().ResolveToFixed(SequenceID, SharedPlaybackState);
478         Вызывает ReverseMappedBindings.FindOrAdd(SpawnableFixedBindingID).AddUnique(InGuid)
479         Перебор — for (TWeakObjectPtr<> BoundObject : Possessable->GetSpawnableObjectBindingID().ResolveBoundObjects(SequenceID, SharedPlaybackState))
481           Если (BoundObject.IsValid())
483             Вызывает FoundObjects.Add(BoundObject.Get())
487       Иначе
489         Объявляет — UE::UniversalObjectLocator::FResolveParams ResolveParams(ResolutionContext);
490         Если (Player)
492           Вызывает Player->ResolveBoundObjects(ResolveParams, InGuid, SequenceID, *Sequence, FoundObjects)
494         Иначе
496           Вызывает Sequence->LocateBoundObjects(InGuid, ResolveParams, SharedPlaybackState, FoundObjects)
500       Записывает в Bindings значение BoundObjects.Find(InGuid)
501       Перебор — for (UObject* Object : FoundObjects)
503         Вызывает Bindings->Objects.Add(Object)
507   Иначе
510     Объявляет — bool bUseDefault = true;
513     Объявляет — const IMovieScenePlaybackClient* DynamicOverrides = SharedPlaybackState->FindCapability<IMovieScenePlaybackClient>();
514     Если (DynamicOverrides)
516       Объявляет — TArray<UObject*, TInlineAllocator<1>> FoundObjects;
517       Записывает в bUseDefault значение DynamicOverrides->RetrieveBindingOverrides(InGuid, SequenceID, FoundObjects)
518       Перебор — for (UObject* Object : FoundObjects)
520         Вызывает Bindings->Objects.Add(Object)
525     Если (bUseDefault)
527       Объявляет — const FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>();
528       Объявляет — UObject* SpawnedObject = SpawnRegister ? SpawnRegister->FindSpawnedObject(InGuid, SequenceID, 0).Get() : nullptr;
529       Если (SpawnedObject)
531         Вызывает Bindings->Objects.Add(SpawnedObject)
537 Объявляет — const int32 NumBoundObjects = Bindings->Objects.Num();
540 Если (NumBoundObjects > 1)
542   Вызывает Algo::Sort(Bindings->Objects, [](const TWeakObjectPtr<>& A, const TWeakObjectPtr<>& B) { return A.Get() < B.Get(); })
543   Объявляет — const int32 EndIndex = Algo::Unique(Bindings->Objects);
544   Если (EndIndex < NumBoundObjects)
546     Объявляет — FText ObjectDisplayName = Sequence->GetMovieScene()->GetObjectDisplayName(InGuid);
547     Вызывает UE_LOGF(LogMovieScene, Warning, "Found %d duplicate object(s) while resolving binding %ls (%ls) in %ls", NumBoundObjects - EndIndex, *ObjectDisplayName.ToString(), *LexToString(InGuid), *Sequence->GetPathName())
551     Вызывает Bindings->Objects.SetNum(EndIndex)
555 Если (NumBoundObjects > 0)
557   Записывает в Bindings->bUpToDate значение true
559   Если (IObjectBindingNotifyPlaybackCapability* Notify = SharedPlaybackState->FindCapability<IObjectBindingNotifyPlaybackCapability>())
561     Вызывает Notify->NotifyBindingUpdate(InGuid, SequenceID, Bindings->Objects)
564   Если (auto* Children = ChildBindings.Find(InGuid))
566     Перебор — for (const FGuid& Child : *Children)
568       Вызывает InvalidateIfValidInternal(Child)
571   Вызывает ChildBindings.Remove(InGuid)
```

<a id="sym-1468739"></a>

## FMovieSceneObjectCache::UpdateBindings::__anon750caebe0102

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 542 · function

```
FMovieSceneObjectCache::UpdateBindings::__anon750caebe0102(const TWeakObjectPtr<>& A, const TWeakObjectPtr<>& B)
```

Лямбда AST · строки 542–542

```
542 Захват лямбды — []
542 Возвращает A.Get() < B.Get()
```

<a id="sym-1468740"></a>

## FMovieSceneObjectCache::UpdateSerialNumber

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 575 · function

```
void FMovieSceneObjectCache::UpdateSerialNumber()
```

AST · строки 575–579

```
578 Операция — ++SerialNumber
```

<a id="sym-1468741"></a>

## FMovieSceneObjectCache::FindBoundObjects

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 581 · function

```
TArrayView<TWeakObjectPtr<>> FMovieSceneObjectCache::FindBoundObjects(const FGuid & InBindingID,IMovieScenePlayer & Player)
```

AST · строки 581–584

```
583 Возвращает FindBoundObjects(InBindingID, Player.GetSharedPlaybackState())
```

<a id="sym-1468742"></a>

## FMovieSceneObjectCache::SetSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 586 · function

```
void FMovieSceneObjectCache::SetSequence(UMovieSceneSequence & InSequence,FMovieSceneSequenceIDRef InSequenceID,IMovieScenePlayer & Player)
```

AST · строки 586–589

```
588 Вызывает SetSequence(InSequence, InSequenceID, Player.GetSharedPlaybackState())
```

<a id="sym-1468743"></a>

## FMovieSceneObjectCache::FindObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 591 · function

```
FGuid FMovieSceneObjectCache::FindObjectId(UObject & InObject,IMovieScenePlayer & Player)
```

AST · строки 591–594

```
593 Возвращает FindObjectId(InObject, Player.GetSharedPlaybackState())
```

<a id="sym-1468744"></a>

## FMovieSceneObjectCache::FindCachedObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 596 · function

```
FGuid FMovieSceneObjectCache::FindCachedObjectId(UObject & InObject,IMovieScenePlayer & Player)
```

AST · строки 596–599

```
598 Возвращает FindCachedObjectId(InObject, Player.GetSharedPlaybackState())
```

<a id="sym-1468745"></a>

## FMovieSceneObjectCache::Clear

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 601 · function

```
void FMovieSceneObjectCache::Clear(IMovieScenePlayer & Player)
```

AST · строки 601–604

```
603 Вызывает Clear(Player.GetSharedPlaybackState())
```

<a id="sym-1468746"></a>

## FMovieSceneObjectCache::FilterObjectBindings

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 606 · function

```
void FMovieSceneObjectCache::FilterObjectBindings(UObject * PredicateObject,IMovieScenePlayer & Player,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

AST · строки 606–609

```
608 Вызывает FilterObjectBindings(PredicateObject, Player.GetSharedPlaybackState(), OutBindings)
```

<a id="sym-1468747"></a>

## UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 611 · function

```
UE_DEFINE_MOVIESCENE_PLAYBACK_CAPABILITY(FMovieSceneEvaluationState)
```

Границы Ctags · строки 611–619

```
615 Перебор — for (auto& Pair : ObjectCaches)
617   Вызывает Pair.Value.ObjectCache.InvalidateExpiredObjects()
```

<a id="sym-1468748"></a>

## FMovieSceneEvaluationState::Invalidate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 621 · function

```
void FMovieSceneEvaluationState::Invalidate(const FGuid & InGuid,FMovieSceneSequenceIDRef SequenceID)
```

AST · строки 621–628

```
624 Перебор — for (auto& Pair : ObjectCaches)
626   Вызывает Pair.Value.ObjectCache.Invalidate(InGuid, SequenceID)
```

<a id="sym-1468749"></a>

## FMovieSceneEvaluationState::GetBindingActivation

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 631 · function

```
bool FMovieSceneEvaluationState::GetBindingActivation(const FGuid & InGuid,FMovieSceneSequenceIDRef InSequenceID) const
```

AST · строки 631–638

```
633 Если (const FMovieSceneObjectCache* Cache = FindObjectCache(InSequenceID))
635   Возвращает Cache->GetBindingActivation(InGuid)
637 Возвращает true
```

<a id="sym-1468750"></a>

## FMovieSceneEvaluationState::SetBindingActivation

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 640 · function

```
void FMovieSceneEvaluationState::SetBindingActivation(const FGuid & InGuid,FMovieSceneSequenceIDRef InSequenceID,bool bActive)
```

AST · строки 640–643

```
642 Вызывает GetObjectCache(InSequenceID).SetBindingActivation(InGuid, bActive)
```

<a id="sym-1468751"></a>

## FMovieSceneEvaluationState::ClearObjectCaches

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 645 · function

```
void FMovieSceneEvaluationState::ClearObjectCaches(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 645–651

```
647 Перебор — for (auto& Pair : ObjectCaches)
649   Вызывает Pair.Value.ObjectCache.Clear(SharedPlaybackState)
```

<a id="sym-1468752"></a>

## FMovieSceneEvaluationState::AssignSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 653 · function

```
void FMovieSceneEvaluationState::AssignSequence(FMovieSceneSequenceIDRef InSequenceID,UMovieSceneSequence & InSequence,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 653–656

```
655 Вызывает GetObjectCache(InSequenceID).SetSequence(InSequence, InSequenceID, SharedPlaybackState)
```

<a id="sym-1468753"></a>

## FMovieSceneEvaluationState::FindSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 658 · function

```
UMovieSceneSequence * FMovieSceneEvaluationState::FindSequence(FMovieSceneSequenceIDRef InSequenceID) const
```

AST · строки 658–662

```
660 Объявляет — const FVersionedObjectCache* Cache = ObjectCaches.Find(InSequenceID);
661 Возвращает Cache ? Cache->ObjectCache.GetSequence() : nullptr
```

<a id="sym-1468754"></a>

## FMovieSceneEvaluationState::FindSequenceId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 664 · function

```
FMovieSceneSequenceID FMovieSceneEvaluationState::FindSequenceId(const UMovieSceneSequence * InSequence) const
```

AST · строки 664–667

```
666 Возвращает FindSequenceId(const_cast<UMovieSceneSequence*>(InSequence))
```

<a id="sym-1468755"></a>

## FMovieSceneEvaluationState::FindSequenceId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 669 · function

```
FMovieSceneSequenceID FMovieSceneEvaluationState::FindSequenceId(UMovieSceneSequence * InSequence) const
```

AST · строки 669–680

```
671 Перебор — for (auto& Pair : ObjectCaches)
673   Если (Pair.Value.ObjectCache.GetSequence() == InSequence)
675     Возвращает Pair.Key
679 Возвращает FMovieSceneSequenceID()
```

<a id="sym-1468756"></a>

## FMovieSceneEvaluationState::FindObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 682 · function

```
FGuid FMovieSceneEvaluationState::FindObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 682–686

```
684 Объявляет — FVersionedObjectCache* Cache = ObjectCaches.Find(InSequenceID);
685 Возвращает Cache ? Cache->ObjectCache.FindObjectId(Object, SharedPlaybackState) : FGuid()
```

<a id="sym-1468757"></a>

## FMovieSceneEvaluationState::FindCachedObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 688 · function

```
FGuid FMovieSceneEvaluationState::FindCachedObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 688–692

```
690 Объявляет — FVersionedObjectCache* Cache = ObjectCaches.Find(InSequenceID);
691 Возвращает Cache ? Cache->ObjectCache.FindCachedObjectId(Object, SharedPlaybackState) : FGuid()
```

<a id="sym-1468758"></a>

## FMovieSceneEvaluationState::FilterObjectBindings

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 694 · function

```
void FMovieSceneEvaluationState::FilterObjectBindings(UObject * PredicateObject,TSharedRef<const FSharedPlaybackState> SharedPlaybackState,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

AST · строки 694–702

```
696 Вызывает check(OutBindings)
698 Перебор — for (TTuple<FMovieSceneSequenceID, FVersionedObjectCache>& Cache : ObjectCaches)
700   Вызывает Cache.Value.ObjectCache.FilterObjectBindings(PredicateObject, SharedPlaybackState, OutBindings)
```

<a id="sym-1468759"></a>

## FMovieSceneEvaluationState::GetSerialNumber

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 704 · function

```
uint32 FMovieSceneEvaluationState::GetSerialNumber()
```

AST · строки 704–719

```
706 Объявляет — bool bUpdateSerial = false;
707 Перебор — for (TTuple<FMovieSceneSequenceID, FVersionedObjectCache>& Cache : ObjectCaches)
709   Объявляет — const uint32 CurrentCacheSerial = Cache.Value.ObjectCache.GetSerialNumber();
710   Записывает в bUpdateSerial значение bUpdateSerial || (CurrentCacheSerial != Cache.Value.LastKnownSerial)
711   Записывает в Cache.Value.LastKnownSerial значение CurrentCacheSerial
713 Если (bUpdateSerial)
716   Операция — ++SerialNumber
718 Возвращает SerialNumber
```

<a id="sym-1468760"></a>

## FMovieSceneEvaluationState::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 721 · function

```
void FMovieSceneEvaluationState::Initialize(TSharedRef<const FSharedPlaybackState> Owner)
```

AST · строки 721–725

```
723 Объявляет — UMovieSceneEntitySystemLinker* Linker = Owner->GetLinker();
724 Вызывает RegisterObjectCacheEvents(Linker, Owner->GetRootInstanceHandle(), MovieSceneSequenceID::Root)
```

<a id="sym-1468761"></a>

## FMovieSceneEvaluationState::OnSubInstanceCreated

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 727 · function

```
void FMovieSceneEvaluationState::OnSubInstanceCreated(TSharedRef<const FSharedPlaybackState> Owner,const UE::MovieScene::FInstanceHandle InstanceHandle)
```

AST · строки 727–732

```
729 Объявляет — UMovieSceneEntitySystemLinker* Linker = Owner->GetLinker();
730 Объявляет — const UE::MovieScene::FSequenceInstance& SubInstance = Linker->GetInstanceRegistry()->GetInstance(InstanceHandle);
731 Вызывает RegisterObjectCacheEvents(Linker, InstanceHandle, SubInstance.GetSequenceID())
```

<a id="sym-1468762"></a>

## FMovieSceneEvaluationState::RegisterObjectCacheEvents

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 734 · function

```
void FMovieSceneEvaluationState::RegisterObjectCacheEvents(UMovieSceneEntitySystemLinker * Linker,const UE::MovieScene::FInstanceHandle & InstanceHandle,const FMovieSceneSequenceID SequenceID)
```

AST · строки 734–740

```
736 Объявляет — FMovieSceneObjectCache& ObjectCache = GetObjectCache(SequenceID);
737 Объявляет — FVersionedObjectCache& VersionedObjectCache = ObjectCaches.FindChecked(SequenceID);
738 Записывает в VersionedObjectCache.OnInvalidateObjectBindingHandle значение ObjectCache.OnBindingInvalidated.AddUObject( Linker, &UMovieSceneEntitySystemLinker::InvalidateObjectBinding, InstanceHandle)
```

<a id="sym-1468763"></a>

## FMovieSceneEvaluationState::AssignSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 742 · function

```
void FMovieSceneEvaluationState::AssignSequence(FMovieSceneSequenceIDRef InSequenceID,UMovieSceneSequence & InSequence,IMovieScenePlayer & Player)
```

AST · строки 742–745

```
744 Вызывает AssignSequence(InSequenceID, InSequence, Player.GetSharedPlaybackState())
```

<a id="sym-1468764"></a>

## FMovieSceneEvaluationState::FindObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 747 · function

```
FGuid FMovieSceneEvaluationState::FindObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,IMovieScenePlayer & Player)
```

AST · строки 747–750

```
749 Возвращает FindObjectId(Object, InSequenceID, Player.GetSharedPlaybackState())
```

<a id="sym-1468765"></a>

## FMovieSceneEvaluationState::FindCachedObjectId

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 752 · function

```
FGuid FMovieSceneEvaluationState::FindCachedObjectId(UObject & Object,FMovieSceneSequenceIDRef InSequenceID,IMovieScenePlayer & Player)
```

AST · строки 752–755

```
754 Возвращает FindCachedObjectId(Object, InSequenceID, Player.GetSharedPlaybackState())
```

<a id="sym-1468766"></a>

## FMovieSceneEvaluationState::FilterObjectBindings

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 757 · function

```
void FMovieSceneEvaluationState::FilterObjectBindings(UObject * PredicateObject,IMovieScenePlayer & Player,TArray<FMovieSceneObjectBindingID> * OutBindings)
```

AST · строки 757–760

```
759 Вызывает FilterObjectBindings(PredicateObject, Player.GetSharedPlaybackState(), OutBindings)
```

<a id="sym-1468767"></a>

## FMovieSceneEvaluationState::ClearObjectCaches

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationState.cpp, строка 762 · function

```
void FMovieSceneEvaluationState::ClearObjectCaches(IMovieScenePlayer & Player)
```

AST · строки 762–765

```
764 Вызывает ClearObjectCaches(Player.GetSharedPlaybackState())
```

<a id="sym-1468768"></a>

## FMovieSceneSubSectionData::FMovieSceneSubSectionData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 9 · function

```
FMovieSceneSubSectionData::FMovieSceneSubSectionData(UMovieSceneSubSection & InSubSection,const FGuid & InObjectBindingId,ESectionEvaluationFlags InFlags)
```

AST · строки 9–11

```
10 Инициализирует — : Section(&InSubSection), ObjectBindingId(InObjectBindingId), Flags(InFlags)
11 Пустое тело функции.
```

<a id="sym-1468769"></a>

## FMovieSceneTemplateGenerationLedger::FindTrackIdentifier

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 13 · function

```
FMovieSceneTrackIdentifier FMovieSceneTemplateGenerationLedger::FindTrackIdentifier(const FGuid & InSignature) const
```

Возвращает результат TrackSignatureToTrackIdentifier.FindRef с аргументами InSignature. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает TrackSignatureToTrackIdentifier.FindRef(InSignature)
```

<a id="sym-1468770"></a>

## FMovieSceneTemplateGenerationLedger::AddTrack

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 18 · function

```
void FMovieSceneTemplateGenerationLedger::AddTrack(const FGuid & InSignature,FMovieSceneTrackIdentifier Identifier)
```

AST · строки 18–22

```
20 Вызывает ensure(!TrackSignatureToTrackIdentifier.Contains(InSignature))
21 Вызывает TrackSignatureToTrackIdentifier.Add(InSignature, Identifier)
```

<a id="sym-1468771"></a>

## FMovieSceneEvaluationTemplate::PostSerialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 25 · function

```
void FMovieSceneEvaluationTemplate::PostSerialize(const FArchive & Ar)
```

AST · строки 25–39

```
27 Если (Ar.IsLoading())
29   Перебор — for (auto& Pair : Tracks)
31     Если (TemplateLedger.LastTrackIdentifier == FMovieSceneTrackIdentifier::Invalid() || TemplateLedger.LastTrackIdentifier.Value < Pair.Key.Value)
34       Записывает в *this значение FMovieSceneEvaluationTemplate()
35       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468772"></a>

## FMovieSceneEvaluationTemplate::AddTrack

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 42 · function

```
FMovieSceneTrackIdentifier FMovieSceneEvaluationTemplate::AddTrack(const FGuid & InSignature,FMovieSceneEvaluationTrack && InTrack)
```

AST · строки 42–51

```
44 Объявляет — FMovieSceneTrackIdentifier NewIdentifier = ++TemplateLedger.LastTrackIdentifier;
46 Вызывает InTrack.SetupOverrides()
47 Вызывает Tracks.Add(NewIdentifier, MoveTemp(InTrack))
48 Вызывает TemplateLedger.AddTrack(InSignature, NewIdentifier)
50 Возвращает NewIdentifier
```

<a id="sym-1468773"></a>

## FMovieSceneEvaluationTemplate::RemoveTrack

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 53 · function

```
void FMovieSceneEvaluationTemplate::RemoveTrack(const FGuid & InSignature)
```

AST · строки 53–69

```
55 Объявляет — FMovieSceneTrackIdentifier TrackIdentifier = TemplateLedger.FindTrackIdentifier(InSignature);
56 Если (TrackIdentifier == FMovieSceneTrackIdentifier::Invalid())
58   Завершает вызов без значения
61 Объявляет — FMovieSceneEvaluationTrack* Track = Tracks.Find(TrackIdentifier);
62 Если (Track)
64   Вызывает StaleTracks.Add(TrackIdentifier, MoveTemp(*Track))
67 Вызывает Tracks.Remove(TrackIdentifier)
68 Вызывает TemplateLedger.TrackSignatureToTrackIdentifier.Remove(InSignature)
```

<a id="sym-1468774"></a>

## FMovieSceneEvaluationTemplate::RemoveStaleData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 71 · function

```
void FMovieSceneEvaluationTemplate::RemoveStaleData(const TSet<FGuid> & ActiveSignatures)
```

AST · строки 71–109

```
74 Объявляет — TArray<FGuid> SignaturesToRemove;
77 Перебор — for (auto& Pair : TemplateLedger.TrackSignatureToTrackIdentifier)
79   Если (!ActiveSignatures.Contains(Pair.Key))
81     Вызывает SignaturesToRemove.Add(Pair.Key)
86 Перебор — for (const FGuid& Signature : SignaturesToRemove)
88   Вызывает RemoveTrack(Signature)
94 Объявляет — TArray<TTuple<FGuid, FMovieSceneFrameRange>> SubSectionsToRemove;
96 Перебор — for (const TTuple<FGuid, FMovieSceneFrameRange>& Pair : TemplateLedger.SubSectionRanges)
98   Если (!ActiveSignatures.Contains(Pair.Key))
100     Вызывает SubSectionsToRemove.Add(Pair)
104 Перебор — for (const TTuple<FGuid, FMovieSceneFrameRange>& Pair : SubSectionsToRemove)
106   Вызывает TemplateLedger.SubSectionRanges.Remove(Pair.Key)
```

<a id="sym-1468775"></a>

## FMovieSceneEvaluationTemplate::GetTracks

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 111 · function

```
const TMap<FMovieSceneTrackIdentifier,FMovieSceneEvaluationTrack> & FMovieSceneEvaluationTemplate::GetTracks() const
```

Границы Ctags · строки 111–114

```
113 Возвращает Tracks
```

<a id="sym-1468776"></a>

## FMovieSceneEvaluationTemplate::GetTracks

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 116 · function

```
TMap<FMovieSceneTrackIdentifier,FMovieSceneEvaluationTrack> & FMovieSceneEvaluationTemplate::GetTracks()
```

Границы Ctags · строки 116–119

```
118 Возвращает Tracks
```

<a id="sym-1468777"></a>

## FMovieSceneEvaluationTemplate::GetStaleTracks

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplate.cpp, строка 121 · function

```
const TMap<FMovieSceneTrackIdentifier,FMovieSceneEvaluationTrack> & FMovieSceneEvaluationTemplate::GetStaleTracks() const
```

Границы Ctags · строки 121–124

```
123 Возвращает StaleTracks
```

<a id="sym-1468778"></a>

## UE::MovieScene::TrackPlaybackClient

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 26 · prototype

```
void UE::MovieScene::TrackPlaybackClient(const TSharedRef<FSharedPlaybackState> & InSharedPlaybackState,IMovieScenePlaybackClient * InClient)
```

[Разбор связанной реализации](symbols-1470.md#sym-1469541)

Комментарий исходника

```
Defined in MovieSceneModule.cpp, which owns the tracker.
```

<a id="sym-1468779"></a>

## FMovieSceneRootEvaluationTemplateInstance::FMovieSceneRootEvaluationTemplateInstance

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 32 · function

```
FMovieSceneRootEvaluationTemplateInstance::FMovieSceneRootEvaluationTemplateInstance()
```

AST · строки 32–39

```
33 Инициализирует — : EntitySystemLinker(nullptr) , bOwnsSharedPlaybackState(false)
36 Ветка препроцессора — #if WITH_EDITOR
37   Записывает в EmulatedNetworkMask значение EMovieSceneServerClientMask::All
```

<a id="sym-1468780"></a>

## FMovieSceneRootEvaluationTemplateInstance::TearDown

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 41 · function

```
void FMovieSceneRootEvaluationTemplateInstance::TearDown()
```

AST · строки 41–64

```
43 Объявляет — using namespace UE::MovieScene;
48 Объявляет — FRootInstanceHandle RootInstanceHandle = SharedPlaybackState ? SharedPlaybackState->GetRootInstanceHandle() : FRootInstanceHandle();
50 Вызывает SharedPlaybackState.Reset()
53 Если (bOwnsSharedPlaybackState && RootInstanceHandle.IsValid() && EntitySystemLinker && IsValidChecked(EntitySystemLinker) && !EntitySystemLinker->IsUnreachable() && !EntitySystemLinker->HasAnyFlags(RF_BeginDestroyed))
60   Вызывает EntitySystemLinker->DestroyInstanceImmediately(RootInstanceHandle)
63 Записывает в EntitySystemLinker значение nullptr
```

<a id="sym-1468781"></a>

## FMovieSceneRootEvaluationTemplateInstance::~FMovieSceneRootEvaluationTemplateInstance

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 66 · function

```
FMovieSceneRootEvaluationTemplateInstance::~FMovieSceneRootEvaluationTemplateInstance()
```

Передаёт управление TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает TearDown()
```

<a id="sym-1468782"></a>

## FMovieSceneRootEvaluationTemplateInstance::ConstructEntityLinker

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 71 · function

```
UMovieSceneEntitySystemLinker * FMovieSceneRootEvaluationTemplateInstance::ConstructEntityLinker(IMovieScenePlayer & Player)
```

AST · строки 71–81

```
73 Объявляет — UMovieSceneEntitySystemLinker* Linker = Player.ConstructEntitySystemLinker();
74 Если (Linker)
76   Возвращает Linker
79 Объявляет — UObject* PlaybackContext = Player.GetPlaybackContext();
80 Возвращает UMovieSceneEntitySystemLinker::FindOrCreateLinker(PlaybackContext, UE::MovieScene::EEntitySystemLinkerRole::Standalone, TEXT("DefaultEntitySystemLinker"))
```

<a id="sym-1468783"></a>

## FMovieSceneRootEvaluationTemplateInstance::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 83 · function

```
void FMovieSceneRootEvaluationTemplateInstance::Initialize(UMovieSceneSequence & InRootSequence,IMovieScenePlayer & Player,UMovieSceneCompiledDataManager * InCompiledDataManager)
```

AST с фрагментами · строки 83–200

```
85 Объявляет — using namespace UE::MovieScene;
87 Объявляет — bool bReinitialize = ( // Initialize if we weren't initialized before and this is our first sequence. !SharedPlaybackState.IsValid() || SharedPlaybackState->GetRootSequence() == nullptr || // Initialize if we lost our linker. EntitySystemLinker == nullptr);
95 Объявляет — const UMovieSceneCompiledDataManager* PreviousCompiledDataManager = SharedPlaybackState ? SharedPlaybackState->GetCompiledDataManager().Get() : nullptr;
97 Если (!InCompiledDataManager)
99   Ветка препроцессора — #if WITH_EDITOR
100     Объявляет — EMovieSceneServerClientMask Mask = EmulatedNetworkMask;
101     Если (Mask == EMovieSceneServerClientMask::All)
103       Объявляет — UObject* PlaybackContext = Player.GetPlaybackContext();
104       Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
106       Если (World)
108         Объявляет — ENetMode NetMode = World->GetNetMode();
109         Если (NetMode == ENetMode::NM_DedicatedServer)
111           Записывает в Mask значение EMovieSceneServerClientMask::Server
113         Иначе
113           Если (NetMode == ENetMode::NM_Client)
115             Записывает в Mask значение EMovieSceneServerClientMask::Client
119     Записывает в InCompiledDataManager значение UMovieSceneCompiledDataManager::GetPrecompiledData(Mask)
120     Ветка препроцессора — #else
121       Записывает в InCompiledDataManager значение UMovieSceneCompiledDataManager::GetPrecompiledData()
124 Обновляет bReinitialize операцией |= с (PreviousCompiledDataManager != InCompiledDataManager)
127 Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> PreviousRunner = SharedPlaybackState ? SharedPlaybackState->GetRunner() : nullptr;
130 Объявляет — UMovieSceneSequence* PreviousRootSequence = SharedPlaybackState ? SharedPlaybackState->GetRootSequence() : nullptr;
132 Обновляет bReinitialize операцией |= с (PreviousRootSequence != &InRootSequence)
134 Если (bReinitialize)
136   Объявляет — FRootInstanceHandle OldRootInstanceHandle = SharedPlaybackState ? SharedPlaybackState->GetRootInstanceHandle() : FRootInstanceHandle();
139   Если (OldRootInstanceHandle.IsValid() && bOwnsSharedPlaybackState)
141     Если (PreviousRunner)
154       Объявляет — auto OnFlushBeforeDestroy = [this]() { SharedPlaybackState.Reset(); };
159       Вызывает PreviousRunner->AbandonAndDestroyInstance( OldRootInstanceHandle, FSimpleDelegate::CreateLambda(OnFlushBeforeDestroy))
163     Иначе
163       Если (EntitySystemLinker)
165         Вызывает EntitySystemLinker->GetInstanceRegistry()->DestroyInstance(OldRootInstanceHandle)
167       Иначе
169         Вызывает ensureMsgf(false, TEXT("Unable to destroy previously allocated sequence instance - this could indicate a memory leak."))
173   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Player.State.PersistentEntityData.Reset();
175   Вызывает Player.State.PersistentSharedData.Reset()
176   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Build a new linker and immediately attach the runner to it, so that we can find both // when initializing the new root instance and shared playback state. EntitySystemLinker = ConstructEntityLinker(Player);
183   Объявляет — FRootInstanceHandle NewRootInstanceHandle;
184   Если (EntitySystemLinker != nullptr && EntitySystemLinker->GetInstanceRegistry())
186     Объявляет — UObject* PlaybackContext = Player.GetPlaybackContext();
187     Объявляет — FInstanceRegistry* InstanceRegistry = EntitySystemLinker->GetInstanceRegistry();
188     Записывает в NewRootInstanceHandle значение InstanceRegistry->AllocateRootInstance(InRootSequence, PlaybackContext, InCompiledDataManager)
189     Записывает в SharedPlaybackState значение InstanceRegistry->GetInstance(NewRootInstanceHandle).GetSharedPlaybackState()
190     Вызывает Player.InitializeRootInstance(SharedPlaybackState.ToSharedRef())
193   Если (NewRootInstanceHandle.IsValid())
195     Вызывает Player.PreAnimatedState.Initialize(EntitySystemLinker, NewRootInstanceHandle)
198   Записывает в bOwnsSharedPlaybackState значение true
```

<a id="sym-1468784"></a>

## FMovieSceneRootEvaluationTemplateInstance::Initialize::__anon1c07f10e0102

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 155 · function

```
FMovieSceneRootEvaluationTemplateInstance::Initialize::__anon1c07f10e0102()
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [this]
156 Вызывает SharedPlaybackState.Reset()
```

<a id="sym-1468785"></a>

## FMovieSceneRootEvaluationTemplateInstance::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 202 · function

```
void FMovieSceneRootEvaluationTemplateInstance::Initialize(TSharedRef<UE::MovieScene::FSharedPlaybackState> InSharedPlaybackState)
```

AST · строки 202–207

```
204 Записывает в EntitySystemLinker значение InSharedPlaybackState->GetLinker()
205 Записывает в SharedPlaybackState значение InSharedPlaybackState
206 Записывает в bOwnsSharedPlaybackState значение false
```

<a id="sym-1468786"></a>

## FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 209 · function

```
void FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking(FMovieSceneContext Context,IMovieScenePlayer & Player)
```

Передаёт управление EvaluateSynchronousBlocking с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает EvaluateSynchronousBlocking(Context)
```

<a id="sym-1468787"></a>

## FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 214 · function

```
void FMovieSceneRootEvaluationTemplateInstance::EvaluateSynchronousBlocking(FMovieSceneContext Context)
```

AST · строки 214–221

```
216 Если (TSharedPtr<FMovieSceneEntitySystemRunner> Runner = GetRunner())
218   Вызывает Runner->QueueUpdate(Context, GetRootInstanceHandle())
219   Вызывает Runner->Flush()
```

<a id="sym-1468788"></a>

## FMovieSceneRootEvaluationTemplateInstance::ResetDirectorInstances

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 223 · function

```
void FMovieSceneRootEvaluationTemplateInstance::ResetDirectorInstances()
```

AST · строки 223–234

```
225 Объявляет — using namespace UE::MovieScene;
227 Если (SharedPlaybackState)
229   Если (FSequenceDirectorPlaybackCapability* Cap = SharedPlaybackState->FindCapability<FSequenceDirectorPlaybackCapability>())
231     Вызывает Cap->ResetDirectorInstances()
```

<a id="sym-1468789"></a>

## FMovieSceneRootEvaluationTemplateInstance::IsValid

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 236 · function

```
bool FMovieSceneRootEvaluationTemplateInstance::IsValid() const
```

AST · строки 236–239

```
238 Возвращает EntitySystemLinker && SharedPlaybackState
```

<a id="sym-1468790"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 241 · function

```
TSharedPtr<UE::MovieScene::FSharedPlaybackState> FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState()
```

AST · строки 241–244

```
243 Возвращает SharedPlaybackState
```

<a id="sym-1468791"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 246 · function

```
TSharedPtr<const UE::MovieScene::FSharedPlaybackState> FMovieSceneRootEvaluationTemplateInstance::GetSharedPlaybackState() const
```

AST · строки 246–249

```
248 Возвращает SharedPlaybackState
```

<a id="sym-1468792"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRootInstanceHandle

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 251 · function

```
UE::MovieScene::FRootInstanceHandle FMovieSceneRootEvaluationTemplateInstance::GetRootInstanceHandle() const
```

AST · строки 251–254

```
253 Возвращает SharedPlaybackState ? SharedPlaybackState->GetRootInstanceHandle() : UE::MovieScene::FRootInstanceHandle()
```

<a id="sym-1468793"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRootSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 256 · function

```
UMovieSceneSequence * FMovieSceneRootEvaluationTemplateInstance::GetRootSequence() const
```

AST · строки 256–265

```
258 Объявляет — using namespace UE::MovieScene;
260 Если (SharedPlaybackState)
262   Возвращает SharedPlaybackState->GetRootSequence()
264 Возвращает nullptr
```

<a id="sym-1468794"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataID

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 267 · function

```
FMovieSceneCompiledDataID FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataID() const
```

AST · строки 267–270

```
269 Возвращает SharedPlaybackState ? SharedPlaybackState->GetRootCompiledDataID() : FMovieSceneCompiledDataID()
```

<a id="sym-1468795"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataManager

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 272 · function

```
UMovieSceneCompiledDataManager * FMovieSceneRootEvaluationTemplateInstance::GetCompiledDataManager() const
```

AST · строки 272–275

```
274 Возвращает SharedPlaybackState ? SharedPlaybackState->GetCompiledDataManager() : nullptr
```

<a id="sym-1468796"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRunner

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 277 · function

```
TSharedPtr<FMovieSceneEntitySystemRunner> FMovieSceneRootEvaluationTemplateInstance::GetRunner() const
```

AST · строки 277–280

```
279 Возвращает SharedPlaybackState ? SharedPlaybackState->GetRunner() : TSharedPtr<FMovieSceneEntitySystemRunner>()
```

<a id="sym-1468797"></a>

## FMovieSceneRootEvaluationTemplateInstance::EnableGlobalPreAnimatedStateCapture

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 282 · function

```
void FMovieSceneRootEvaluationTemplateInstance::EnableGlobalPreAnimatedStateCapture()
```

AST · строки 282–290

```
284 Объявляет — using namespace UE::MovieScene;
286 Если (ensure(SharedPlaybackState))
288   Вызывает SharedPlaybackState->GetPreAnimatedState().EnableGlobalPreAnimatedStateCapture()
```

<a id="sym-1468798"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 292 · function

```
UMovieSceneSequence * FMovieSceneRootEvaluationTemplateInstance::GetSequence(FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 292–295

```
294 Возвращает SharedPlaybackState ? SharedPlaybackState->GetSequence(SequenceID) : nullptr
```

<a id="sym-1468799"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetEntitySystemLinker

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 297 · function

```
UMovieSceneEntitySystemLinker * FMovieSceneRootEvaluationTemplateInstance::GetEntitySystemLinker() const
```

AST · строки 297–300

```
299 Возвращает EntitySystemLinker
```

<a id="sym-1468800"></a>

## FMovieSceneRootEvaluationTemplateInstance::HasEverUpdated

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 302 · function

```
bool FMovieSceneRootEvaluationTemplateInstance::HasEverUpdated() const
```

AST · строки 302–312

```
304 Объявляет — const UE::MovieScene::FRootInstanceHandle RootInstanceHandle = GetRootInstanceHandle();
305 Если (EntitySystemLinker && RootInstanceHandle.IsValid())
307   Объявляет — const UE::MovieScene::FSequenceInstance& SequenceInstance = EntitySystemLinker->GetInstanceRegistry()->GetInstance(RootInstanceHandle);
308   Возвращает SequenceInstance.HasEverUpdated()
311 Возвращает false
```

<a id="sym-1468801"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetHierarchy

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 314 · function

```
const FMovieSceneSequenceHierarchy * FMovieSceneRootEvaluationTemplateInstance::GetHierarchy() const
```

AST · строки 314–317

```
316 Возвращает SharedPlaybackState ? SharedPlaybackState->GetHierarchy() : nullptr
```

<a id="sym-1468802"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetSequenceParentage

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 319 · function

```
void FMovieSceneRootEvaluationTemplateInstance::GetSequenceParentage(const UE::MovieScene::FInstanceHandle InstanceHandle,TArray<UE::MovieScene::FInstanceHandle> & OutParentHandles) const
```

AST · строки 319–359

```
321 Объявляет — using namespace UE::MovieScene;
323 Если (!ensure(EntitySystemLinker))
325   Завершает вызов без значения
329 Объявляет — const FInstanceRegistry* InstanceRegistry = EntitySystemLinker->GetInstanceRegistry();
331 Вызывает check(InstanceHandle.IsValid())
332 Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle);
334 Объявляет — const UE::MovieScene::FRootInstanceHandle RootInstanceHandle = GetRootInstanceHandle();
335 Вызывает checkf(Instance.GetRootInstanceHandle() == RootInstanceHandle, TEXT("The provided instance handle relates to a different root sequence."))
336 Объявляет — const FSequenceInstance& RootInstance = InstanceRegistry->GetInstance(RootInstanceHandle);
339 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = GetHierarchy();
340 Если (!ensure(Hierarchy))
342   Завершает вызов без значения
345 Объявляет — const FMovieSceneSequenceHierarchyNode* HierarchyNode = Hierarchy->FindNode(Instance.GetSequenceID());
346 Цикл с условием — while (HierarchyNode && HierarchyNode->ParentID.IsValid())
348   Если (HierarchyNode->ParentID != MovieSceneSequenceID::Root)
350     Объявляет — const FInstanceHandle ParentHandle = RootInstance.FindSubInstance(HierarchyNode->ParentID);
351     Вызывает OutParentHandles.Add(ParentHandle)
353   Иначе
355     Вызывает OutParentHandles.Add(RootInstanceHandle)
357   Записывает в HierarchyNode значение Hierarchy->FindNode(HierarchyNode->ParentID)
```

<a id="sym-1468803"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetRootInstance

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 361 · function

```
const UE::MovieScene::FSequenceInstance * FMovieSceneRootEvaluationTemplateInstance::GetRootInstance() const
```

AST · строки 361–370

```
363 Объявляет — const UE::MovieScene::FRootInstanceHandle RootInstanceHandle = GetRootInstanceHandle();
364 Если (RootInstanceHandle.IsValid())
366   Объявляет — const UE::MovieScene::FInstanceRegistry* InstanceRegistry = EntitySystemLinker->GetInstanceRegistry();
367   Возвращает &InstanceRegistry->GetInstance(RootInstanceHandle)
369 Возвращает nullptr
```

<a id="sym-1468804"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindInstance

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 372 · function

```
UE::MovieScene::FSequenceInstance * FMovieSceneRootEvaluationTemplateInstance::FindInstance(FMovieSceneSequenceID SequenceID)
```

AST · строки 372–394

```
374 Объявляет — using namespace UE::MovieScene;
376 Объявляет — const UE::MovieScene::FRootInstanceHandle RootInstanceHandle = GetRootInstanceHandle();
377 Если (ensure(EntitySystemLinker && RootInstanceHandle.IsValid()))
379   Объявляет — FSequenceInstance* SequenceInstance = &EntitySystemLinker->GetInstanceRegistry()->MutateInstance(RootInstanceHandle);
381   Если (SequenceID == MovieSceneSequenceID::Root)
383     Возвращает SequenceInstance
386   Объявляет — FInstanceHandle SubHandle = SequenceInstance->FindSubInstance(SequenceID);
387   Если (SubHandle.IsValid())
389     Возвращает &EntitySystemLinker->GetInstanceRegistry()->MutateInstance(SubHandle)
393 Возвращает nullptr
```

<a id="sym-1468805"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindInstance

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 396 · function

```
const UE::MovieScene::FSequenceInstance * FMovieSceneRootEvaluationTemplateInstance::FindInstance(FMovieSceneSequenceID SequenceID) const
```

AST · строки 396–418

```
398 Объявляет — using namespace UE::MovieScene;
400 Объявляет — const UE::MovieScene::FRootInstanceHandle RootInstanceHandle = GetRootInstanceHandle();
401 Если (ensure(EntitySystemLinker && RootInstanceHandle.IsValid()))
403   Объявляет — const FSequenceInstance* SequenceInstance = &EntitySystemLinker->GetInstanceRegistry()->GetInstance(RootInstanceHandle);
405   Если (SequenceID == MovieSceneSequenceID::Root)
407     Возвращает SequenceInstance
410   Объявляет — FInstanceHandle SubHandle = SequenceInstance->FindSubInstance(SequenceID);
411   Если (SubHandle.IsValid())
413     Возвращает &EntitySystemLinker->GetInstanceRegistry()->GetInstance(SubHandle)
417 Возвращает nullptr
```

<a id="sym-1468806"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindEntityFromOwner

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 420 · function

```
UE::MovieScene::FMovieSceneEntityID FMovieSceneRootEvaluationTemplateInstance::FindEntityFromOwner(UObject * Owner,uint32 EntityID,FMovieSceneSequenceID SequenceID) const
```

AST · строки 420–430

```
422 Объявляет — using namespace UE::MovieScene;
424 Если (const FSequenceInstance* SequenceInstance = FindInstance(SequenceID))
426   Возвращает SequenceInstance->FindEntity(Owner, EntityID)
429 Возвращает FMovieSceneEntityID::Invalid()
```

<a id="sym-1468807"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindEntitiesFromOwner

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 432 · function

```
void FMovieSceneRootEvaluationTemplateInstance::FindEntitiesFromOwner(UObject * Owner,FMovieSceneSequenceID SequenceID,TArray<UE::MovieScene::FMovieSceneEntityID> & OutEntityIDs) const
```

AST · строки 432–440

```
434 Объявляет — using namespace UE::MovieScene;
436 Если (const FSequenceInstance* SequenceInstance = FindInstance(SequenceID))
438   Вызывает SequenceInstance->FindEntities(Owner, OutEntityIDs)
```

<a id="sym-1468808"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetOrCreateDirectorInstance

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 442 · function

```
UObject * FMovieSceneRootEvaluationTemplateInstance::GetOrCreateDirectorInstance(FMovieSceneSequenceIDRef SequenceID,IMovieScenePlayer & Player)
```

AST · строки 442–454

```
444 Объявляет — using namespace UE::MovieScene;
446 Если (SharedPlaybackState)
448   Если (FSequenceDirectorPlaybackCapability* Cap = SharedPlaybackState->FindCapability<FSequenceDirectorPlaybackCapability>())
450     Возвращает Cap->GetOrCreateDirectorInstance(SharedPlaybackState.ToSharedRef(), SequenceID)
453 Возвращает nullptr
```

<a id="sym-1468809"></a>

## FMovieSceneRootEvaluationTemplateInstance::PlaybackContextChanged

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 456 · function

```
void FMovieSceneRootEvaluationTemplateInstance::PlaybackContextChanged(IMovieScenePlayer & Player)
```

AST · строки 456–528

```
458 Объявляет — using namespace UE::MovieScene;
460 Если (!ensure(bOwnsSharedPlaybackState))
462   Завершает вызов без значения
466 Объявляет — UMovieSceneSequence* RootSequence = SharedPlaybackState->GetRootSequence();
467 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
469 Объявляет — const bool bGlobalCapture = SharedPlaybackState->GetPreAnimatedState().IsCapturingGlobalPreAnimatedState();
470 Объявляет — const FRootInstanceHandle PreviousRootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
472 Если (PreviousRootInstanceHandle.IsValid() && EntitySystemLinker && IsValidChecked(EntitySystemLinker) && !EntitySystemLinker->IsUnreachable() && !EntitySystemLinker->HasAnyFlags(RF_BeginDestroyed))
478   Вызывает EntitySystemLinker->CleanupInvalidBoundObjects()
482   Если (SharedPlaybackState->HasCapability<IMovieScenePlaybackClient>())
484     Объявляет — IMovieScenePlaybackClient* PlaybackClient = Player.GetPlaybackClient();
485     Вызывает SharedPlaybackState->GetCapabilities().OverwriteCapabilityRaw(PlaybackClient)
489     Вызывает TrackPlaybackClient(SharedPlaybackState.ToSharedRef(), PlaybackClient)
492   Объявляет — TSharedPtr<FMovieSceneEntitySystemRunner> Runner = SharedPlaybackState->GetRunner();
493   Если (Runner)
495     Если (Runner->QueueFinalUpdate(PreviousRootInstanceHandle))
497       Вызывает Runner->Flush()
501   Если (bGlobalCapture)
503     Вызывает Player.RestorePreAnimatedState()
508   Вызывает SharedPlaybackState.Reset()
510   Вызывает EntitySystemLinker->GetInstanceRegistry()->DestroyInstance(PreviousRootInstanceHandle)
513 Записывает в EntitySystemLinker значение ConstructEntityLinker(Player)
515 Объявляет — UObject* PlaybackContext = Player.GetPlaybackContext();
516 Объявляет — FInstanceRegistry* InstanceRegistry = EntitySystemLinker->GetInstanceRegistry();
517 Объявляет — const FRootInstanceHandle RootInstanceHandle = InstanceRegistry->AllocateRootInstance( *RootSequence, PlaybackContext, CompiledDataManager);
519 Объявляет — FSequenceInstance& RootInstance = InstanceRegistry->MutateInstance(RootInstanceHandle);
520 Записывает в SharedPlaybackState значение RootInstance.GetSharedPlaybackState()
521 Вызывает Player.InitializeRootInstance(SharedPlaybackState.ToSharedRef())
523 Вызывает Player.PreAnimatedState.Initialize(EntitySystemLinker, RootInstanceHandle)
524 Если (bGlobalCapture)
526   Вызывает SharedPlaybackState->GetPreAnimatedState().EnableGlobalPreAnimatedStateCapture()
```

<a id="sym-1468810"></a>

## FMovieSceneRootEvaluationTemplateInstance::FindSubData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 530 · function

```
const FMovieSceneSubSequenceData * FMovieSceneRootEvaluationTemplateInstance::FindSubData(FMovieSceneSequenceIDRef SequenceID) const
```

AST · строки 530–537

```
532 Если (const FMovieSceneSequenceHierarchy* Hierarchy = SharedPlaybackState->GetHierarchy())
534   Возвращает Hierarchy->FindSubData(SequenceID)
536 Возвращает nullptr
```

<a id="sym-1468811"></a>

## FMovieSceneRootEvaluationTemplateInstance::CopyActuators

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 539 · function

```
void FMovieSceneRootEvaluationTemplateInstance::CopyActuators(FMovieSceneBlendingAccumulator & Accumulator) const
```

AST · строки 539–551

```
541 Объявляет — using namespace UE::MovieScene;
543 Объявляет — FRootInstanceHandle RootInstanceHandle = SharedPlaybackState->GetRootInstanceHandle();
544 Объявляет — const FSequenceInstance& SequenceInstance = EntitySystemLinker->GetInstanceRegistry()->GetInstance(RootInstanceHandle);
545 Объявляет — const FMovieSceneTrackEvaluator* LegacyEvaluator = SequenceInstance.GetLegacyEvaluator();
547 Если (LegacyEvaluator)
549   Вызывает LegacyEvaluator->CopyActuators(Accumulator)
```

<a id="sym-1468812"></a>

## FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 554 · function

```
void FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask(EMovieSceneServerClientMask InNewMask,IMovieScenePlayer & Player)
```

Передаёт управление SetEmulatedNetworkMask с аргументами InNewMask. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает SetEmulatedNetworkMask(InNewMask)
```

<a id="sym-1468813"></a>

## FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 558 · function

```
void FMovieSceneRootEvaluationTemplateInstance::SetEmulatedNetworkMask(EMovieSceneServerClientMask InNewMask)
```

AST · строки 558–562

```
560 Вызывает check(InNewMask != EMovieSceneServerClientMask::None)
561 Записывает в EmulatedNetworkMask значение InNewMask
```

<a id="sym-1468814"></a>

## FMovieSceneRootEvaluationTemplateInstance::GetEmulatedNetworkMask

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTemplateInstance.cpp, строка 563 · function

```
EMovieSceneServerClientMask FMovieSceneRootEvaluationTemplateInstance::GetEmulatedNetworkMask() const
```

AST · строки 563–566

```
565 Возвращает EmulatedNetworkMask
```

<a id="sym-1468815"></a>

## FGetTrackSegmentBlender::operator ()

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 20 · function

```
FMovieSceneTrackSegmentBlender * FGetTrackSegmentBlender::operator ()(const UMovieSceneTrack * Track,FMovieSceneTrackSegmentBlenderPtr & OutOwnerPtr) const
```

AST · строки 20–32

```
22 Если (Override.IsValid())
24   Возвращает &Override.GetValue()
26 Иначе
26   Если (Track)
28     Записывает в OutOwnerPtr значение Track->GetTrackSegmentBlender()
31 Возвращает OutOwnerPtr.GetPtr()
```

<a id="sym-1468816"></a>

## FScopedOverrideTrackSegmentBlender::FScopedOverrideTrackSegmentBlender

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 40 · function

```
FScopedOverrideTrackSegmentBlender::FScopedOverrideTrackSegmentBlender(FMovieSceneTrackSegmentBlenderPtr && InTrackSegmentBlender)
```

AST · строки 40–44

```
42 Вызывает check(!GetTrackSegmentBlender.Override.IsValid())
43 Записывает в GetTrackSegmentBlender.Override значение MoveTemp(InTrackSegmentBlender)
```

<a id="sym-1468817"></a>

## FScopedOverrideTrackSegmentBlender::~FScopedOverrideTrackSegmentBlender

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 46 · function

```
FScopedOverrideTrackSegmentBlender::~FScopedOverrideTrackSegmentBlender()
```

Передаёт управление GetTrackSegmentBlender.Override.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает GetTrackSegmentBlender.Override.Reset()
```

<a id="sym-1468818"></a>

## GetTrackSegmentBlender

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 53 · function

```
FMovieSceneTrackSegmentBlender * GetTrackSegmentBlender(const UMovieSceneTrack * Track,FMovieSceneTrackSegmentBlenderPtr & OutOwnerPtr)
```

AST · строки 53–60

```
55 Если (Track)
57   Записывает в OutOwnerPtr значение Track->GetTrackSegmentBlender()
59 Возвращает OutOwnerPtr.GetPtr()
```

<a id="sym-1468819"></a>

## FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 65 · function

```
FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack()
```

AST · строки 65–73

```
66 Инициализирует — : EvaluationPriority(1000) , EvaluationMethod(EEvaluationMethod::Static) , SourceTrack(nullptr) , bEvaluateInPreroll(true) , bEvaluateInPostroll(true) , bTearDownPriority(false)
72 Пустое тело функции.
```

<a id="sym-1468820"></a>

## FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 75 · function

```
FMovieSceneEvaluationTrack::FMovieSceneEvaluationTrack(const FGuid & InObjectBindingID)
```

AST · строки 75–84

```
76 Инициализирует — : ObjectBindingID(InObjectBindingID) , EvaluationPriority(1000) , EvaluationMethod(EEvaluationMethod::Static) , SourceTrack(nullptr) , bEvaluateInPreroll(true) , bEvaluateInPostroll(true) , bTearDownPriority(false)
83 Пустое тело функции.
```

<a id="sym-1468821"></a>

## FMovieSceneEvaluationTrack::PostSerialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 86 · function

```
void FMovieSceneEvaluationTrack::PostSerialize(const FArchive & Ar)
```

AST · строки 86–92

```
88 Если (Ar.IsLoading() && !Ar.IsObjectReferenceCollector())
90   Вызывает SetupOverrides()
```

<a id="sym-1468822"></a>

## FMovieSceneEvaluationTrack::DefineAsSingleTemplate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 94 · function

```
void FMovieSceneEvaluationTrack::DefineAsSingleTemplate(FMovieSceneEvalTemplatePtr && InTemplate)
```

AST · строки 94–98

```
96 Вызывает ChildTemplates.Reset(1)
97 Вызывает ChildTemplates.Add(MoveTemp(InTemplate))
```

<a id="sym-1468823"></a>

## FMovieSceneEvaluationTrack::AddChildTemplate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 100 · function

```
int32 FMovieSceneEvaluationTrack::AddChildTemplate(FMovieSceneEvalTemplatePtr && InTemplate)
```

AST · строки 100–103

```
102 Возвращает ChildTemplates.Add(MoveTemp(InTemplate))
```

<a id="sym-1468824"></a>

## FMovieSceneEvaluationTrack::SetupOverrides

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 105 · function

```
void FMovieSceneEvaluationTrack::SetupOverrides()
```

AST · строки 105–119

```
107 Перебор — for (FMovieSceneEvalTemplatePtr& ChildTemplate : ChildTemplates)
109   Если (ChildTemplate.IsValid())
111     Вызывает ChildTemplate->SetupOverrides()
115 Если (TrackTemplate.IsValid())
117   Вызывает TrackTemplate->SetupOverrides()
```

<a id="sym-1468825"></a>

## FMovieSceneEvaluationTrack::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 121 · function

```
void FMovieSceneEvaluationTrack::Initialize(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 121–131

```
123 Если (!TrackTemplate.IsValid() || !TrackTemplate->HasCustomInitialize())
125   Вызывает DefaultInitialize(Children, Operand, Context, PersistentData, Player)
127 Иначе
129   Вызывает TrackTemplate->Initialize(*this, Children, Operand, Context, PersistentData, Player)
```

<a id="sym-1468826"></a>

## FMovieSceneEvaluationTrack::DefaultInitialize

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 133 · function

```
void FMovieSceneEvaluationTrack::DefaultInitialize(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,FMovieSceneContext Context,FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

AST · строки 133–156

```
135 Перебор — for (FMovieSceneFieldEntry_ChildTemplate FieldEntry : Children)
137   Объявляет — const FMovieSceneEvalTemplate* Template = HasChildTemplate(FieldEntry.ChildIndex) ? &GetChildTemplate(FieldEntry.ChildIndex) : nullptr;
138   Если (!Template)
140     Переходит к следующей итерации — continue;
143   Если (Template->RequiresInitialization())
145     Вызывает PersistentData.DeriveSectionKey(FieldEntry.ChildIndex)
146     Вызывает Context.OverrideTime(FieldEntry.ForcedTime)
148     Объявляет — const bool bIsPreRoll = EnumHasAnyFlags(FieldEntry.Flags, ESectionEvaluationFlags::PreRoll);
149     Объявляет — const bool bIsPostRoll = EnumHasAnyFlags(FieldEntry.Flags, ESectionEvaluationFlags::PostRoll);
151     Вызывает Context.ApplySectionPrePostRoll(bIsPreRoll, bIsPostRoll)
153     Вызывает Template->Initialize(Operand, Context, PersistentData, Player)
```

<a id="sym-1468827"></a>

## FMovieSceneEvaluationTrack::Evaluate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 158 · function

```
void FMovieSceneEvaluationTrack::Evaluate(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 158–168

```
160 Если (!TrackTemplate.IsValid() || !TrackTemplate->HasCustomEvaluate())
162   Вызывает DefaultEvaluate(Children, Operand, Context, PersistentData, ExecutionTokens)
164 Иначе
166   Вызывает TrackTemplate->Evaluate(*this, Children, Operand, Context, PersistentData, ExecutionTokens)
```

<a id="sym-1468828"></a>

## FMovieSceneEvaluationTrack::DefaultEvaluate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 170 · function

```
void FMovieSceneEvaluationTrack::DefaultEvaluate(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 170–181

```
172 Выбор ветви — switch (EvaluationMethod)
174   Ветка EEvaluationMethod::Static
175     Вызывает EvaluateStatic(Children, Operand, Context, PersistentData, ExecutionTokens)
176     Выходит из ближайшего цикла или switch — break;
177   Ветка EEvaluationMethod::Swept
178     Вызывает EvaluateSwept(Children, Operand, Context, PersistentData, ExecutionTokens)
179     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1468829"></a>

## FMovieSceneEvaluationTrack::EvaluateStatic

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 183 · function

```
void FMovieSceneEvaluationTrack::EvaluateStatic(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,FMovieSceneContext Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 183–212

```
186 Перебор — for (FMovieSceneFieldEntry_ChildTemplate FieldEntry : Children)
188   Объявляет — const FMovieSceneEvalTemplate* Template = HasChildTemplate(FieldEntry.ChildIndex) ? &GetChildTemplate(FieldEntry.ChildIndex) : nullptr;
189   Если (!Template)
191     Переходит к следующей итерации — continue;
194   Вызывает Context.OverrideTime(FieldEntry.ForcedTime)
196   Объявляет — const bool bIsPreRoll = EnumHasAnyFlags(FieldEntry.Flags, ESectionEvaluationFlags::PreRoll);
197   Объявляет — const bool bIsPostRoll = EnumHasAnyFlags(FieldEntry.Flags, ESectionEvaluationFlags::PostRoll);
199   Вызывает Context.ApplySectionPrePostRoll(bIsPreRoll, bIsPostRoll)
201   Объявляет — EMovieSceneCompletionMode CompletionMode = EnumHasAnyFlags(FieldEntry.Flags, ESectionEvaluationFlags::ForceRestoreState) ? EMovieSceneCompletionMode::RestoreState : EnumHasAnyFlags(FieldEntry.Flags, ESectionEvaluationFlags::ForceKeepState) ? EMovieSceneCompletionMode::KeepState : Template->GetCompletionMode();
206   Вызывает PersistentData.DeriveSectionKey(FieldEntry.ChildIndex)
207   Вызывает ExecutionTokens.SetCurrentScope(FMovieSceneEvaluationScope(PersistentData.GetSectionKey(), CompletionMode))
208   Вызывает ExecutionTokens.SetContext(Context)
210   Вызывает Template->Evaluate(Operand, Context, PersistentData, ExecutionTokens)
```

<a id="sym-1468830"></a>

## FMovieSceneEvaluationTrack::EvaluateSwept

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 214 · function

```
void FMovieSceneEvaluationTrack::EvaluateSwept(TArrayView<const FMovieSceneFieldEntry_ChildTemplate> Children,const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 214–251

```
216 Объявляет — FFrameNumber Time = Context.GetTime().FrameNumber;
217 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : SourceTrack->GetEvaluationField().Entries)
219   Если (!Entry.Range.Contains(Time) || Entry.Flags != ESectionEvaluationFlags::None)
221     Переходит к следующей итерации — continue;
224   Объявляет — auto MatchTemplateToSection = [Section=Entry.Section](const FMovieSceneEvalTemplatePtr& ChildTemplate) { return ChildTemplate.IsValid() && ChildTemplate->GetSourceSection() == Section; };
229   Объявляет — const int32 ChildIndex = ChildTemplates.IndexOfByPredicate(MatchTemplateToSection);
230   Если (ChildIndex != INDEX_NONE)
232     Объявляет — const FMovieSceneEvalTemplate& Template = *ChildTemplates[ChildIndex];
234     Объявляет — EMovieSceneCompletionMode CompletionMode = EnumHasAnyFlags(Entry.Flags, ESectionEvaluationFlags::ForceRestoreState) ? EMovieSceneCompletionMode::RestoreState : EnumHasAnyFlags(Entry.Flags, ESectionEvaluationFlags::ForceKeepState) ? EMovieSceneCompletionMode::KeepState : Template.GetCompletionMode();
239     Вызывает PersistentData.DeriveSectionKey(ChildIndex)
240     Вызывает ExecutionTokens.SetCurrentScope(FMovieSceneEvaluationScope(PersistentData.GetSectionKey(), CompletionMode))
241     Вызывает ExecutionTokens.SetContext(Context)
243     Вызывает Template.EvaluateSwept( Operand, Context, TRange<FFrameNumber>::Intersection(Entry.Range, Context.GetFrameNumberRange()), PersistentData, ExecutionTokens)
```

<a id="sym-1468831"></a>

## FMovieSceneEvaluationTrack::EvaluateSwept::__anone9ca56520102

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 225 · function

```
FMovieSceneEvaluationTrack::EvaluateSwept::__anone9ca56520102(const FMovieSceneEvalTemplatePtr& ChildTemplate)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [Section=Entry.Section]
226 Возвращает ChildTemplate.IsValid() && ChildTemplate->GetSourceSection() == Section
```

<a id="sym-1468832"></a>

## FMovieSceneEvaluationTrack::Interrogate

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 253 · function

```
void FMovieSceneEvaluationTrack::Interrogate(const FMovieSceneContext & Context,FMovieSceneInterrogationData & Container,UObject * BindingOverride) const
```

AST · строки 253–282

```
255 Если (TrackTemplate.IsValid() && TrackTemplate->Interrogate(Context, Container, BindingOverride))
257   Завершает вызов без значения
260 Объявляет — FFrameNumber Time = Context.GetTime().FrameNumber;
261 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : SourceTrack->GetEvaluationField().Entries)
263   Если (!Entry.Range.Contains(Time) || Entry.Flags != ESectionEvaluationFlags::None)
265     Переходит к следующей итерации — continue;
268   Объявляет — auto MatchTemplateToSection = [Section=Entry.Section](const FMovieSceneEvalTemplatePtr& ChildTemplate) { return ChildTemplate.IsValid() && ChildTemplate->GetSourceSection() == Section; };
273   Объявляет — const int32 ChildIndex = ChildTemplates.IndexOfByPredicate(MatchTemplateToSection);
274   Если (ChildIndex != INDEX_NONE)
276     Вызывает ChildTemplates[ChildIndex]->Interrogate(Context, Container, BindingOverride)
281 Вызывает Container.Finalize(Context, BindingOverride)
```

<a id="sym-1468833"></a>

## FMovieSceneEvaluationTrack::Interrogate::__anone9ca56520202

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTrack.cpp, строка 269 · function

```
FMovieSceneEvaluationTrack::Interrogate::__anone9ca56520202(const FMovieSceneEvalTemplatePtr& ChildTemplate)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [Section=Entry.Section]
270 Возвращает ChildTemplate.IsValid() && ChildTemplate->GetSourceSection() == Section
```

<a id="sym-1468834"></a>

## FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 15 · function

```
FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator(const FMovieSceneEvaluationTree & InTree)
```

AST · строки 15–41

```
16 Инициализирует — : CurrentRange(TRange<FFrameNumber>::All()), CurrentNodeHandle(FMovieSceneEvaluationTreeNodeHandle::Root()), Tree(&InTree)
19 Объявляет — const FMovieSceneEvaluationTreeNode* CurrentNode = &Tree->GetRootNode();
20 Объявляет — TArrayView<const FMovieSceneEvaluationTreeNode> Children;
23 Цикл — for(;;)
25   Записывает в Children значение Tree->GetChildren(*CurrentNode)
26   Если (Children.Num() && Children[0].Range.GetLowerBound().IsOpen())
29     Записывает в CurrentNodeHandle значение FMovieSceneEvaluationTreeNodeHandle(CurrentNode->ChildrenID, 0)
30     Записывает в CurrentNode значение &Tree->GetNode(CurrentNodeHandle)
32   Иначе
34     Выходит из ближайшего цикла или switch — break;
39 Объявляет — TRangeBound<FFrameNumber> TrailingBound = Children.Num() ? TRangeBound<FFrameNumber>::FlipInclusion(Children[0].Range.GetLowerBound()) : CurrentNode->Range.GetUpperBound();
40 Записывает в CurrentRange значение TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Open(), TrailingBound)
```

<a id="sym-1468835"></a>

## FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 43 · function

```
FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator(const FMovieSceneEvaluationTree & InTree,TRangeBound<FFrameNumber> StartingBound)
```

AST · строки 43–88

```
44 Инициализирует — : CurrentNodeHandle(FMovieSceneEvaluationTreeNodeHandle::Root()), Tree(&InTree)
46 Объявляет — auto GetLowerBound = [](const FMovieSceneEvaluationTreeNode& In) { return In.Range.GetLowerBound(); };
50 Объявляет — TRange<FFrameNumber> CompareRange(StartingBound, TRangeBound<FFrameNumber>::Open());
52 Цикл — for (;;)
54   Объявляет — const FMovieSceneEvaluationTreeNode& ThisNode = Tree->GetNode(CurrentNodeHandle);
57   Записывает в CurrentRange значение ThisNode.Range
58   Если (!ThisNode.ChildrenID.IsValid())
60     Выходит из ближайшего цикла или switch — break;
63   Объявляет — TArrayView<const FMovieSceneEvaluationTreeNode> Children = Tree->GetChildren(ThisNode);
66   Объявляет — int32 ChildIndex = Algo::LowerBoundBy(Children, StartingBound, GetLowerBound, MovieSceneHelpers::SortLowerBounds);
67   Если (Children.IsValidIndex(ChildIndex) && Children[ChildIndex].Range.GetLowerBound() == StartingBound)
69     Записывает в CurrentNodeHandle значение FMovieSceneEvaluationTreeNodeHandle(ThisNode.ChildrenID, ChildIndex)
71   Иначе
71     Если (Children.IsValidIndex(ChildIndex-1) && Children[ChildIndex-1].Range.Overlaps(CompareRange))
73       Записывает в CurrentNodeHandle значение FMovieSceneEvaluationTreeNodeHandle(ThisNode.ChildrenID, ChildIndex - 1)
75     Иначе
78       Записывает в CurrentRange значение TRange<FFrameNumber>( Children.IsValidIndex(ChildIndex-1) ? TRangeBound<FFrameNumber>::FlipInclusion(Children[ChildIndex-1].Range.GetUpperBound()) : CurrentRange.GetLowerBound(), Children.IsValidIndex(ChildIndex) ? TRangeBound<FFrameNumber>::FlipInclusion(Children[ChildIndex].Range.GetLowerBound()) : CurrentRange.GetUpperBound() )
83       Выходит из ближайшего цикла или switch — break;
87 Вызывает check(CurrentRange.Overlaps(CompareRange))
```

<a id="sym-1468836"></a>

## FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator::__anond25e652d0102

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 46 · function

```
FMovieSceneEvaluationTreeRangeIterator::FMovieSceneEvaluationTreeRangeIterator::__anond25e652d0102(const FMovieSceneEvaluationTreeNode& In)
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — []
47 Возвращает In.Range.GetLowerBound()
```

<a id="sym-1468837"></a>

## FMovieSceneEvaluationTreeRangeIterator::Iter

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 90 · function

```
void FMovieSceneEvaluationTreeRangeIterator::Iter(bool bForwards)
```

AST · строки 90–129

```
92 Если (!CurrentNodeHandle.IsValid())
94   Завершает вызов без значения
97 Объявляет — const FMovieSceneEvaluationTreeNode& CurrentNode = Tree->GetNode(CurrentNodeHandle);
98 Если (GetTrailingBound(bForwards, CurrentNode.Range) == GetTrailingBound(bForwards, CurrentRange))
101   Записывает в CurrentNodeHandle значение CurrentNode.Parent
102   Вызывает Iter(bForwards)
103   Завершает вызов без значения
106 Объявляет — TRangeBound<FFrameNumber> NewLeadingBound = CurrentRange.IsEmpty() ? TRangeBound<FFrameNumber>::Open() : TRangeBound<FFrameNumber>::FlipInclusion(GetTrailingBound(bForwards, CurrentRange));
109 Объявляет — FMovieSceneEvaluationTreeNodeHandle NextChildHandle = FindNextChild(CurrentNodeHandle, NewLeadingBound, bForwards);
110 Цикл с условием — while (NextChildHandle.IsValid() && CompareBound(bForwards, Tree->GetNode(NextChildHandle).Range, NewLeadingBound))
112   Записывает в CurrentNodeHandle значение NextChildHandle
113   Записывает в NextChildHandle значение FindNextChild(CurrentNodeHandle, NewLeadingBound, bForwards)
118 Объявляет — TRangeBound<FFrameNumber> NewTrailingBound = GetTrailingBound(bForwards, Tree->GetNode(CurrentNodeHandle).Range);
119 Если (NextChildHandle.IsValid())
121   Объявляет — const FMovieSceneEvaluationTreeNode& NextChildNode = Tree->GetNode(NextChildHandle);
122   Если (!CompareBound(bForwards, NextChildNode.Range, NewLeadingBound))
124     Записывает в NewTrailingBound значение TRangeBound<FFrameNumber>::FlipInclusion(GetLeadingBound(bForwards, NextChildNode.Range))
128 Записывает в CurrentRange значение TRange<FFrameNumber>(bForwards ? NewLeadingBound : NewTrailingBound, bForwards ? NewTrailingBound : NewLeadingBound)
```

<a id="sym-1468838"></a>

## FMovieSceneEvaluationTreeRangeIterator::FindNextChild

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 131 · function

```
FMovieSceneEvaluationTreeNodeHandle FMovieSceneEvaluationTreeRangeIterator::FindNextChild(FMovieSceneEvaluationTreeNodeHandle ParentNodeHandle,TRangeBound<FFrameNumber> PredicateBound,bool bForwards)
```

AST · строки 131–156

```
133 Объявляет — auto GetLowerBound = [](const FMovieSceneEvaluationTreeNode& In) { return In.Range.GetLowerBound(); };
136 Объявляет — auto GetUpperBound = [](const FMovieSceneEvaluationTreeNode& In) { return In.Range.GetUpperBound(); };
140 Объявляет — const FMovieSceneEvaluationTreeNode& ParentNode = Tree->GetNode(ParentNodeHandle);
141 Объявляет — TArrayView<const FMovieSceneEvaluationTreeNode> Children = Tree->GetChildren(ParentNode);
142 Если (Children.Num())
145   Объявляет — int32 SearchIndex = bForwards ? Algo::LowerBoundBy(Children, PredicateBound, GetLowerBound, MovieSceneHelpers::SortLowerBounds) : Algo::UpperBoundBy(Children, PredicateBound, GetUpperBound, MovieSceneHelpers::SortUpperBounds)-1;
149   Если (Children.IsValidIndex(SearchIndex))
151     Возвращает FMovieSceneEvaluationTreeNodeHandle(ParentNode.ChildrenID, SearchIndex)
155 Возвращает FMovieSceneEvaluationTreeNodeHandle::Invalid()
```

<a id="sym-1468839"></a>

## FMovieSceneEvaluationTreeRangeIterator::FindNextChild::__anond25e652d0202

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 133 · function

```
FMovieSceneEvaluationTreeRangeIterator::FindNextChild::__anond25e652d0202(const FMovieSceneEvaluationTreeNode& In)
```

Лямбда AST · строки 133–135

```
133 Захват лямбды — []
134 Возвращает In.Range.GetLowerBound()
```

<a id="sym-1468840"></a>

## FMovieSceneEvaluationTreeRangeIterator::FindNextChild::__anond25e652d0302

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 136 · function

```
FMovieSceneEvaluationTreeRangeIterator::FindNextChild::__anond25e652d0302(const FMovieSceneEvaluationTreeNode& In)
```

Лямбда AST · строки 136–138

```
136 Захват лямбды — []
137 Возвращает In.Range.GetUpperBound()
```

<a id="sym-1468841"></a>

## FMovieSceneEvaluationTree::GetChildren

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 159 · function

```
TArrayView<const FMovieSceneEvaluationTreeNode> FMovieSceneEvaluationTree::GetChildren(const FMovieSceneEvaluationTreeNode & InNode) const
```

AST · строки 159–162

```
161 Возвращает InNode.ChildrenID.IsValid() ? ChildNodes.Get(InNode.ChildrenID) : TArrayView<const FMovieSceneEvaluationTreeNode>()
```

<a id="sym-1468842"></a>

## FMovieSceneEvaluationTree::GetChildren

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 164 · function

```
TArrayView<FMovieSceneEvaluationTreeNode> FMovieSceneEvaluationTree::GetChildren(const FMovieSceneEvaluationTreeNode & InNode)
```

AST · строки 164–167

```
166 Возвращает InNode.ChildrenID.IsValid() ? ChildNodes.Get(InNode.ChildrenID) : TArrayView<FMovieSceneEvaluationTreeNode>()
```

<a id="sym-1468843"></a>

## FMovieSceneEvaluationTree::IterateFromTime

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 169 · function

```
FMovieSceneEvaluationTreeRangeIterator FMovieSceneEvaluationTree::IterateFromTime(FFrameNumber InTime) const
```

AST · строки 169–172

```
171 Возвращает IterateFromLowerBound(TRangeBound<FFrameNumber>::Inclusive(InTime))
```

<a id="sym-1468844"></a>

## FMovieSceneEvaluationTree::IterateFromLowerBound

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 174 · function

```
FMovieSceneEvaluationTreeRangeIterator FMovieSceneEvaluationTree::IterateFromLowerBound(TRangeBound<FFrameNumber> InStartingLowerBound) const
```

Возвращает результат FMovieSceneEvaluationTreeRangeIterator с аргументами *this, InStartingLowerBound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FMovieSceneEvaluationTreeRangeIterator(*this, InStartingLowerBound)
```

<a id="sym-1468845"></a>

## FMovieSceneEvaluationTree::InsertNewChild

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 179 · function

```
void FMovieSceneEvaluationTree::InsertNewChild(TRange<FFrameNumber> InEffectiveRange,const IMovieSceneEvaluationTreeNodeOperator & InOperator,int32 InsertIndex,FMovieSceneEvaluationTreeNodeHandle InParent)
```

AST · строки 179–206

```
182 Объявляет — FEvaluationTreeEntryHandle ChildID = GetNode(InParent).ChildrenID;
183 Если (!ChildID.IsValid())
186   Записывает в ChildID значение ChildNodes.AllocateEntry(1)
187   Записывает в GetNode(InParent).ChildrenID значение ChildID
189 Иначе
192   Объявляет — TArrayView<FMovieSceneEvaluationTreeNode> ExistingChildren = ChildNodes.Get(ChildID);
193   Цикл — for (int32 Index = InsertIndex; Index < ExistingChildren.Num(); ++Index)
195     Объявляет — FMovieSceneEvaluationTreeNodeHandle FixedUpParentNode(ChildID, Index+1);
196     Перебор — for (FMovieSceneEvaluationTreeNode& GrandChild : GetChildren(ExistingChildren[Index]))
198       Записывает в GrandChild.Parent значение FixedUpParentNode
203 Объявляет — FMovieSceneEvaluationTreeNode NewChildNode(InEffectiveRange, InParent);
204 Вызывает InOperator(NewChildNode)
205 Вызывает ChildNodes.Insert(ChildID, InsertIndex, MoveTemp(NewChildNode))
```

<a id="sym-1468846"></a>

## FMovieSceneEvaluationTree::AddTimeRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 208 · function

```
void FMovieSceneEvaluationTree::AddTimeRange(TRange<FFrameNumber> InTimeRange)
```

AST · строки 208–216

```
210 Операция — struct FNullOp : IMovieSceneEvaluationTreeNodeOperator { virtual void operator()(FMovieSceneEvaluationTreeNode& Node) const {} }
215 Вызывает AddTimeRange(InTimeRange, FNullOp(), FMovieSceneEvaluationTreeNodeHandle::Root(), nullptr)
```

<a id="sym-1468847"></a>

## FMovieSceneEvaluationTree::AddTimeRange::FNullOp::operator ()

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 212 · function

```
void FMovieSceneEvaluationTree::AddTimeRange::FNullOp::operator ()(FMovieSceneEvaluationTreeNode & Node) const
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1468848"></a>

## FMovieSceneEvaluationTree::AddTimeRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTree.cpp, строка 218 · function

```
void FMovieSceneEvaluationTree::AddTimeRange(TRange<FFrameNumber> InTimeRange,const IMovieSceneEvaluationTreeNodeOperator & InOperator,FMovieSceneEvaluationTreeNodeHandle InParent,const TFunctionRef<bool (FMovieSceneEvaluationTreeNodeHandle)> * Predicate)
```

AST · строки 218–291

```
221 Объявляет — FMovieSceneEvaluationTreeNode ThisNode = GetNode(InParent);
222 Если (!ensure(ThisNode.Range.Overlaps(InTimeRange)))
224   Завершает вызов без значения
226 Иначе
226   Если (Predicate && !(*Predicate)(InParent))
228     Завершает вызов без значения
231 Если (InTimeRange.Contains(ThisNode.Range))
235   Вызывает InOperator(GetNode(InParent))
237 Иначе
237   Если (!ThisNode.ChildrenID.IsValid())
240     Объявляет — TRange<FFrameNumber> Intersection = TRange<FFrameNumber>::Intersection(ThisNode.Range, InTimeRange);
241     Вызывает InsertNewChild(Intersection, InOperator, 0, InParent)
243   Иначе
246     Объявляет — TRangeBound<FFrameNumber> LastBound = ThisNode.Range.GetLowerBound();
249     Объявляет — int32 ChildIndex = 0;
250     Цикл с условием — while (ChildIndex < ChildNodes.Get(ThisNode.ChildrenID).Num())
252       Объявляет — FMovieSceneEvaluationTreeNode ChildNode = GetNode(ThisNode.ChildrenID, ChildIndex);
254       Если (!ChildNode.Range.GetLowerBound().IsOpen())
256         Объявляет — TRange<FFrameNumber> PrecedingSpace(LastBound, TRangeBound<FFrameNumber>::FlipInclusion(ChildNode.Range.GetLowerBound()));
257         Объявляет — TRange<FFrameNumber> PrecedingIntersection = TRange<FFrameNumber>::Intersection(PrecedingSpace, InTimeRange);
259         Если (!PrecedingIntersection.IsEmpty())
262           Вызывает InsertNewChild(PrecedingIntersection, InOperator, ChildIndex, InParent)
265           Операция — ChildIndex++
269       Если (ChildNode.Range.Overlaps(InTimeRange))
272         Вызывает AddTimeRange(InTimeRange, InOperator, FMovieSceneEvaluationTreeNodeHandle(ThisNode.ChildrenID, ChildIndex), Predicate)
274       Записывает в LastBound значение TRangeBound<FFrameNumber>::FlipInclusion(ChildNode.Range.GetUpperBound())
275       Операция — ChildIndex++
279     Если (!LastBound.IsOpen())
281       Объявляет — TRange<FFrameNumber> ProceedingSpace(LastBound, ThisNode.Range.GetUpperBound());
282       Объявляет — TRange<FFrameNumber> ProceedingIntersection = TRange<FFrameNumber>::Intersection(ProceedingSpace, InTimeRange);
284       Если (!ProceedingIntersection.IsEmpty())
287         Вызывает InsertNewChild(ProceedingIntersection, InOperator, ChildNodes.Get(ThisNode.ChildrenID).Num(), InParent)
```

<a id="sym-1468849"></a>

## TMovieSceneEvaluationTreeFormatter::DECLARE_DELEGATE_TwoParams

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 20 · prototype

```
TMovieSceneEvaluationTreeFormatter::DECLARE_DELEGATE_TwoParams(FOnFormatData,const DataType &,TStringBuilder<256> &)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFormatData,const DataType &,TStringBuilder<256> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1468850"></a>

## TMovieSceneEvaluationTreeFormatter::TMovieSceneEvaluationTreeFormatter

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 44 · function

```
TMovieSceneEvaluationTreeFormatter::TMovieSceneEvaluationTreeFormatter(const TMovieSceneEvaluationTree<DataType> & InTree)
```

AST · строки 44–46

```
45 Инициализирует — : Tree(InTree)
46 Пустое тело функции.
```

<a id="sym-1468851"></a>

## TMovieSceneEvaluationTreeFormatter::LogTree

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 48 · function

```
void TMovieSceneEvaluationTreeFormatter::LogTree()
```

AST · строки 48–59

```
50 Вызывает LogRows.Reset()
51 Вызывает DataIndices.Reset()
53 Вызывает BuildLogRows(INDEX_NONE, &Tree.RootNode, 0)
54 Вызывает AccumulateWidths()
55 Вызывает AccumulateLeftOffsets()
56 Вызывает OutputLogRows()
58 Вызывает OutputData()
```

<a id="sym-1468852"></a>

## TMovieSceneEvaluationTreeFormatter::BuildLogRows

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 62 · function

```
void TMovieSceneEvaluationTreeFormatter::BuildLogRows(int32 InParentRowItemIndex,const FMovieSceneEvaluationTreeNode * InNode,int32 InDepth)
```

AST · строки 62–82

```
64 Если (LogRows.Num() <= InDepth)
66   Вызывает LogRows.SetNum(InDepth + 1)
68 Объявляет — FLogRow& LogRow = LogRows[InDepth];
70 Объявляет — TArrayView<const DataType> NodeData = Tree.GetDataForSingleNode(*InNode);
71 Объявляет — const int32 NodeWidth = GetItemMinWidth(NodeData.Num());
72 Объявляет — const int32 CurItemIndex = LogRow.Add(FLogRowItem{InParentRowItemIndex, InNode, NodeWidth});
74 Если (InNode->ChildrenID.IsValid())
76   Объявляет — TArrayView<const FMovieSceneEvaluationTreeNode> ChildNodes = Tree.ChildNodes.Get(InNode->ChildrenID);
77   Перебор — for (const FMovieSceneEvaluationTreeNode& ChildNode : ChildNodes)
79     Вызывает BuildLogRows(CurItemIndex, &ChildNode, InDepth + 1)
```

<a id="sym-1468853"></a>

## TMovieSceneEvaluationTreeFormatter::AccumulateWidths

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 84 · function

```
void TMovieSceneEvaluationTreeFormatter::AccumulateWidths()
```

AST · строки 84–119

```
86 Цикл — for (int32 RowIndex = LogRows.Num() - 1; RowIndex >= 0; --RowIndex)
88   Объявляет — FLogRow& LogRow = LogRows[RowIndex];
90   Если (RowIndex > 0)
92     Объявляет — FLogRow& ParentLogRow = LogRows[RowIndex - 1];
94     Перебор — for (FLogRowItem& RowItem : LogRow)
96       Если (RowItem.ChildrenWidthTotal > 0)
98         Записывает в RowItem.Width значение FMath::Max(RowItem.Width, RowItem.ChildrenWidthTotal + ParentItemMargin)
101       Если (ensure(ParentLogRow.IsValidIndex(RowItem.ParentRowItemIndex)))
103         Объявляет — FLogRowItem& ParentRowItem = ParentLogRow[RowItem.ParentRowItemIndex];
104         Обновляет ParentRowItem.ChildrenWidthTotal операцией += с RowItem.Width
108   Иначе
110     Перебор — for (FLogRowItem& RowItem : LogRow)
112       Если (RowItem.ChildrenWidthTotal > 0)
114         Записывает в RowItem.Width значение FMath::Max(RowItem.Width, RowItem.ChildrenWidthTotal + ParentItemMargin)
```

<a id="sym-1468854"></a>

## TMovieSceneEvaluationTreeFormatter::AccumulateLeftOffsets

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 121 · function

```
void TMovieSceneEvaluationTreeFormatter::AccumulateLeftOffsets()
```

AST · строки 121–149

```
123 Цикл — for (int32 RowIndex = 1; RowIndex < LogRows.Num(); ++RowIndex)
125   Объявляет — FLogRow& LogRow = LogRows[RowIndex];
126   Объявляет — FLogRow& ParentLogRow = LogRows[RowIndex - 1];
128   Объявляет — int32 CurParentRowItemIndex = INDEX_NONE;
129   Объявляет — int32 NextLeftOffset = 0;
131   Цикл — for (int32 ItemIndex = 0; ItemIndex < LogRow.Num(); ++ItemIndex)
133     Объявляет — FLogRowItem& RowItem = LogRow[ItemIndex];
134     Если (ensure(ParentLogRow.IsValidIndex(RowItem.ParentRowItemIndex)))
136       Объявляет — FLogRowItem& ParentRowItem = ParentLogRow[RowItem.ParentRowItemIndex];
138       Если (RowItem.ParentRowItemIndex != CurParentRowItemIndex)
140         Записывает в NextLeftOffset значение ParentRowItem.LeftOffset + ParentItemMargin / 2
141         Записывает в CurParentRowItemIndex значение RowItem.ParentRowItemIndex
144       Записывает в RowItem.LeftOffset значение NextLeftOffset
145       Обновляет NextLeftOffset операцией += с RowItem.Width
```

<a id="sym-1468855"></a>

## TMovieSceneEvaluationTreeFormatter::OutputLogRows

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 151 · function

```
void TMovieSceneEvaluationTreeFormatter::OutputLogRows()
```

AST · строки 151–197

```
153 Объявляет — TStringBuilder<1024> Builder;
155 Перебор — for (const FLogRow& LogRow : LogRows)
157   Вызывает Builder.Reset()
159   Перебор — for (const FLogRowItem& RowItem : LogRow)
162     Объявляет — const int32 CurLeftOffset = Builder.Len();
163     Вызывает ensure(RowItem.LeftOffset >= CurLeftOffset)
164     Объявляет — int32 IndentWidth = FMath::Max(0, RowItem.LeftOffset - CurLeftOffset);
165     Цикл — for (int32 Index = 0; Index < IndentWidth; ++Index)
167       Вызывает Builder.Append(TEXT(" "))
171     Объявляет — const FString DataString = LexToStringAllDataIndexes(RowItem.Node);
173     Объявляет — const int32 Padding = FMath::Max(0, RowItem.Width - DataString.Len() - 4);
174     Объявляет — const int32 PaddingLeft = Padding / 2;
175     Объявляет — const int32 PaddingRight = Padding - PaddingLeft;
177     Вызывает Builder.Append(TEXT("["))
178     Цикл — for (int32 Index = 0; Index < PaddingLeft; ++Index)
180       Вызывает Builder.Append(TEXT("="))
182     Вызывает Builder.Append(TEXT(" "))
184     Вызывает Builder.Append(DataString)
186     Вызывает Builder.Append(TEXT(" "))
187     Цикл — for (int32 Index = 0; Index < PaddingLeft; ++Index)
189       Вызывает Builder.Append(TEXT("="))
191     Вызывает Builder.Append(TEXT("]"))
194   Объявляет — FString RowString(Builder.ToString());
195   Вызывает UE_LOGF(LogMovieScene, Log, "%ls", *RowString)
```

<a id="sym-1468856"></a>

## TMovieSceneEvaluationTreeFormatter::OutputData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 199 · function

```
void TMovieSceneEvaluationTreeFormatter::OutputData()
```

AST · строки 199–229

```
201 Если (!DataFormatter.IsBound())
203   Вызывает UE_LOGF(LogMovieScene, Log, "No data formatter provided.")
204   Завершает вызов без значения
207 Объявляет — FMovieSceneEvaluationTreeNode Dummy;
208 Объявляет — TStringBuilder<256> DataStringBuilder;
210 Перебор — for (auto It : DataIndices)
212   Вызывает DataStringBuilder.Reset()
213   Записывает в Dummy.DataID.EntryIndex значение It.Key.template Get<0>()
214   Объявляет — TArrayView<const DataType> DataView = Tree.GetDataForSingleNode(Dummy);
215   Объявляет — const int32 DataIndex = It.Key.template Get<1>();
216   Если (ensure(DataView.IsValidIndex(DataIndex)))
218     Объявляет — const FDataInfo DataInfo = It.Value;
220     Вызывает DataStringBuilder.Appendf(TEXT("%d: "), DataInfo.template Get<0>())
221     Вызывает DataStringBuilder.Appendf(TEXT("%s "), *LexToString(DataInfo.template Get<1>()))
223     Объявляет — const DataType& Data = DataView[DataIndex];
224     Вызывает DataFormatter.Execute(Data, DataStringBuilder)
225     Объявляет — const FString DataString = DataStringBuilder.ToString();
226     Вызывает UE_LOGF(LogMovieScene, Log, "%ls", *DataString)
```

<a id="sym-1468857"></a>

## TMovieSceneEvaluationTreeFormatter::LexToStringAllDataIndexes

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 231 · function

```
FString TMovieSceneEvaluationTreeFormatter::LexToStringAllDataIndexes(const FMovieSceneEvaluationTreeNode * Node)
```

AST · строки 231–253

```
233 Объявляет — TStringBuilder<64> DataBuilder;
234 Объявляет — TArrayView<const DataType> DataView = Tree.GetDataForSingleNode(*Node);
235 Цикл — for (int32 Index = 0; Index < DataView.Num(); ++Index)
237   Если (Index > 0)
239     Вызывает DataBuilder.Append(TEXT(","))
242   Объявляет — const DataType& Data = DataView[Index];
243   Объявляет — const FDataIndex Key(Node->DataID.EntryIndex, Index);
244   Объявляет — const FDataInfo DefaultValue(DataIndices.Num(), Node->Range);
245   Объявляет — const FDataInfo ActualValue = DataIndices.FindOrAdd(Key, DefaultValue);
246   Вызывает DataBuilder.Append(LexToString(ActualValue.template Get<0>()))
248 Если (DataView.Num() == 0)
250   Вызывает DataBuilder.Append(TEXT("nil"))
252 Возвращает DataBuilder.ToString()
```

<a id="sym-1468858"></a>

## TMovieSceneEvaluationTreeFormatter::GetItemMinWidth

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneEvaluationTreeFormatter.h, строка 255 · function

```
int32 TMovieSceneEvaluationTreeFormatter::GetItemMinWidth(int32 NumData)
```

AST · строки 255–273

```
258 Если (NumData > 0)
260   Возвращает NumData + // unit digit FMath::Max(0, NumData - 9) + // tens digit FMath::Max(0, NumData - 99) + // hundred digit (NumData - 1) + // commas 4 + 2
267 Иначе
269   Возвращает 3 + // nil 4 + 2
```

<a id="sym-1468859"></a>

## SortTokens

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneExecutionTokens.cpp, строка 11 · function

```
bool SortTokens(const TInlineValue<IMovieSceneSharedExecutionToken,32> & A,const TInlineValue<IMovieSceneSharedExecutionToken,32> & B)
```

Результат определяет оператор < для левого операнда A->Order и правого операнда B->Order.

AST · строки 11–14

```
13 Возвращает A->Order < B->Order
```

<a id="sym-1468860"></a>

## FMovieSceneExecutionTokens::Apply

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneExecutionTokens.cpp, строка 16 · function

```
void FMovieSceneExecutionTokens::Apply(const FMovieSceneContext & RootContext,IMovieScenePlayer & Player)
```

AST · строки 16–78

```
18 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_ApplyExecutionTokens)
20 Объявляет — FPersistentEvaluationData PersistentDataProxy(Player);
22 Объявляет — TArray<TInlineValue<IMovieSceneSharedExecutionToken, 32>> SortedSharedTokens;
23 Вызывает SortedSharedTokens.Reserve(SharedTokens.Num())
25 Перебор — for (auto& Pair : SharedTokens)
27   Вызывает SortedSharedTokens.Add(MoveTemp(Pair.Value))
30 Вызывает Algo::Sort(SortedSharedTokens, SortTokens)
33 Вызывает PersistentDataProxy.SetSectionKey(FMovieSceneEvaluationKey())
34 Вызывает PersistentDataProxy.SetTrackKey(FMovieSceneEvaluationKey())
36 Объявляет — int32 SharedTokenIndex = 0;
37 Цикл с условием — while (SharedTokenIndex < SortedSharedTokens.Num())
39   Объявляет — IMovieSceneSharedExecutionToken& Token = SortedSharedTokens[SharedTokenIndex].GetValue();
40   Если (Token.Order <= 0)
42     Вызывает Token.Execute(PersistentDataProxy, Player)
43     Операция — ++SharedTokenIndex
45   Иначе
47     Выходит из ближайшего цикла или switch — break;
51 Перебор — for (FMovieSceneExecutionTokens::FEntry& Entry : OrderedTokens)
53   Вызывает PersistentDataProxy.SetTrackKey(Entry.Scope.Key.AsTrack())
54   Вызывает PersistentDataProxy.SetSectionKey(Entry.Scope.Key)
56   Объявляет — FScopedPreAnimatedCaptureSource CaptureSource(&Player.PreAnimatedState, Entry.Scope.Key, Entry.Scope.CompletionMode == EMovieSceneCompletionMode::RestoreState);
59   Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_ApplyExecutionToken)
60   Вызывает Entry.Token->Execute(Entry.Context, Entry.Operand, PersistentDataProxy, Player)
64 Вызывает OrderedTokens.Reset()
67 Вызывает PersistentDataProxy.SetSectionKey(FMovieSceneEvaluationKey())
68 Вызывает PersistentDataProxy.SetTrackKey(FMovieSceneEvaluationKey())
70 Цикл с условием — while (SharedTokenIndex < SortedSharedTokens.Num())
72   Вызывает SortedSharedTokens[SharedTokenIndex++]->Execute(PersistentDataProxy, Player)
75 Вызывает SharedTokens.Reset()
77 Вызывает BlendingAccumulator.Apply(RootContext, PersistentDataProxy, Player)
```

<a id="sym-1468861"></a>

## __anon72973d4c0111::CalculateEvaluationRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 9 · function

```
TRange<FFrameTime> __anon72973d4c0111::CalculateEvaluationRange(FFrameTime CurrentTime,FFrameTime PreviousTime,bool bInclusivePreviousTime)
```

AST · строки 9–31

```
11 Если (CurrentTime == PreviousTime)
13   Возвращает TRange<FFrameTime>(CurrentTime)
15 Иначе
15   Если (CurrentTime < PreviousTime)
17     Возвращает TRange<FFrameTime>( TRangeBound<FFrameTime>::Inclusive(CurrentTime), bInclusivePreviousTime ? TRangeBound<FFrameTime>::Inclusive(PreviousTime) : TRangeBound<FFrameTime>::Exclusive(PreviousTime) )
25 Возвращает TRange<FFrameTime>( bInclusivePreviousTime ? TRangeBound<FFrameTime>::Inclusive(PreviousTime) : TRangeBound<FFrameTime>::Exclusive(PreviousTime) , TRangeBound<FFrameTime>::Inclusive(CurrentTime) )
```

<a id="sym-1468862"></a>

## FMovieSceneEvaluationRange::FMovieSceneEvaluationRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 34 · function

```
FMovieSceneEvaluationRange::FMovieSceneEvaluationRange(FFrameTime InTime,FFrameRate InFrameRate)
```

AST · строки 34–40

```
35 Инициализирует — : EvaluationRange(InTime) , CurrentFrameRate(InFrameRate) , Direction(EPlayDirection::Forwards) , TimeOverride(FFrameNumber(TNumericLimits<int32>::Lowest()))
39 Пустое тело функции.
```

<a id="sym-1468863"></a>

## FMovieSceneEvaluationRange::FMovieSceneEvaluationRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 42 · function

```
FMovieSceneEvaluationRange::FMovieSceneEvaluationRange(TRange<FFrameTime> InRange,FFrameRate InFrameRate,EPlayDirection InDirection)
```

AST · строки 42–48

```
43 Инициализирует — : EvaluationRange(InRange) , CurrentFrameRate(InFrameRate) , Direction(InDirection) , TimeOverride(FFrameNumber(TNumericLimits<int32>::Lowest()))
47 Пустое тело функции.
```

<a id="sym-1468864"></a>

## FMovieSceneEvaluationRange::FMovieSceneEvaluationRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 50 · function

```
FMovieSceneEvaluationRange::FMovieSceneEvaluationRange(FFrameTime InCurrentTime,FFrameTime InPreviousTime,FFrameRate InFrameRate,bool bInclusivePreviousTime,EPlayDirection PreferredDirection)
```

AST · строки 50–60

```
51 Инициализирует — : EvaluationRange(CalculateEvaluationRange(InCurrentTime, InPreviousTime, bInclusivePreviousTime)) , CurrentFrameRate(InFrameRate) , TimeOverride(TNumericLimits<int32>::Lowest())
55 Объявляет — const FFrameTime ZeroTime;
56 Объявляет — const FFrameTime RangeLength = (InCurrentTime - InPreviousTime);
57 Записывает в Direction значение (RangeLength > ZeroTime) ? EPlayDirection::Forwards : ((RangeLength < ZeroTime) ? EPlayDirection::Backwards : PreferredDirection)
```

<a id="sym-1468865"></a>

## FMovieSceneEvaluationRange::ResetRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 62 · function

```
void FMovieSceneEvaluationRange::ResetRange(const TRange<FFrameTime> & NewRange)
```

AST · строки 62–67

```
64 Вызывает ensureMsgf(TimeOverride == TNumericLimits<int32>::Lowest(), TEXT("Should reset time ranges on a range with a fixed time override. This should never happen because such ranges are internal to the movie scene compiler."))
66 Записывает в EvaluationRange значение NewRange
```

<a id="sym-1468866"></a>

## FMovieSceneEvaluationRange::GetTraversedFrameNumberRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 69 · function

```
TRange<FFrameNumber> FMovieSceneEvaluationRange::GetTraversedFrameNumberRange() const
```

AST · строки 69–86

```
71 Объявляет — TRange<FFrameNumber> FrameNumberRange;
73 Если (!EvaluationRange.GetLowerBound().IsOpen())
75   Объявляет — FFrameNumber StartFrame = EvaluationRange.GetLowerBoundValue().FloorToFrame();
76   Вызывает FrameNumberRange.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(StartFrame))
79 Если (!EvaluationRange.GetUpperBound().IsOpen())
81   Объявляет — FFrameNumber EndFrame = EvaluationRange.GetUpperBoundValue().FloorToFrame() + 1;
82   Вызывает FrameNumberRange.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(EndFrame))
85 Возвращает FrameNumberRange
```

<a id="sym-1468867"></a>

## FMovieSceneEvaluationRange::TimeRangeToNumberRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 88 · function

```
TRange<FFrameNumber> FMovieSceneEvaluationRange::TimeRangeToNumberRange(const TRange<FFrameTime> & InFrameTimeRange)
```

AST · строки 88–118

```
90 Объявляет — TRange<FFrameNumber> FrameNumberRange;
91 Объявляет — TOptional<FFrameTime> UpperTime;
92 Если (!InFrameTimeRange.GetUpperBound().IsOpen())
94   Записывает в UpperTime значение InFrameTimeRange.GetUpperBoundValue()
96   Если (UpperTime.GetValue().GetSubFrame() != 0.f || InFrameTimeRange.GetUpperBound().IsInclusive())
98     Записывает в UpperTime.GetValue().FrameNumber значение UpperTime.GetValue().FrameNumber + 1
100   Вызывает FrameNumberRange.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(UpperTime.GetValue().FrameNumber))
103 Если (!InFrameTimeRange.GetLowerBound().IsOpen())
105   Объявляет — FFrameTime LowerTime = InFrameTimeRange.GetLowerBoundValue();
107   Если (LowerTime.GetSubFrame() != 0.f || InFrameTimeRange.GetLowerBound().IsExclusive())
109     Записывает в LowerTime.FrameNumber значение (!UpperTime.IsSet() || LowerTime.FrameNumber < UpperTime.GetValue().FrameNumber) ? LowerTime.FrameNumber + 1 : LowerTime.FrameNumber
113   Вызывает FrameNumberRange.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(LowerTime.FrameNumber))
117 Возвращает FrameNumberRange
```

<a id="sym-1468868"></a>

## FMovieSceneEvaluationRange::NumberRangeToTimeRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 120 · function

```
TRange<FFrameTime> FMovieSceneEvaluationRange::NumberRangeToTimeRange(const TRange<FFrameNumber> & InFrameNumberRange)
```

AST · строки 120–147

```
122 Объявляет — TRange<FFrameTime> FrameTimeRange;
124 Если (!InFrameNumberRange.GetLowerBound().IsOpen())
126   Объявляет — const FFrameNumber FrameNumber = InFrameNumberRange.GetLowerBoundValue();
128   Вызывает FrameTimeRange.SetLowerBound( InFrameNumberRange.GetLowerBound().IsExclusive() ? TRangeBound<FFrameTime>::Exclusive(FrameNumber) : TRangeBound<FFrameTime>::Inclusive(FrameNumber) )
135 Если (!InFrameNumberRange.GetUpperBound().IsOpen())
137   Объявляет — const FFrameNumber FrameNumber = InFrameNumberRange.GetUpperBoundValue();
139   Вызывает FrameTimeRange.SetUpperBound( InFrameNumberRange.GetUpperBound().IsExclusive() ? TRangeBound<FFrameTime>::Exclusive(FrameNumber) : TRangeBound<FFrameTime>::Inclusive(FrameNumber) )
146 Возвращает FrameTimeRange
```

<a id="sym-1468869"></a>

## FMovieSceneContext::Transform

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 150 · function

```
FMovieSceneContext FMovieSceneContext::Transform(const FMovieSceneSequenceTransform & InTransform,FFrameRate NewFrameRate) const
```

AST · строки 150–173

```
152 Объявляет — using namespace UE::MovieScene;
154 Объявляет — FMovieSceneContext NewContext = *this;
155 Записывает в NewContext.RootToSequenceTransform значение NewContext.RootToSequenceTransform * InTransform
156 Записывает в NewContext.CurrentFrameRate значение NewFrameRate
158 Записывает в NewContext.EvaluationRange значение InTransform.ComputeTraversedHull(EvaluationRange)
160 Если (NewContext.EvaluationRange.GetLowerBound().IsClosed() && NewContext.EvaluationRange.GetUpperBound().IsClosed() && NewContext.EvaluationRange.GetLowerBoundValue() > NewContext.EvaluationRange.GetUpperBoundValue())
162   Объявляет — TRangeBound<FFrameTime> OldLower = NewContext.EvaluationRange.GetLowerBound();
163   Объявляет — TRangeBound<FFrameTime> OldUpper = NewContext.EvaluationRange.GetUpperBound();
164   Вызывает NewContext.EvaluationRange.SetLowerBound(OldUpper)
165   Вызывает NewContext.EvaluationRange.SetUpperBound(OldLower)
166   Записывает в NewContext.Direction значение EPlayDirection::Backwards
170 Вызывает InTransform.TransformTime(GetTime(), FTransformTimeParams().AppendBreadcrumbs(NewContext.RootToSequenceWarpCounter))
172 Возвращает NewContext
```

<a id="sym-1468870"></a>

## FMovieSceneContext::GetSequenceToRootTransform

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 176 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMovieSceneTimeTransform FMovieSceneContext::GetSequenceToRootTransform() const
```

AST · строки 176–179

```
178 Возвращает RootToSequenceTransform.Inverse().AsLegacyLinearTimeTransform()
```

<a id="sym-1468871"></a>

## FMovieSceneContext::GetSequenceToRootSequenceTransform

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 182 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FMovieSceneInverseSequenceTransform FMovieSceneContext::GetSequenceToRootSequenceTransform() const
```

Возвращает результат RootToSequenceTransform.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает RootToSequenceTransform.Inverse()
```

<a id="sym-1468872"></a>

## FMovieScenePlaybackPosition::CheckInvariants

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 187 · function

```
void FMovieScenePlaybackPosition::CheckInvariants() const
```

Текст тела в диапазоне Ctags · строки 187–190

```
189 Строка реализации — checkf(InputRate.IsValid() && OutputRate.IsValid(), TEXT("Invalid input or output rate. SetTimeBase must be called before any use of this class."))
```

<a id="sym-1468873"></a>

## FMovieScenePlaybackPosition::SetTimeBase

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 192 · function

```
void FMovieScenePlaybackPosition::SetTimeBase(FFrameRate NewInputRate,FFrameRate NewOutputRate,EMovieSceneEvaluationType NewEvaluationType)
```

AST · строки 192–209

```
195 Если (InputRate.IsValid() && InputRate != NewInputRate)
197   Объявляет — FFrameTime NewPosition = ConvertFrameTime(CurrentPosition, InputRate, NewInputRate);
198   Если (NewEvaluationType == EMovieSceneEvaluationType::FrameLocked)
200     Записывает в NewPosition значение NewPosition.FloorToFrame()
203   Вызывает Reset(NewPosition)
206 Записывает в InputRate значение NewInputRate
207 Записывает в OutputRate значение NewOutputRate
208 Записывает в EvaluationType значение NewEvaluationType
```

<a id="sym-1468874"></a>

## FMovieScenePlaybackPosition::Reset

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 211 · function

```
void FMovieScenePlaybackPosition::Reset(FFrameTime StartPos)
```

AST · строки 211–216

```
213 Записывает в CurrentPosition значение StartPos
214 Вызывает PreviousPlayEvalPosition.Reset()
215 Вызывает LastRange.Reset()
```

<a id="sym-1468875"></a>

## FMovieScenePlaybackPosition::GetCurrentPositionAsRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 218 · function

```
FMovieSceneEvaluationRange FMovieScenePlaybackPosition::GetCurrentPositionAsRange() const
```

AST · строки 218–224

```
220 Вызывает CheckInvariants()
222 Объявляет — FFrameTime OutputPosition = ConvertFrameTime(CurrentPosition, InputRate, OutputRate);
223 Возвращает FMovieSceneEvaluationRange(OutputPosition, OutputRate)
```

<a id="sym-1468876"></a>

## FMovieScenePlaybackPosition::JumpTo

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 226 · function

```
FMovieSceneEvaluationRange FMovieScenePlaybackPosition::JumpTo(FFrameTime InputPosition,EPlayDirection PreferredDirection)
```

AST · строки 226–246

```
228 Вызывает CheckInvariants()
230 Вызывает PreviousPlayEvalPosition.Reset()
233 Если (EvaluationType == EMovieSceneEvaluationType::FrameLocked)
235   Записывает в InputPosition значение InputPosition.FloorToFrame()
239 Записывает в CurrentPosition значение InputPosition
242 Объявляет — FFrameTime OutputPosition = ConvertFrameTime(InputPosition, InputRate, OutputRate);
244 Записывает в LastRange значение FMovieSceneEvaluationRange(TRange<FFrameTime>(OutputPosition), OutputRate, PreferredDirection)
245 Возвращает LastRange.GetValue()
```

<a id="sym-1468877"></a>

## FMovieScenePlaybackPosition::PlayTo

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 248 · function

```
FMovieSceneEvaluationRange FMovieScenePlaybackPosition::PlayTo(FFrameTime InputPosition,EPlayDirection PreferredDirection)
```

AST · строки 248–270

```
250 Вызывает CheckInvariants()
253 Если (EvaluationType == EMovieSceneEvaluationType::FrameLocked)
255   Записывает в InputPosition значение InputPosition.FloorToFrame()
259 Объявляет — FFrameTime InputEvalPositionFrom = PreviousPlayEvalPosition.Get(CurrentPosition);
260 Объявляет — FFrameTime OutputEvalPositionFrom = ConvertFrameTime(InputEvalPositionFrom, InputRate, OutputRate);
261 Объявляет — FFrameTime OutputEvalPositionTo = ConvertFrameTime(InputPosition, InputRate, OutputRate);
263 Записывает в LastRange значение FMovieSceneEvaluationRange(OutputEvalPositionTo, OutputEvalPositionFrom, OutputRate, !PreviousPlayEvalPosition.IsSet(), PreferredDirection)
266 Записывает в CurrentPosition значение InputPosition
267 Записывает в PreviousPlayEvalPosition значение InputPosition
269 Возвращает LastRange.GetValue()
```

<a id="sym-1468878"></a>

## FMovieScenePlaybackPosition::GetLastRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlayback.cpp, строка 272 · function

```
TOptional<FMovieSceneEvaluationRange> FMovieScenePlaybackPosition::GetLastRange() const
```

AST · строки 272–275

```
274 Возвращает LastRange
```

<a id="sym-1468879"></a>

## UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 8 · function

```
UE::MovieScene::FPlaybackCapabilities::FPlaybackCapabilities(FPlaybackCapabilities && RHS)
```

AST · строки 8–17

```
10 Записывает в Memory значение RHS.Memory
11 Записывает в Alignment значение RHS.Alignment
12 Записывает в Capacity значение RHS.Capacity
13 Записывает в Num значение RHS.Num
14 Записывает в AllCapabilities значение RHS.AllCapabilities
16 Операция — new (&RHS) FPlaybackCapabilities()
```

<a id="sym-1468880"></a>

## UE::MovieScene::FPlaybackCapabilities::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 19 · function

```
FPlaybackCapabilities & UE::MovieScene::FPlaybackCapabilities::operator =(FPlaybackCapabilities && RHS)
```

Границы Ctags · строки 19–34

```
21 Если (ensure(this != &RHS))
23   Вызывает Destroy()
25   Записывает в Memory значение RHS.Memory
26   Записывает в Alignment значение RHS.Alignment
27   Записывает в Capacity значение RHS.Capacity
28   Записывает в Num значение RHS.Num
29   Записывает в AllCapabilities значение RHS.AllCapabilities
31   Операция — new (&RHS) FPlaybackCapabilities()
33 Возвращает *this
```

<a id="sym-1468881"></a>

## UE::MovieScene::FPlaybackCapabilities::~FPlaybackCapabilities

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 36 · function

```
UE::MovieScene::FPlaybackCapabilities::~FPlaybackCapabilities()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Destroy()
```

<a id="sym-1468882"></a>

## UE::MovieScene::FPlaybackCapabilities::OnSubInstanceCreated

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 41 · function

```
void UE::MovieScene::FPlaybackCapabilities::OnSubInstanceCreated(TSharedRef<const FSharedPlaybackState> Owner,const FInstanceHandle InstanceHandle)
```

AST · строки 41–44

```
43 Вызывает ForEachCapabilityInterface([Owner, &InstanceHandle](IPlaybackCapability& Cap) { Cap.OnSubInstanceCreated(Owner, InstanceHandle); })
```

<a id="sym-1468883"></a>

## UE::MovieScene::FPlaybackCapabilities::OnSubInstanceCreated::__anond5c942d60102

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 43 · function

```
UE::MovieScene::FPlaybackCapabilities::OnSubInstanceCreated::__anond5c942d60102(IPlaybackCapability& Cap)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [Owner, &InstanceHandle]
43 Вызывает Cap.OnSubInstanceCreated(Owner, InstanceHandle)
```

<a id="sym-1468884"></a>

## UE::MovieScene::FPlaybackCapabilities::InvalidateCachedData

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 46 · function

```
void UE::MovieScene::FPlaybackCapabilities::InvalidateCachedData(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 46–49

```
48 Вызывает ForEachCapabilityInterface([Linker](IPlaybackCapability& Cap) { Cap.InvalidateCachedData(Linker); })
```

<a id="sym-1468885"></a>

## UE::MovieScene::FPlaybackCapabilities::InvalidateCachedData::__anond5c942d60202

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 48 · function

```
UE::MovieScene::FPlaybackCapabilities::InvalidateCachedData::__anond5c942d60202(IPlaybackCapability& Cap)
```

Лямбда AST · строки 48–48

```
48 Захват лямбды — [Linker]
48 Вызывает Cap.InvalidateCachedData(Linker)
```

<a id="sym-1468886"></a>

## UE::MovieScene::FPlaybackCapabilities::Destroy

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackCapabilities.cpp, строка 51 · function

```
void UE::MovieScene::FPlaybackCapabilities::Destroy()
```

AST · строки 51–71

```
53 Вызывает check((Memory == nullptr) == (Num == 0))
55 Если (Memory)
57   Объявляет — TArrayView<const FPlaybackCapabilityHeader> Headers = GetHeaders();
58   Цикл — for (int32 Index = 0; Index < Headers.Num(); ++Index)
60     Объявляет — const FPlaybackCapabilityHeader& Header = Headers[Index];
61     Объявляет — const FPlaybackCapabilityHelpers& ThisHelpers = Helpers[Index];
62     Вызывает check(ThisHelpers.Destructor != nullptr)
64     Объявляет — void* Ptr = Header.Capability.Resolve(Memory);
65     Вызывает (*ThisHelpers.Destructor)(Ptr)
69   Вызывает FMemory::Free(Memory)
```

<a id="sym-1468887"></a>

## FMovieScenePlaybackManager::FMovieScenePlaybackManager

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 11 · function

```
FMovieScenePlaybackManager::FMovieScenePlaybackManager()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1468888"></a>

## FMovieScenePlaybackManager::FMovieScenePlaybackManager

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 15 · function

```
FMovieScenePlaybackManager::FMovieScenePlaybackManager(UMovieSceneSequence * InSequence)
```

Передаёт управление Initialize с аргументами InSequence. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает Initialize(InSequence)
```

<a id="sym-1468889"></a>

## FMovieScenePlaybackManager::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 20 · function

```
void FMovieScenePlaybackManager::Initialize(UMovieSceneSequence * InSequence)
```

AST · строки 20–43

```
22 Если (!ensure(InSequence))
24   Завершает вызов без значения
27 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
28 Объявляет — const EMovieSceneEvaluationType EvaluationType = MovieScene->GetEvaluationType();
30 Записывает в DisplayRate значение MovieScene->GetDisplayRate()
33 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
34 Вызывает PlaybackPosition.SetTimeBase(TickResolution, TickResolution, EvaluationType)
36 Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
37 Записывает в SequenceStartTick значение UE::MovieScene::DiscreteInclusiveLower(PlaybackRange)
38 Записывает в SequenceEndTick значение UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange)
40 Вызывает ResetPlaybackSettings()
42 Вызывает PlaybackPosition.Reset(SequenceStartTick)
```

<a id="sym-1468890"></a>

## FMovieScenePlaybackManager::ResetPlaybackSettings

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 45 · function

```
void FMovieScenePlaybackManager::ResetPlaybackSettings()
```

AST · строки 45–52

```
47 Записывает в StartOffsetTicks значение EndOffsetTicks = FFrameNumber(0)
48 Записывает в NumLoopsToPlay значение 1
49 Записывает в NumLoopsCompleted значение 0
50 Записывает в PlayRate значение 1.0
51 Записывает в PlayDirection значение EPlayDirection::Forwards
```

<a id="sym-1468891"></a>

## FMovieScenePlaybackManager::Update

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 54 · function

```
void FMovieScenePlaybackManager::Update(float InDeltaSeconds,FContexts & OutContexts)
```

AST · строки 54–79

```
56 Объявляет — using namespace UE::MovieScene;
58 Если (PlaybackStatus != EMovieScenePlayerStatus::Playing)
60   Завершает вызов без значения
64 Объявляет — const FFrameTime PreviousTick = PlaybackPosition.GetCurrentPosition();
65 Объявляет — const FFrameTime DeltaTicks = PlaybackPosition.GetInputRate().AsFrameTime( (IsPlayingForward() ? InDeltaSeconds : (-InDeltaSeconds)) * PlayRate);
67 Объявляет — const FFrameTime NextTick = PreviousTick + DeltaTicks;
69 Объявляет — FFrameTime WarpedNextTick = NextTick;
70 Если (bTransformPlaybackTime)
72   Если (TimeTransform.FindFirstWarpDomain() == ETimeWarpChannelDomain::PlayRate)
74     Записывает в WarpedNextTick значение TimeTransform.TransformTime(WarpedNextTick)
78 Вызывает InternalUpdateToTick(WarpedNextTick.RoundToFrame(), OutContexts)
```

<a id="sym-1468892"></a>

## FMovieScenePlaybackManager::UpdateTo

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 81 · function

```
void FMovieScenePlaybackManager::UpdateTo(const FFrameTime NextTime,FContexts & OutContexts)
```

AST · строки 81–85

```
83 Объявляет — const FFrameTime NextTick = ConvertFrameTime(NextTime, DisplayRate, PlaybackPosition.GetInputRate());
84 Вызывает InternalUpdateToTick(NextTick.RoundToFrame(), OutContexts)
```

<a id="sym-1468893"></a>

## FMovieScenePlaybackManager::InternalUpdateToTick

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 87 · function

```
void FMovieScenePlaybackManager::InternalUpdateToTick(const FFrameNumber NextTick,FContexts & OutContexts)
```

AST · строки 87–351

```
89 Объявляет — using namespace UE::MovieScene;
92 Если (PlaybackStatus == EMovieScenePlayerStatus::Stopped)
94   Вызывает PlaybackPosition.Reset(NextTick)
95   Завершает вызов без значения
99 Если (NumLoopsToPlay > 0 && !ensure(NumLoopsCompleted < NumLoopsToPlay))
101   Записывает в PlaybackStatus значение EMovieScenePlayerStatus::Stopped
102   Вызывает PlaybackPosition.Reset(NextTick)
106 Объявляет — const bool bShouldJump = (PlaybackStatus != EMovieScenePlayerStatus::Playing && PlaybackStatus != EMovieScenePlayerStatus::Scrubbing);
109 Объявляет — const FFrameNumber EffectiveStartTick = SequenceStartTick + StartOffsetTicks;
110 Объявляет — const FFrameNumber EffectiveEndTick = SequenceEndTick - EndOffsetTicks;
111 Объявляет — const FFrameNumber EffectiveDurationTicks = FMath::Max(FFrameNumber(0), EffectiveEndTick - EffectiveStartTick);
112 Объявляет — const FFrameNumber LastValidTick = GetLastValidTick();
116 Объявляет — bool bIsPlayingForward = IsPlayingForward();
117 Объявляет — FFrameNumber LoopStartTick = bIsPlayingForward ? EffectiveStartTick : LastValidTick;
118 Объявляет — FFrameNumber LoopLastTick = bIsPlayingForward ? LastValidTick : EffectiveStartTick;
119 Объявляет — FFrameNumber LastLoopLastTick = PlaybackEndTick.Get(LoopLastTick);
121 Объявляет — const FFrameNumber LoopDurationTicks = FMath::Max(FFrameNumber(1), EffectiveDurationTicks);
124 Объявляет — const bool bCrossedLoopEnd = ( (bIsPlayingForward && NextTick > LoopLastTick) || (!bIsPlayingForward && NextTick < LoopLastTick) );
128 Объявляет — const bool bReachedLastLoopEnd = ( (NumLoopsToPlay > 0 && NumLoopsCompleted >= NumLoopsToPlay - 1) && ( (bIsPlayingForward && NextTick >= LastLoopLastTick) || (!bIsPlayingForward && NextTick <= LastLoopLastTick) ));
134 Если (bReachedLastLoopEnd)
138   Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(LastLoopLastTick), PlaybackStatus) .SetHasJumped(bShouldJump) )
143   Операция — ++NumLoopsCompleted
144   Вызывает ensure(NumLoopsToPlay > 0 && NumLoopsCompleted == NumLoopsToPlay)
146   Записывает в PlaybackStatus значение EMovieScenePlayerStatus::Stopped
148 Иначе
148   Если (bCrossedLoopEnd)
153     Объявляет — const FFrameNumber LoopRelativeTick = NextTick - LoopStartTick;
154     Объявляет — const int32 NumLoopingsOver = FMath::Abs(LoopRelativeTick.Value) / LoopDurationTicks.Value;
155     Вызывает ensure(NumLoopingsOver > 0)
159     Объявляет — const int32 NumLoopsNewlyCompleted = ((NumLoopsToPlay > 0) ? FMath::Min(NumLoopingsOver, NumLoopsToPlay - NumLoopsCompleted) : NumLoopingsOver);
162     Объявляет — const bool bCompletesLastLoop = ( NumLoopsToPlay > 0 && NumLoopsCompleted + NumLoopsNewlyCompleted >= NumLoopsToPlay);
164     Вызывает ensure(NumLoopsNewlyCompleted > 0)
169     Если (DissectLooping != EMovieSceneLoopDissection::None)
171       Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(LoopLastTick), PlaybackStatus) .SetHasJumped(bShouldJump) )
180     Если (NumLoopsNewlyCompleted > 1 && DissectLooping == EMovieSceneLoopDissection::DissectAll)
184       Объявляет — const int32 ExtraLoops = NumLoopsNewlyCompleted - 1 - (bCompletesLastLoop ? 1 : 0);
185       Вызывает ensure(ExtraLoops >= 0)
187       Если (!bPingPongPlayback)
189         Цикл — for (int32 Index = 0; Index < ExtraLoops; ++Index)
191           Вызывает PlaybackPosition.Reset(LoopStartTick)
192           Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(LoopLastTick), PlaybackStatus) .SetHasJumped(true) .SetHasLooped(true) )
199       Иначе
201         Вызывает ReversePlayDirection()
203         Цикл — for (int32 Index = 0; Index < ExtraLoops; ++Index)
205           Если (IsPlayingForward())
207             Вызывает PlaybackPosition.Reset(EffectiveStartTick)
208             Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(LastValidTick), PlaybackStatus) .SetHasJumped(true) .SetHasLooped(true) )
214           Иначе
216             Вызывает PlaybackPosition.Reset(LastValidTick)
217             Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(EffectiveStartTick), PlaybackStatus) .SetHasJumped(true) .SetHasLooped(true) )
224           Вызывает ReversePlayDirection()
232     Если (bPingPongPlayback && DissectLooping != EMovieSceneLoopDissection::DissectAll)
236       Объявляет — const int32 NumPingPongs = NumLoopsNewlyCompleted - (bCompletesLastLoop ? 1 : 0);
237       Если (NumPingPongs % 2 != 0)
239         Вызывает ReversePlayDirection()
244     Обновляет NumLoopsCompleted операцией += с NumLoopsNewlyCompleted
247     Записывает в bIsPlayingForward значение IsPlayingForward()
248     Записывает в LoopStartTick значение bIsPlayingForward ? EffectiveStartTick : LastValidTick
249     Записывает в LoopLastTick значение bIsPlayingForward ? LastValidTick : EffectiveStartTick
250     Записывает в LastLoopLastTick значение PlaybackEndTick.Get(LoopLastTick)
252     Если (bCompletesLastLoop)
255       Вызывает ensure(NumLoopsNewlyCompleted > 1)
257       Если (DissectLooping == EMovieSceneLoopDissection::None)
261         Объявляет — const FFrameNumber CurrentTick = PlaybackPosition.GetCurrentPosition().FrameNumber;
262         Объявляет — const bool bCanPlayToEndFromCurrentTick = (bIsPlayingForward && CurrentTick < LastLoopLastTick) || (!bIsPlayingForward && CurrentTick > LastLoopLastTick);
265         Если (bCanPlayToEndFromCurrentTick)
267           Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(LastLoopLastTick), PlaybackStatus) .SetHasJumped(bShouldJump) )
272         Иначе
274           Вызывает PlaybackPosition.Reset(LoopStartTick)
275           Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(LastLoopLastTick), PlaybackStatus) .SetHasJumped(true) .SetHasLooped(true) )
282       Иначе
286         Вызывает PlaybackPosition.Reset(LoopStartTick)
287         Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(LastLoopLastTick), PlaybackStatus) .SetHasJumped(true) .SetHasLooped(true) )
294       Записывает в PlaybackStatus значение EMovieScenePlayerStatus::Stopped
296     Иначе
305       Объявляет — const FFrameNumber OverplayTicks = LoopRelativeTick.Value % LoopDurationTicks.Value;
309       Объявляет — FFrameTime EffectiveOverplayTick = LoopStartTick + ((!bPingPongPlayback) ? OverplayTicks : (-OverplayTicks));
312       Объявляет — const bool bIsLastLoop = ( NumLoopsToPlay > 0 && NumLoopsCompleted >= NumLoopsToPlay - 1);
314       Если (bIsLastLoop)
316         Записывает в EffectiveOverplayTick значение bIsPlayingForward ? FMath::Min(EffectiveOverplayTick, FFrameTime(LastLoopLastTick)) : FMath::Max(EffectiveOverplayTick, FFrameTime(LastLoopLastTick))
322       Вызывает PlaybackPosition.Reset(bIsPlayingForward ? EffectiveStartTick : LastValidTick)
323       Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(EffectiveOverplayTick), PlaybackStatus) .SetHasJumped(true) .SetHasLooped(true) )
332       Если (bIsLastLoop && EffectiveOverplayTick == LastLoopLastTick)
334         Операция — ++NumLoopsCompleted
336         Записывает в PlaybackStatus значение EMovieScenePlayerStatus::Stopped
340   Иначе
343     Вызывает OutContexts.Add( FMovieSceneContext(PlaybackPosition.PlayTo(NextTick), PlaybackStatus) .SetHasJumped(bShouldJump) )
349 Вызывает ensure(OutContexts.Num() > 0)
350 Вызывает ensure(OutContexts.Num() == 1 || (DissectLooping != EMovieSceneLoopDissection::None))
```

<a id="sym-1468894"></a>

## FMovieScenePlaybackManager::GetLastValidTick

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 353 · function

```
FFrameNumber FMovieScenePlaybackManager::GetLastValidTick() const
```

AST · строки 353–357

```
356 Возвращает SequenceEndTick - EndOffsetTicks - 1
```

<a id="sym-1468895"></a>

## FMovieScenePlaybackManager::UpdateToNextTick

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 359 · function

```
FMovieSceneContext FMovieScenePlaybackManager::UpdateToNextTick()
```

AST · строки 359–363

```
361 Объявляет — const FFrameTime CurrentTick = PlaybackPosition.GetCurrentPosition();
362 Возвращает FMovieSceneContext(PlaybackPosition.PlayTo(CurrentTick, PlayDirection), PlaybackStatus)
```

<a id="sym-1468896"></a>

## FMovieScenePlaybackManager::UpdateAtCurrentTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 365 · function

```
FMovieSceneContext FMovieScenePlaybackManager::UpdateAtCurrentTime() const
```

AST · строки 365–368

```
367 Возвращает FMovieSceneContext(PlaybackPosition.GetCurrentPositionAsRange(), PlaybackStatus)
```

<a id="sym-1468897"></a>

## FMovieScenePlaybackManager::GetCurrentTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 370 · function

```
FFrameTime FMovieScenePlaybackManager::GetCurrentTime() const
```

AST · строки 370–374

```
372 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
373 Возвращает ConvertFrameTime(PlaybackPosition.GetCurrentPosition(), TickResolution, DisplayRate)
```

<a id="sym-1468898"></a>

## FMovieScenePlaybackManager::SetCurrentTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 376 · function

```
void FMovieScenePlaybackManager::SetCurrentTime(const FFrameTime & InFrameTime)
```

AST · строки 376–383

```
378 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
379 Объявляет — const FFrameNumber CurrentTick = ConvertFrameTime(InFrameTime, DisplayRate, TickResolution).RoundToFrame();
380 Объявляет — const FFrameNumber EffectiveStartTick = SequenceStartTick + StartOffsetTicks;
381 Объявляет — const FFrameNumber LastValidTick = GetLastValidTick();
382 Вызывает PlaybackPosition.Reset(FMath::Clamp(CurrentTick, EffectiveStartTick, LastValidTick))
```

<a id="sym-1468899"></a>

## FMovieScenePlaybackManager::SetCurrentTimeOffset

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 385 · function

```
void FMovieScenePlaybackManager::SetCurrentTimeOffset(const FFrameTime & InFrameTimeOffset)
```

AST · строки 385–392

```
387 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
388 Объявляет — const FFrameNumber CurrentTickOffset = ConvertFrameTime(InFrameTimeOffset, DisplayRate, TickResolution).RoundToFrame();
389 Объявляет — const FFrameNumber EffectiveStartTick = SequenceStartTick + StartOffsetTicks;
390 Объявляет — const FFrameNumber LastValidTick = GetLastValidTick();
391 Вызывает PlaybackPosition.Reset(FMath::Clamp(EffectiveStartTick + CurrentTickOffset, EffectiveStartTick, LastValidTick))
```

<a id="sym-1468900"></a>

## FMovieScenePlaybackManager::GetEffectivePlaybackRange

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 394 · function

```
TRange<FFrameTime> FMovieScenePlaybackManager::GetEffectivePlaybackRange() const
```

AST · строки 394–405

```
396 Объявляет — const FFrameNumber StartTick = SequenceStartTick + StartOffsetTicks;
397 Объявляет — const FFrameNumber EndTick = SequenceEndTick - EndOffsetTicks;
399 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
401 Объявляет — const FFrameTime StartFrame = ConvertFrameTime(StartTick, TickResolution, DisplayRate);
402 Объявляет — const FFrameTime EndFrame = ConvertFrameTime(EndTick, TickResolution, DisplayRate);
404 Возвращает TRange<FFrameTime>(TRangeBound<FFrameTime>::Inclusive(StartFrame), TRangeBound<FFrameTime>::Exclusive(EndFrame))
```

<a id="sym-1468901"></a>

## FMovieScenePlaybackManager::GetEffectiveStartTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 407 · function

```
FFrameTime FMovieScenePlaybackManager::GetEffectiveStartTime() const
```

AST · строки 407–411

```
409 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
410 Возвращает ConvertFrameTime(SequenceStartTick + StartOffsetTicks, TickResolution, DisplayRate)
```

<a id="sym-1468902"></a>

## FMovieScenePlaybackManager::GetEffectiveEndTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 413 · function

```
FFrameTime FMovieScenePlaybackManager::GetEffectiveEndTime() const
```

AST · строки 413–417

```
415 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
416 Возвращает ConvertFrameTime(SequenceEndTick - EndOffsetTicks, TickResolution, DisplayRate)
```

<a id="sym-1468903"></a>

## FMovieScenePlaybackManager::SetStartOffset

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 419 · function

```
void FMovieScenePlaybackManager::SetStartOffset(const FFrameTime & InStartOffset)
```

AST · строки 419–425

```
421 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
422 Объявляет — const FFrameNumber InStartOffsetTicks = ConvertFrameTime(InStartOffset, DisplayRate, TickResolution).RoundToFrame();
424 Вызывает SetStartAndEndOffsetTicks(InStartOffsetTicks, EndOffsetTicks)
```

<a id="sym-1468904"></a>

## FMovieScenePlaybackManager::SetEndOffset

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 427 · function

```
void FMovieScenePlaybackManager::SetEndOffset(const FFrameTime & InEndOffset)
```

AST · строки 427–433

```
429 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
430 Объявляет — const FFrameNumber InEndOffsetTicks = ConvertFrameTime(InEndOffset, DisplayRate, TickResolution).RoundToFrame();
432 Вызывает SetStartAndEndOffsetTicks(StartOffsetTicks, InEndOffsetTicks)
```

<a id="sym-1468905"></a>

## FMovieScenePlaybackManager::SetEndOffsetAsTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 435 · function

```
void FMovieScenePlaybackManager::SetEndOffsetAsTime(const FFrameTime & InEndTime)
```

AST · строки 435–442

```
437 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
438 Объявляет — const FFrameNumber InEndTick = ConvertFrameTime(InEndTime, DisplayRate, TickResolution).RoundToFrame();
440 Объявляет — const FFrameNumber InEndOffsetTicks = SequenceEndTick - InEndTick;
441 Вызывает SetStartAndEndOffsetTicks(StartOffsetTicks, InEndOffsetTicks)
```

<a id="sym-1468906"></a>

## FMovieScenePlaybackManager::SetStartAndEndOffsetTicks

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 444 · function

```
void FMovieScenePlaybackManager::SetStartAndEndOffsetTicks(FFrameNumber InStartOffsetTicks,FFrameNumber InEndOffsetTicks)
```

AST · строки 444–455

```
446 Объявляет — const FFrameNumber SequenceDurationTicks = SequenceEndTick - SequenceStartTick;
448 Записывает в StartOffsetTicks значение FMath::Min( FMath::Max(InStartOffsetTicks, FFrameNumber(0)), SequenceDurationTicks)
452 Записывает в EndOffsetTicks значение FMath::Min( FMath::Max(InEndOffsetTicks, FFrameNumber(0)), SequenceDurationTicks - StartOffsetTicks)
```

<a id="sym-1468907"></a>

## FMovieScenePlaybackManager::GetStartOffset

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 457 · function

```
FFrameTime FMovieScenePlaybackManager::GetStartOffset() const
```

AST · строки 457–461

```
459 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
460 Возвращает ConvertFrameTime(StartOffsetTicks, TickResolution, DisplayRate)
```

<a id="sym-1468908"></a>

## FMovieScenePlaybackManager::GetEndOffset

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 463 · function

```
FFrameTime FMovieScenePlaybackManager::GetEndOffset() const
```

AST · строки 463–467

```
465 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
466 Возвращает ConvertFrameTime(EndOffsetTicks, TickResolution, DisplayRate)
```

<a id="sym-1468909"></a>

## FMovieScenePlaybackManager::GetPlaybackEndTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 469 · function

```
TOptional<FFrameTime> FMovieScenePlaybackManager::GetPlaybackEndTime() const
```

AST · строки 469–477

```
471 Если (const FFrameNumber* EndTickValue = PlaybackEndTick.GetPtrOrNull())
473   Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
474   Возвращает ConvertFrameTime(*EndTickValue, TickResolution, DisplayRate)
476 Возвращает TOptional<FFrameTime>()
```

<a id="sym-1468910"></a>

## FMovieScenePlaybackManager::SetPlaybackEndTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 479 · function

```
void FMovieScenePlaybackManager::SetPlaybackEndTime(const FFrameTime & InEndTime)
```

AST · строки 479–486

```
481 Объявляет — const FFrameRate TickResolution = PlaybackPosition.GetOutputRate();
482 Записывает в PlaybackEndTick значение FMath::Clamp( ConvertFrameTime(InEndTime, DisplayRate, TickResolution).RoundToFrame(), SequenceStartTick + StartOffsetTicks, SequenceEndTick - EndOffsetTicks)
```

<a id="sym-1468911"></a>

## FMovieScenePlaybackManager::ClearPlaybackEndTime

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 488 · function

```
void FMovieScenePlaybackManager::ClearPlaybackEndTime()
```

Передаёт управление PlaybackEndTick.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает PlaybackEndTick.Reset()
```

<a id="sym-1468912"></a>

## FMovieScenePlaybackManager::SetNumLoopsToPlay

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 493 · function

```
void FMovieScenePlaybackManager::SetNumLoopsToPlay(int32 InNumLoopsToPlay)
```

Выполняет присваивание NumLoopsToPlay из InNumLoopsToPlay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 493–496

```
495 Записывает в NumLoopsToPlay значение InNumLoopsToPlay
```

<a id="sym-1468913"></a>

## FMovieScenePlaybackManager::ReversePlayDirection

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 498 · function

```
void FMovieScenePlaybackManager::ReversePlayDirection()
```

AST · строки 498–508

```
500 Если (PlayDirection == EPlayDirection::Forwards)
502   Записывает в PlayDirection значение EPlayDirection::Backwards
504 Иначе
506   Записывает в PlayDirection значение EPlayDirection::Forwards
```

<a id="sym-1468914"></a>

## FMovieScenePlaybackManager::SetPingPongPlayback

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePlaybackManager.cpp, строка 510 · function

```
void FMovieScenePlaybackManager::SetPingPongPlayback(bool bInPingPongPlayback)
```

Выполняет присваивание bPingPongPlayback из bInPingPongPlayback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 510–513

```
512 Записывает в bPingPongPlayback значение bInPingPongPlayback
```

<a id="sym-1468915"></a>

## FMovieSceneInstancePreAnimatedState::FMovieSceneInstancePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 17 · function

```
FMovieSceneInstancePreAnimatedState::FMovieSceneInstancePreAnimatedState(UMovieSceneEntitySystemLinker * InLinker,UE::MovieScene::FRootInstanceHandle InInstanceHandle)
```

AST · строки 17–22

```
18 Инициализирует — : WeakLinker(InLinker) , InstanceHandle(InInstanceHandle) , bCapturingGlobalPreAnimatedState(false)
21 Пустое тело функции.
```

<a id="sym-1468916"></a>

## FMovieSceneInstancePreAnimatedState::~FMovieSceneInstancePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 24 · function

```
FMovieSceneInstancePreAnimatedState::~FMovieSceneInstancePreAnimatedState()
```

AST · строки 24–33

```
27 Объявляет — UMovieSceneEntitySystemLinker* CurrentLinker = WeakLinker.Get();
28 Если (CurrentLinker && bCapturingGlobalPreAnimatedState)
30   Вызывает checkf(CurrentLinker->PreAnimatedState.NumRequestsForGlobalState > 0, TEXT("Increment/Decrement mismatch on FPreAnimatedState::NumRequestsForGlobalState"))
31   Операция — --CurrentLinker->PreAnimatedState.NumRequestsForGlobalState
```

<a id="sym-1468917"></a>

## FMovieSceneInstancePreAnimatedState::GetLinker

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 35 · function

```
UMovieSceneEntitySystemLinker * FMovieSceneInstancePreAnimatedState::GetLinker() const
```

Возвращает результат WeakLinker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает WeakLinker.Get()
```

<a id="sym-1468918"></a>

## FMovieSceneInstancePreAnimatedState::IsCapturingGlobalPreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 40 · function

```
bool FMovieSceneInstancePreAnimatedState::IsCapturingGlobalPreAnimatedState() const
```

AST · строки 40–43

```
42 Возвращает bCapturingGlobalPreAnimatedState
```

<a id="sym-1468919"></a>

## FMovieSceneInstancePreAnimatedState::EnableGlobalPreAnimatedStateCapture

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 45 · function

```
void FMovieSceneInstancePreAnimatedState::EnableGlobalPreAnimatedStateCapture()
```

AST · строки 45–59

```
47 Если (bCapturingGlobalPreAnimatedState)
49   Завершает вызов без значения
52 Записывает в bCapturingGlobalPreAnimatedState значение true
54 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
55 Если (ensure(Linker))
57   Операция — ++Linker->PreAnimatedState.NumRequestsForGlobalState
```

<a id="sym-1468920"></a>

## FMovieSceneInstancePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 61 · function

```
void FMovieSceneInstancePreAnimatedState::SavePreAnimatedState(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

AST · строки 61–75

```
63 Объявляет — using namespace UE::MovieScene;
65 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
66 Если (!Linker)
68   Завершает вызов без значения
71 Если (bCapturingGlobalPreAnimatedState || Linker->PreAnimatedState.HasActiveCaptureSource())
73   Вызывает Linker->PreAnimatedState.SavePreAnimatedStateDirectly(InObject, InTokenType, Producer)
```

<a id="sym-1468921"></a>

## FMovieSceneInstancePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 77 · function

```
void FMovieSceneInstancePreAnimatedState::SavePreAnimatedState(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

AST · строки 77–91

```
79 Объявляет — using namespace UE::MovieScene;
81 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
82 Если (!Linker)
84   Завершает вызов без значения
87 Если (bCapturingGlobalPreAnimatedState || Linker->PreAnimatedState.HasActiveCaptureSource())
89   Вызывает Linker->PreAnimatedState.SavePreAnimatedStateDirectly(InTokenType, Producer)
```

<a id="sym-1468922"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 93 · function

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState()
```

AST · строки 93–102

```
95 Объявляет — using namespace UE::MovieScene;
97 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
98 Если (Linker)
100   Вызывает Linker->PreAnimatedState.RestoreGlobalState(FRestoreStateParams{Linker, InstanceHandle})
```

<a id="sym-1468923"></a>

## FMovieSceneInstancePreAnimatedState::DiscardPreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 104 · function

```
void FMovieSceneInstancePreAnimatedState::DiscardPreAnimatedState()
```

AST · строки 104–113

```
106 Объявляет — using namespace UE::MovieScene;
108 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
109 Если (Linker)
111   Вызывает Linker->PreAnimatedState.DiscardGlobalState(FRestoreStateParams{ Linker, InstanceHandle })
```

<a id="sym-1468924"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 115 · function

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState(UObject & Object)
```

AST · строки 115–138

```
117 Объявляет — using namespace UE::MovieScene;
119 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
120 Если (!Linker)
122   Завершает вызов без значения
125 Объявляет — TSharedPtr<FPreAnimatedObjectGroupManager> ObjectGroupManager = Linker->PreAnimatedState.FindGroupManager<FPreAnimatedObjectGroupManager>();
126 Если (!ObjectGroupManager)
128   Завершает вызов без значения
131 Объявляет — FPreAnimatedStorageGroupHandle Group = ObjectGroupManager->FindGroupForKey(&Object);
132 Если (!Group)
134   Завершает вызов без значения
137 Вызывает Linker->PreAnimatedState.RestoreStateForGroup(Group, FRestoreStateParams{Linker, InstanceHandle})
```

<a id="sym-1468925"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 140 · function

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState(UClass * GeneratedClass)
```

AST · строки 140–162

```
142 Объявляет — using namespace UE::MovieScene;
144 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
145 Если (!Linker)
147   Завершает вызов без значения
150 Объявляет — TSharedPtr<FPreAnimatedObjectGroupManager> ObjectGroupManager = Linker->PreAnimatedState.FindGroupManager<FPreAnimatedObjectGroupManager>();
151 Если (ObjectGroupManager)
153   Объявляет — TArray<FPreAnimatedStorageGroupHandle> Handles;
154   Вызывает ObjectGroupManager->GetGroupsByClass(GeneratedClass, Handles)
156   Объявляет — FRestoreStateParams Params{Linker, InstanceHandle};
157   Перебор — for (FPreAnimatedStorageGroupHandle GroupHandle : Handles)
159     Вызывает Linker->PreAnimatedState.RestoreStateForGroup(GroupHandle, Params)
```

<a id="sym-1468926"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 165 · function

```
void FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState(UObject & Object,TFunctionRef<bool (FMovieSceneAnimTypeID)> InFilter)
```

AST · строки 165–197

```
167 Объявляет — using namespace UE::MovieScene;
169 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
170 Если (!Linker)
172   Завершает вызов без значения
175 Объявляет — TSharedPtr<FAnimTypePreAnimatedStateObjectStorage> ObjectStorage = Linker->PreAnimatedState.FindStorage(FAnimTypePreAnimatedStateObjectStorage::StorageID);
176 Если (!ObjectStorage)
178   Завершает вызов без значения
181 Объявляет — struct FRestoreMask : FAnimTypePreAnimatedStateObjectStorage::IRestoreMask { TFunctionRef<bool(FMovieSceneAnimTypeID)>* Filter; virtual bool CanRestore(const FPreAnimatedObjectTokenTraits::KeyType& InKey) const override { return (*Filter)(InKey.Get<1>()); } } RestoreMask;
190 Записывает в RestoreMask.Filter значение &InFilter
192 Вызывает ObjectStorage->SetRestoreMask(&RestoreMask)
194 Вызывает RestorePreAnimatedState(Object)
196 Вызывает ObjectStorage->SetRestoreMask(nullptr)
```

<a id="sym-1468927"></a>

## FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState::FRestoreMask::CanRestore

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 185 · function

```
bool FMovieSceneInstancePreAnimatedState::RestorePreAnimatedState::FRestoreMask::CanRestore(const FPreAnimatedObjectTokenTraits::KeyType & InKey) const
```

AST · строки 185–188

```
187 Возвращает (*Filter)(InKey.Get<1>())
```

<a id="sym-1468928"></a>

## FMovieSceneInstancePreAnimatedState::DiscardEntityTokens

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 199 · function

```
void FMovieSceneInstancePreAnimatedState::DiscardEntityTokens()
```

AST · строки 199–208

```
201 Объявляет — using namespace UE::MovieScene;
203 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
204 Если (Linker)
206   Вызывает Linker->PreAnimatedState.DiscardTransientState()
```

<a id="sym-1468929"></a>

## FMovieSceneInstancePreAnimatedState::DiscardAndRemoveEntityTokensForObject

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 210 · function

```
void FMovieSceneInstancePreAnimatedState::DiscardAndRemoveEntityTokensForObject(UObject & Object)
```

AST · строки 210–233

```
212 Объявляет — using namespace UE::MovieScene;
214 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
215 Если (!Linker)
217   Завершает вызов без значения
220 Объявляет — TSharedPtr<FPreAnimatedObjectGroupManager> ObjectGroupManager = Linker->PreAnimatedState.FindGroupManager<FPreAnimatedObjectGroupManager>();
221 Если (!ObjectGroupManager)
223   Завершает вызов без значения
226 Объявляет — FPreAnimatedStorageGroupHandle Group = ObjectGroupManager->FindGroupForKey(&Object);
227 Если (!Group)
229   Завершает вызов без значения
232 Вызывает Linker->PreAnimatedState.DiscardStateForGroup(Group)
```

<a id="sym-1468930"></a>

## FMovieSceneInstancePreAnimatedState::ContainsAnyStateForSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 235 · function

```
bool FMovieSceneInstancePreAnimatedState::ContainsAnyStateForSequence() const
```

AST · строки 235–241

```
237 Объявляет — using namespace UE::MovieScene;
239 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
240 Возвращает Linker && InstanceHandle.IsValid() && Linker->PreAnimatedState.ContainsAnyStateForInstanceHandle(InstanceHandle)
```

<a id="sym-1468931"></a>

## FMovieScenePreAnimatedState::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 243 · function

```
void FMovieScenePreAnimatedState::Initialize(UMovieSceneEntitySystemLinker * Linker,UE::MovieScene::FRootInstanceHandle InInstanceHandle)
```

AST · строки 243–247

```
245 Записывает в WeakLinker значение Linker
246 Записывает в InstanceHandle значение InInstanceHandle
```

<a id="sym-1468932"></a>

## FMovieScenePreAnimatedState::IsCapturingGlobalPreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 249 · function

```
bool FMovieScenePreAnimatedState::IsCapturingGlobalPreAnimatedState() const
```

AST · строки 249–256

```
251 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
253   Возвращает State->IsCapturingGlobalPreAnimatedState()
255 Возвращает false
```

<a id="sym-1468933"></a>

## FMovieScenePreAnimatedState::EnableGlobalPreAnimatedStateCapture

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 258 · function

```
void FMovieScenePreAnimatedState::EnableGlobalPreAnimatedStateCapture()
```

AST · строки 258–264

```
260 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
262   Вызывает State->EnableGlobalPreAnimatedStateCapture()
```

<a id="sym-1468934"></a>

## FMovieScenePreAnimatedState::GetLinker

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 266 · function

```
UMovieSceneEntitySystemLinker * FMovieScenePreAnimatedState::GetLinker() const
```

Возвращает результат WeakLinker.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–269

```
268 Возвращает WeakLinker.Get()
```

<a id="sym-1468935"></a>

## FMovieScenePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 271 · function

```
void FMovieScenePreAnimatedState::SavePreAnimatedState(UObject & InObject,FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedTokenProducer & Producer)
```

AST · строки 271–277

```
273 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
275   Вызывает State->SavePreAnimatedState(InObject, InTokenType, Producer)
```

<a id="sym-1468936"></a>

## FMovieScenePreAnimatedState::SavePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 279 · function

```
void FMovieScenePreAnimatedState::SavePreAnimatedState(FMovieSceneAnimTypeID InTokenType,const IMovieScenePreAnimatedGlobalTokenProducer & Producer)
```

AST · строки 279–285

```
281 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
283   Вызывает State->SavePreAnimatedState(InTokenType, Producer)
```

<a id="sym-1468937"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 287 · function

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState()
```

AST · строки 287–293

```
289 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
291   Вызывает State->RestorePreAnimatedState()
```

<a id="sym-1468938"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 295 · function

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState(UObject & Object)
```

AST · строки 295–301

```
297 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
299   Вызывает State->RestorePreAnimatedState(Object)
```

<a id="sym-1468939"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 303 · function

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState(UClass * GeneratedClass)
```

AST · строки 303–309

```
305 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
307   Вызывает State->RestorePreAnimatedState(GeneratedClass)
```

<a id="sym-1468940"></a>

## FMovieScenePreAnimatedState::RestorePreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 311 · function

```
void FMovieScenePreAnimatedState::RestorePreAnimatedState(UObject & Object,TFunctionRef<bool (FMovieSceneAnimTypeID)> InFilter)
```

AST · строки 311–317

```
313 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
315   Вызывает State->RestorePreAnimatedState(Object, InFilter)
```

<a id="sym-1468941"></a>

## FMovieScenePreAnimatedState::DiscardPreAnimatedState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 319 · function

```
void FMovieScenePreAnimatedState::DiscardPreAnimatedState()
```

AST · строки 319–325

```
321 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
323   Вызывает State->DiscardPreAnimatedState()
```

<a id="sym-1468942"></a>

## FMovieScenePreAnimatedState::DiscardEntityTokens

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 327 · function

```
void FMovieScenePreAnimatedState::DiscardEntityTokens()
```

AST · строки 327–333

```
329 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
331   Вызывает State->DiscardEntityTokens()
```

<a id="sym-1468943"></a>

## FMovieScenePreAnimatedState::DiscardAndRemoveEntityTokensForObject

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 335 · function

```
void FMovieScenePreAnimatedState::DiscardAndRemoveEntityTokensForObject(UObject & Object)
```

AST · строки 335–341

```
337 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
339   Вызывает State->DiscardAndRemoveEntityTokensForObject(Object)
```

<a id="sym-1468944"></a>

## FMovieScenePreAnimatedState::ContainsAnyStateForSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 343 · function

```
bool FMovieScenePreAnimatedState::ContainsAnyStateForSequence() const
```

AST · строки 343–350

```
345 Если (FMovieSceneInstancePreAnimatedState* State = GetState())
347   Возвращает State->ContainsAnyStateForSequence()
349 Возвращает false
```

<a id="sym-1468945"></a>

## FMovieScenePreAnimatedState::GetState

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePreAnimatedState.cpp, строка 352 · function

```
FMovieSceneInstancePreAnimatedState * FMovieScenePreAnimatedState::GetState() const
```

AST · строки 352–363

```
354 Объявляет — using namespace UE::MovieScene;
356 Объявляет — UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get();
357 Если (Linker && InstanceHandle.IsValid() && Linker->GetInstanceRegistry()->IsHandleValid(InstanceHandle))
359   Объявляет — const FSequenceInstance& Instance = Linker->GetInstanceRegistry()->GetInstance(InstanceHandle);
360   Возвращает &Instance.GetSharedPlaybackState()->GetPreAnimatedState()
362 Возвращает nullptr
```

<a id="sym-1468946"></a>

## PropertyTemplate::FSectionData::FSectionData

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 10 · function

```
PropertyTemplate::FSectionData::FSectionData()
```

Границы Ctags · строки 10–13

```
12 Пустое тело функции.
```

<a id="sym-1468947"></a>

## PropertyTemplate::FSectionData::Initialize

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 15 · function

```
void PropertyTemplate::FSectionData::Initialize(FName InPropertyName,FString InPropertyPath)
```

Границы Ctags · строки 15–19

```
17 Записывает в PropertyID значение PropertyTypeIDs.GetAnimTypeID(InPropertyPath)
18 Записывает в PropertyBindings значение MakeShareable(new FTrackInstancePropertyBindings(InPropertyName, MoveTemp(InPropertyPath)))
```

<a id="sym-1468948"></a>

## FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 21 · prototype

```
FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468949"></a>

## FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 22 · prototype

```
FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate(const FMovieScenePropertySectionTemplate &)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468950"></a>

## FMovieScenePropertySectionTemplate::~FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 23 · prototype

```
FMovieScenePropertySectionTemplate::~FMovieScenePropertySectionTemplate()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468951"></a>

## FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 25 · function

```
FMovieScenePropertySectionTemplate::FMovieScenePropertySectionTemplate(FName PropertyName,const FString & InPropertyPath)
```

AST · строки 25–27

```
26 Инициализирует — : PropertyData(PropertyName, InPropertyPath)
27 Пустое тело функции.
```

<a id="sym-1468952"></a>

## FMovieScenePropertySectionTemplate::Setup

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 29 · function

```
void FMovieScenePropertySectionTemplate::Setup(FPersistentEvaluationData & PersistentData,IMovieScenePlayer & Player) const
```

Передаёт управление PropertyData.SetupTrack с аргументами PersistentData. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает PropertyData.SetupTrack(PersistentData)
```

<a id="sym-1468953"></a>

## FMovieScenePropertySectionTemplate::GetPropertyTypeID

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 34 · function

```
FMovieSceneAnimTypeID FMovieScenePropertySectionTemplate::GetPropertyTypeID() const
```

Возвращает результат PropertyTypeIDs.GetAnimTypeID с аргументами PropertyData.PropertyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает PropertyTypeIDs.GetAnimTypeID(PropertyData.PropertyPath)
```

<a id="sym-1468954"></a>

## FMovieScenePropertySectionTemplate::GetFloatInterrogationKey

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 39 · function

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetFloatInterrogationKey()
```

AST · строки 39–43

```
41 Объявляет — const static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
42 Возвращает TypeID
```

<a id="sym-1468955"></a>

## FMovieScenePropertySectionTemplate::GetInt32InterrogationKey

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 44 · function

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetInt32InterrogationKey()
```

AST · строки 44–48

```
46 Объявляет — const static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
47 Возвращает TypeID
```

<a id="sym-1468956"></a>

## FMovieScenePropertySectionTemplate::GetVector4InterrogationKey

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 50 · function

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetVector4InterrogationKey()
```

AST · строки 50–54

```
52 Объявляет — const static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
53 Возвращает TypeID
```

<a id="sym-1468957"></a>

## FMovieScenePropertySectionTemplate::GetVectorInterrogationKey

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 55 · function

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetVectorInterrogationKey()
```

AST · строки 55–59

```
57 Объявляет — const static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
58 Возвращает TypeID
```

<a id="sym-1468958"></a>

## FMovieScenePropertySectionTemplate::GetVector2DInterrogationKey

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 60 · function

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetVector2DInterrogationKey()
```

AST · строки 60–64

```
62 Объявляет — const static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
63 Возвращает TypeID
```

<a id="sym-1468959"></a>

## FMovieScenePropertySectionTemplate::GetColorInterrogationKey

Source/Runtime/MovieScene/Private/Evaluation/MovieScenePropertyTemplate.cpp, строка 66 · function

```
const FMovieSceneInterrogationKey FMovieScenePropertySectionTemplate::GetColorInterrogationKey()
```

AST · строки 66–70

```
68 Объявляет — const static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
69 Возвращает TypeID
```

<a id="sym-1468960"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 15 · function

```
UE::MovieScene::FSubSequencePath::FSubSequencePath()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1468961"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 18 · function

```
UE::MovieScene::FSubSequencePath::FSubSequencePath(FMovieSceneSequenceID LeafID,TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 18–21

```
20 Вызывает Reset(LeafID, SharedPlaybackState->GetHierarchy())
```

<a id="sym-1468962"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 23 · function

```
UE::MovieScene::FSubSequencePath::FSubSequencePath(FMovieSceneSequenceID LeafID,IMovieScenePlayer & Player)
```

AST · строки 23–26

```
25 Вызывает Reset(LeafID, Player.GetEvaluationTemplate().GetHierarchy())
```

<a id="sym-1468963"></a>

## UE::MovieScene::FSubSequencePath::FSubSequencePath

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 28 · function

```
UE::MovieScene::FSubSequencePath::FSubSequencePath(FMovieSceneSequenceID LeafID,const FMovieSceneSequenceHierarchy * RootHierarchy)
```

Передаёт управление Reset с аргументами LeafID, RootHierarchy. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Reset(LeafID, RootHierarchy)
```

<a id="sym-1468964"></a>

## UE::MovieScene::FSubSequencePath::FindCommonParent

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 33 · function

```
FMovieSceneSequenceID UE::MovieScene::FSubSequencePath::FindCommonParent(const FSubSequencePath & A,const FSubSequencePath & B)
```

AST · строки 33–60

```
35 Если (A.PathToRoot.Num() == 0 || B.PathToRoot.Num() == 0)
37   Возвращает MovieSceneSequenceID::Root
40 Объявляет — FMovieSceneSequenceID CommonParent = MovieSceneSequenceID::Root;
42 Объявляет — int32 IndexA = A.PathToRoot.Num()-1;
43 Объявляет — int32 IndexB = B.PathToRoot.Num()-1;
46 Цикл — for (; IndexA >= 0 && IndexB >= 0; --IndexA, --IndexB)
48   Объявляет — FMovieSceneSequenceID CurrentSequenceID = A.PathToRoot[IndexA].Accumulated;
49   Если (B.PathToRoot[IndexB].Accumulated == CurrentSequenceID)
51     Записывает в CommonParent значение CurrentSequenceID
53   Иначе
55     Выходит из ближайшего цикла или switch — break;
59 Возвращает CommonParent
```

<a id="sym-1468965"></a>

## UE::MovieScene::FSubSequencePath::Reset

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 62 · function

```
void UE::MovieScene::FSubSequencePath::Reset()
```

Передаёт управление PathToRoot.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает PathToRoot.Reset()
```

<a id="sym-1468966"></a>

## UE::MovieScene::FSubSequencePath::Reset

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 67 · function

```
void UE::MovieScene::FSubSequencePath::Reset(FMovieSceneSequenceID LeafID,const FMovieSceneSequenceHierarchy * RootHierarchy)
```

AST · строки 67–89

```
69 Вызывает check(LeafID != MovieSceneSequenceID::Invalid)
71 Вызывает PathToRoot.Reset()
73 Объявляет — FMovieSceneSequenceID CurrentSequenceID = LeafID;
75 Вызывает check(LeafID == MovieSceneSequenceID::Root || RootHierarchy != nullptr)
77 Цикл с условием — while (CurrentSequenceID != MovieSceneSequenceID::Root)
79   Объявляет — const FMovieSceneSequenceHierarchyNode* CurrentNode = RootHierarchy->FindNode(CurrentSequenceID);
80   Объявляет — const FMovieSceneSubSequenceData* OuterSubData = RootHierarchy->FindSubData(CurrentSequenceID);
81   Если (!ensureAlwaysMsgf(CurrentNode && OuterSubData, TEXT("Malformed sequence hierarchy")))
83     Завершает вызов без значения
86   Вызывает PathToRoot.Add(FSequenceIDPair{ OuterSubData->DeterministicSequenceID, CurrentSequenceID })
87   Записывает в CurrentSequenceID значение CurrentNode->ParentID
```

<a id="sym-1468967"></a>

## UE::MovieScene::FSubSequencePath::Contains

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 91 · function

```
bool UE::MovieScene::FSubSequencePath::Contains(FMovieSceneSequenceID SequenceID) const
```

AST · строки 91–94

```
93 Возвращает SequenceID == MovieSceneSequenceID::Root || Algo::FindBy(PathToRoot, SequenceID, &FSequenceIDPair::Accumulated) != nullptr
```

<a id="sym-1468968"></a>

## UE::MovieScene::FSubSequencePath::NumGenerationsFromLeaf

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 96 · function

```
int32 UE::MovieScene::FSubSequencePath::NumGenerationsFromLeaf(FMovieSceneSequenceID SequenceID) const
```

AST · строки 96–112

```
98 Объявляет — int32 Count = 0;
102 Цикл — for ( ; Count < PathToRoot.Num(); ++Count)
104   Если (PathToRoot[Count].Accumulated == SequenceID)
106     Возвращает Count
110 Вызывает ensureAlwaysMsgf(SequenceID == MovieSceneSequenceID::Root, TEXT("Specified SequenceID does not exist in this path"))
111 Возвращает Count
```

<a id="sym-1468969"></a>

## UE::MovieScene::FSubSequencePath::NumGenerationsFromRoot

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 114 · function

```
int32 UE::MovieScene::FSubSequencePath::NumGenerationsFromRoot(FMovieSceneSequenceID SequenceID) const
```

AST · строки 114–133

```
116 Объявляет — const int32 Num = PathToRoot.Num();
117 Объявляет — int32 Count = 0;
121 Цикл — for ( ; Count < Num; ++Count)
123   Объявляет — const int32 Index = Num - Count - 1;
124   Если (PathToRoot[Index].Accumulated == SequenceID)
126     Возвращает Count
130 Объявляет — FMovieSceneSequenceID LeafID = PathToRoot.Num() != 0 ? PathToRoot.Last().Accumulated : MovieSceneSequenceID::Root;
131 Вызывает ensureAlwaysMsgf(LeafID == SequenceID, TEXT("Specified SequenceID does not exist in this path"))
132 Возвращает Count
```

<a id="sym-1468970"></a>

## UE::MovieScene::FSubSequencePath::MakeLocalSequenceID

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 135 · function

```
FMovieSceneSequenceID UE::MovieScene::FSubSequencePath::MakeLocalSequenceID(FMovieSceneSequenceID ParentSequenceID) const
```

AST · строки 135–149

```
137 Объявляет — FMovieSceneSequenceID AccumulatedID = MovieSceneSequenceID::Root;
138 Перебор — for (FSequenceIDPair Pair : PathToRoot)
140   Если (Pair.Accumulated == ParentSequenceID)
142     Выходит из ближайшего цикла или switch — break;
145   Записывает в AccumulatedID значение AccumulatedID.AccumulateParentID(Pair.Unaccumulated)
148 Возвращает AccumulatedID
```

<a id="sym-1468971"></a>

## UE::MovieScene::FSubSequencePath::MakeLocalSequenceID

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 151 · function

```
FMovieSceneSequenceID UE::MovieScene::FSubSequencePath::MakeLocalSequenceID(FMovieSceneSequenceID ParentSequenceID,FMovieSceneSequenceID TargetSequenceID) const
```

AST · строки 151–174

```
153 Объявляет — FMovieSceneSequenceID AccumulatedID = MovieSceneSequenceID::Root;
155 Объявляет — int32 Index = 0;
158 Цикл — for ( ; Index < PathToRoot.Num() && TargetSequenceID != PathToRoot[Index].Accumulated; ++Index)
161 Цикл — for ( ; Index < PathToRoot.Num(); ++Index)
163   Объявляет — FSequenceIDPair Pair = PathToRoot[Index];
165   Записывает в AccumulatedID значение AccumulatedID.AccumulateParentID(Pair.Unaccumulated)
167   Если (Pair.Accumulated == ParentSequenceID)
169     Выходит из ближайшего цикла или switch — break;
173 Возвращает AccumulatedID
```

<a id="sym-1468972"></a>

## UE::MovieScene::FSubSequencePath::PushGeneration

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 176 · function

```
void UE::MovieScene::FSubSequencePath::PushGeneration(FMovieSceneSequenceID AccumulatedSequenceID,FMovieSceneSequenceID UnaccumulatedSequenceID)
```

Передаёт управление PathToRoot.Insert с аргументами FSequenceIDPair{ UnaccumulatedSequenceID, AccumulatedSequenceID }, 0. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает PathToRoot.Insert(FSequenceIDPair{ UnaccumulatedSequenceID, AccumulatedSequenceID }, 0)
```

<a id="sym-1468973"></a>

## UE::MovieScene::FSubSequencePath::PopTo

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 181 · function

```
void UE::MovieScene::FSubSequencePath::PopTo(FMovieSceneSequenceID ParentSequenceID)
```

AST · строки 181–185

```
183 Объявляет — const int32 NumToRemove = NumGenerationsFromLeaf(ParentSequenceID);
184 Вызывает PopGenerations(NumToRemove)
```

<a id="sym-1468974"></a>

## UE::MovieScene::FSubSequencePath::PopGenerations

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneRootOverridePath.cpp, строка 187 · function

```
void UE::MovieScene::FSubSequencePath::PopGenerations(int32 NumGenerations)
```

AST · строки 187–199

```
189 Если (NumGenerations != 0)
191   Если (!ensureMsgf(NumGenerations <= PathToRoot.Num(), TEXT("FSubSequencePath::PopGenerations NumGenerations [%d] PathToRoot.Num [%d]. This can be caused by copy/pasting between sequences"), NumGenerations, PathToRoot.Num()))
193     Записывает в NumGenerations значение PathToRoot.Num()
197   Вызывает PathToRoot.RemoveAt(0, NumGenerations, EAllowShrinking::No)
```

<a id="sym-1468975"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 18 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMovieSceneSubSequenceData::FMovieSceneSubSequenceData(const FMovieSceneSubSequenceData &)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468976"></a>

## FMovieSceneSubSequenceData::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 19 · prototype

```
FMovieSceneSubSequenceData & FMovieSceneSubSequenceData::operator =(const FMovieSceneSubSequenceData &)
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1468977"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 20 · prototype

```
FMovieSceneSubSequenceData::FMovieSceneSubSequenceData(FMovieSceneSubSequenceData &&)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468978"></a>

## FMovieSceneSubSequenceData::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 21 · prototype

```
FMovieSceneSubSequenceData & FMovieSceneSubSequenceData::operator =(FMovieSceneSubSequenceData &&)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1468979"></a>

## FMovieSceneSubSequenceData::~FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 22 · prototype

```
FMovieSceneSubSequenceData::~FMovieSceneSubSequenceData()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468980"></a>

## FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 24 · prototype

```
FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468981"></a>

## FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 25 · prototype

```
FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry(const FMovieSceneSubSequenceTreeEntry &)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468982"></a>

## FMovieSceneSubSequenceTreeEntry::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 26 · prototype

```
FMovieSceneSubSequenceTreeEntry & FMovieSceneSubSequenceTreeEntry::operator =(const FMovieSceneSubSequenceTreeEntry &)
```

Явное объявление · строки 26–26

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1468983"></a>

## FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 27 · prototype

```
FMovieSceneSubSequenceTreeEntry::FMovieSceneSubSequenceTreeEntry(FMovieSceneSubSequenceTreeEntry &&)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468984"></a>

## FMovieSceneSubSequenceTreeEntry::operator =

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 28 · prototype

```
FMovieSceneSubSequenceTreeEntry & FMovieSceneSubSequenceTreeEntry::operator =(FMovieSceneSubSequenceTreeEntry &&)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1468985"></a>

## FMovieSceneSubSequenceTreeEntry::~FMovieSceneSubSequenceTreeEntry

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 29 · prototype

```
FMovieSceneSubSequenceTreeEntry::~FMovieSceneSubSequenceTreeEntry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1468986"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 32 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FMovieSceneSubSequenceData::FMovieSceneSubSequenceData()
```

AST · строки 32–36

```
33 Инициализирует — : Sequence(nullptr) , HierarchicalBias(0) , AccumulatedFlags(EMovieSceneSubSectionFlags::None)
36 Пустое тело функции.
```

<a id="sym-1468987"></a>

## FMovieSceneSubSequenceData::FMovieSceneSubSequenceData

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 38 · function

```
FMovieSceneSubSequenceData::FMovieSceneSubSequenceData(const UMovieSceneSubSection & InSubSection)
```

AST · строки 38–105

```
39 Инициализирует — : Sequence(InSubSection.GetSequence()) , DeterministicSequenceID(InSubSection.GetSequenceID()) , ParentPlayRange(InSubSection.GetTrueRange()) , HierarchicalBias(InSubSection.Parameters.HierarchicalBias) , AccumulatedFlags(InSubSection.Parameters.Flags) , bCanLoop(InSubSection.Parameters.bCanLoop) #if WITH_EDITORONLY_DATA , SectionPath(*InSubSection.GetPathNameInMovieScene()) #endif , SubSectionSignature(InSubSection.GetSignature())
50 Объявляет — using namespace UE::MovieScene;
52 Записывает в PreRollRange.Value значение TRange<FFrameNumber>::Empty()
53 Записывает в PostRollRange.Value значение TRange<FFrameNumber>::Empty()
56 Объявляет — UMovieSceneSequence* SequencePtr = GetSequence();
57 Объявляет — UMovieScene* MovieScenePtr = SequencePtr ? SequencePtr->GetMovieScene() : nullptr;
59 Вызывает checkf(MovieScenePtr, TEXT("Attempting to construct sub sequence data with a null sequence."))
61 Записывает в TickResolution значение MovieScenePtr->GetTickResolution()
63 Вызывает checkf(ParentPlayRange.GetLowerBound().IsClosed() && ParentPlayRange.GetUpperBound().IsClosed(), TEXT("Use of open (infinite) bounds with sub sections is not supported."))
68 Записывает в OuterToInnerTransform значение InSubSection.OuterToInnerTransform_NoInnerTimeWarp()
70 Ветка препроцессора — #if WITH_EDITORONLY_DATA
71   Записывает в RootToUnwarpedLocalTransform значение OuterToInnerTransform
72   Вызывает InSubSection.AppendInnerTimeWarpTransform(LocalToWarpedLocalTransform)
73   Вызывает OuterToInnerTransform.Append(LocalToWarpedLocalTransform)
74   Ветка препроцессора — #else
75     Вызывает InSubSection.AppendInnerTimeWarpTransform(OuterToInnerTransform)
78 Записывает в RootToSequenceTransform значение OuterToInnerTransform
80 Записывает в PlayRange.Value значение UE::MovieScene::ConvertToDiscreteRange(OuterToInnerTransform.ComputeTraversedHull(ParentPlayRange.Value))
82 Ветка препроцессора — #if WITH_EDITORONLY_DATA
84   Вызывает OuterToInnerTransform.TransformTime(InSubSection.GetInclusiveStartFrame(), FTransformTimeParams().HarvestBreadcrumbs(StartTimeBreadcrumbs))
85   Вызывает OuterToInnerTransform.TransformTime(InSubSection.GetExclusiveEndFrame(), FTransformTimeParams().HarvestBreadcrumbs(EndTimeBreadcrumbs))
89 Если (InSubSection.GetPreRollFrames() > 0)
91   Объявляет — FFrameNumber PreRollStart = OuterToInnerTransform.TransformTime(InSubSection.GetInclusiveStartFrame() - InSubSection.GetPreRollFrames()).FloorToFrame();
92   Объявляет — FFrameNumber PreRollEnd = OuterToInnerTransform.TransformTime(InSubSection.GetInclusiveStartFrame()).FloorToFrame();
94   Записывает в PreRollRange значение TRange<FFrameNumber>(PreRollStart, PreRollEnd)
96 Если (InSubSection.GetPostRollFrames() > 0)
98   Объявляет — FFrameNumber PostRollStart = OuterToInnerTransform.TransformTime(InSubSection.GetExclusiveEndFrame()).FloorToFrame();
99   Объявляет — FFrameNumber PostRollEnd = OuterToInnerTransform.TransformTime(InSubSection.GetExclusiveEndFrame() + InSubSection.GetPostRollFrames()).FloorToFrame();
101   Записывает в PostRollRange значение TRange<FFrameNumber>(PostRollStart, PostRollEnd)
104 Записывает в WeakCondition значение MovieSceneHelpers::GetSequenceCondition(InSubSection.GetTypedOuter<UMovieSceneTrack>(), &InSubSection, true)
```

<a id="sym-1468988"></a>

## FMovieSceneSubSequenceData::GetSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 107 · function

```
UMovieSceneSequence * FMovieSceneSubSequenceData::GetSequence() const
```

AST · строки 107–122

```
109 Объявляет — UMovieSceneSequence* ResolvedSequence = GetLoadedSequence();
110 Если (!ResolvedSequence)
112   Записывает в ResolvedSequence значение Cast<UMovieSceneSequence>(Sequence.ResolveObject())
114   Если (!ResolvedSequence)
116     Записывает в ResolvedSequence значение Cast<UMovieSceneSequence>(Sequence.TryLoad())
119   Записывает в CachedSequence значение ResolvedSequence
121 Возвращает ResolvedSequence
```

<a id="sym-1468989"></a>

## FMovieSceneSubSequenceData::GetLoadedSequence

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 125 · function

```
UMovieSceneSequence * FMovieSceneSubSequenceData::GetLoadedSequence() const
```

Возвращает результат CachedSequence.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает CachedSequence.Get()
```

<a id="sym-1468990"></a>

## FMovieSceneSubSequenceData::IsDirty

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 130 · function

```
bool FMovieSceneSubSequenceData::IsDirty(const UMovieSceneSubSection & InSubSection) const
```

AST · строки 130–133

```
132 Возвращает InSubSection.GetSignature() != SubSectionSignature || InSubSection.OuterToInnerTransform() != OuterToInnerTransform
```

<a id="sym-1468991"></a>

## FMovieSceneSubSequenceData::ToSubSectionParameters

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 135 · function

```
FMovieSceneSectionParameters FMovieSceneSubSequenceData::ToSubSectionParameters() const
```

Возвращает результат FMovieSceneSectionParameters без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FMovieSceneSectionParameters()
```

<a id="sym-1468992"></a>

## FMovieSceneSequenceHierarchy::Add

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 140 · function

```
void FMovieSceneSequenceHierarchy::Add(const FMovieSceneSubSequenceData & Data,FMovieSceneSequenceIDRef ThisSequenceID,FMovieSceneSequenceIDRef ParentID)
```

AST · строки 140–175

```
142 Вызывает check(ParentID != MovieSceneSequenceID::Invalid)
145 Объявляет — FMovieSceneSubSequenceData& AddedData = SubSequences.Add(ThisSequenceID, Data);
148 Объявляет — FMovieSceneSequenceHierarchyNode* ExistingHierarchyNode = FindNode(ThisSequenceID);
149 Если (!ExistingHierarchyNode || ExistingHierarchyNode->ParentID != ParentID)
151   Если (!ExistingHierarchyNode)
154     Объявляет — FMovieSceneSequenceHierarchyNode Node(ParentID);
155     Вызывает Hierarchy.Add(ThisSequenceID, Node)
157   Иначе
160     Объявляет — FMovieSceneSequenceHierarchyNode* Parent = FindNode(ExistingHierarchyNode->ParentID);
161     Вызывает check(Parent)
163     Вызывает Parent->Children.Remove(ThisSequenceID)
166     Записывает в ExistingHierarchyNode->ParentID значение ParentID
170   Объявляет — FMovieSceneSequenceHierarchyNode* Parent = FindNode(ParentID);
171   Вызывает check(Parent)
172   Вызывает ensure(!Parent->Children.Contains(ThisSequenceID))
173   Вызывает Parent->Children.Add(ThisSequenceID)
```

<a id="sym-1468993"></a>

## FMovieSceneSequenceHierarchy::Remove

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 177 · function

```
void FMovieSceneSequenceHierarchy::Remove(TArrayView<const FMovieSceneSequenceID> SequenceIDs)
```

AST · строки 177–207

```
179 Объявляет — TArray<FMovieSceneSequenceID, TInlineAllocator<16>> IDsToRemove;
180 Вызывает IDsToRemove.Append(SequenceIDs.GetData(), SequenceIDs.Num())
182 Цикл с условием — while (IDsToRemove.Num())
184   Объявляет — int32 NumRemaining = IDsToRemove.Num();
185   Цикл — for (int32 Index = 0; Index < NumRemaining; ++Index)
187     Объявляет — FMovieSceneSequenceID ID = IDsToRemove[Index];
189     Вызывает SubSequences.Remove(ID)
192     Если (const FMovieSceneSequenceHierarchyNode* Node = FindNode(ID))
194       Объявляет — FMovieSceneSequenceHierarchyNode* Parent = FindNode(Node->ParentID);
195       Если (Parent)
197         Вызывает Parent->Children.Remove(ID)
200       Вызывает IDsToRemove.Append(Node->Children)
201       Вызывает Hierarchy.Remove(ID)
205   Вызывает IDsToRemove.RemoveAt(0, NumRemaining)
```

<a id="sym-1468994"></a>

## FMovieSceneSequenceHierarchy::AddRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 209 · function

```
void FMovieSceneSequenceHierarchy::AddRange(const TRange<FFrameNumber> & RootSpaceRange,FMovieSceneSequenceIDRef InSequenceID,ESectionEvaluationFlags InFlags,FMovieSceneWarpCounter RootToSequenceWarpCounter)
```

Передаёт управление AddRange с аргументами RootSpaceRange, InSequenceID, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает AddRange(RootSpaceRange, InSequenceID, InFlags)
```

<a id="sym-1468995"></a>

## FMovieSceneSequenceHierarchy::AddRange

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 214 · function

```
void FMovieSceneSequenceHierarchy::AddRange(const TRange<FFrameNumber> & RootSpaceRange,FMovieSceneSequenceIDRef InSequenceID,ESectionEvaluationFlags InFlags)
```

Передаёт управление Tree.Data.AddUnique с аргументами RootSpaceRange, FMovieSceneSubSequenceTreeEntry{ InSequenceID, InFlags }. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает Tree.Data.AddUnique(RootSpaceRange, FMovieSceneSubSequenceTreeEntry{ InSequenceID, InFlags })
```

<a id="sym-1468996"></a>

## operator <<

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 219 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneSubSequenceTreeEntry & InOutEntry)
```

Границы Ctags · строки 219–223

```
221 Операция — Ar << InOutEntry.SequenceID << InOutEntry.Flags
222 Возвращает Ar
```

<a id="sym-1468997"></a>

## operator ==

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 225 · function

```
bool operator ==(const FMovieSceneSubSequenceTreeEntry & A,const FMovieSceneSubSequenceTreeEntry & B)
```

AST · строки 225–229

```
227 Возвращает A.SequenceID == B.SequenceID && A.Flags == B.Flags
```

<a id="sym-1468998"></a>

## FMovieSceneSequenceHierarchy::LogHierarchy

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 232 · function

```
void FMovieSceneSequenceHierarchy::LogHierarchy() const
```

AST · строки 232–276

```
234 Операция — using FNodeInfo = TTuple<FMovieSceneSequenceID, const FMovieSceneSequenceHierarchyNode*, uint32>;
236 Объявляет — TArray<FNodeInfo> NodeInfoStack;
237 Вызывает NodeInfoStack.Add(FNodeInfo{MovieSceneSequenceID::Root, &RootNode, 0})
239 Цикл с условием — while (NodeInfoStack.Num() > 0)
241   Объявляет — const FNodeInfo CurNodeInfo = NodeInfoStack.Pop();
243   Объявляет — const FMovieSceneSequenceID CurSequenceID = CurNodeInfo.Get<0>();
244   Объявляет — const FMovieSceneSequenceHierarchyNode* CurNode = CurNodeInfo.Get<1>();
245   Объявляет — const uint32 CurDepth = CurNodeInfo.Get<2>();
247   Если (CurSequenceID == MovieSceneSequenceID::Root)
249     Вызывает UE_LOGF(LogMovieScene, Log, "ROOT SEQUENCE")
251   Иначе
253     Объявляет — const FMovieSceneSubSequenceData* CurData = SubSequences.Find(CurSequenceID);
255     Объявляет — FString Indent;
256     Вызывает Indent.Append(TEXT(" "), CurDepth * 2)
257     Вызывает UE_LOGF(LogMovieScene, Log, "%ls%ls Loop=%ls HBias=%d UnwarpedRange=%ls Transform=%ls", *Indent, *CurData->GetSequence()->GetName(), *LexToString(CurData->bCanLoop), CurData->HierarchicalBias, *LexToString(CurData->ParentPlayRange.Value), *LexToString(CurData->RootToSequenceTransform))
265   Объявляет — const TArray<FMovieSceneSequenceID> CurNodeChildren = CurNodeInfo.Get<1>()->Children;
266   Цикл — for (int32 Index = CurNodeChildren.Num() - 1; Index >= 0; --Index)
268     Объявляет — const FMovieSceneSequenceID CurChildID = CurNodeChildren[Index];
269     Объявляет — const FMovieSceneSequenceHierarchyNode* CurChild = Hierarchy.Find(CurChildID);
270     Если (ensure(CurChild && CurChild->ParentID == CurSequenceID))
272       Вызывает NodeInfoStack.Add(FNodeInfo{CurChildID, CurChild, CurDepth + 1})
```

<a id="sym-1468999"></a>

## FMovieSceneSequenceHierarchy::LogSubSequenceTree

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 278 · function

```
void FMovieSceneSequenceHierarchy::LogSubSequenceTree() const
```

AST · строки 278–289

```
280 Операция — using TreeFormatter = TMovieSceneEvaluationTreeFormatter<FMovieSceneSubSequenceTreeEntry>;
281 Объявляет — TreeFormatter Formatter(Tree.Data);
282 Записывает в Formatter.DataFormatter значение TreeFormatter::FOnFormatData::CreateLambda( [](const FMovieSceneSubSequenceTreeEntry& Entry, TStringBuilder<256>& Builder) { Builder.Appendf(TEXT("ID=%d"), Entry.SequenceID.GetInternalValue()); })
288 Вызывает Formatter.LogTree()
```

<a id="sym-1469000"></a>

## FMovieSceneSequenceHierarchy::LogSubSequenceTree::__anon464351bd0102

Source/Runtime/MovieScene/Private/Evaluation/MovieSceneSequenceHierarchy.cpp, строка 284 · function

```
FMovieSceneSequenceHierarchy::LogSubSequenceTree::__anon464351bd0102(const FMovieSceneSubSequenceTreeEntry& Entry, TStringBuilder<256>& Builder)
```

Лямбда AST · строки 284–287

```
283 Захват лямбды — []
285 Вызывает Builder.Appendf(TEXT("ID=%d"), Entry.SequenceID.GetInternalValue())
```

