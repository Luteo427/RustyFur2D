# Записи 1085001–1086000

[По модулям](README.md) · [Предыдущий том](symbols-1085.md) · [Следующий том](symbols-1087.md)

<a id="sym-1085001"></a>

## FActorHierarchy::FindOrCreateParentItem

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 132 · function

```
FSceneOutlinerTreeItemPtr FActorHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 132–376

```
134 Если (Item.IsA<FWorldTreeItem>())
136   Возвращает nullptr
138 Иначе
138   Если (const FActorTreeItem* ActorTreeItem = Item.CastTo<FActorTreeItem>())
140     Если (AActor* Actor = ActorTreeItem->Actor.Get())
143       Если (AActor* ParentActor = Actor->GetSceneOutlinerParent())
145         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentActor))
147           Возвращает *ParentItem
150         Иначе
150           Если (ParentActor->IsListedInSceneOutliner())
152             Возвращает bCreate ? CreateItemForActor(ParentActor, true) : nullptr
157       Объявляет — FFolder Folder = Actor->GetFolder();
158       Если (Mode->ShouldShowFolders() && !Folder.IsNone())
160         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(Folder))
162           Возвращает *ParentItem
164         Иначе
166           Возвращает bCreate ? CreateItemForFolder(Folder, ActorTreeItem->Actor->GetWorld(), true) : nullptr
171       Если (ILevelInstanceInterface* OwningLevelInstance = Cast<ILevelInstanceInterface>(Folder.GetRootObjectPtr()))
173         Объявляет — const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor);
174         Объявляет — const bool bIsAnEditingLevelInstance = LevelInstance ? (LevelInstance->IsEditing() || LevelInstance->IsEditingPropertyOverrides()) : false;
176         Если (bShowingLevelInstances || OwningLevelInstance->IsEditing() || OwningLevelInstance->IsEditingPropertyOverrides() || bIsAnEditingLevelInstance)
178           Объявляет — AActor* OwningActor = CastChecked<AActor>(OwningLevelInstance);
179           Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningActor))
181             Возвращает *ParentItem
183           Иначе
185             Возвращает bCreate ? CreateItemForActor(OwningActor, true) : nullptr
191       Объявляет — ULevel* OwningLevel = Cast<ULevel>(Folder.GetRootObjectPtr());
193       Если (FActorMode::IsActorLevelDisplayable(OwningLevel))
195         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningLevel))
197           Возвращает *ParentItem
199         Иначе
201           Возвращает bCreate ? Mode->CreateItemFor<FLevelTreeItem>(OwningLevel, true) : nullptr
206   Иначе
206     Если (const FActorFolderTreeItem* FolderItem = Item.CastTo<FActorFolderTreeItem>())
209       Вызывает check(Mode->ShouldShowFolders())
211       Объявляет — const FFolder ParentPath = FolderItem->GetFolder().GetParent();
214       Если (!ParentPath.IsNone())
216         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentPath))
218           Возвращает *ParentItem
220         Иначе
222           Возвращает bCreate ? CreateItemForFolder(ParentPath, FolderItem->World, true) : nullptr
226       Иначе
226         Если (ILevelInstanceInterface* OwningLevelInstance = Cast<ILevelInstanceInterface>(ParentPath.GetRootObjectPtr()))
228           Если (bShowingLevelInstances || OwningLevelInstance->IsEditing() || OwningLevelInstance->IsEditingPropertyOverrides())
230             Объявляет — AActor* OwningActor = CastChecked<AActor>(OwningLevelInstance);
231             Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningActor))
233               Возвращает *ParentItem
235             Иначе
237               Возвращает bCreate ? CreateItemForActor(OwningActor, true) : nullptr
242         Иначе
242           Если (ULevel* OwningLevel = Cast<ULevel>(ParentPath.GetRootObjectPtr()))
244             Если (FActorMode::IsActorLevelDisplayable(OwningLevel))
246               Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningLevel))
248                 Возвращает *ParentItem
250               Иначе
252                 Возвращает bCreate ? Mode->CreateItemFor<FLevelTreeItem>(OwningLevel, true) : nullptr
257     Иначе
257       Если (const FComponentTreeItem* ComponentTreeItem = Item.CastTo<FComponentTreeItem>())
259         Если (AActor* Owner = ComponentTreeItem->Component->GetOwner())
261           Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(Owner))
263             Возвращает *ParentItem
265           Иначе
265             Если (Owner->IsListedInSceneOutliner())
267               Возвращает bCreate ? CreateItemForActor(Owner, true) : nullptr
271         Возвращает nullptr
273       Иначе
273         Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
275           Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
277             Если (UWorld* RepresentingWorldPtr = RepresentingWorld.Get())
279               Объявляет — const FFolder ActorDescFolder = FActorFolders::GetActorDescInstanceFolder(*RepresentingWorldPtr, ActorDescInstance);
280               Если (!ActorDescFolder.IsNone())
282                 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ActorDescFolder))
284                   Возвращает *ParentItem
286                 Иначе
288                   Возвращает bCreate ? CreateItemForFolder(ActorDescFolder, RepresentingWorldPtr, true) : nullptr
294             Объявляет — const FGuid& ParentActorGuid = ActorDescInstance->GetSceneOutlinerParent();
295             Если (ParentActorGuid.IsValid())
297               Если (UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance())
299                 Если (const FWorldPartitionActorDescInstance* ParentActorDesc = ContainerInstance->GetActorDescInstance(ParentActorGuid))
302                   Если (AActor* ParentActor = ParentActorDesc->GetActor())
305                     Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentActor))
307                       Возвращает *ParentItem
309                     Иначе
311                       Возвращает bCreate ? CreateItemForActor(ParentActor, true) : nullptr
316                   Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(FActorDescTreeItem::ComputeTreeItemID(ParentActorGuid, ContainerInstance)))
318                     Возвращает *ParentItem
320                   Иначе
322                     Возвращает bCreate ? Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ParentActorGuid, ContainerInstance)) : nullptr
327             Иначе
327               Если (UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance())
329                 Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(RepresentingWorld.Get());
330                 Объявляет — UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>();
332                 Если (AActor* ParentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr)
334                   Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentActor))
336                     Возвращает *ParentItem
338                   Иначе
340                     Возвращает bCreate ? CreateItemForActor(ParentActor, true) : nullptr
344                 Иначе
344                   Если (UActorDescContainerInstance* ParentContainerInstance = Cast<UActorDescContainerInstance>(ContainerInstance->GetOuter()))
346                     Если (const FWorldPartitionActorDescInstance* ParentActorDescInstance = ParentContainerInstance->GetActorDescInstance(ContainerInstance->GetContainerActorGuid()))
348                       Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(FActorDescTreeItem::ComputeTreeItemID(ParentActorDescInstance->GetGuid(), ParentContainerInstance)))
350                         Возвращает *ParentItem
352                       Иначе
354                         Возвращает bCreate ? CreateItemForActorDescInstance(ParentActorDescInstance, true) : nullptr
363 Если (UWorld* RepresentingWorldPtr = RepresentingWorld.Get())
365   Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(RepresentingWorldPtr))
367     Возвращает *ParentItem
369   Иначе
371     Возвращает bCreate ? Mode->CreateItemFor<FWorldTreeItem>(RepresentingWorldPtr, true) : nullptr
375 Возвращает nullptr
```

<a id="sym-1085002"></a>

## FActorHierarchy::CreateComponentItems

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 378 · function

```
void FActorHierarchy::CreateComponentItems(const AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 378–396

```
380 Вызывает check(Actor)
382 Если (bShowingComponents)
384   Перебор — for (UActorComponent* Component : Actor->GetComponents())
386     Если (Component != nullptr && !Component->GetClass()->HasAnyClassFlags(CLASS_Hidden))
388       Если (FSceneOutlinerTreeItemPtr ComponentItem = Mode->CreateItemFor<FComponentTreeItem>(FComponentTreeItem(Component, bSearchComponentsByActorName)))
391         Вызывает OutItems.Add(ComponentItem)
```

<a id="sym-1085003"></a>

## FActorHierarchy::IsShowingUnloadedActors

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 398 · function

```
bool FActorHierarchy::IsShowingUnloadedActors() const
```

AST · строки 398–401

```
400 Возвращает bShowingUnloadedActors && RepresentingWorld.IsValid() && !RepresentingWorld->IsPlayInEditor()
```

<a id="sym-1085004"></a>

## FActorHierarchy::CreateFolderItems

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 403 · function

```
void FActorHierarchy::CreateFolderItems(UWorld * InWorld,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 403–423

```
406 Если (InWorld->IsGameWorld())
408   Завершает вызов без значения
411 Если (Mode->ShouldShowFolders() && bShowingEmptyFolders)
414   Вызывает FActorFolders::Get().ForEachFolder(*InWorld, [this, &InWorld, &OutItems](const FFolder& Folder) { if (FSceneOutlinerTreeItemPtr FolderItem = CreateItemForFolder(Folder, InWorld)) { OutItems.Add(FolderItem); } return true; })
```

<a id="sym-1085005"></a>

## FActorHierarchy::CreateFolderItems::__anon72ab6c5d0102

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 415 · function

```
FActorHierarchy::CreateFolderItems::__anon72ab6c5d0102(const FFolder& Folder)
```

Лямбда AST · строки 415–421

```
414 Захват лямбды — [this, &InWorld, &OutItems]
416 Если (FSceneOutlinerTreeItemPtr FolderItem = CreateItemForFolder(Folder, InWorld))
418   Вызывает OutItems.Add(FolderItem)
420 Возвращает true
```

<a id="sym-1085006"></a>

## FActorHierarchy::CreateItemForActor

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 425 · function

```
FSceneOutlinerTreeItemPtr FActorHierarchy::CreateItemForActor(AActor * InActor,bool bForce) const
```

AST · строки 425–428

```
427 Возвращает Mode->CreateItemFor<FActorTreeItem>(InActor, bForce)
```

<a id="sym-1085007"></a>

## FActorHierarchy::CreateItemForActorDescInstance

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 430 · function

```
FSceneOutlinerTreeItemPtr FActorHierarchy::CreateItemForActorDescInstance(const FWorldPartitionActorDescInstance * InActorDescInstance,bool bForce) const
```

AST · строки 430–433

```
432 Возвращает Mode->CreateItemFor<FActorDescTreeItem>(InActorDescInstance, bForce)
```

<a id="sym-1085008"></a>

## FActorHierarchy::CreateItemForFolder

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 435 · function

```
FSceneOutlinerTreeItemPtr FActorHierarchy::CreateItemForFolder(const FFolder & InFolder,const TWeakObjectPtr<UWorld> & InWorld,bool bForce) const
```

AST · строки 435–438

```
437 Возвращает Mode->CreateItemFor<FActorFolderTreeItem>(FActorFolderTreeItem(InFolder, InWorld), bForce)
```

<a id="sym-1085009"></a>

## FActorHierarchy::CheckLevelInstanceEditing

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 440 · function

```
bool FActorHierarchy::CheckLevelInstanceEditing(UWorld * World,AActor * Actor) const
```

AST · строки 440–456

```
442 Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>();
444 Если (LevelInstanceSubsystem)
446   Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
448     Если (!bShowingLevelInstances && !ParentLevelInstance->IsEditing() && !ParentLevelInstance->IsEditingPropertyOverrides())
450       Возвращает false
455 Возвращает true
```

<a id="sym-1085010"></a>

## FActorHierarchy::InsertActorItemAndCreateComponents

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 458 · function

```
void FActorHierarchy::InsertActorItemAndCreateComponents(AActor * InActor,FSceneOutlinerTreeItemPtr ActorItem,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 458–480

```
460 Объявляет — const int32 InsertLocation = OutItems.Num();
463 Вызывает CreateComponentItems(InActor, OutItems)
466 Если (bShowingOnlyActorWithValidComponents)
469   Если (OutItems.Num() == InsertLocation)
471     Завершает вызов без значения
475 Если (ActorItem)
478   Вызывает OutItems.Insert(ActorItem, InsertLocation)
```

<a id="sym-1085011"></a>

## FActorHierarchy::CreateUnloadedItems

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 482 · function

```
void FActorHierarchy::CreateUnloadedItems(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 482–565

```
484 Объявляет — TFunction<void(const FWorldPartitionActorDescInstance*)> AddChildContainer = [this, &OutItems, &AddChildContainer](const FWorldPartitionActorDescInstance* ActorDescInstance) { FWorldPartitionActorDesc::FContainerInstance SubContainerInstance; if (ActorDescInstance->GetChildContainerInstance(SubContainerInstance)) { for (FActorDescInstanceList::TIterator<> It(SubContainerInstance.ContainerInstance); It; ++It) { const FWorldPartitionActorDescInstance* SubActorDescInstance = *It; if (SubActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(SubActorDescInstance)) { if (FSceneOutlinerTreeItemPtr SubActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(SubActorDescInstance)) { OutItems.Add(SubActorDescItem); } AddChildContainer(SubActorDescInstance); } } } };
506 Если (IsShowingUnloadedActors())
508   Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(World))
510     Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>();
512     Вызывает WorldPartitionSubsystem->ForEachWorldPartition([this, LevelInstanceSubsystem, &OutItems, &AddChildContainer](UWorldPartition* WorldPartition) { UWorld* OuterWorld = WorldPartition->GetTypedOuter<UWorld>(); ULevel* OuterLevel = OuterWorld ? OuterWorld->PersistentLevel.Get() : nullptr; // Skip unloaded actors if they are part of a non editing level instance and the outliner hides the content of level instances if (!bShowingLevelInstances) { ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(OuterLevel) : nullptr; if (LevelInstance && !LevelInstance->IsEditing()) { return true; } } const TMap<FGuid, AActor*> LoadedActors = FWorldPartitionHelpers::GetLoadedActorsForLevel(OuterLevel); const TMap<FGuid, AActor*> RegisteredActors = FWorldPartitionHelpers::GetRegisteredActorsForLevel(OuterLevel); FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [this, &LoadedActors, &RegisteredActors, &OutItems, &AddChildContainer, LevelInstanceSubsystem](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (ActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance)) { if (AActor* const* LoadedActor = LoadedActors.Find(ActorDescInstance->GetGuid())) { if (!IsValid(*LoadedActor) || RegisteredActors.Contains(ActorDescInstance->GetGuid())) { return true; } } UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance(); if (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ActorDescInstance->GetGuid(), ContainerInstance))) { OutItems.Add(ActorDescItem); } if (bShowingLevelInstances) { // If parent actor is not loaded, recurse UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>(); if (AActor* ParentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr; !ParentActor) { AddChildContainer(ActorDescInstance); } } } return true; }); return true; })
```

<a id="sym-1085012"></a>

## FActorHierarchy::CreateUnloadedItems::__anon72ab6c5d0202

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 485 · function

```
FActorHierarchy::CreateUnloadedItems::__anon72ab6c5d0202(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 485–504

```
484 Захват лямбды — [this, &OutItems, &AddChildContainer]
486 Объявляет — FWorldPartitionActorDesc::FContainerInstance SubContainerInstance;
487 Если (ActorDescInstance->GetChildContainerInstance(SubContainerInstance))
489   Цикл — for (FActorDescInstanceList::TIterator<> It(SubContainerInstance.ContainerInstance); It; ++It)
491     Объявляет — const FWorldPartitionActorDescInstance* SubActorDescInstance = *It;
493     Если (SubActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(SubActorDescInstance))
495       Если (FSceneOutlinerTreeItemPtr SubActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(SubActorDescInstance))
497         Вызывает OutItems.Add(SubActorDescItem)
500       Вызывает AddChildContainer(SubActorDescInstance)
```

<a id="sym-1085013"></a>

## FActorHierarchy::CreateUnloadedItems::__anon72ab6c5d0302

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 513 · function

```
FActorHierarchy::CreateUnloadedItems::__anon72ab6c5d0302(UWorldPartition* WorldPartition)
```

Лямбда AST · строки 513–562

```
512 Захват лямбды — [this, LevelInstanceSubsystem, &OutItems, &AddChildContainer]
514 Объявляет — UWorld* OuterWorld = WorldPartition->GetTypedOuter<UWorld>();
515 Объявляет — ULevel* OuterLevel = OuterWorld ? OuterWorld->PersistentLevel.Get() : nullptr;
518 Если (!bShowingLevelInstances)
520   Объявляет — ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(OuterLevel) : nullptr;
521   Если (LevelInstance && !LevelInstance->IsEditing())
523     Возвращает true
527 Объявляет — const TMap<FGuid, AActor*> LoadedActors = FWorldPartitionHelpers::GetLoadedActorsForLevel(OuterLevel);
528 Объявляет — const TMap<FGuid, AActor*> RegisteredActors = FWorldPartitionHelpers::GetRegisteredActorsForLevel(OuterLevel);
530 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [this, &LoadedActors, &RegisteredActors, &OutItems, &AddChildContainer, LevelInstanceSubsystem](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (ActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance)) { if (AActor* const* LoadedActor = LoadedActors.Find(ActorDescInstance->GetGuid())) { if (!IsValid(*LoadedActor) || RegisteredActors.Contains(ActorDescInstance->GetGuid())) { return true; } } UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance(); if (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ActorDescInstance->GetGuid(), ContainerInstance))) { OutItems.Add(ActorDescItem); } if (bShowingLevelInstances) { // If parent actor is not loaded, recurse UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>(); if (AActor* ParentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr; !ParentActor) { AddChildContainer(ActorDescInstance); } } } return true; })
561 Возвращает true
```

<a id="sym-1085014"></a>

## FActorHierarchy::CreateUnloadedItems::__anon72ab6c5d0302::__anon72ab6c5d0402

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 531 · function

```
FActorHierarchy::CreateUnloadedItems::__anon72ab6c5d0302::__anon72ab6c5d0402(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 531–560

```
530 Захват лямбды — [this, &LoadedActors, &RegisteredActors, &OutItems, &AddChildContainer, LevelInstanceSubsystem]
532 Если (ActorDescInstance && FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance))
534   Если (AActor* const* LoadedActor = LoadedActors.Find(ActorDescInstance->GetGuid()))
536     Если (!IsValid(*LoadedActor) || RegisteredActors.Contains(ActorDescInstance->GetGuid()))
538       Возвращает true
542   Объявляет — UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance();
544   Если (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ActorDescInstance->GetGuid(), ContainerInstance)))
546     Вызывает OutItems.Add(ActorDescItem)
549   Если (bShowingLevelInstances)
552     Объявляет — UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>();
553     Если (AActor* ParentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr; !ParentActor)
555       Вызывает AddChildContainer(ActorDescInstance)
559 Возвращает true
```

<a id="sym-1085015"></a>

## FActorHierarchy::CreateWorldChildren

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 567 · function

```
void FActorHierarchy::CreateWorldChildren(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 567–592

```
569 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FActorHierarchy::CreateWorldChildren)
571 Вызывает check(World)
573 Вызывает CreateFolderItems(World, OutItems)
576 Цикл — for (FActorIterator ActorIt(World); ActorIt; ++ActorIt)
578   Объявляет — AActor* Actor = *ActorIt;
580   Если (!CheckLevelInstanceEditing(World, Actor))
582     Переходит к следующей итерации — continue;
585   Объявляет — FSceneOutlinerTreeItemPtr ActorItem = CreateItemForActor(Actor);
587   Вызывает InsertActorItemAndCreateComponents(Actor, ActorItem, OutItems)
591 Вызывает CreateUnloadedItems(World, OutItems)
```

<a id="sym-1085016"></a>

## FActorHierarchy::CreateItems

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 594 · function

```
void FActorHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 594–609

```
596 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FActorHierarchy::CreateItems)
598 Если (RepresentingWorld.IsValid())
600   Объявляет — UWorld* RepresentingWorldPtr = RepresentingWorld.Get();
601   Вызывает check(RepresentingWorldPtr)
602   Если (FSceneOutlinerTreeItemPtr WorldItem = Mode->CreateItemFor<FWorldTreeItem>(RepresentingWorldPtr))
604     Вызывает OutItems.Add(WorldItem)
607   Вызывает CreateWorldChildren(RepresentingWorldPtr, OutItems)
```

<a id="sym-1085017"></a>

## FActorHierarchy::CreateChildren

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 611 · function

```
void FActorHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

AST · строки 611–695

```
613 Объявляет — auto CreateChildrenFolders = [this](UWorld* InWorld, const FFolder& InParentFolder, const FFolder::FRootObject& InFolderRootObject, TArray<FSceneOutlinerTreeItemPtr>& OutChildren) { // In game world, create folder through FindOrCreateParentItem if (InWorld->IsGameWorld()) { return; } FActorFolders::Get().ForEachFolderWithRootObject(*InWorld, InFolderRootObject, [this, InWorld, &InParentFolder, &OutChildren](const FFolder& Folder) { if (Folder.IsChildOf(InParentFolder)) { if (FSceneOutlinerTreeItemPtr NewFolderItem = CreateItemForFolder(Folder, InWorld)) { OutChildren.Add(NewFolderItem); } } return true; }); };
634 Объявляет — UWorld* World = RepresentingWorld.Get();
635 Если (FWorldTreeItem* WorldItem = Item->CastTo<FWorldTreeItem>())
637   Вызывает check(WorldItem->World == RepresentingWorld)
638   Вызывает CreateWorldChildren(WorldItem->World.Get(), OutChildren)
640 Иначе
640   Если (const FActorTreeItem* ParentActorItem = Item->CastTo<FActorTreeItem>())
642     Объявляет — AActor* ParentActor = ParentActorItem->Actor.Get();
643     Вызывает check(ParentActor->GetWorld() == RepresentingWorld)
645     Вызывает CreateComponentItems(ParentActor, OutChildren)
647     Объявляет — TArray<AActor*> ChildActors;
649     Если (const ILevelInstanceInterface* LevelInstanceParent = Cast<ILevelInstanceInterface>(ParentActor))
651       Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
652       Вызывает check(LevelInstanceSubsystem)
654       Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstanceParent, [this, LevelInstanceParent, LevelInstanceSubsystem, &ChildActors](AActor* SubActor) { const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(SubActor); const bool bIsAnEditingLevelInstance = LevelInstance ? LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstance) : false; if (bShowingLevelInstances || (LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstanceParent) || bIsAnEditingLevelInstance)) { ChildActors.Add(SubActor); } return true; })
665       Вызывает check(World == CastChecked<AActor>(LevelInstanceParent)->GetWorld())
666       Объявляет — FFolder ParentFolder = ParentActor->GetFolder();
667       Вызывает CreateChildrenFolders(World, ParentFolder, ParentActor, OutChildren)
669     Иначе
673       Вызывает ParentActor->GetAttachedActors(ChildActors, true, true)
676     Перебор — for (auto ChildActor : ChildActors)
678       Если (FSceneOutlinerTreeItemPtr ChildActorItem = CreateItemForActor(ChildActor))
680         Вызывает OutChildren.Add(ChildActorItem)
682         Вызывает CreateComponentItems(ChildActor, OutChildren)
686   Иначе
686     Если (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
688       Вызывает check(Mode->ShouldShowFolders())
690       Вызывает check(World == FolderItem->World.Get())
691       Объявляет — FFolder ParentFolder = FolderItem->GetFolder();
692       Вызывает check(!ParentFolder.IsNone())
693       Вызывает CreateChildrenFolders(World, ParentFolder, ParentFolder.GetRootObject(), OutChildren)
```

<a id="sym-1085018"></a>

## FActorHierarchy::CreateChildren::__anon72ab6c5d0502

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 614 · function

```
FActorHierarchy::CreateChildren::__anon72ab6c5d0502(UWorld* InWorld, const FFolder& InParentFolder, const FFolder::FRootObject& InFolderRootObject, TArray<FSceneOutlinerTreeItemPtr>& OutChildren)
```

Лямбда AST · строки 614–632

```
613 Захват лямбды — [this]
616 Если (InWorld->IsGameWorld())
618   Завершает вызов без значения
621 Вызывает FActorFolders::Get().ForEachFolderWithRootObject(*InWorld, InFolderRootObject, [this, InWorld, &InParentFolder, &OutChildren](const FFolder& Folder) { if (Folder.IsChildOf(InParentFolder)) { if (FSceneOutlinerTreeItemPtr NewFolderItem = CreateItemForFolder(Folder, InWorld)) { OutChildren.Add(NewFolderItem); } } return true; })
```

<a id="sym-1085019"></a>

## FActorHierarchy::CreateChildren::__anon72ab6c5d0502::__anon72ab6c5d0602

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 622 · function

```
FActorHierarchy::CreateChildren::__anon72ab6c5d0502::__anon72ab6c5d0602(const FFolder& Folder)
```

Лямбда AST · строки 622–631

```
621 Захват лямбды — [this, InWorld, &InParentFolder, &OutChildren]
623 Если (Folder.IsChildOf(InParentFolder))
625   Если (FSceneOutlinerTreeItemPtr NewFolderItem = CreateItemForFolder(Folder, InWorld))
627     Вызывает OutChildren.Add(NewFolderItem)
630 Возвращает true
```

<a id="sym-1085020"></a>

## FActorHierarchy::CreateChildren::__anon72ab6c5d0702

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 655 · function

```
FActorHierarchy::CreateChildren::__anon72ab6c5d0702(AActor* SubActor)
```

Лямбда AST · строки 655–663

```
654 Захват лямбды — [this, LevelInstanceParent, LevelInstanceSubsystem, &ChildActors]
656 Объявляет — const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(SubActor);
657 Объявляет — const bool bIsAnEditingLevelInstance = LevelInstance ? LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstance) : false;
658 Если (bShowingLevelInstances || (LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstanceParent) || bIsAnEditingLevelInstance))
660   Вызывает ChildActors.Add(SubActor)
662 Возвращает true
```

<a id="sym-1085021"></a>

## FActorHierarchy::FullRefreshEvent

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 697 · function

```
void FActorHierarchy::FullRefreshEvent()
```

AST · строки 697–703

```
699 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
700 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FullRefresh
702 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085022"></a>

## FActorHierarchy::OnWorldPartitionCreated

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 705 · function

```
void FActorHierarchy::OnWorldPartitionCreated(UWorld * InWorld)
```

AST · строки 705–711

```
707 Если (RepresentingWorld.Get() == InWorld)
709   Вызывает FullRefreshEvent()
```

<a id="sym-1085023"></a>

## FActorHierarchy::OnLevelActorAdded

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 713 · function

```
void FActorHierarchy::OnLevelActorAdded(AActor * InActor)
```

AST · строки 713–727

```
715 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
719   Если (InActor->IsListedInSceneOutliner())
721     Объявляет — FSceneOutlinerHierarchyChangedData EventData;
722     Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
723     Вызывает EventData.Items.Add(CreateItemForActor(InActor))
724     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085024"></a>

## FActorHierarchy::OnLevelActorDeleted

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 729 · function

```
void FActorHierarchy::OnLevelActorDeleted(AActor * InActor)
```

AST · строки 729–738

```
731 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
733   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
734   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
735   Вызывает EventData.ItemIDs.Add(InActor)
736   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085025"></a>

## FActorHierarchy::OnLevelActorAttached

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 740 · function

```
void FActorHierarchy::OnLevelActorAttached(AActor * InActor,const AActor * InParent)
```

AST · строки 740–749

```
742 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
744   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
745   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Moved
746   Вызывает EventData.ItemIDs.Add(InActor)
747   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085026"></a>

## FActorHierarchy::OnLevelActorDetached

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 751 · function

```
void FActorHierarchy::OnLevelActorDetached(AActor * InActor,const AActor * InParent)
```

AST · строки 751–760

```
753 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
755   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
756   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Moved
757   Вызывает EventData.ItemIDs.Add(InActor)
758   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085027"></a>

## FActorHierarchy::RemoveActorDesc

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 762 · function

```
void FActorHierarchy::RemoveActorDesc(AActor & InActor)
```

AST · строки 762–776

```
765 Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(&InActor))
767   Объявляет — const FGuid& ActorGuid = InActor.GetActorGuid();
768   Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid))
770     Объявляет — FSceneOutlinerHierarchyChangedData EventData;
771     Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
772     Вызывает EventData.ItemIDs.Add(FActorDescTreeItem::ComputeTreeItemID(ActorGuid, ActorDescInstance->GetContainerInstance()))
773     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085028"></a>

## FActorHierarchy::AddActorDesc

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 778 · function

```
void FActorHierarchy::AddActorDesc(AActor & InActor)
```

AST · строки 778–794

```
780 Если (IsShowingUnloadedActors())
782   Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(&InActor))
784     Объявляет — const FGuid& ActorGuid = InActor.GetActorGuid();
785     Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid); FActorDescTreeItem::ShouldDisplayInOutliner(ActorDescInstance))
787       Объявляет — FSceneOutlinerHierarchyChangedData EventData;
788       Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
789       Вызывает EventData.Items.Add(Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance())))
790       Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085029"></a>

## FActorHierarchy::OnLoadedActorAdded

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 796 · function

```
void FActorHierarchy::OnLoadedActorAdded(AActor & InActor)
```

AST · строки 796–801

```
798 Вызывает OnLevelActorAdded(&InActor)
800 Вызывает RemoveActorDesc(InActor)
```

<a id="sym-1085030"></a>

## FActorHierarchy::OnLoadedActorRemoved

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 803 · function

```
void FActorHierarchy::OnLoadedActorRemoved(AActor & InActor)
```

AST · строки 803–808

```
805 Вызывает OnLevelActorDeleted(&InActor)
807 Вызывает AddActorDesc(InActor)
```

<a id="sym-1085031"></a>

## FActorHierarchy::OnActorDescInstanceAdded

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 810 · function

```
void FActorHierarchy::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 810–819

```
812 Если (IsShowingUnloadedActors() && InActorDescInstance && !InActorDescInstance->IsLoaded(true) && FActorDescTreeItem::ShouldDisplayInOutliner(InActorDescInstance))
814   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
815   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
816   Вызывает EventData.Items.Add(Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(InActorDescInstance->GetGuid(), InActorDescInstance->GetContainerInstance())))
817   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085032"></a>

## FActorHierarchy::OnActorDescInstanceRemoved

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 821 · function

```
void FActorHierarchy::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 821–830

```
823 Если (IsShowingUnloadedActors() && InActorDescInstance)
825   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
826   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
827   Вызывает EventData.ItemIDs.Add(FActorDescTreeItem::ComputeTreeItemID(InActorDescInstance->GetGuid(), InActorDescInstance->GetContainerInstance()))
828   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085033"></a>

## FActorHierarchy::OnWorldPartitionInitialized

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 832 · function

```
void FActorHierarchy::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 832–835

```
834 Вызывает FullRefreshEvent()
```

<a id="sym-1085034"></a>

## FActorHierarchy::OnWorldPartitionUninitialized

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 837 · function

```
void FActorHierarchy::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 837–840

```
839 Вызывает FullRefreshEvent()
```

<a id="sym-1085035"></a>

## FActorHierarchy::OnComponentsUpdated

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 842 · function

```
void FActorHierarchy::OnComponentsUpdated()
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 842–845

```
844 Вызывает FullRefreshEvent()
```

<a id="sym-1085036"></a>

## FActorHierarchy::OnLevelActorListChanged

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 847 · function

```
void FActorHierarchy::OnLevelActorListChanged()
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 847–850

```
849 Вызывает FullRefreshEvent()
```

<a id="sym-1085037"></a>

## FActorHierarchy::OnActorFoldersUpdatedEvent

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 852 · function

```
void FActorHierarchy::OnActorFoldersUpdatedEvent(ULevel * InLevel)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 852–855

```
854 Вызывает FullRefreshEvent()
```

<a id="sym-1085038"></a>

## FActorHierarchy::OnActorFolderAdded

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 857 · function

```
void FActorHierarchy::OnActorFolderAdded(UActorFolder * InActorFolder)
```

AST · строки 857–868

```
859 Вызывает check(InActorFolder)
860 Объявляет — ULevel* Level = InActorFolder->GetOuterULevel();
861 Если (Level && Mode->ShouldShowFolders() && (RepresentingWorld.Get() == Level->GetWorld()))
863   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
864   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
865   Вызывает EventData.Items.Add(CreateItemForFolder(InActorFolder->GetFolder(), RepresentingWorld))
866   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085039"></a>

## FActorHierarchy::OnLevelAdded

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 870 · function

```
void FActorHierarchy::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 870–887

```
872 Если (InLevel != nullptr && RepresentingWorld.Get() == InWorld)
874   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
875   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
877   Вызывает EventData.Items.Reserve(InLevel->Actors.Num())
878   Перебор — for (AActor* Actor : InLevel->Actors)
880     Если (Actor != nullptr)
882       Вызывает EventData.Items.Add(CreateItemForActor(Actor))
885   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085040"></a>

## FActorHierarchy::RemoveLevelActorFolders

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 889 · function

```
void FActorHierarchy::RemoveLevelActorFolders(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 889–899

```
892 Если (InLevel->IsUsingActorFolders() || InWorld->PersistentLevel->IsUsingActorFolders())
894   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
895   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
896   Вызывает EventData.ItemIDs.Add(InLevel)
897   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085041"></a>

## FActorHierarchy::OnLevelRemoved

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 901 · function

```
void FActorHierarchy::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 901–921

```
903 Если (InLevel != nullptr && RepresentingWorld.Get() == InWorld)
906   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
907   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
908   Вызывает EventData.ItemIDs.Reserve(InLevel->Actors.Num())
909   Перебор — for (AActor* Actor : InLevel->Actors)
911     Если (Actor != nullptr)
913       Вызывает EventData.ItemIDs.Add(Actor)
916   Вызывает HierarchyChangedEvent.Broadcast(EventData)
919   Вызывает RemoveLevelActorFolders(InLevel, InWorld)
```

<a id="sym-1085042"></a>

## FActorHierarchy::OnBroadcastFolderCreate

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 924 · function

```
void FActorHierarchy::OnBroadcastFolderCreate(UWorld & InWorld,const FFolder & InNewFolder)
```

AST · строки 924–934

```
926 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == &InWorld)
928   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
929   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
930   Вызывает EventData.Items.Add(CreateItemForFolder(InNewFolder, &InWorld))
931   Записывает в EventData.ItemActions значение SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename
932   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085043"></a>

## FActorHierarchy::OnBroadcastFolderMove

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 937 · function

```
void FActorHierarchy::OnBroadcastFolderMove(UWorld & InWorld,const FFolder & InOldFolder,const FFolder & InNewFolder)
```

AST · строки 937–947

```
939 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == &InWorld)
941   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
942   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FolderMoved
943   Вызывает EventData.ItemIDs.Add(InOldFolder)
944   Вызывает EventData.NewPaths.Add(InNewFolder)
945   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085044"></a>

## FActorHierarchy::OnBroadcastFolderDelete

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 950 · function

```
void FActorHierarchy::OnBroadcastFolderDelete(UWorld & InWorld,const FFolder & InFolder)
```

AST · строки 950–959

```
952 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == &InWorld)
954   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
955   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
956   Вызывает EventData.ItemIDs.Add(InFolder)
957   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085045"></a>

## FActorHierarchy::OnLevelActorFolderChanged

Source/Editor/SceneOutliner/Private/ActorHierarchy.cpp, строка 961 · function

```
void FActorHierarchy::OnLevelActorFolderChanged(const AActor * InActor,FName OldPath)
```

AST · строки 961–970

```
963 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == InActor->GetWorld())
965   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
966   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Moved
967   Вызывает EventData.ItemIDs.Add(FSceneOutlinerTreeItemID(InActor))
968   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-1085046"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 37 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogActorMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1085047"></a>

## SceneOutliner::FWeakActorSelector::operator ()

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 47 · function

```
bool SceneOutliner::FWeakActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

AST · строки 47–61

```
49 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
51   Если (FActorTreeItem* ActorItem = ItemPtr->CastTo<FActorTreeItem>())
53     Если (ActorItem->IsValid())
55       Записывает в DataOut значение ActorItem->Actor
56       Возвращает true
60 Возвращает false
```

<a id="sym-1085048"></a>

## SceneOutliner::FActorSelector::operator ()

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 63 · function

```
bool SceneOutliner::FActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,AActor * & ActorPtrOut) const
```

AST · строки 63–95

```
65 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
67   Если (FActorTreeItem* ActorItem = ItemPtr->CastTo<FActorTreeItem>())
69     Если (ActorItem->IsValid())
71       Объявляет — AActor* Actor = ActorItem->Actor.Get();
72       Если (Actor)
74         Записывает в ActorPtrOut значение Actor
75         Возвращает true
80   Иначе
80     Если (FComponentTreeItem* ComponentItem = ItemPtr->CastTo<FComponentTreeItem>())
82       Если (ComponentItem->IsValid())
84         Объявляет — AActor* Actor = ComponentItem->Component->GetOwner();
85         Если (Actor)
87           Записывает в ActorPtrOut значение Actor
88           Возвращает true
94 Возвращает false
```

<a id="sym-1085049"></a>

## SceneOutliner::FActorHandleSelector::operator ()

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 97 · function

```
bool SceneOutliner::FActorHandleSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FWorldPartitionHandle & ActorHandleOut) const
```

AST · строки 97–109

```
99 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
101   Если (FActorDescTreeItem* ActorDescItem = ItemPtr->CastTo<FActorDescTreeItem>())
103     Записывает в ActorHandleOut значение ActorDescItem->ActorDescHandle
104     Возвращает true
108 Возвращает false
```

<a id="sym-1085050"></a>

## FActorMode::FActorMode

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 112 · function

```
FActorMode::FActorMode(const FActorModeParams & Params)
```

AST · строки 112–165

```
113 Инициализирует — : ISceneOutlinerMode(Params.SceneOutliner) , SpecifiedWorldToDisplay(Params.SpecifiedWorldToDisplay) , bHideComponents(Params.bHideComponents) , bHideActorWithNoComponent(Params.bHideActorWithNoComponent) , bHideLevelInstanceHierarchy(Params.bHideLevelInstanceHierarchy) , bHideUnloadedActors(Params.bHideUnloadedActors) , bHideEmptyFolders(Params.bHideEmptyFolders) , bCanInteractWithSelectableActorsOnly(Params.bCanInteractWithSelectableActorsOnly) , bShouldUpdateContentWhileInPIEFocused(Params.bShouldUpdateContentWhileInPIEFocused) , bSearchComponentsByActorName(Params.bSearchComponentsByActorName)
124 Вызывает SceneOutliner->AddFilter(MakeShared<FActorFilter>(FActorTreeItem::FFilterPredicate::CreateLambda([this](const AActor* Actor) { return IsActorDisplayable(Actor); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
130 Вызывает SceneOutliner->AddFilter(MakeShared<FComponentFilter>(FComponentTreeItem::FFilterPredicate::CreateLambda([this](const UActorComponent* ActorComponent) { return ActorComponent && IsActorDisplayable(ActorComponent->GetOwner()); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
136 Объявляет — auto FolderPassesFilter = [this](const FFolder& InFolder, bool bInCheckHideLevelInstanceFlag) { if (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InFolder.GetRootObjectPtr())) { if (LevelInstance->IsEditing() || LevelInstance->IsEditingPropertyOverrides()) { return true; } if (bInCheckHideLevelInstanceFlag) { return !bHideLevelInstanceHierarchy; } } if (ULevel* Level = Cast<ULevel>(InFolder.GetRootObjectPtr())) { return true; } return false; };
156 Вызывает SceneOutliner->AddFilter(MakeShared<FFolderFilter>(FFolderTreeItem::FFilterPredicate::CreateLambda([FolderPassesFilter](const FFolder& InFolder) { return FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/true); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
161 Вызывает SceneOutliner->AddInteractiveFilter(MakeShared<FFolderFilter>(FFolderTreeItem::FFilterPredicate::CreateLambda([FolderPassesFilter](const FFolder& InFolder) { return FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/false); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-1085051"></a>

## FActorMode::FActorMode::__anon13d31e630102

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 125 · function

```
FActorMode::FActorMode::__anon13d31e630102(const AActor* Actor)
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [this]
126 Возвращает IsActorDisplayable(Actor)
```

<a id="sym-1085052"></a>

## FActorMode::FActorMode::__anon13d31e630202

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 131 · function

```
FActorMode::FActorMode::__anon13d31e630202(const UActorComponent* ActorComponent)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [this]
132 Возвращает ActorComponent && IsActorDisplayable(ActorComponent->GetOwner())
```

<a id="sym-1085053"></a>

## FActorMode::FActorMode::__anon13d31e630302

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 137 · function

```
FActorMode::FActorMode::__anon13d31e630302(const FFolder& InFolder, bool bInCheckHideLevelInstanceFlag)
```

Лямбда AST · строки 137–154

```
136 Захват лямбды — [this]
138 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InFolder.GetRootObjectPtr()))
140   Если (LevelInstance->IsEditing() || LevelInstance->IsEditingPropertyOverrides())
142     Возвращает true
144   Если (bInCheckHideLevelInstanceFlag)
146     Возвращает !bHideLevelInstanceHierarchy
149 Если (ULevel* Level = Cast<ULevel>(InFolder.GetRootObjectPtr()))
151   Возвращает true
153 Возвращает false
```

<a id="sym-1085054"></a>

## FActorMode::FActorMode::__anon13d31e630402

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 157 · function

```
FActorMode::FActorMode::__anon13d31e630402(const FFolder& InFolder)
```

Лямбда AST · строки 157–159

```
156 Захват лямбды — [FolderPassesFilter]
158 Возвращает FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/true)
```

<a id="sym-1085055"></a>

## FActorMode::FActorMode::__anon13d31e630502

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 162 · function

```
FActorMode::FActorMode::__anon13d31e630502(const FFolder& InFolder)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — [FolderPassesFilter]
163 Возвращает FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/false)
```

<a id="sym-1085056"></a>

## FActorMode::~FActorMode

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 167 · function

```
FActorMode::~FActorMode()
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-1085057"></a>

## FActorMode::CreateHierarchy

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 171 · function

```
TUniquePtr<ISceneOutlinerHierarchy> FActorMode::CreateHierarchy()
```

AST · строки 171–182

```
173 Объявляет — TUniquePtr<FActorHierarchy> ActorHierarchy = FActorHierarchy::Create(this, RepresentingWorld);
174 Вызывает ActorHierarchy->SetShowingComponents(!bHideComponents)
175 Вызывает ActorHierarchy->SetShowingOnlyActorWithValidComponents(!bHideComponents && bHideActorWithNoComponent)
176 Вызывает ActorHierarchy->SetShowingLevelInstances(!bHideLevelInstanceHierarchy)
177 Вызывает ActorHierarchy->SetShowingUnloadedActors(!bHideUnloadedActors)
178 Вызывает ActorHierarchy->SetShowingEmptyFolders(!bHideEmptyFolders)
179 Вызывает ActorHierarchy->SetSearchComponentsByActorName(bSearchComponentsByActorName)
181 Возвращает ActorHierarchy
```

<a id="sym-1085058"></a>

## FActorMode::Rebuild

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 184 · function

```
void FActorMode::Rebuild()
```

AST · строки 184–189

```
186 Вызывает ChooseRepresentingWorld()
188 Записывает в Hierarchy значение CreateHierarchy()
```

<a id="sym-1085059"></a>

## FActorMode::ChooseRepresentingWorld

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 191 · function

```
void FActorMode::ChooseRepresentingWorld()
```

Передаёт управление SceneOutliner::FSceneOutlinerHelpers::ChooseRepresentingWorld с аргументами RepresentingWorld, SpecifiedWorldToDisplay, UserChosenWorld. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает SceneOutliner::FSceneOutlinerHelpers::ChooseRepresentingWorld(RepresentingWorld, SpecifiedWorldToDisplay, UserChosenWorld)
```

<a id="sym-1085060"></a>

## FActorMode::BuildWorldPickerMenu

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 196 · function

```
void FActorMode::BuildWorldPickerMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 196–234

```
198 Вызывает MenuBuilder.BeginSection("Worlds", LOCTEXT("WorldsHeading", "Worlds"))
200 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoWorld", "Auto"), LOCTEXT("AutoWorldToolTip", "Automatically pick the world to display based on context."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorMode::OnSelectWorld, TWeakObjectPtr<UWorld>()), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorMode::IsWorldChecked, TWeakObjectPtr<UWorld>()) ), NAME_None, EUserInterfaceActionType::RadioButton )
213 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
215   Объявляет — UWorld* World = Context.World();
216   Если (World && (World->WorldType == EWorldType::PIE || Context.WorldType == EWorldType::Editor))
218     Вызывает MenuBuilder.AddMenuEntry( SceneOutliner::GetWorldDescription(World), LOCTEXT("ChooseWorldToolTip", "Display actors for this world."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FActorMode::OnSelectWorld, MakeWeakObjectPtr(World)), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FActorMode::IsWorldChecked, MakeWeakObjectPtr(World)) ), NAME_None, EUserInterfaceActionType::RadioButton )
233 Вызывает MenuBuilder.EndSection()
```

<a id="sym-1085061"></a>

## FActorMode::OnSelectWorld

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 236 · function

```
void FActorMode::OnSelectWorld(TWeakObjectPtr<UWorld> World)
```

AST · строки 236–240

```
238 Записывает в UserChosenWorld значение World
239 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1085062"></a>

## FActorMode::IsWorldChecked

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 242 · function

```
bool FActorMode::IsWorldChecked(TWeakObjectPtr<UWorld> World) const
```

AST · строки 242–245

```
244 Возвращает (UserChosenWorld == World) || (World.IsExplicitlyNull() && !UserChosenWorld.IsValid())
```

<a id="sym-1085063"></a>

## FActorMode::SynchronizeActorSelection

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 247 · function

```
void FActorMode::SynchronizeActorSelection()
```

AST · строки 247–288

```
249 Объявляет — USelection* SelectedActors = GEditor->GetSelectedActors();
252 Объявляет — const FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection());
253 Объявляет — auto DeselectActors = [this](FActorTreeItem& Item) { if (!Item.Actor.IsValid() || !Item.Actor.Get()->IsSelected()) { SceneOutliner->SetItemSelection(Item.AsShared(), false); } };
260 Вызывает Selection.ForEachItem<FActorTreeItem>(DeselectActors)
263 Если (!Selection.Has<FComponentTreeItem>())
266   Объявляет — bool bSelectorInSelectionSet = false;
268   Объявляет — TArray<FSceneOutlinerTreeItemPtr> ActorItems;
269   Цикл — for (FSelectionIterator SelectionIt(*SelectedActors); SelectionIt; ++SelectionIt)
271     Объявляет — AActor* Actor = CastChecked< AActor >(*SelectionIt);
272     Если (FSceneOutlinerTreeItemPtr ActorItem = SceneOutliner->GetTreeItem(Actor))
274       Если (!bSelectorInSelectionSet && SceneOutliner->HasSelectorFocus(ActorItem))
276         Записывает в bSelectorInSelectionSet значение true
279       Вызывает ActorItems.Add(ActorItem)
284   Объявляет — ESelectInfo::Type SelectInfo = bSelectorInSelectionSet ? ESelectInfo::Direct : ESelectInfo::OnMouseClick;
285   Вызывает SceneOutliner->AddToSelection(ActorItems, SelectInfo)
287 Вызывает FSceneOutlinerDelegates::Get().SelectionChanged.Broadcast()
```

<a id="sym-1085064"></a>

## FActorMode::SynchronizeActorSelection::__anon13d31e630602

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 254 · function

```
FActorMode::SynchronizeActorSelection::__anon13d31e630602(FActorTreeItem& Item)
```

Лямбда AST · строки 254–259

```
253 Захват лямбды — [this]
255 Если (!Item.Actor.IsValid() || !Item.Actor.Get()->IsSelected())
257   Вызывает SceneOutliner->SetItemSelection(Item.AsShared(), false)
```

<a id="sym-1085065"></a>

## FActorMode::IsActorDisplayable

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 290 · function

```
bool FActorMode::IsActorDisplayable(const AActor * Actor) const
```

Возвращает результат FActorMode::IsActorDisplayable с аргументами SceneOutliner, Actor, !bHideLevelInstanceHierarchy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает FActorMode::IsActorDisplayable(SceneOutliner, Actor, !bHideLevelInstanceHierarchy)
```

<a id="sym-1085066"></a>

## FActorMode::GetRootObject

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 295 · function

```
FFolder::FRootObject FActorMode::GetRootObject() const
```

AST · строки 295–298

```
297 Возвращает FFolder::GetWorldRootFolder(RepresentingWorld.Get()).GetRootObject()
```

<a id="sym-1085067"></a>

## FActorMode::GetPasteTargetRootObject

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 300 · function

```
FFolder::FRootObject FActorMode::GetPasteTargetRootObject() const
```

AST · строки 300–307

```
302 Если (UWorld* World = RepresentingWorld.Get())
304   Возвращает FFolder::GetOptionalFolderRootObject(World->GetCurrentLevel()).Get(FFolder::GetWorldRootFolder(World).GetRootObject())
306 Возвращает FFolder::GetInvalidRootObject()
```

<a id="sym-1085068"></a>

## FActorMode::IsActorDisplayable

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 309 · function

```
bool FActorMode::IsActorDisplayable(const SSceneOutliner * SceneOutliner,const AActor * Actor,bool bShowLevelInstanceContent)
```

AST · строки 309–329

```
311 Объявляет — const bool bIsActorDisplayable = FActorEditorUtils::IsActorDisplayable(Actor) && !SceneOutliner->GetSharedData().bOnlyShowFolders;
314 Если (bIsActorDisplayable && Actor->HasAnyFlags(RF_Transient))
317   Если (Actor->IsInLevelInstance())
319     Возвращает bShowLevelInstanceContent
321   Иначе
324     Возвращает SceneOutliner->GetSharedData().bShowTransient || (Actor->GetWorld() && Actor->GetWorld()->IsPlayInEditor())
328 Возвращает bIsActorDisplayable
```

<a id="sym-1085069"></a>

## FActorMode::CanInteract

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 331 · function

```
bool FActorMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 331–360

```
333 Если (bCanInteractWithSelectableActorsOnly)
335   Объявляет — AActor* FoundActor = nullptr;
336   Если (const FActorTreeItem* ActorTreeItem = Item.CastTo<FActorTreeItem>())
338     Записывает в FoundActor значение ActorTreeItem->Actor.Get()
340   Иначе
340     Если (const FComponentTreeItem* ComponentTreeItem = Item.CastTo<FComponentTreeItem>())
342       Если (UActorComponent* Component = ComponentTreeItem->Component.Get())
344         Записывает в FoundActor значение Component->GetOwner()
348   Если (FoundActor)
350     Объявляет — const bool bInSelected = true;
351     Объявляет — const bool bSelectEvenIfHidden = true;
352     Если (!GEditor->CanSelectActor(FoundActor, bInSelected, bSelectEvenIfHidden))
354       Возвращает false
359 Возвращает true
```

<a id="sym-1085070"></a>

## FActorMode::CanPopulate

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 362 · function

```
bool FActorMode::CanPopulate() const
```

AST · строки 362–372

```
364 Если (!bShouldUpdateContentWhileInPIEFocused)
366   Если (UGameViewportClient* GameViewport = RepresentingWorld->GetGameViewport())
368     Возвращает !GameViewport->Viewport || !GameViewport->Viewport->HasFocus()
371 Возвращает true
```

<a id="sym-1085071"></a>

## FActorMode::IsActorLevelDisplayable

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 374 · function

```
bool FActorMode::IsActorLevelDisplayable(ULevel * InLevel)
```

AST · строки 374–378

```
377 Возвращает (InLevel && !InLevel->IsPersistentLevel())
```

<a id="sym-1085072"></a>

## FActorMode::OnFilterTextChanged

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 380 · function

```
void FActorMode::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 380–408

```
383 Если (const AActor* LastSelectedActor = GEditor->GetSelectedActors()->GetBottom<AActor>())
390   Объявляет — const FSceneOutlinerTreeItemPtr TreeItem = SceneOutliner->GetTreeItem(LastSelectedActor);
391   Если (!TreeItem.IsValid() || !SceneOutliner->PassesTextFilter(TreeItem))
393     Завершает вызов без значения
404   Вызывает SceneOutliner->ScrollItemIntoView(TreeItem)
406   Вызывает SetAsMostRecentOutliner()
```

<a id="sym-1085073"></a>

## FActorMode::SetAsMostRecentOutliner

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 410 · function

```
void FActorMode::SetAsMostRecentOutliner() const
```

AST · строки 410–418

```
412 Объявляет — TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
414 Если (TSharedPtr<ILevelEditor> LevelEditorPin = LevelEditor.Pin())
416   Вызывает LevelEditorPin->SetMostRecentlyUsedSceneOutliner(SceneOutliner->GetOutlinerIdentifier())
```

<a id="sym-1085074"></a>

## FActorMode::GetTypeSortPriority

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 420 · function

```
int32 FActorMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 420–442

```
422 Если (Item.IsA<FWorldTreeItem>())
424   Возвращает EItemSortOrder::World
426 Иначе
426   Если (Item.IsA<FLevelTreeItem>())
428     Возвращает EItemSortOrder::Level
430   Иначе
430     Если (Item.IsA<FFolderTreeItem>())
432       Возвращает EItemSortOrder::Folder
434     Иначе
434       Если (Item.IsA<FActorTreeItem>() || Item.IsA<FComponentTreeItem>() || Item.IsA<FActorDescTreeItem>())
436         Возвращает EItemSortOrder::Actor
440 Вызывает check(false)
441 Возвращает -1
```

<a id="sym-1085075"></a>

## FActorMode::ValidateDrop

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 444 · function

```
FSceneOutlinerDragValidationInfo FActorMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 444–754

```
446 Если (Payload.Has<FFolderTreeItem>())
448   Объявляет — FFolder::FRootObject TargetRootObject = DropTarget.GetRootObject();
449   Объявляет — FFolder::FRootObject CommonPayloadFoldersRootObject;
450   Объявляет — TArray<FName> PayloadFolders;
451   Объявляет — const bool bHasCommonRootObject = GetFolderNamesFromPayload(Payload, PayloadFolders, CommonPayloadFoldersRootObject);
452   Если (!bHasCommonRootObject)
454     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("CantMoveFoldersWithMultipleRoots", "Cannot move folders with multiple roots"))
456   Иначе
456     Если (CommonPayloadFoldersRootObject != TargetRootObject)
458       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("CantChangeFoldersRoot", "Cannot change folders root"))
462 Если (const FActorTreeItem* ActorItem = DropTarget.CastTo<FActorTreeItem>())
464   Объявляет — const AActor* ActorTarget = ActorItem->Actor.Get();
465   Если (!ActorTarget)
467     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
470   Объявляет — const ILevelInstanceInterface* LevelInstanceTarget = Cast<ILevelInstanceInterface>(ActorTarget);
471   Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
472   Если (LevelInstanceTarget)
474     Вызывает check(LevelInstanceSubsystem)
475     Если (!LevelInstanceTarget->IsEditing())
477       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_AttachToClosedLevelInstance", "Cannot attach to LevelInstance which is not being edited"))
480   Иначе
482     Если (Payload.Has<FFolderTreeItem>())
484       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("FoldersOnActorError", "Cannot attach folders to actors"))
487     Если (!Payload.Has<FActorTreeItem>())
489       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
493   Объявляет — FText AttachErrorMsg;
494   Объявляет — bool bCanAttach = true;
495   Объявляет — bool bDraggedOntoAttachmentParent = true;
496   Объявляет — const auto& DragActors = Payload.GetData<TWeakObjectPtr<AActor>>(SceneOutliner::FWeakActorSelector());
497   Перебор — for (const auto& DragActorPtr : DragActors)
499     Объявляет — AActor* DragActor = DragActorPtr.Get();
500     Если (DragActor)
502       Если (bCanAttach)
504         Если (LevelInstanceSubsystem)
507           Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(DragActor))
509             Если (!ParentLevelInstance->IsEditing())
511               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_RemoveEditingLevelInstance", "Cannot detach from a LevelInstance which is not being edited"))
515           Если (!LevelInstanceSubsystem->CanMoveActorToLevel(DragActor, &AttachErrorMsg))
517             Записывает в bCanAttach значение bDraggedOntoAttachmentParent = false
518             Выходит из ближайшего цикла или switch — break;
522         Если (DragActor->IsChildActor())
524           Записывает в AttachErrorMsg значение FText::Format(LOCTEXT("Error_AttachChildActor", "Cannot move {0} as it is a child actor."), FText::FromString(DragActor->GetActorLabel()))
525           Записывает в bCanAttach значение bDraggedOntoAttachmentParent = false
526           Выходит из ближайшего цикла или switch — break;
528         Если (!LevelInstanceTarget && !GEditor->CanParentActors(ActorTarget, DragActor, &AttachErrorMsg))
530           Записывает в bCanAttach значение false
534       Если (DragActor->GetSceneOutlinerParent() != ActorTarget)
536         Записывает в bDraggedOntoAttachmentParent значение false
541   Объявляет — const FText ActorLabel = FText::FromString(ActorTarget->GetActorLabel());
542   Если (bDraggedOntoAttachmentParent)
544     Перебор — for (const auto& DragActorPtr : DragActors)
546       Объявляет — AActor* DragActor = DragActorPtr.Get();
547       Если (!DragActor->EditorCanDetachFrom(DragActor->GetSceneOutlinerParent(), AttachErrorMsg))
550         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, AttachErrorMsg)
554     Если (DragActors.Num() == 1)
556       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleDetach, ActorLabel)
558     Иначе
560       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleMultipleDetach, ActorLabel)
563   Иначе
563     Если (bCanAttach)
565       Если (DragActors.Num() == 1)
567         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleAttach, ActorLabel)
569       Иначе
571         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleMultipleAttach, ActorLabel)
574     Иначе
576       Если (DragActors.Num() == 1)
578         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, AttachErrorMsg)
580       Иначе
582         Объявляет — const FText ReasonText = FText::Format(LOCTEXT("DropOntoText", "{0}. {1}"), ActorLabel, AttachErrorMsg);
583         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleMultipleAttach, ReasonText)
587 Иначе
587   Если (DropTarget.IsA<FFolderTreeItem>() || DropTarget.IsA<FWorldTreeItem>() || DropTarget.IsA<FLevelTreeItem>())
589     Объявляет — const FFolderTreeItem* FolderItem = DropTarget.CastTo<FFolderTreeItem>();
590     Объявляет — const FWorldTreeItem* WorldItem = DropTarget.CastTo<FWorldTreeItem>();
591     Объявляет — const FLevelTreeItem* LevelItem = DropTarget.CastTo<FLevelTreeItem>();
593     Объявляет — const FFolder DestinationPath = FolderItem ? FolderItem->GetFolder() : (LevelItem ? FFolder(FFolder::GetOptionalFolderRootObject(LevelItem->Level.Get()).Get(FFolder::GetInvalidRootObject())) : GetWorldDefaultRootFolder());
594     Объявляет — const FFolder::FRootObject& DestinationRootObject = DestinationPath.GetRootObject();
595     Объявляет — ILevelInstanceInterface* LevelInstanceTarget = Cast<ILevelInstanceInterface>(DestinationPath.GetRootObjectPtr());
596     Если (LevelInstanceTarget && !LevelInstanceTarget->IsEditing())
598       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_DragInNonEditingLevelInstance", "Cannot drag into a LevelInstance which is not being edited"))
601     Если (Payload.Has<FFolderTreeItem>())
603       Объявляет — FFolder::FRootObject CommonFolderRootObject;
604       Объявляет — TArray<FName> DraggedFolders;
605       Если (GetFolderNamesFromPayload(Payload, DraggedFolders, CommonFolderRootObject))
608         Перебор — for (const FName& DraggedFolder : DraggedFolders)
610           Объявляет — const FName Leaf = FEditorFolderUtils::GetLeafName(DraggedFolder);
611           Объявляет — const FName Parent = FEditorFolderUtils::GetParentPath(DraggedFolder);
613           Если ((CommonFolderRootObject != DestinationRootObject) && FFolder::IsRootObjectValid(CommonFolderRootObject) && FFolder::IsRootObjectValid(DestinationRootObject))
615             Объявляет — FFormatNamedArguments Args;
616             Вызывает Args.Add(TEXT("SourceName"), FText::FromName(Leaf))
617             Объявляет — FText Text = FText::Format(LOCTEXT("CantChangeFolderRoot", "Cannot change {SourceName} folder root"), Args);
618             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
621           Если (Parent == DestinationPath.GetPath())
623             Объявляет — FFormatNamedArguments Args;
624             Вызывает Args.Add(TEXT("SourceName"), FText::FromName(Leaf))
626             Объявляет — FText Text;
627             Если (DestinationPath.IsNone())
629               Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssignedRoot", "{SourceName} is already assigned to root"), Args)
631             Иначе
633               Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
634               Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssigned", "{SourceName} is already assigned to {DestPath}"), Args)
637             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
640           Объявляет — const FString DragFolderPath = DraggedFolder.ToString();
641           Объявляет — const FString LeafName = Leaf.ToString();
642           Объявляет — const FString DstFolderPath = DestinationPath.IsNone() ? FString() : DestinationPath.ToString();
643           Объявляет — const FString NewPath = DstFolderPath / LeafName;
645           Если (FActorFolders::Get().ContainsFolder(*RepresentingWorld, FFolder(DestinationRootObject, FName(*NewPath))))
648             Объявляет — FFormatNamedArguments Args;
649             Вызывает Args.Add(TEXT("DragName"), FText::FromString(LeafName))
650             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("FolderAlreadyExistsRoot", "A folder called \"{DragName}\" already exists at this level"), Args))
653           Иначе
653             Если (DragFolderPath == DstFolderPath || DstFolderPath.StartsWith(DragFolderPath + "/"))
656               Объявляет — FFormatNamedArguments Args;
657               Вызывает Args.Add(TEXT("FolderPath"), FText::FromName(DraggedFolder))
658               Возвращает FSceneOutlinerDragValidationInfo( ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("ChildOfItself", "Cannot move \"{FolderPath}\" to be a child of itself"), Args))
666     Если (Payload.Has<FActorTreeItem>())
668       Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
670       Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : Payload.GetData<TWeakObjectPtr<AActor>>(SceneOutliner::FWeakActorSelector()))
672         Объявляет — const AActor* Actor = WeakActor.Get();
674         Объявляет — bool bActorContainedInLevelInstance = false;
675         Если (LevelInstanceSubsystem)
677           Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
679             Если (!ParentLevelInstance->IsEditing())
681               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_RemoveEditingLevelInstance", "Cannot detach from a LevelInstance which is not being edited"))
683             Записывает в bActorContainedInLevelInstance значение true
686           Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
688             Объявляет — FText Reason;
689             Если (!LevelInstanceSubsystem->CanMoveActorToLevel(Actor, &Reason))
691               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Reason)
696         Если (Actor->IsChildActor())
698           Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("Error_AttachChildActor", "Cannot move {0} as it is a child actor."), FText::FromString(Actor->GetActorLabel())))
700         Иначе
700           Если ((Actor->GetFolderRootObject() != DestinationRootObject) && FFolder::IsRootObjectValid(Actor->GetFolderRootObject()) && FFolder::IsRootObjectValid(DestinationRootObject))
702             Объявляет — FFormatNamedArguments Args;
703             Вызывает Args.Add(TEXT("SourceName"), FText::FromString(Actor->GetActorLabel()))
704             Объявляет — FText Text = FText::Format(LOCTEXT("CantChangeActorRoot", "Cannot change {SourceName} folder root"), Args);
705             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
707           Иначе
707             Если (Actor->GetFolder() == DestinationPath && !Actor->GetSceneOutlinerParent() && !bActorContainedInLevelInstance)
709               Объявляет — FFormatNamedArguments Args;
710               Вызывает Args.Add(TEXT("SourceName"), FText::FromString(Actor->GetActorLabel()))
712               Объявляет — FText Text;
713               Если (DestinationPath.IsNone())
715                 Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssignedRoot", "{SourceName} is already assigned to root"), Args)
717               Иначе
719                 Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
720                 Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssigned", "{SourceName} is already assigned to {DestPath}"), Args)
723               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
725             Иначе
725               Если (Actor->GetSceneOutlinerParent())
727                 Объявляет — FText DetachErrorMsg;
728                 Если (!Actor->EditorCanDetachFrom(Actor->GetSceneOutlinerParent(), DetachErrorMsg))
730                   Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, DetachErrorMsg)
737     Если (DestinationPath.IsNone())
739       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, LOCTEXT("MoveToRoot", "Move to root"))
741     Иначе
743       Объявляет — FFormatNamedArguments Args;
744       Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
745       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FText::Format(LOCTEXT("MoveInto", "Move into \"{DestPath}\""), Args))
748   Иначе
748     Если (DropTarget.IsA<FComponentTreeItem>())
751       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
753 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-1085076"></a>

## FActorMode::CreateDragDropOperation

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 756 · function

```
TSharedPtr<FDragDropOperation> FActorMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

AST · строки 756–788

```
758 Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(InTreeItems);
761 Если (DraggedObjects.Has<FActorTreeItem>() && !DraggedObjects.Has<FFolderTreeItem>())
763   Возвращает FActorDragDropGraphEdOp::New(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(SceneOutliner::FWeakActorSelector()))
766 Объявляет — TSharedPtr<FSceneOutlinerDragDropOp> OutlinerOp = MakeShareable(new FSceneOutlinerDragDropOp());
768 Если (DraggedObjects.Has<FActorTreeItem>())
770   Объявляет — TSharedPtr<FActorDragDropOp> ActorOperation = MakeShareable(new FActorDragDropGraphEdOp);
771   Вызывает ActorOperation->Init(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(SceneOutliner::FWeakActorSelector()))
772   Вызывает OutlinerOp->AddSubOp(ActorOperation)
775 Если (DraggedObjects.Has<FFolderTreeItem>())
777   Объявляет — FFolder::FRootObject CommonRootObject;
778   Объявляет — TArray<FName> DraggedFolders;
779   Если (GetFolderNamesFromPayload(DraggedObjects, DraggedFolders, CommonRootObject))
781     Объявляет — TSharedPtr<FFolderDragDropOp> FolderOperation = MakeShareable(new FFolderDragDropOp);
782     Вызывает FolderOperation->Init(DraggedFolders, RepresentingWorld.Get(), CommonRootObject)
783     Вызывает OutlinerOp->AddSubOp(FolderOperation)
786 Вызывает OutlinerOp->Construct()
787 Возвращает OutlinerOp
```

<a id="sym-1085077"></a>

## FActorMode::ParseDragDrop

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 790 · function

```
bool FActorMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

AST · строки 790–829

```
792 Если (Operation.IsOfType<FSceneOutlinerDragDropOp>())
794   Объявляет — const auto& OutlinerOp = static_cast<const FSceneOutlinerDragDropOp&>(Operation);
795   Если (const auto& FolderOp = OutlinerOp.GetSubOp<FFolderDragDropOp>())
797     Перебор — for (const auto& Folder : FolderOp->Folders)
799       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(FFolder(FolderOp->RootObject, Folder)))
802   Если (const auto& ActorOp = OutlinerOp.GetSubOp<FActorDragDropOp>())
804     Перебор — for (const TWeakObjectPtr<AActor>& Actor : ActorOp->Actors)
806       Если (!Actor.IsValid())
808         Переходит к следующей итерации — continue;
810       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(Actor.Get()))
813   Возвращает true
815 Иначе
815   Если (Operation.IsOfType<FActorDragDropOp>())
817     Перебор — for (const TWeakObjectPtr<AActor>& Actor : static_cast<const FActorDragDropOp&>(Operation).Actors)
819       Если (!Actor.IsValid())
821         Переходит к следующей итерации — continue;
823       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(Actor.Get()))
825     Возвращает true
828 Возвращает false
```

<a id="sym-1085078"></a>

## FActorMode::OnDrop

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 831 · function

```
void FActorMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 831–1098

```
833 Если (const FActorTreeItem* ActorItem = DropTarget.CastTo<FActorTreeItem>())
835   Объявляет — AActor* DropActor = ActorItem->Actor.Get();
836   Если (!DropActor)
838     Завершает вызов без значения
841   Объявляет — FMessageLog EditorErrors("EditorErrors");
842   Вызывает EditorErrors.NewPage(LOCTEXT("ActorAttachmentsPageLabel", "Actor attachment"))
844   Если (ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleMultipleDetach || ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleDetach)
846     Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_DetachActors", "Detach actors"));
848     Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = Payload.GetData<TWeakObjectPtr<AActor>>(SceneOutliner::FWeakActorSelector());
849     Перебор — for (const auto& WeakActor : DraggedActors)
851       Если (auto* DragActor = WeakActor.Get())
854         Объявляет — USceneComponent* RootComp = DragActor->GetRootComponent();
855         Если (RootComp && RootComp->GetAttachParent())
857           Объявляет — AActor* OldParent = RootComp->GetAttachParent()->GetOwner();
859           Вызывает OldParent->Modify(/*bAlwaysMarkDirty=*/false)
860           Вызывает RootComp->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
862           Вызывает DragActor->SetFolderPath_Recursively(OldParent->GetFolderPath())
867   Иначе
867     Если (ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleMultipleAttach || ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleAttach)
871       Если (ILevelInstanceInterface* TargetLevelInstance = Cast<ILevelInstanceInterface>(DropActor))
873         Вызывает check(TargetLevelInstance->IsEditing())
874         Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_MoveActorsToLevelInstance", "Move actors to LevelInstance"));
876         Объявляет — const FFolder DestinationPath = FFolder(FFolder::FRootObject(DropActor));
877         Объявляет — auto MoveToDestination = [&DestinationPath](FFolderTreeItem& Item) { Item.MoveTo(DestinationPath); };
881         Вызывает Payload.ForEachItem<FFolderTreeItem>(MoveToDestination)
884         Объявляет — TArray<AActor*> DraggedActors = Payload.GetData<AActor*>(SceneOutliner::FActorSelector());
885         Перебор — for (auto& Actor : DraggedActors)
887           Вызывает Actor->SetFolderPath_Recursively(FName())
890         Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
891         Вызывает check(LevelInstanceSubsystem)
892         Вызывает LevelInstanceSubsystem->MoveActorsTo(TargetLevelInstance, DraggedActors)
894       Иначе
896         Объявляет — auto PerformAttachment = [this](FName SocketName, TWeakObjectPtr<AActor> Parent, const TArray<TWeakObjectPtr<AActor>> NewAttachments) { AActor* ParentActor = Parent.Get(); if (ParentActor) { TArray<TWeakObjectPtr<AActor>> AttachedActors; // modify parent and child const FScopedTransaction Transaction(LOCTEXT("UndoAction_PerformAttachment", "Attach actors")); // Attach each child for (auto& Child : NewAttachments) { AActor* ChildActor = Child.Get(); if (GEditor->CanParentActors(ParentActor, ChildActor)) { GEditor->ParentActors(ParentActor, ChildActor, SocketName); AttachedActors.Add(ChildActor); } } OnActorsAttached(ParentActor, AttachedActors); } };
919         Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = Payload.GetData<TWeakObjectPtr<AActor>>(SceneOutliner::FWeakActorSelector());
922         Объявляет — USceneComponent* Component = DropActor->GetRootComponent();
923         Если ((Component != NULL) && (Component->HasAnySockets()))
926           Вызывает FSlateApplication::Get().PushMenu( SceneOutliner->AsShared(), FWidgetPath(), SNew(SSocketChooserPopup) .SceneComponent(Component) .OnSocketChosen_Lambda(PerformAttachment, DropActor, MoveTemp(DraggedActors)), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::TypeInPopup) )
936         Иначе
938           Вызывает PerformAttachment(NAME_None, DropActor, MoveTemp(DraggedActors))
944   Вызывает EditorErrors.Notify(NSLOCTEXT("ActorAttachmentError", "AttachmentsFailed", "Attachments Failed!"))
946 Иначе
946   Если (DropTarget.IsA<FFolderTreeItem>() || DropTarget.IsA<FWorldTreeItem>() || DropTarget.IsA<FLevelTreeItem>())
948     Объявляет — const FFolderTreeItem* FolderItem = DropTarget.CastTo<FFolderTreeItem>();
949     Объявляет — const FWorldTreeItem* WorldItem = DropTarget.CastTo<FWorldTreeItem>();
950     Объявляет — const FLevelTreeItem* LevelItem = DropTarget.CastTo<FLevelTreeItem>();
952     Объявляет — const FFolder DestinationPath = FolderItem ? FolderItem->GetFolder() : (LevelItem ? FFolder(FFolder::GetOptionalFolderRootObject(LevelItem->Level.Get()).Get(FFolder::GetInvalidRootObject())) : GetWorldDefaultRootFolder());
954     Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveOutlinerItems", "Move World Outliner Items"));
956     Объявляет — auto MoveToDestination = [&DestinationPath](FFolderTreeItem& Item) { Item.MoveTo(DestinationPath); };
960     Вызывает Payload.ForEachItem<FFolderTreeItem>(MoveToDestination)
963     Если (Payload.Has<FActorTreeItem>())
965       Объявляет — TSet<const AActor*> ParentActors;
966       Объявляет — TSet<const AActor*> ChildActors;
968       Объявляет — TArray<AActor*> MovingActorsToValidRootObject;
969       Вызывает Payload.ForEachItem<FActorTreeItem>([&DestinationPath, &ParentActors, &ChildActors, &MovingActorsToValidRootObject](const FActorTreeItem& ActorItem) { AActor* Actor = ActorItem.Actor.Get(); if (Actor) { // First mark this object as a parent, then set its children's path ParentActors.Add(Actor); const FFolder SrcFolder = Actor->GetFolder(); // If the folder root object changes, 1st pass will put actors at root. 2nd pass will set the destination path. FName NewPath = (SrcFolder.GetRootObject() == DestinationPath.GetRootObject()) ? DestinationPath.GetPath() : NAME_None; Actor->SetFolderPath(NewPath); FActorEditorUtils::TraverseActorTree_ParentFirst(Actor, [&](AActor* InActor) { ChildActors.Add(InActor); InActor->SetFolderPath(NewPath); return true; }, false); if ((Actor->GetFolderRootObject() != DestinationPath.GetRootObject()) && SrcFolder.IsRootObjectPersistentLevel() && (DestinationPath.IsRootObjectValid() && !DestinationPath.IsRootObjectPersistentLevel())) { MovingActorsToValidRootObject.Add(Actor); } } })
997       Перебор — for (const AActor* Parent : ParentActors)
999         Объявляет — auto* RootComp = Parent->GetRootComponent();
1002         Если (RootComp && RootComp->GetAttachParent() && !ChildActors.Contains(Parent))
1004           Если (AActor* OldParentActor = RootComp->GetAttachParent()->GetOwner())
1007             Вызывает OldParentActor->Modify(/*bAlwaysMarkDirty=*/false)
1009           Вызывает RootComp->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
1013       Объявляет — auto MoveActorsToLevel = [](const TArray<AActor*>& InActorsToMove, ULevel* InDestLevel, const FName& InDestinationPath) { // We are moving actors to another level const bool bWarnAboutReferences = true; const bool bWarnAboutRenaming = true; const bool bMoveAllOrFail = true; TArray<AActor*> MovedActors; if (!EditorLevelUtils::MoveActorsToLevel(InActorsToMove, InDestLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, &MovedActors)) { UE_LOGF(LogActorMode, Warning, "Failed to move actors because not all actors could be moved"); } // Once moved, update actors folder path for (AActor* Actor : MovedActors) { Actor->SetFolderPath_Recursively(InDestinationPath); } };
1031       Если (DestinationPath.IsRootObjectPersistentLevel())
1033         Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
1034         Вызывает check(LevelInstanceSubsystem)
1035         Объявляет — ULevel* DestinationLevel = RepresentingWorld->PersistentLevel;
1036         Вызывает check(DestinationLevel)
1038         Объявляет — TArray<AActor*> LevelInstanceActorsToMove;
1039         Объявляет — TArray<AActor*> ActorsToMoveToPersistentLevel;
1040         Вызывает Payload.ForEachItem<FActorTreeItem>([LevelInstanceSubsystem, &LevelInstanceActorsToMove, &ActorsToMoveToPersistentLevel](const FActorTreeItem& ActorItem) { AActor* Actor = ActorItem.Actor.Get(); if (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor)) { check(ParentLevelInstance->IsEditing()); LevelInstanceActorsToMove.Add(Actor); } else { const FFolder ActorSrcFolder = Actor->GetFolder(); if (ActorSrcFolder.IsRootObjectValid() && !ActorSrcFolder.IsRootObjectPersistentLevel()) { ActorsToMoveToPersistentLevel.Add(Actor); } } })
1059         Если (LevelInstanceActorsToMove.Num() > 0)
1061           Объявляет — TArray<AActor*> MovedActors;
1062           Вызывает LevelInstanceSubsystem->MoveActorsToLevel(LevelInstanceActorsToMove, DestinationLevel, &MovedActors)
1064           Перебор — for (AActor* Actor : MovedActors)
1066             Вызывает Actor->SetFolderPath_Recursively(DestinationPath.GetPath())
1069         Если (ActorsToMoveToPersistentLevel.Num() > 0)
1071           Вызывает MoveActorsToLevel(ActorsToMoveToPersistentLevel, DestinationLevel, DestinationPath.GetPath())
1074       Иначе
1074         Если (MovingActorsToValidRootObject.Num())
1076           Если (ILevelInstanceInterface* TargetLevelInstance = Cast<ILevelInstanceInterface>(DestinationPath.GetRootObjectPtr()))
1079             Вызывает check(TargetLevelInstance->IsEditing())
1081             Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
1082             Вызывает check(LevelInstanceSubsystem)
1083             Объявляет — TArray<AActor*> MovedActors;
1084             Вызывает LevelInstanceSubsystem->MoveActorsTo(TargetLevelInstance, MovingActorsToValidRootObject, &MovedActors)
1086             Перебор — for (AActor* Actor : MovedActors)
1088               Вызывает Actor->SetFolderPath_Recursively(DestinationPath.GetPath())
1091           Иначе
1091             Если (ULevel* DestinationLevel = Cast<ULevel>(DestinationPath.GetRootObjectPtr()))
1093               Вызывает MoveActorsToLevel(MovingActorsToValidRootObject, DestinationLevel, DestinationPath.GetPath())
```

<a id="sym-1085079"></a>

## FActorMode::OnDrop::__anon13d31e630702

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 878 · function

```
FActorMode::OnDrop::__anon13d31e630702(FFolderTreeItem& Item)
```

Лямбда AST · строки 878–880

```
877 Захват лямбды — [&DestinationPath]
879 Вызывает Item.MoveTo(DestinationPath)
```

<a id="sym-1085080"></a>

## FActorMode::OnDrop::__anon13d31e630802

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 897 · function

```
FActorMode::OnDrop::__anon13d31e630802(FName SocketName, TWeakObjectPtr<AActor> Parent, const TArray<TWeakObjectPtr<AActor>> NewAttachments)
```

Лямбда AST · строки 897–917

```
896 Захват лямбды — [this]
898 Объявляет — AActor* ParentActor = Parent.Get();
899 Если (ParentActor)
901   Объявляет — TArray<TWeakObjectPtr<AActor>> AttachedActors;
903   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_PerformAttachment", "Attach actors"));
906   Перебор — for (auto& Child : NewAttachments)
908     Объявляет — AActor* ChildActor = Child.Get();
909     Если (GEditor->CanParentActors(ParentActor, ChildActor))
911       Вызывает GEditor->ParentActors(ParentActor, ChildActor, SocketName)
912       Вызывает AttachedActors.Add(ChildActor)
915   Вызывает OnActorsAttached(ParentActor, AttachedActors)
```

<a id="sym-1085081"></a>

## FActorMode::OnDrop::__anon13d31e630902

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 957 · function

```
FActorMode::OnDrop::__anon13d31e630902(FFolderTreeItem& Item)
```

Лямбда AST · строки 957–959

```
956 Захват лямбды — [&DestinationPath]
958 Вызывает Item.MoveTo(DestinationPath)
```

<a id="sym-1085082"></a>

## FActorMode::OnDrop::__anon13d31e630a02

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 970 · function

```
FActorMode::OnDrop::__anon13d31e630a02(const FActorTreeItem& ActorItem)
```

Лямбда AST · строки 970–994

```
969 Захват лямбды — [&DestinationPath, &ParentActors, &ChildActors, &MovingActorsToValidRootObject]
971 Объявляет — AActor* Actor = ActorItem.Actor.Get();
972 Если (Actor)
975   Вызывает ParentActors.Add(Actor)
977   Объявляет — const FFolder SrcFolder = Actor->GetFolder();
980   Объявляет — FName NewPath = (SrcFolder.GetRootObject() == DestinationPath.GetRootObject()) ? DestinationPath.GetPath() : NAME_None;
982   Вызывает Actor->SetFolderPath(NewPath)
983   Вызывает FActorEditorUtils::TraverseActorTree_ParentFirst(Actor, [&](AActor* InActor) { ChildActors.Add(InActor); InActor->SetFolderPath(NewPath); return true; }, false)
989   Если ((Actor->GetFolderRootObject() != DestinationPath.GetRootObject()) && SrcFolder.IsRootObjectPersistentLevel() && (DestinationPath.IsRootObjectValid() && !DestinationPath.IsRootObjectPersistentLevel()))
991     Вызывает MovingActorsToValidRootObject.Add(Actor)
```

<a id="sym-1085083"></a>

## FActorMode::OnDrop::__anon13d31e630a02::__anon13d31e630b02

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 983 · function

```
FActorMode::OnDrop::__anon13d31e630a02::__anon13d31e630b02(AActor* InActor)
```

Лямбда AST · строки 983–987

```
983 Захват лямбды — [&]
984 Вызывает ChildActors.Add(InActor)
985 Вызывает InActor->SetFolderPath(NewPath)
986 Возвращает true
```

<a id="sym-1085084"></a>

## FActorMode::OnDrop::__anon13d31e630c02

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 1014 · function

```
FActorMode::OnDrop::__anon13d31e630c02(const TArray<AActor*>& InActorsToMove, ULevel* InDestLevel, const FName& InDestinationPath)
```

Лямбда AST · строки 1014–1029

```
1013 Захват лямбды — []
1016 Объявляет — const bool bWarnAboutReferences = true;
1017 Объявляет — const bool bWarnAboutRenaming = true;
1018 Объявляет — const bool bMoveAllOrFail = true;
1019 Объявляет — TArray<AActor*> MovedActors;
1020 Если (!EditorLevelUtils::MoveActorsToLevel(InActorsToMove, InDestLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, &MovedActors))
1022   Вызывает UE_LOGF(LogActorMode, Warning, "Failed to move actors because not all actors could be moved")
1025 Перебор — for (AActor* Actor : MovedActors)
1027   Вызывает Actor->SetFolderPath_Recursively(InDestinationPath)
```

<a id="sym-1085085"></a>

## FActorMode::OnDrop::__anon13d31e630d02

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 1041 · function

```
FActorMode::OnDrop::__anon13d31e630d02(const FActorTreeItem& ActorItem)
```

Лямбда AST · строки 1041–1056

```
1040 Захват лямбды — [LevelInstanceSubsystem, &LevelInstanceActorsToMove, &ActorsToMoveToPersistentLevel]
1042 Объявляет — AActor* Actor = ActorItem.Actor.Get();
1043 Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
1045   Вызывает check(ParentLevelInstance->IsEditing())
1046   Вызывает LevelInstanceActorsToMove.Add(Actor)
1048 Иначе
1050   Объявляет — const FFolder ActorSrcFolder = Actor->GetFolder();
1051   Если (ActorSrcFolder.IsRootObjectValid() && !ActorSrcFolder.IsRootObjectPersistentLevel())
1053     Вызывает ActorsToMoveToPersistentLevel.Add(Actor)
```

<a id="sym-1085086"></a>

## FActorMode::GetFolderNamesFromPayload

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 1100 · function

```
bool FActorMode::GetFolderNamesFromPayload(const FSceneOutlinerDragDropPayload & InPayload,TArray<FName> & OutFolders,FFolder::FRootObject & OutCommonRootObject) const
```

AST · строки 1100–1103

```
1102 Возвращает FFolder::GetFolderPathsAndCommonRootObject(InPayload.GetData<FFolder>(SceneOutliner::FFolderPathSelector()), OutFolders, OutCommonRootObject)
```

<a id="sym-1085087"></a>

## FActorMode::GetWorldDefaultRootFolder

Source/Editor/SceneOutliner/Private/ActorMode.cpp, строка 1105 · function

```
FFolder FActorMode::GetWorldDefaultRootFolder() const
```

AST · строки 1105–1108

```
1107 Возвращает FFolder::GetWorldRootFolder(RepresentingWorld.Get())
```

<a id="sym-1085088"></a>

## FActorModeInteractive::FActorModeInteractive

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 10 · function

```
FActorModeInteractive::FActorModeInteractive(const FActorModeParams & Params)
```

AST · строки 10–23

```
11 Инициализирует — : FActorMode(Params)
13 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &FActorModeInteractive::OnLevelSelectionChanged)
14 Вызывает USelection::SelectObjectEvent.AddRaw(this, &FActorModeInteractive::OnLevelSelectionChanged)
16 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FActorModeInteractive::OnMapChange)
17 Вызывает FEditorDelegates::NewCurrentLevel.AddRaw(this, &FActorModeInteractive::OnNewCurrentLevel)
19 Вызывает FCoreDelegates::OnActorLabelChanged.AddRaw(this, &FActorModeInteractive::OnActorLabelChanged)
20 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FActorModeInteractive::OnObjectsReplaced)
21 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FActorModeInteractive::OnPostLoadMapWithWorld)
22 Вызывает GEngine->OnLevelActorRequestRename().AddRaw(this, &FActorModeInteractive::OnLevelActorRequestsRename)
```

<a id="sym-1085089"></a>

## FActorModeInteractive::~FActorModeInteractive

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 25 · function

```
FActorModeInteractive::~FActorModeInteractive()
```

AST · строки 25–37

```
27 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
28 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
30 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
31 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
33 Вызывает FCoreDelegates::OnActorLabelChanged.RemoveAll(this)
34 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
35 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
36 Вызывает GEngine->OnLevelActorRequestRename().RemoveAll(this)
```

<a id="sym-1085090"></a>

## FActorModeInteractive::OnMapChange

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 39 · function

```
void FActorModeInteractive::OnMapChange(uint32 MapFlags)
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–43

```
42 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1085091"></a>

## FActorModeInteractive::OnNewCurrentLevel

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 45 · function

```
void FActorModeInteractive::OnNewCurrentLevel()
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–49

```
48 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1085092"></a>

## FActorModeInteractive::OnLevelSelectionChanged

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 51 · function

```
void FActorModeInteractive::OnLevelSelectionChanged(UObject * Obj)
```

AST · строки 51–91

```
53 Объявляет — const FSceneOutlinerFilterInfo* ShowOnlySelectedActorsFilter = FilterInfoMap.Find(TEXT("ShowOnlySelectedActors"));
56 Если (ShowOnlySelectedActorsFilter && ShowOnlySelectedActorsFilter->IsFilterActive())
58   Вызывает SceneOutliner->FullRefresh()
61 Иначе
61   Если (!SceneOutliner->GetIsReentrant())
63     Вызывает SceneOutliner->ClearSelection()
64     Вызывает SceneOutliner->RefreshSelection()
67     Если (const AActor* LastSelectedActor = GEditor->GetSelectedActors()->GetBottom<AActor>())
69       Если (bCollapseOutlinerTreeOnNewSelection)
71         Вызывает SceneOutliner->CollapseAll()
74       Если (FSceneOutlinerTreeItemPtr TreeItem = SceneOutliner->GetTreeItem(LastSelectedActor, false))
77         Если (bAlwaysFrameSelection)
79           Вызывает SceneOutliner->ScrollItemIntoView(TreeItem)
82       Иначе
84         Объявляет — SceneOutliner::ENewItemAction::Type Action = bAlwaysFrameSelection ? SceneOutliner::ENewItemAction::ScrollIntoView : SceneOutliner::ENewItemAction::Select;
86         Вызывает SceneOutliner->OnItemAdded(LastSelectedActor, Action)
```

<a id="sym-1085093"></a>

## FActorModeInteractive::OnLevelActorRequestsRename

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 93 · function

```
void FActorModeInteractive::OnLevelActorRequestsRename(const AActor * Actor)
```

AST · строки 93–117

```
95 Объявляет — TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
97 Если (TSharedPtr<ILevelEditor> LevelEditorPin = LevelEditor.Pin())
102   Если (SceneOutliner == LevelEditorPin->GetMostRecentlyUsedSceneOutliner().Get())
104     Объявляет — const TArray<FSceneOutlinerTreeItemPtr>& SelectedItems = SceneOutliner->GetSelectedItems();
105     Если (SelectedItems.Num() > 0)
108       Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = SelectedItems[SelectedItems.Num() - 1];
109       Если (SceneOutliner->CanExecuteRenameRequest(*ItemToRename) && ItemToRename->CanInteract())
111         Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
112         Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
```

<a id="sym-1085094"></a>

## FActorModeInteractive::OnPostLoadMapWithWorld

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 119 · function

```
void FActorModeInteractive::OnPostLoadMapWithWorld(UWorld * World)
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-1085095"></a>

## FActorModeInteractive::OnActorLabelChanged

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 124 · function

```
void FActorModeInteractive::OnActorLabelChanged(AActor * ChangedActor)
```

AST · строки 124–139

```
126 Если (!ensure(ChangedActor))
128   Завершает вызов без значения
131 Если (IsActorDisplayable(ChangedActor) && RepresentingWorld.Get() == ChangedActor->GetWorld())
134   Если (FSceneOutlinerTreeItemPtr Item = CreateItemFor<FActorTreeItem>(ChangedActor, true))
136     Вызывает SceneOutliner->OnItemLabelChanged(Item)
```

<a id="sym-1085096"></a>

## FActorModeInteractive::OnObjectsReplaced

Source/Editor/SceneOutliner/Private/ActorModeInteractive.cpp, строка 141 · function

```
void FActorModeInteractive::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 141–154

```
143 Перебор — for (const TPair<UObject*, UObject*>& Pair : ReplacementMap)
145   Объявляет — AActor* Actor = Cast<AActor>(Pair.Value);
146   Если (Actor && RepresentingWorld.Get() == Actor->GetWorld() && IsActorDisplayable(Actor))
148     Если (FSceneOutlinerTreeItemPtr Item = CreateItemFor<FActorTreeItem>(Actor, true))
150       Вызывает SceneOutliner->OnItemLabelChanged(Item)
```

<a id="sym-1085097"></a>

## FActorPickingMode::FActorPickingMode

Source/Editor/SceneOutliner/Private/ActorPickingMode.cpp, строка 7 · function

```
FActorPickingMode::FActorPickingMode(const FActorModeParams & Params,FOnSceneOutlinerItemPicked OnItemPickedDelegate)
```

AST · строки 7–11

```
8 Инициализирует — : FActorMode(Params) , OnItemPicked(OnItemPickedDelegate)
10 Пустое тело функции.
```

<a id="sym-1085098"></a>

## FActorPickingMode::OnItemSelectionChanged

Source/Editor/SceneOutliner/Private/ActorPickingMode.cpp, строка 13 · function

```
void FActorPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 13–26

```
17 Объявляет — auto SelectedItems = SceneOutliner->GetSelectedItems();
18 Если (SelectedItems.Num() > 0)
20   Объявляет — auto FirstItem = SelectedItems[0];
21   Если (FirstItem->CanInteract())
23     Вызывает OnItemPicked.ExecuteIfBound(FirstItem.ToSharedRef())
```

<a id="sym-1085099"></a>

## FActorPickingMode::OnFilterTextCommited

Source/Editor/SceneOutliner/Private/ActorPickingMode.cpp, строка 28 · function

```
void FActorPickingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

AST · строки 28–40

```
33 Объявляет — TArray<FActorTreeItem*> Actors;
34 Вызывает Selection.Get(Actors)
35 Если (Actors.Num() == 1 && Actors[0])
38   Вызывает SceneOutliner->SetItemSelection(Actors[0]->AsShared(), true, ESelectInfo::OnKeyPress)
```

<a id="sym-1085100"></a>

## FActorPickingMode::CreateViewContent

Source/Editor/SceneOutliner/Private/ActorPickingMode.cpp, строка 42 · function

```
void FActorPickingMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

Передаёт управление FActorMode::BuildWorldPickerMenu с аргументами MenuBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает FActorMode::BuildWorldPickerMenu(MenuBuilder)
```

<a id="sym-1085101"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 34 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1085102"></a>

## SActorTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 39 · function

```
SActorTreeLabel::SLATE_BEGIN_ARGS(SActorTreeLabel)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1085103"></a>

## SActorTreeLabel::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 40 · function

```
SActorTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 40–109

```
44 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
46 Записывает в TreeItemPtr значение StaticCastSharedRef<FActorTreeItem>(ActorItem.AsShared())
47 Записывает в ActorPtr значение ActorItem.Actor
49 Записывает в HighlightText значение SceneOutliner.GetFilterHighlightText()
51 Объявляет — const bool bShouldUseMiddleEllipsis = GetDefault<UEditorStyleSettings>()->bEnableMiddleEllipsis;
53 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineTextBlock;
55 Объявляет — auto MainContent = SNew(SHorizontalBox) // Main actor label + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Text(this, &SActorTreeLabel::GetDisplayText) .ToolTipText(this, &SActorTreeLabel::GetTooltipText) .HighlightText(HighlightText) .ColorAndOpacity(this, &SActorTreeLabel::GetForegroundColorInternal) .OnTextCommitted(this, &SActorTreeLabel::OnLabelCommitted) .OnVerifyTextChanged(this, &SActorTreeLabel::OnVerifyItemLabelChanged) .OnEnterEditingMode(this, &SActorTreeLabel::OnEnterEditingMode) .OnExitEditingMode(this, &SActorTreeLabel::OnExitEditingMode) .IsSelected(FIsSelected::CreateSP(&InRow, &STableRow<FSceneOutlinerTreeItemPtr>::IsSelectedExclusively)) .OverflowPolicy(bShouldUseMiddleEllipsis ? ETextOverflowPolicy::MiddleEllipsis : TOptional<ETextOverflowPolicy>()) .IsReadOnly(this, &SActorTreeLabel::IsReadOnly) ];
75 Если (WeakSceneOutliner.Pin()->GetMode()->IsInteractive())
77   Вызывает ActorItem.RenameRequestEvent.BindSP(InlineTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
80 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(this, &SActorTreeLabel::GetIcon) .ToolTipText(this, &SActorTreeLabel::GetIconTooltip) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ MainContent ] ]
108 Вызывает SetForegroundColor(TAttribute<FSlateColor>::CreateRaw(this, &SActorTreeLabel::GetForegroundColorInternal))
```

<a id="sym-1085104"></a>

## SActorTreeLabel::GetDisplayText

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 116 · function

```
FText SActorTreeLabel::GetDisplayText() const
```

AST · строки 116–133

```
118 Если (const FSceneOutlinerTreeItemPtr TreeItem = TreeItemPtr.Pin())
120   Объявляет — const AActor* Actor = ActorPtr.Get();
121   Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
123     Если (!bInEditingMode)
125       Объявляет — FText IsCurrentSuffixText = LevelInstance->GetLoadedLevel() && LevelInstance->GetLoadedLevel()->IsCurrentLevel() ? FText(LOCTEXT("IsCurrentSuffix", " (Current)")) : FText::GetEmpty();
126       Возвращает FText::Format(LOCTEXT("LevelInstanceDisplay", "{0}{1}"), FText::FromString(TreeItem->GetDisplayString()), IsCurrentSuffixText)
129   Возвращает FText::FromString(TreeItem->GetDisplayString())
132 Возвращает FText()
```

<a id="sym-1085105"></a>

## SActorTreeLabel::GetTooltipText

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 135 · function

```
FText SActorTreeLabel::GetTooltipText() const
```

AST · строки 135–143

```
137 Если (const FSceneOutlinerTreeItemPtr TreeItem = TreeItemPtr.Pin())
139   Возвращает FText::FromString(TreeItem->GetDisplayString())
142 Возвращает FText()
```

<a id="sym-1085106"></a>

## SActorTreeLabel::GetIcon

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 145 · function

```
const FSlateBrush * SActorTreeLabel::GetIcon() const
```

AST · строки 145–179

```
147 Если (const AActor* Actor = ActorPtr.Get())
149   Если (WeakSceneOutliner.IsValid())
151     Объявляет — FName IconName = Actor->GetCustomIconName();
152     Если (IconName == NAME_None)
154       Записывает в IconName значение Actor->GetClass()->GetFName()
157     Объявляет — const FSlateBrush* CachedBrush = WeakSceneOutliner.Pin()->GetCachedIconForClass(IconName);
158     Если (CachedBrush != nullptr)
160       Возвращает CachedBrush
162     Иначе
165       Объявляет — const FSlateBrush* FoundSlateBrush = FClassIconFinder::FindIconForActor(Actor);
166       Вызывает WeakSceneOutliner.Pin()->CacheIconForClass(IconName, FoundSlateBrush)
167       Возвращает FoundSlateBrush
170   Иначе
172     Возвращает nullptr
175 Иначе
177   Возвращает FSlateIconFinder::FindIconForClass(AActor::StaticClass()).GetOptionalIcon()
```

<a id="sym-1085107"></a>

## SActorTreeLabel::GetIconOverlay

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 181 · function

```
const FSlateBrush * SActorTreeLabel::GetIconOverlay() const
```

AST · строки 181–198

```
183 Объявляет — static const FName SequencerActorTag(TEXT("SequencerActor"));
184 Объявляет — static const FName SequencerPreviewActorTag(TEXT("SequencerPreviewActor"));
186 Если (const AActor* Actor = ActorPtr.Get())
188   Если (Actor->ActorHasTag(SequencerPreviewActorTag))
190     Возвращает FAppStyle::GetBrush("Sequencer.ReplaceableIconOverlay")
192   Иначе
192     Если (Actor->ActorHasTag(SequencerActorTag))
194       Возвращает FAppStyle::GetBrush("Sequencer.SpawnableIconOverlay")
197 Возвращает nullptr
```

<a id="sym-1085108"></a>

## SActorTreeLabel::GetIconTooltip

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 200 · function

```
FText SActorTreeLabel::GetIconTooltip() const
```

AST · строки 200–237

```
202 Объявляет — auto TreeItem = TreeItemPtr.Pin();
203 Если (!TreeItem.IsValid())
205   Возвращает FText()
208 Объявляет — FText ToolTipText;
209 Если (AActor* Actor = ActorPtr.Get())
211   Записывает в ToolTipText значение FText::FromString(Actor->GetClass()->GetName())
212   Если (WeakSceneOutliner.Pin()->GetMode()->IsInteractive())
214     Объявляет — USceneComponent* RootComponent = Actor->GetRootComponent();
215     Если (RootComponent)
217       Объявляет — FFormatNamedArguments Args;
218       Вызывает Args.Add(TEXT("ActorClassName"), ToolTipText)
220       Если (RootComponent->Mobility == EComponentMobility::Static)
222         Записывает в ToolTipText значение FText::Format(LOCTEXT("ComponentMobility_Static", "{ActorClassName} with static mobility"), Args)
224       Иначе
224         Если (RootComponent->Mobility == EComponentMobility::Stationary)
226           Записывает в ToolTipText значение FText::Format(LOCTEXT("ComponentMobility_Stationary", "{ActorClassName} with stationary mobility"), Args)
228         Иначе
228           Если (RootComponent->Mobility == EComponentMobility::Movable)
230             Записывает в ToolTipText значение FText::Format(LOCTEXT("ComponentMobility_Movable", "{ActorClassName} with movable mobility"), Args)
236 Возвращает ToolTipText
```

<a id="sym-1085109"></a>

## SActorTreeLabel::GetForegroundColorInternal

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 243 · function

```
FSlateColor SActorTreeLabel::GetForegroundColorInternal() const
```

AST · строки 243–267

```
245 Объявляет — AActor* Actor = ActorPtr.Get();
248 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
250   Если (LevelInstance->IsEditing())
252     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
254   Иначе
254     Если (LevelInstance->IsEditingPropertyOverrides())
256       Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentBlue")
260 Объявляет — auto TreeItem = TreeItemPtr.Pin();
261 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem))
263   Возвращает BaseColor.GetValue()
266 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1085110"></a>

## SActorTreeLabel::OnVerifyItemLabelChanged

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 269 · function

```
bool SActorTreeLabel::OnVerifyItemLabelChanged(const FText & InLabel,FText & OutErrorMessage)
```

Возвращает результат FActorEditorUtils::ValidateActorName с аргументами InLabel, OutErrorMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает FActorEditorUtils::ValidateActorName(InLabel, OutErrorMessage)
```

<a id="sym-1085111"></a>

## SActorTreeLabel::OnLabelCommitted

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 274 · function

```
void SActorTreeLabel::OnLabelCommitted(const FText & InLabel,ETextCommit::Type InCommitInfo)
```

AST · строки 274–288

```
276 Объявляет — auto* Actor = ActorPtr.Get();
277 Если (Actor && Actor->IsActorLabelEditable() && !InLabel.ToString().Equals(Actor->GetActorLabel(), ESearchCase::CaseSensitive))
279   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SceneOutlinerRenameActorTransaction", "Rename Actor"));
280   Вызывает FActorLabelUtilities::RenameExistingActor(Actor, InLabel.ToString())
282   Объявляет — auto Outliner = WeakSceneOutliner.Pin();
283   Если (Outliner.IsValid())
285     Вызывает Outliner->SetKeyboardFocus()
```

<a id="sym-1085112"></a>

## SActorTreeLabel::OnEnterEditingMode

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 290 · function

```
void SActorTreeLabel::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 290–293

```
292 Записывает в bInEditingMode значение true
```

<a id="sym-1085113"></a>

## SActorTreeLabel::OnExitEditingMode

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 295 · function

```
void SActorTreeLabel::OnExitEditingMode()
```

Выполняет присваивание bInEditingMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–298

```
297 Записывает в bInEditingMode значение false
```

<a id="sym-1085114"></a>

## SActorTreeLabel::IsReadOnly

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 300 · function

```
bool SActorTreeLabel::IsReadOnly() const
```

AST · строки 300–304

```
302 Объявляет — AActor* Actor = ActorPtr.Get();
303 Возвращает !(Actor && Actor->IsActorLabelEditable() && CanExecuteRenameRequest(*TreeItemPtr.Pin()))
```

<a id="sym-1085115"></a>

## FActorTreeItem::FActorTreeItem

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 309 · function

```
FActorTreeItem::FActorTreeItem(AActor * InActor)
```

AST · строки 309–311

```
311 Инициализирует — : FActorTreeItem(Type, InActor)
311 Пустое тело функции.
```

<a id="sym-1085116"></a>

## FActorTreeItem::FActorTreeItem

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 313 · function

```
FActorTreeItem::FActorTreeItem(FSceneOutlinerTreeItemType TypeIn,AActor * InActor)
```

AST · строки 313–325

```
314 Инициализирует — : IActorBaseTreeItem(TypeIn) , Actor(InActor) , ID(InActor)
318 Вызывает check(InActor)
320 Вызывает UpdateDisplayStringInternal()
322 Записывает в Flags.bIsExpanded значение InActor->bDefaultOutlinerExpansionState
324 Записывает в bExistsInCurrentWorldAndPIE значение GEditor->ObjectsThatExistInEditorWorld.Get(InActor)
```

<a id="sym-1085117"></a>

## FActorTreeItem::GetID

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 327 · function

```
FSceneOutlinerTreeItemID FActorTreeItem::GetID() const
```

AST · строки 327–330

```
329 Возвращает ID
```

<a id="sym-1085118"></a>

## FActorTreeItem::GetRootObject

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 332 · function

```
FFolder::FRootObject FActorTreeItem::GetRootObject() const
```

AST · строки 332–336

```
334 Объявляет — AActor* ActorPtr = Actor.Get();
335 Возвращает ActorPtr ? ActorPtr->GetFolderRootObject() : nullptr
```

<a id="sym-1085119"></a>

## FActorTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 338 · function

```
FString FActorTreeItem::GetDisplayString() const
```

AST · строки 338–341

```
340 Возвращает DisplayString
```

<a id="sym-1085120"></a>

## FActorTreeItem::CanInteract

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 343 · function

```
bool FActorTreeItem::CanInteract() const
```

AST · строки 343–352

```
345 Объявляет — AActor* ActorPtr = Actor.Get();
346 Если (!ActorPtr || !Flags.bInteractive)
348   Возвращает false
351 Возвращает WeakSceneOutliner.Pin()->GetMode()->CanInteract(*this)
```

<a id="sym-1085121"></a>

## FActorTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 354 · function

```
TSharedRef<SWidget> FActorTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SActorTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает SNew(SActorTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1085122"></a>

## FActorTreeItem::ShouldShowPinnedState

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 359 · function

```
bool FActorTreeItem::ShouldShowPinnedState() const
```

AST · строки 359–362

```
361 Возвращает FLoaderAdapterPinnedActors::SupportsPinning(Actor.Get())
```

<a id="sym-1085123"></a>

## FActorTreeItem::ShouldShowVisibilityState

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 364 · function

```
bool FActorTreeItem::ShouldShowVisibilityState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 364–367

```
366 Возвращает true
```

<a id="sym-1085124"></a>

## FActorTreeItem::OnVisibilityChanged

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 369 · function

```
void FActorTreeItem::OnVisibilityChanged(const bool bNewVisibility)
```

AST · строки 369–379

```
371 Если (AActor* ActorPtr = Actor.Get())
376   Вызывает SaveToTransactionBuffer(ActorPtr, false)
377   Вызывает ActorPtr->SetIsTemporarilyHiddenInEditor(!bNewVisibility)
```

<a id="sym-1085125"></a>

## FActorTreeItem::GetVisibility

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 381 · function

```
bool FActorTreeItem::GetVisibility() const
```

AST · строки 381–385

```
384 Возвращает !Actor.IsValid() || !Actor->IsTemporarilyHiddenInEditor(true)
```

<a id="sym-1085126"></a>

## FActorTreeItem::GetPinnedState

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 387 · function

```
bool FActorTreeItem::GetPinnedState() const
```

AST · строки 387–401

```
389 Если (Actor.IsValid())
391   Если (const UWorld* const World = Actor->GetWorld())
393     Если (const UWorldPartition* const WorldPartition = World->GetWorldPartition())
395       Возвращает WorldPartition->IsActorPinned(Actor->GetActorGuid())
400 Возвращает false
```

<a id="sym-1085127"></a>

## FActorTreeItem::OnLabelChanged

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 403 · function

```
void FActorTreeItem::OnLabelChanged()
```

Передаёт управление UpdateDisplayString без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает UpdateDisplayString()
```

<a id="sym-1085128"></a>

## FActorTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 408 · function

```
void FActorTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

AST · строки 408–418

```
410 Объявляет — const AActor* ActorPtr = Actor.Get();
411 Объявляет — const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(ActorPtr);
412 Если (LevelInstance && LevelInstance->IsEditing())
414   Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
415   Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(Section, Outliner)
416   Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders(Section, LevelInstance->GetLoadedLevel())
```

<a id="sym-1085129"></a>

## FActorTreeItem::GetPackageName

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 420 · function

```
FString FActorTreeItem::GetPackageName() const
```

AST · строки 420–431

```
422 Если (const AActor* ActorPtr = Actor.Get())
424   Если (UPackage* ActorPackage = ActorPtr->GetSceneOutlinerItemPackage())
426     Возвращает ActorPackage->GetName()
430 Возвращает IActorBaseTreeItem::GetPackageName()
```

<a id="sym-1085130"></a>

## FActorTreeItem::GetGuid

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 433 · function

```
const FGuid & FActorTreeItem::GetGuid() const
```

Границы Ctags · строки 433–437

```
435 Объявляет — static const FGuid InvalidGuid;
436 Возвращает Actor.IsValid() ? Actor->GetActorGuid() : InvalidGuid
```

<a id="sym-1085131"></a>

## FActorTreeItem::UpdateDisplayString

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 439 · function

```
void FActorTreeItem::UpdateDisplayString()
```

Передаёт управление UpdateDisplayStringInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает UpdateDisplayStringInternal()
```

<a id="sym-1085132"></a>

## FActorTreeItem::UpdateDisplayStringInternal

Source/Editor/SceneOutliner/Private/ActorTreeItem.cpp, строка 444 · function

```
void FActorTreeItem::UpdateDisplayStringInternal()
```

AST · строки 444–447

```
446 Записывает в DisplayString значение Actor.IsValid() ? Actor->GetActorLabel() : TEXT("None")
```

<a id="sym-1085133"></a>

## SComponentTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 20 · function

```
SComponentTreeLabel::SLATE_BEGIN_ARGS(SComponentTreeLabel)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1085134"></a>

## SComponentTreeLabel::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 21 · function

```
SComponentTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 21–86

```
25 Записывает в TreeItemPtr значение StaticCastSharedRef<FComponentTreeItem>(ComponentItem.AsShared())
26 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
28 Записывает в ComponentPtr значение ComponentItem.Component
30 Записывает в HighlightText значение SceneOutliner.GetFilterHighlightText()
32 Объявляет — TSharedPtr<SInlineEditableTextBlock> InlineTextBlock;
34 Объявляет — auto MainContent = SNew(SHorizontalBox) // Main actor label + SHorizontalBox::Slot() [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Text(this, &SComponentTreeLabel::GetDisplayText) .ToolTipText(this, &SComponentTreeLabel::GetTooltipText) .HighlightText(HighlightText) .ColorAndOpacity(this, &SComponentTreeLabel::GetForegroundColor) //.OnTextCommitted(this, &SComponentTreeLabel::OnLabelCommitted) //.OnVerifyTextChanged(this, &SComponentTreeLabel::OnVerifyItemLabelChanged) .IsReadOnly_Lambda([Item = ComponentItem.AsShared(), this]() { return !CanExecuteRenameRequest(Item.Get()); }) .IsSelected(FIsSelected::CreateSP(&InRow, &STableRow<FSceneOutlinerTreeItemPtr>::IsSelectedExclusively)) ];
53 Если (WeakSceneOutliner.Pin()->GetMode()->IsInteractive())
55   Вызывает ComponentItem.RenameRequestEvent.BindSP(InlineTextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
58 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(this, &SComponentTreeLabel::GetIcon) .ToolTipText(this, &SComponentTreeLabel::GetIconTooltip) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f) [ MainContent ] ]
```

<a id="sym-1085135"></a>

## SComponentTreeLabel::SLATE_END_ARGS::__anonaf270dd70102

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 47 · function

```
SComponentTreeLabel::SLATE_END_ARGS::__anonaf270dd70102()
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [Item = ComponentItem.AsShared(), this]
48 Возвращает !CanExecuteRenameRequest(Item.Get())
```

<a id="sym-1085136"></a>

## SComponentTreeLabel::GetDisplayText

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 94 · function

```
FText SComponentTreeLabel::GetDisplayText() const
```

AST · строки 94–98

```
96 Объявляет — auto Item = TreeItemPtr.Pin();
97 Возвращает Item.IsValid() ? FText::FromString(Item->GetDisplayString()) : FText()
```

<a id="sym-1085137"></a>

## SComponentTreeLabel::GetTypeText

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 100 · function

```
FText SComponentTreeLabel::GetTypeText() const
```

AST · строки 100–108

```
102 Если (const UActorComponent* Component = ComponentPtr.Get())
104   Возвращает FText::FromName(Component->GetClass()->GetFName())
107 Возвращает FText()
```

<a id="sym-1085138"></a>

## SComponentTreeLabel::GetTypeTextVisibility

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 110 · function

```
EVisibility SComponentTreeLabel::GetTypeTextVisibility() const
```

AST · строки 110–113

```
112 Возвращает HighlightText.Get().IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1085139"></a>

## SComponentTreeLabel::GetTooltipText

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 115 · function

```
FText SComponentTreeLabel::GetTooltipText() const
```

AST · строки 115–126

```
117 Если (const UActorComponent* Component = ComponentPtr.Get())
119   Объявляет — FFormatNamedArguments Args;
120   Вызывает Args.Add(TEXT("ID_Name"), LOCTEXT("CustomColumnMode_InternalName", "ID Name"))
121   Вызывает Args.Add(TEXT("Name"), FText::FromString(Component->GetName()))
122   Возвращает FText::Format(LOCTEXT("ComponentNameTooltip", "{ID_Name}: {Name}"), Args)
125 Возвращает FText()
```

<a id="sym-1085140"></a>

## SComponentTreeLabel::GetIcon

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 128 · function

```
const FSlateBrush * SComponentTreeLabel::GetIcon() const
```

AST · строки 128–155

```
130 Если (const UActorComponent* Component = ComponentPtr.Get())
132   Если (WeakSceneOutliner.IsValid())
134     Объявляет — const FSlateBrush* CachedBrush = WeakSceneOutliner.Pin()->GetCachedIconForClass(Component->GetClass()->GetFName());
135     Если (CachedBrush != nullptr)
137       Возвращает CachedBrush
139     Иначе
141       Объявляет — const FSlateBrush* FoundSlateBrush = FSlateIconFinder::FindIconBrushForClass(Component->GetClass());
142       Вызывает WeakSceneOutliner.Pin()->CacheIconForClass(Component->GetClass()->GetFName(), const_cast<FSlateBrush*>(FoundSlateBrush))
143       Возвращает FoundSlateBrush
146   Иначе
148     Возвращает nullptr
151 Иначе
153   Возвращает nullptr
```

<a id="sym-1085141"></a>

## SComponentTreeLabel::GetIconTooltip

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 157 · function

```
FText SComponentTreeLabel::GetIconTooltip() const
```

AST · строки 157–161

```
159 Объявляет — FText ToolTipText;
160 Возвращает ToolTipText
```

<a id="sym-1085142"></a>

## SComponentTreeLabel::GetForegroundColor

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 163 · function

```
FSlateColor SComponentTreeLabel::GetForegroundColor() const
```

AST · строки 163–171

```
165 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItemPtr.Pin()))
167   Возвращает BaseColor.GetValue()
170 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1085143"></a>

## FComponentTreeItem::FComponentTreeItem

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 176 · function

```
FComponentTreeItem::FComponentTreeItem(UActorComponent * InComponent,bool bInSearchComponentsByActorName)
```

AST · строки 176–192

```
177 Инициализирует — : ISceneOutlinerTreeItem(Type) , Component(InComponent) , ID(InComponent) , bSearchComponentsByActorName(bInSearchComponentsByActorName)
182 Объявляет — AActor* OwningActor = InComponent->GetOwner();
183 Записывает в bExistsInCurrentWorldAndPIE значение GEditor->ObjectsThatExistInEditorWorld.Get(OwningActor)
185 Объявляет — const FName VariableName = FComponentEditorUtils::FindVariableNameGivenComponentInstance(InComponent);
186 Объявляет — const bool bIsArrayVariable = !VariableName.IsNone() && InComponent->GetOwner() != nullptr && FindFProperty<FArrayProperty>(InComponent->GetOwner()->GetClass(), VariableName);
188 Если (!VariableName.IsNone() && !bIsArrayVariable)
190   Записывает в CachedDisplayString значение VariableName.ToString()
```

<a id="sym-1085144"></a>

## FComponentTreeItem::GetID

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 194 · function

```
FSceneOutlinerTreeItemID FComponentTreeItem::GetID() const
```

AST · строки 194–197

```
196 Возвращает ID
```

<a id="sym-1085145"></a>

## FComponentTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 199 · function

```
FString FComponentTreeItem::GetDisplayString() const
```

AST · строки 199–214

```
201 Объявляет — const UActorComponent* ComponentPtr = Component.Get();
202 Если (ComponentPtr)
204   Если (!CachedDisplayString.IsEmpty())
206     Возвращает CachedDisplayString
208   Иначе
210     Возвращает ComponentPtr->GetName()
213 Возвращает LOCTEXT("ComponentLabelForMissingComponent", "(Deleted Component)").ToString()
```

<a id="sym-1085146"></a>

## FComponentTreeItem::CanInteract

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 216 · function

```
bool FComponentTreeItem::CanInteract() const
```

AST · строки 216–225

```
218 Объявляет — UActorComponent* ComponentPtr = Component.Get();
219 Если (!ComponentPtr || !Flags.bInteractive)
221   Возвращает false
224 Возвращает WeakSceneOutliner.Pin()->GetMode()->CanInteract(*this)
```

<a id="sym-1085147"></a>

## FComponentTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 227 · function

```
TSharedRef<SWidget> FComponentTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SComponentTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает SNew(SComponentTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1085148"></a>

## FComponentTreeItem::GetSearchComponentByActorName

Source/Editor/SceneOutliner/Private/ComponentTreeItem.cpp, строка 232 · function

```
bool FComponentTreeItem::GetSearchComponentByActorName() const
```

AST · строки 232–235

```
234 Возвращает bSearchComponentsByActorName
```

<a id="sym-1085149"></a>

## SceneOutliner::FFolderPathSelector::operator ()

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 20 · function

```
bool SceneOutliner::FFolderPathSelector::operator ()(TWeakPtr<ISceneOutlinerTreeItem> Item,FFolder & DataOut) const
```

AST · строки 20–31

```
22 Если (FFolderTreeItem* FolderItem = Item.Pin()->CastTo<FFolderTreeItem>())
24   Если (FolderItem->IsValid())
26     Записывает в DataOut значение FolderItem->GetFolder()
27     Возвращает true
30 Возвращает false
```

<a id="sym-1085150"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 36 · function

```
FFolderTreeItem::FFolderTreeItem(const FFolder & InFolder,FSceneOutlinerTreeItemType InType)
```

AST · строки 36–41

```
37 Инициализирует — : ISceneOutlinerTreeItem(InType) , RootObject(InFolder.GetRootObject())
40 Вызывает SetPath(InFolder.GetPath())
```

<a id="sym-1085151"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 43 · function

```
FFolderTreeItem::FFolderTreeItem(const FFolder & InFolder)
```

AST · строки 43–48

```
44 Инициализирует — : ISceneOutlinerTreeItem(Type) , RootObject(InFolder.GetRootObject())
47 Вызывает SetPath(InFolder.GetPath())
```

<a id="sym-1085152"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 50 · function

```
FFolderTreeItem::FFolderTreeItem(FName InPath)
```

AST · строки 50–55

```
51 Инициализирует — : ISceneOutlinerTreeItem(Type) , Path(InPath)
54 Вызывает SetPath(InPath)
```

<a id="sym-1085153"></a>

## FFolderTreeItem::FFolderTreeItem

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 57 · function

```
FFolderTreeItem::FFolderTreeItem(FName InPath,FSceneOutlinerTreeItemType InType)
```

AST · строки 57–61

```
58 Инициализирует — : ISceneOutlinerTreeItem(InType)
60 Вызывает SetPath(InPath)
```

<a id="sym-1085154"></a>

## FFolderTreeItem::SetPath

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 63 · function

```
void FFolderTreeItem::SetPath(const FName & InNewPath)
```

AST · строки 63–67

```
65 Записывает в Path значение InNewPath
66 Записывает в LeafName значение FEditorFolderUtils::GetLeafName(Path)
```

<a id="sym-1085155"></a>

## FFolderTreeItem::GetID

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 69 · function

```
FSceneOutlinerTreeItemID FFolderTreeItem::GetID() const
```

AST · строки 69–73

```
71 Объявляет — FFolderKey Key(Path, RootObject);
72 Возвращает FSceneOutlinerTreeItemID(Key)
```

<a id="sym-1085156"></a>

## FFolderTreeItem::GetRootObject

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 75 · function

```
FFolder::FRootObject FFolderTreeItem::GetRootObject() const
```

AST · строки 75–78

```
77 Возвращает RootObject
```

<a id="sym-1085157"></a>

## FFolderTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 80 · function

```
FString FFolderTreeItem::GetDisplayString() const
```

Возвращает результат LeafName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает LeafName.ToString()
```

<a id="sym-1085158"></a>

## FFolderTreeItem::CanInteract

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 85 · function

```
bool FFolderTreeItem::CanInteract() const
```

AST · строки 85–88

```
87 Возвращает Flags.bInteractive
```

<a id="sym-1085159"></a>

## FFolderTreeItem::DuplicateHierarchy

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 90 · function

```
void FFolderTreeItem::DuplicateHierarchy(TWeakPtr<SSceneOutliner> WeakOutliner)
```

AST · строки 90–99

```
92 Объявляет — TSharedPtr<SSceneOutliner> Outliner = WeakOutliner.Pin();
94 Если (Outliner.IsValid())
96   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_DuplicateHierarchy", "Duplicate Folder Hierarchy"));
97   Вызывает Outliner->DuplicateFoldersHierarchy()
```

<a id="sym-1085160"></a>

## FFolderTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Private/FolderTreeItem.cpp, строка 101 · function

```
void FFolderTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

AST · строки 101–110

```
103 Объявляет — auto SharedOutliner = StaticCastSharedRef<SSceneOutliner>(Outliner.AsShared());
105 Объявляет — const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.NewFolderIcon");
107 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
108 Вызывает Section.AddMenuEntry("CreateSubFolder", LOCTEXT("CreateSubFolder", "Create Sub Folder"), FText(), NewFolderIcon, FUIAction(FExecuteAction::CreateSP(this, &FFolderTreeItem::CreateSubFolder, TWeakPtr<SSceneOutliner>(SharedOutliner))))
109 Вызывает Section.AddMenuEntry("DuplicateFolderHierarchy", LOCTEXT("DuplicateFolderHierarchy", "Duplicate Hierarchy"), FText(), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(&Outliner, &SSceneOutliner::DuplicateFoldersHierarchy)))
```

<a id="sym-1085161"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 22 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1085162"></a>

## SLevelTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 27 · function

```
SLevelTreeLabel::SLATE_BEGIN_ARGS(SLevelTreeLabel)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1085163"></a>

## SLevelTreeLabel::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 28 · function

```
SLevelTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 28–67

```
32 Записывает в TreeItemPtr значение StaticCastSharedRef<FLevelTreeItem>(LevelItem.AsShared())
33 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
35 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(UWorld::StaticClass())) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("LevelIcon_Tooltip", "Level")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SLevelTreeLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SLevelTreeLabel::GetForegroundColorInternal) ] ]
66 Вызывает SetForegroundColor(TAttribute<FSlateColor>::CreateRaw(this, &SLevelTreeLabel::GetForegroundColorInternal))
```

<a id="sym-1085164"></a>

## SLevelTreeLabel::GetDisplayText

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 72 · function

```
FText SLevelTreeLabel::GetDisplayText() const
```

AST · строки 72–76

```
74 Объявляет — auto Item = TreeItemPtr.Pin();
75 Возвращает Item.IsValid() ? FText::FromString(Item->GetDisplayString()) : FText()
```

<a id="sym-1085165"></a>

## SLevelTreeLabel::GetForegroundColorInternal

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 82 · function

```
FSlateColor SLevelTreeLabel::GetForegroundColorInternal() const
```

AST · строки 82–90

```
84 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItemPtr.Pin()))
86   Возвращает BaseColor.GetValue()
89 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1085166"></a>

## FLevelTreeItem::FLevelTreeItem

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 93 · function

```
FLevelTreeItem::FLevelTreeItem(ULevel * InLevel)
```

AST · строки 93–99

```
94 Инициализирует — : ISceneOutlinerTreeItem(Type) , Level(InLevel) , ID(InLevel)
98 Вызывает check(InLevel)
```

<a id="sym-1085167"></a>

## FLevelTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 101 · function

```
FString FLevelTreeItem::GetDisplayString() const
```

AST · строки 101–104

```
103 Возвращает IsValid() ? FPackageName::GetShortName(Level->GetOutermost()->GetName()) : TEXT("None")
```

<a id="sym-1085168"></a>

## FLevelTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 106 · function

```
TSharedRef<SWidget> FLevelTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SLevelTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает SNew(SLevelTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1085169"></a>

## FLevelTreeItem::CanInteract

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 111 · function

```
bool FLevelTreeItem::CanInteract() const
```

AST · строки 111–118

```
113 Если (!Flags.bInteractive)
115   Возвращает false
117 Возвращает Level.IsValid() ? !FLevelUtils::IsLevelLocked(Level.Get()) : true
```

<a id="sym-1085170"></a>

## FLevelTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Private/LevelTreeItem.cpp, строка 120 · function

```
void FLevelTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

AST · строки 120–127

```
122 Если (Level.IsValid() && Level->IsUsingActorFolders())
124   Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
125   Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders(Section, Level.Get())
```

<a id="sym-1085171"></a>

## UpdateOperationDecorator

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 18 · function

```
void UpdateOperationDecorator(TWeakPtr<SSceneOutliner> WeakSceneOutlinerPtr,const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo & ValidationInfo)
```

AST · строки 18–36

```
20 Если (TSharedPtr<SSceneOutliner> SharedSceneOutliner = WeakSceneOutlinerPtr.Pin())
22   Если (SharedSceneOutliner->UpdateOperationDecorator(Event, &ValidationInfo))
24     Завершает вызов без значения
28 Объявляет — const FSlateBrush* Icon = ValidationInfo.IsValid() ? FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.OK")) : FAppStyle::GetBrush(TEXT("Graph.ConnectorFeedback.Error"));
30 Объявляет — FDragDropOperation* Operation = Event.GetOperation().Get();
31 Если (Operation && Operation->IsOfType<FDecoratedDragDropOp>())
33   Объявляет — auto* DecoratedOp = static_cast<FDecoratedDragDropOp*>(Operation);
34   Вызывает DecoratedOp->SetToolTip(ValidationInfo.ValidationText, Icon)
```

<a id="sym-1085172"></a>

## ResetOperationDecorator

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 38 · function

```
void ResetOperationDecorator(TWeakPtr<SSceneOutliner> WeakSceneOutlinerPtr,const FDragDropEvent & Event)
```

AST · строки 38–60

```
40 Если (TSharedPtr<SSceneOutliner> SharedSceneOutliner = WeakSceneOutlinerPtr.Pin())
42   Если (SharedSceneOutliner->UpdateOperationDecorator(Event, nullptr))
44     Завершает вызов без значения
48 Объявляет — FDragDropOperation* Operation = Event.GetOperation().Get();
49 Если (Operation)
51   Если (Operation->IsOfType<FSceneOutlinerDragDropOp>())
53     Вызывает static_cast<FSceneOutlinerDragDropOp*>(Operation)->ResetTooltip()
55   Иначе
55     Если (Operation->IsOfType<FDecoratedDragDropOp>())
57       Вызывает static_cast<FDecoratedDragDropOp*>(Operation)->ResetToDefaultToolTip()
```

<a id="sym-1085173"></a>

## HandleOnDragDetected

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 62 · function

```
FReply HandleOnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<SSceneOutlinerTreeView> Table)
```

AST · строки 62–76

```
64 Объявляет — auto TablePtr = Table.Pin();
65 Если (TablePtr.IsValid() && MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ))
67   Объявляет — auto Operation = TablePtr->GetOutlinerPtr().Pin()->CreateDragDropOperation(MouseEvent, TablePtr->GetSelectedItems());
69   Если (Operation.IsValid())
71     Возвращает FReply::Handled().BeginDragDrop(Operation.ToSharedRef())
75 Возвращает FReply::Unhandled()
```

<a id="sym-1085174"></a>

## HandleDrop

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 78 · function

```
FReply HandleDrop(TSharedPtr<SSceneOutliner> SceneOutlinerPtr,const FDragDropEvent & DragDropEvent,ISceneOutlinerTreeItem & DropTarget,FSceneOutlinerDragValidationInfo & ValidationInfo,bool bApplyDrop=false)
```

AST · строки 78–119

```
80 Если (!SceneOutlinerPtr.IsValid())
82   Возвращает FReply::Unhandled()
86 Объявляет — const FSharedSceneOutlinerData& SharedData = SceneOutlinerPtr->GetSharedData();
87 Если (!SharedData.bShowParentTree)
89   Возвращает FReply::Unhandled()
93 Если (!SceneOutlinerPtr->CanSupportDragAndDrop())
95   Возвращает FReply::Unhandled()
98 Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(*DragDropEvent.GetOperation());
100 Если (!SceneOutlinerPtr->ParseDragDrop(DraggedObjects, *DragDropEvent.GetOperation()))
102   Возвращает FReply::Unhandled()
105 Записывает в ValidationInfo значение SceneOutlinerPtr->ValidateDrop(StaticCast<ISceneOutlinerTreeItem&>(DropTarget), DraggedObjects)
107 Если (!ValidationInfo.IsValid())
110   Возвращает FReply::Handled()
113 Если (bApplyDrop)
115   Вызывает SceneOutlinerPtr->OnDropPayload(DropTarget, DraggedObjects, ValidationInfo)
118 Возвращает FReply::Handled()
```

<a id="sym-1085175"></a>

## HandleDropFromWeak

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 121 · function

```
FReply HandleDropFromWeak(TWeakPtr<SSceneOutliner> SceneOutlinerWeak,const FDragDropEvent & DragDropEvent,FSceneOutlinerDragValidationInfo & ValidationInfo,bool bApplyDrop=false)
```

AST · строки 121–128

```
123 Объявляет — const ISceneOutlinerMode* Mode = SceneOutlinerWeak.IsValid() ? SceneOutlinerWeak.Pin()->GetMode() : nullptr;
124 Объявляет — FFolder::FRootObject RootObject = Mode ? Mode->GetRootObject() : FFolder::GetInvalidRootObject();
125 Объявляет — FFolder RootFolder(RootObject);
126 Объявляет — FFolderTreeItem DropTarget(RootFolder);
127 Возвращает HandleDrop(SceneOutlinerWeak.Pin(), DragDropEvent, DropTarget, ValidationInfo, bApplyDrop)
```

<a id="sym-1085176"></a>

## SSceneOutlinerTreeView::Construct

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 130 · function

```
void SSceneOutlinerTreeView::Construct(const SSceneOutlinerTreeView::FArguments & InArgs,TSharedRef<SSceneOutliner> Owner)
```

AST · строки 130–134

```
132 Записывает в SceneOutlinerWeak значение Owner
133 Вызывает STreeView::Construct(InArgs)
```

<a id="sym-1085177"></a>

## SSceneOutlinerTreeView::FlashHighlightOnItem

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 136 · function

```
void SSceneOutlinerTreeView::FlashHighlightOnItem(FSceneOutlinerTreeItemPtr FlashHighlightOnItem)
```

AST · строки 136–143

```
138 Объявляет — TSharedPtr< SSceneOutlinerTreeRow > RowWidget = StaticCastSharedPtr< SSceneOutlinerTreeRow >( WidgetGenerator.GetWidgetForItem( FlashHighlightOnItem ) );
139 Если ( RowWidget.IsValid() )
141   Вызывает RowWidget->FlashHighlight()
```

<a id="sym-1085178"></a>

## SSceneOutlinerTreeView::OnDragOver

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 145 · function

```
FReply SSceneOutlinerTreeView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 145–155

```
147 Объявляет — FSceneOutlinerDragValidationInfo ValidationInfo = FSceneOutlinerDragValidationInfo::Invalid();
148 Объявляет — auto Reply = HandleDropFromWeak(SceneOutlinerWeak, DragDropEvent, ValidationInfo);
149 Если (Reply.IsEventHandled())
151   Вызывает UpdateOperationDecorator(SceneOutlinerWeak, DragDropEvent, ValidationInfo)
154 Возвращает Reply
```

<a id="sym-1085179"></a>

## SSceneOutlinerTreeView::OnDragLeave

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 157 · function

```
void SSceneOutlinerTreeView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 157–168

```
159 Если (!SceneOutlinerWeak.IsValid())
161   Завершает вызов без значения
164 Если ( SceneOutlinerWeak.Pin()->GetSharedData().bShowParentTree )
166   Вызывает ResetOperationDecorator(SceneOutlinerWeak, DragDropEvent)
```

<a id="sym-1085180"></a>

## SSceneOutlinerTreeView::OnDrop

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 170 · function

```
FReply SSceneOutlinerTreeView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 170–174

```
172 Объявляет — FSceneOutlinerDragValidationInfo ValidationInfo = FSceneOutlinerDragValidationInfo::Invalid();
173 Возвращает HandleDropFromWeak(SceneOutlinerWeak, DragDropEvent, ValidationInfo, true)
```

<a id="sym-1085181"></a>

## SSceneOutlinerTreeView::Private_UpdateParentHighlights

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 176 · function

```
void SSceneOutlinerTreeView::Private_UpdateParentHighlights()
```

AST · строки 176–190

```
178 Вызывает this->ClearHighlightedItems()
181 Цикл — for( typename TItemSet::TConstIterator SelectedItemIt(SelectedItems); SelectedItemIt; ++SelectedItemIt )
183   Объявляет — auto Parent = (*SelectedItemIt)->GetParent();
184   Цикл с условием — while (Parent.IsValid())
186     Вызывает Private_SetItemHighlighted(Parent, true)
187     Записывает в Parent значение Parent->GetParent()
```

<a id="sym-1085182"></a>

## SSceneOutlinerTreeRow::OnDrop

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 192 · function

```
FReply SSceneOutlinerTreeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 192–203

```
194 Объявляет — auto ItemPtr = Item.Pin();
195 Объявляет — auto SceneOutlinerPtr = SceneOutlinerWeak.Pin();
196 Если (ItemPtr.IsValid() && SceneOutlinerPtr.IsValid())
198   Объявляет — FSceneOutlinerDragValidationInfo ValidationInfo = FSceneOutlinerDragValidationInfo::Invalid();
199   Возвращает HandleDrop(SceneOutlinerPtr, DragDropEvent, *ItemPtr, ValidationInfo, true)
202 Возвращает FReply::Unhandled()
```

<a id="sym-1085183"></a>

## SSceneOutlinerTreeRow::OnDragEnter

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 205 · function

```
void SSceneOutlinerTreeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 205–219

```
207 Объявляет — auto ItemPtr = Item.Pin();
208 Объявляет — auto SceneOutlinerPtr = SceneOutlinerWeak.Pin();
209 Если (ItemPtr.IsValid() && SceneOutlinerPtr.IsValid())
211   Объявляет — FSceneOutlinerDragValidationInfo ValidationInfo = FSceneOutlinerDragValidationInfo::Invalid();
213   Объявляет — FReply Reply = HandleDrop(SceneOutlinerPtr, DragDropEvent, *ItemPtr, ValidationInfo, false);
214   Если (Reply.IsEventHandled())
216     Вызывает UpdateOperationDecorator(SceneOutlinerPtr, DragDropEvent, ValidationInfo)
```

<a id="sym-1085184"></a>

## SSceneOutlinerTreeRow::OnDragLeave

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 221 · function

```
void SSceneOutlinerTreeRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Передаёт управление ResetOperationDecorator с аргументами SceneOutlinerWeak, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает ResetOperationDecorator(SceneOutlinerWeak, DragDropEvent)
```

<a id="sym-1085185"></a>

## SSceneOutlinerTreeRow::OnDragOver

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 226 · function

```
FReply SSceneOutlinerTreeRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 226–239

```
228 Объявляет — auto SceneOutlinerPtr = SceneOutlinerWeak.Pin();
229 Если (SSceneOutliner* SceneOutliner = SceneOutlinerPtr.Get())
231   Если (const auto* ItemPtr = Item.Pin().Get())
233     Возвращает SceneOutliner->OnDragOverItem(DragDropEvent, *ItemPtr)
235   Возвращает FReply::Unhandled()
238 Возвращает FReply::Handled()
```

<a id="sym-1085186"></a>

## SSceneOutlinerTreeRow::OnMouseButtonDown

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 241 · function

```
FReply SSceneOutlinerTreeRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 241–260

```
243 Объявляет — auto ItemPtr = Item.Pin();
244 Если (ItemPtr.IsValid() && ItemPtr->CanInteract())
246   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
248     Объявляет — FReply Reply = SMultiColumnTableRow<FSceneOutlinerTreeItemPtr>::OnMouseButtonDown( MyGeometry, MouseEvent );
250     Если (SceneOutlinerWeak.Pin()->CanSupportDragAndDrop())
252       Возвращает Reply.DetectDrag( SharedThis(this) , EKeys::LeftMouseButton )
255     Возвращает Reply.PreventThrottling()
259 Возвращает FReply::Handled()
```

<a id="sym-1085187"></a>

## SSceneOutlinerTreeRow::OnMouseButtonUp

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 262 · function

```
FReply SSceneOutlinerTreeRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 262–272

```
264 Объявляет — auto ItemPtr = Item.Pin();
266 Если (ItemPtr.IsValid() && ItemPtr->CanInteract())
268   Возвращает SMultiColumnTableRow<FSceneOutlinerTreeItemPtr>::OnMouseButtonUp(MyGeometry, MouseEvent)
271 Возвращает FReply::Handled()
```

<a id="sym-1085188"></a>

## SSceneOutlinerTreeRow::OnMouseButtonDoubleClick

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 274 · function

```
FReply SSceneOutlinerTreeRow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 274–284

```
276 Объявляет — auto ItemPtr = Item.Pin();
278 Если (ItemPtr.IsValid() && ItemPtr->CanInteract())
280   Возвращает SMultiColumnTableRow<FSceneOutlinerTreeItemPtr>::OnMouseButtonDoubleClick(MyGeometry, MouseEvent)
283 Возвращает FReply::Handled()
```

<a id="sym-1085189"></a>

## SSceneOutlinerTreeRow::GenerateWidgetForColumn

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 286 · function

```
TSharedRef<SWidget> SSceneOutlinerTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 286–334

```
288 Объявляет — auto ItemPtr = Item.Pin();
289 Если (!ItemPtr.IsValid())
291   Возвращает SNullWidget::NullWidget
295 Объявляет — auto Outliner = SceneOutlinerWeak.Pin();
296 Вызывает check(Outliner.IsValid())
299 Объявляет — TSharedRef<SWidget> NewItemWidget = SNullWidget::NullWidget;
301 Объявляет — auto Column = Outliner->GetColumns().FindRef(ColumnName);
302 Если (Column.IsValid())
304   Записывает в NewItemWidget значение Column->ConstructRowWidget(ItemPtr.ToSharedRef(), *this)
307 Если ( ColumnName == Outliner->GetPrimaryColumnName() )
310   Возвращает SNew(SBox) .MinDesiredHeight(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::RowHeight())) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ SNew( SExpanderArrow, SharedThis(this) ).IndentAmount(12) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ NewItemWidget ] ]
329 Иначе
332   Возвращает NewItemWidget
```

<a id="sym-1085190"></a>

## SSceneOutlinerTreeRow::Construct

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 336 · function

```
void SSceneOutlinerTreeRow::Construct(const FArguments & InArgs,const TSharedRef<SSceneOutlinerTreeView> & OutlinerTreeView,TSharedRef<SSceneOutliner> SceneOutliner)
```

AST · строки 336–349

```
338 Записывает в Item значение InArgs._Item->AsShared()
339 Записывает в SceneOutlinerWeak значение SceneOutliner
340 Записывает в LastHighlightInteractionTime значение 0.0
342 Объявляет — auto Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
346 Вызывает Args.OnDragDetected_Static(HandleOnDragDetected, TWeakPtr<SSceneOutlinerTreeView>(OutlinerTreeView))
348 Вызывает SMultiColumnTableRow<FSceneOutlinerTreeItemPtr>::Construct(Args, OutlinerTreeView)
```

<a id="sym-1085191"></a>

## SSceneOutlinerTreeRow::FlashHighlight

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 358 · function

```
void SSceneOutlinerTreeRow::FlashHighlight()
```

AST · строки 358–362

```
360 Записывает в LastHighlightInteractionTime значение FSlateApplication::Get().GetCurrentTime()
361 Вызывает Invalidate(EInvalidateWidgetReason::PaintAndVolatility)
```

<a id="sym-1085192"></a>

## SSceneOutlinerTreeRow::ComputeVolatility

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 364 · function

```
bool SSceneOutlinerTreeRow::ComputeVolatility() const
```

AST · строки 364–369

```
366 Объявляет — const double CurrentTime = FSlateApplication::Get().GetCurrentTime();
367 Объявляет — const float TimeSinceHighlightInteraction = (float)( CurrentTime - LastHighlightInteractionTime );
368 Возвращает TimeSinceHighlightInteraction <= HighlightTargetEffectDuration
```

<a id="sym-1085193"></a>

## SSceneOutlinerTreeRow::Tick

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 371 · function

```
void SSceneOutlinerTreeRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 371–397

```
374 Вызывает SCompoundWidget::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
378 Объявляет — const float HighlightLeftX = HighlightRectLeftOffset;
379 Объявляет — const float HighlightRightX = HighlightRectRightOffset + AllottedGeometry.GetLocalSize().X;
381 Вызывает HighlightTargetLeftSpring.SetTarget( HighlightLeftX )
382 Вызывает HighlightTargetRightSpring.SetTarget( HighlightRightX )
384 Объявляет — float TimeSinceHighlightInteraction = (float)( InCurrentTime - LastHighlightInteractionTime );
385 Если ( TimeSinceHighlightInteraction <= HighlightTargetEffectDuration)
387   Вызывает HighlightTargetLeftSpring.Tick( InDeltaTime )
388   Вызывает HighlightTargetRightSpring.Tick( InDeltaTime )
390 Иначе
390   Если (const float LastTimeSinceHighlightInteraction = (float)( (InCurrentTime - InDeltaTime) - LastHighlightInteractionTime ); LastTimeSinceHighlightInteraction <= HighlightTargetEffectDuration)
394     Вызывает Invalidate(EInvalidateWidgetReason::PaintAndVolatility)
```

<a id="sym-1085194"></a>

## SSceneOutlinerTreeRow::OnPaint

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 399 · function

```
int32 SSceneOutlinerTreeRow::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 399–455

```
401 Объявляет — int32 StartLayer = SMultiColumnTableRow::OnPaint( Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
403 Объявляет — const int32 TextLayer = 1;
406 Объявляет — bool bEnabled = ShouldBeEnabled( bParentEnabled );
407 Объявляет — ESlateDrawEffect DrawEffects = (bEnabled) ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
409 Объявляет — const double CurrentTime = FSlateApplication::Get().GetCurrentTime();
412 Объявляет — const float TimeSinceHighlightInteraction = (float)( CurrentTime - LastHighlightInteractionTime );
413 Если ( TimeSinceHighlightInteraction <= HighlightTargetEffectDuration )
417   Объявляет — float EffectAlpha = FMath::Clamp( TimeSinceHighlightInteraction / HighlightTargetEffectDuration, 0.0f, 1.0f );
418   Записывает в EffectAlpha значение 1.0f - EffectAlpha * EffectAlpha
421   Объявляет — float EffectOpacity = EffectAlpha;
424   Объявляет — FLinearColor HighlightTargetColorAndOpacity = ( (FLinearColor::White - GetColorAndOpacity())*0.5f + FLinearColor(+0.4f, +0.1f, -0.2f)) * InWidgetStyle.GetColorAndOpacityTint();
425   Записывает в HighlightTargetColorAndOpacity.A значение HighlightTargetOpacity * EffectOpacity * 255.0f
429   Объявляет — const float LabelChangedAnimOffset = LabelChangedAnimOffsetPercent * AllottedGeometry.GetLocalSize().Y;
432   Объявляет — const float EffectOffset = EffectAlpha * LabelChangedAnimOffset;
434   Объявляет — const float HighlightLeftX = HighlightTargetLeftSpring.GetPosition() - EffectOffset;
435   Объявляет — const float HighlightRightX = HighlightTargetRightSpring.GetPosition() + EffectOffset;
436   Объявляет — const float HighlightTopY = 0.0f - LabelChangedAnimOffset;
437   Объявляет — const float HighlightBottomY = AllottedGeometry.GetLocalSize().Y + EffectOffset;
439   Объявляет — const FVector2D DrawPosition = FVector2D( HighlightLeftX, HighlightTopY );
440   Объявляет — const FVector2D DrawSize = FVector2D( HighlightRightX - HighlightLeftX, HighlightBottomY - HighlightTopY );
442   Объявляет — const FSlateBrush* StyleInfo = FAppStyle::GetBrush("SceneOutliner.ChangedItemHighlight");
445   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + TextLayer, AllottedGeometry.ToPaintGeometry( DrawSize, FSlateLayoutTransform(DrawPosition) ), // Position, Size, Scale StyleInfo, // Style DrawEffects, // Effects to use HighlightTargetColorAndOpacity )
454 Возвращает FMath::Max(StartLayer, LayerId + TextLayer)
```

<a id="sym-1085195"></a>

## SSceneOutlinerPinnedTreeRow::Construct

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 457 · function

```
void SSceneOutlinerPinnedTreeRow::Construct(const FArguments & InArgs,const TSharedRef<SSceneOutlinerTreeView> & OutlinerTreeView,TSharedRef<SSceneOutliner> SceneOutliner)
```

AST · строки 457–470

```
459 Записывает в Item значение InArgs._Item->AsShared()
460 Записывает в SceneOutlinerWeak значение SceneOutliner
461 Записывает в OutlinerTreeViewWeak значение OutlinerTreeView
463 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
466 Вызывает Args.OnDragDetected_Static(HandleOnDragDetected, TWeakPtr<SSceneOutlinerTreeView>(OutlinerTreeView))
468 Вызывает SMultiColumnTableRow<FSceneOutlinerTreeItemPtr>::Construct(Args, OutlinerTreeView)
```

<a id="sym-1085196"></a>

## SSceneOutlinerPinnedTreeRow::GenerateWidgetForColumn

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 472 · function

```
TSharedRef<SWidget> SSceneOutlinerPinnedTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 472–551

```
474 Объявляет — TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin();
475 Если (!ItemPtr.IsValid())
477   Возвращает SNullWidget::NullWidget
480 Объявляет — TSharedPtr<SSceneOutliner> Outliner = SceneOutlinerWeak.Pin();
481 Вызывает check(Outliner.IsValid())
484 Объявляет — TSharedRef<SWidget> NewItemWidget = SNullWidget::NullWidget;
486 Объявляет — TSharedPtr<ISceneOutlinerColumn> Column = Outliner->GetColumns().FindRef(ColumnName);
488 Если (Column.IsValid())
491   Объявляет — TSharedRef<SWidget> ActualWidget = Column->ConstructRowWidget(ItemPtr.ToSharedRef(), *this);
493   Если (ColumnName == FSceneOutlinerBuiltInColumnTypes::Label())
496     Записывает в NewItemWidget значение SNew(SBox) .MinDesiredHeight(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::RowHeight())) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) .Visibility(EVisibility::Hidden) // Hidden SExpanderArrow to occupy the same space as non-pinned rows ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ ActualWidget ] ]
514   Иначе
516     Если (ActualWidget != SNullWidget::NullWidget)
519       Объявляет — TArray<FName> SortedColumnIDs;
520       Вызывает Outliner->GetSortedColumnIDs(SortedColumnIDs)
523       Объявляет — int32 ColumnIndex = SortedColumnIDs.Find(ColumnName);
524       Объявляет — int32 LabelColumnIndex = SortedColumnIDs.Find(FSceneOutlinerBuiltInColumnTypes::Label());
527       Если (ColumnIndex == INDEX_NONE || LabelColumnIndex == INDEX_NONE)
529         Вызывает ActualWidget->SetVisibility(EVisibility::Collapsed)
533       Если (ColumnIndex < LabelColumnIndex)
535         Вызывает ActualWidget->SetVisibility(EVisibility::Hidden)
538       Иначе
540         Вызывает ActualWidget->SetVisibility(EVisibility::Collapsed)
545     Записывает в NewItemWidget значение ActualWidget
550 Возвращает NewItemWidget
```

<a id="sym-1085197"></a>

## SSceneOutlinerPinnedTreeRow::OnDrop

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 553 · function

```
FReply SSceneOutlinerPinnedTreeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 553–564

```
555 Объявляет — TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin();
556 Объявляет — TSharedPtr<SSceneOutliner> SceneOutlinerPtr = SceneOutlinerWeak.Pin();
557 Если (ItemPtr.IsValid() && SceneOutlinerPtr.IsValid())
559   Объявляет — FSceneOutlinerDragValidationInfo ValidationInfo = FSceneOutlinerDragValidationInfo::Invalid();
560   Возвращает HandleDrop(SceneOutlinerPtr, DragDropEvent, *ItemPtr, ValidationInfo, true)
563 Возвращает FReply::Unhandled()
```

<a id="sym-1085198"></a>

## SSceneOutlinerPinnedTreeRow::OnDragEnter

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 566 · function

```
void SSceneOutlinerPinnedTreeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 566–580

```
568 Объявляет — TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin();
569 Объявляет — TSharedPtr<SSceneOutliner> SceneOutlinerPtr = SceneOutlinerWeak.Pin();
570 Если (ItemPtr.IsValid() && SceneOutlinerPtr.IsValid())
572   Объявляет — FSceneOutlinerDragValidationInfo ValidationInfo = FSceneOutlinerDragValidationInfo::Invalid();
574   Объявляет — FReply Reply = HandleDrop(SceneOutlinerPtr, DragDropEvent, *ItemPtr, ValidationInfo, false);
575   Если (Reply.IsEventHandled())
577     Вызывает UpdateOperationDecorator(SceneOutlinerPtr, DragDropEvent, ValidationInfo)
```

<a id="sym-1085199"></a>

## SSceneOutlinerPinnedTreeRow::OnDragLeave

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 582 · function

```
void SSceneOutlinerPinnedTreeRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Передаёт управление ResetOperationDecorator с аргументами SceneOutlinerWeak, DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 582–585

```
584 Вызывает ResetOperationDecorator(SceneOutlinerWeak, DragDropEvent)
```

<a id="sym-1085200"></a>

## SSceneOutlinerPinnedTreeRow::OnDragOver

Source/Editor/SceneOutliner/Private/SOutlinerTreeView.cpp, строка 587 · function

```
FReply SSceneOutlinerPinnedTreeRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 587–600

```
589 Объявляет — TSharedPtr<SSceneOutliner> SceneOutlinerPtr = SceneOutlinerWeak.Pin();
590 Если (SSceneOutliner* SceneOutliner = SceneOutlinerPtr.Get())
592   Если (const ISceneOutlinerTreeItem* ItemPtr = Item.Pin().Get())
594     Возвращает SceneOutliner->OnDragOverItem(DragDropEvent, *ItemPtr)
596   Возвращает FReply::Unhandled()
599 Возвращает FReply::Handled()
```

<a id="sym-1085201"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 36 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneOutliner)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1085202"></a>

## SSceneOutliner::Construct

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 50 · function

```
void SSceneOutliner::Construct(const FArguments & InArgs,const FSceneOutlinerInitializationOptions & InInitOptions)
```

AST с фрагментами · строки 50–368

```
53 Записывает в static_cast<FSharedSceneOutlinerData&>(*SharedData) значение static_cast<const FSharedSceneOutlinerData&>(InInitOptions)
56 Записывает в Filters значение InInitOptions.Filters.IsValid() ? InInitOptions.Filters : MakeShareable(new FSceneOutlinerFilters)
58 Записывает в OutlinerIdentifier значение InInitOptions.OutlinerIdentifier
63 Записывает в SearchBoxFilter значение CreateTextFilter()
65 Записывает в FilterTextBoxWidget значение SNew(SFilterSearchBox) .Visibility( InInitOptions.bShowSearchBox ? EVisibility::Visible : EVisibility::Collapsed ) .HintText( LOCTEXT( "FilterSearch", "Search..." ) ) .OnTextChanged( this, &SSceneOutliner::OnFilterTextChanged ) .OnTextCommitted( this, &SSceneOutliner::OnFilterTextCommitted ) .DelayChangeNotificationsWhileTyping( true ) .DelayChangeNotificationsWhileTypingSeconds( 0.2f )
74 Вызывает CreateFilterBar(InInitOptions.FilterBarOptions)
76 Вызывает check(InInitOptions.ModeFactory.IsBound())
77 Записывает в Mode значение InInitOptions.ModeFactory.Execute(this)
78 Вызывает check(Mode)
80 Если (FilterBar)
84   Вызывает FilterBar->LoadSettings()
87 Записывает в bProcessingFullRefresh значение false
88 Записывает в bFullRefresh значение true
89 Записывает в bNeedsRefresh значение true
90 Записывает в bNeedsColumRefresh значение true
91 Записывает в bShouldCacheColumnVisibility значение true
92 Записывает в bForceParentItemsExpanded значение false
93 Записывает в bIsReentrant значение false
94 Записывает в bSortDirty значение true
95 Записывает в bSelectionDirty значение true
96 Записывает в SortOutlinerTimer значение 0.0f
97 Записывает в bPendingFocusNextFrame значение InInitOptions.bFocusSearchBoxWhenOpened
98 Записывает в PrimaryColumnName значение InInitOptions.PrimaryColumnName
100 Записывает в SortByColumn значение PrimaryColumnName
101 Записывает в SortMode значение EColumnSortMode::Ascending
103 Вызывает UOutlinerConfig::Initialize()
104 Вызывает UOutlinerConfig::Get()->LoadEditorConfig()
106 Объявляет — const FSceneOutlinerConfig* SceneOutlinerConfig = GetConstConfig();
109 Если (SceneOutlinerConfig)
111   Записывает в bShouldStackHierarchyHeaders значение SceneOutlinerConfig->bShouldStackHierarchyHeaders
118 Вызывает BindCommands(InInitOptions.CommandList)
120 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
121 Вызывает SceneOutlinerModule.OnColumnPermissionListChanged().AddSP(this, &SSceneOutliner::OnColumnPermissionListChanged)
123 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
125 Перебор — for (auto& ModeFilterInfo : Mode->GetFilterInfos())
127   Вызывает ModeFilterInfo.Value.InitFilter(Filters)
130 Вызывает SearchBoxFilter->OnChanged().AddSP( this, &SSceneOutliner::FullRefresh )
131 Вызывает Filters->OnChanged().AddSP(this, &SSceneOutliner::FullRefresh)
133 Записывает в HeaderRowWidget значение SNew( SHeaderRow ) // Only show the list header if the user configured the outliner for that .Visibility(InInitOptions.bShowHeaderRow ? EVisibility::Visible : EVisibility::Collapsed) .CanSelectGeneratedColumn(InInitOptions.bCanSelectGeneratedColumns) .OnHiddenColumnsListChanged(this, &SSceneOutliner::HandleHiddenColumnsChanged)
140 Вызывает SetupColumns()
142 Записывает в CacheHiddenColumns значение TSet(HeaderRowWidget->GetHiddenColumnIds())
144 Операция — ChildSlot [ VerticalBox ]
149 Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SMultiLineEditableTextBox) .IsReadOnly(true) .Visibility_Lambda([this]() { return Mode->HasErrors() ? EVisibility::Visible : EVisibility::Collapsed; }) .Font(IDetailLayoutBuilder::GetDetailFontBold()) .BackgroundColor(FAppStyle::GetColor("ErrorReporting.WarningBackgroundColor")) .Text(Mode->GetErrorsText()) .AutoWrapText(true) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SButton) .OnClicked_Lambda([this] { Mode->RepairErrors(); return FReply::Handled(); }) .Visibility_Lambda([this]() { return Mode->HasErrors() ? EVisibility::Visible : EVisibility::Collapsed; }) .HAlign(HAlign_Center) .Text(LOCTEXT("SceneOutlinerRepairErrors", "Repair Errors")) ] ]
175 Объявляет — auto Toolbar = SNew(SHorizontalBox);
177 Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) [ FilterTextBoxWidget.ToSharedRef() ]
183 Если (Mode->CanCustomizeToolbar())
185   Вызывает CustomAddToToolbar(Toolbar)
188 Если (Mode->SupportsCreateNewFolder() && InInitOptions.bShowCreateNewFolder)
190   Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("CreateFolderToolTip", "Create a new folder containing the current selection")) .OnClicked(this, &SSceneOutliner::OnCreateFolderClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("SceneOutliner.NewFolderIcon")) ] ]
208 Если (Mode->ShowViewButton())
211   Операция — Toolbar->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew( ViewOptionsComboButton, SComboButton ) .ComboButtonStyle( FAppStyle::Get(), "SimpleComboButtonWithIcon" ) // Use the tool bar item style for this button .OnGetMenuContent( this, &SSceneOutliner::GetViewButtonContent, Mode->ShowFilterOptions()) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image( FAppStyle::Get().GetBrush("Icons.Settings") ) ] ]
228 Операция — VerticalBox->AddSlot() .AutoHeight() .Padding( 8.0f, 8.0f, 8.0f, 4.0f ) [ Toolbar ]
236 Если (FilterBar)
239   Операция — Toolbar->InsertSlot(0) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SSceneOutlinerFilterBar::MakeAddFilterButton(FilterBar.ToSharedRef()) ]
247   Операция — VerticalBox->AddSlot() .AutoHeight() .Padding( 0.0f, 0.0f, 0.0f, 4.0f ) [ FilterBar.ToSharedRef() ]
255 Операция — VerticalBox->AddSlot() .FillHeight(1.0) [ SNew( SOverlay ) +SOverlay::Slot() .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Visibility( this, &SSceneOutliner::GetEmptyLabelVisibility ) .Text( LOCTEXT( "EmptyLabel", "Empty" ) ) .ColorAndOpacity( FLinearColor( 0.4f, 1.0f, 0.4f ) ) ] +SOverlay::Slot() [ SNew(SBorder).BorderImage( FAppStyle::Get().GetBrush("Brushes.Recessed") ) ] +SOverlay::Slot() [ #if UE_SLATE_WITH_DYNAMIC_INVALIDATION SNew(SInvalidationPanel) .UseDynamicInvalidation(true) [ #endif SAssignNew( OutlinerTreeView, SSceneOutlinerTreeView, StaticCastSharedRef<SSceneOutliner>(AsShared()) ) // Determined by the mode .SelectionMode( this, &SSceneOutliner::GetSelectionMode ) // Point the tree to our array of root-level items. Whenever this changes, we'll call RequestTreeRefresh() .TreeItemsSource( &RootTreeItems ) // Find out when the user selects something in the tree .OnSelectionChanged( this, &SSceneOutliner::OnOutlinerTreeSelectionChanged ) // Called when the user double-clicks with LMB on an item in the list .OnMouseButtonDoubleClick( this, &SSceneOutliner::OnOutlinerTreeDoubleClick ) // Called when the user single-clicks with LMB on an item in the list .OnMouseButtonClick( this, &SSceneOutliner::OnOutlinerTreeSingleClick ) // Called when an item is scrolled into view .OnItemScrolledIntoView( this, &SSceneOutliner::OnOutlinerTreeItemScrolledIntoView ) // Called when an item is expanded or collapsed .OnExpansionChanged(this, &SSceneOutliner::OnItemExpansionChanged) // Called to child items for any given parent item .OnGetChildren( this, &SSceneOutliner::OnGetChildrenForOutlinerTree ) // Generates the actual widget for a tree item .OnGenerateRow( this, &SSceneOutliner::OnGenerateRowForOutlinerTree ) // Generates the actual widget for a pinned tree item .OnGeneratePinnedRow(this, &SSceneOutliner::OnGeneratePinnedRowForOutlinerTree) // Use the level viewport context menu as the right click menu for tree items .OnContextMenuOpening(this, &SSceneOutliner::OnOpenContextMenu) // Header for the tree .HeaderRow( HeaderRowWidget ) // Called when an item is expanded or collapsed with the shift-key pressed down .OnSetExpansionRecursive(this, &SSceneOutliner::SetItemExpansionRecursive) // Make it easier to see hierarchies when there are a lot of items .HighlightParentNodesForSelection(true) // Show the Hierarchy of actors pinned at the top of the tree view .ShouldStackHierarchyHeaders(this, &SSceneOutliner::ShouldStackHierarchyHeaders) // Preserve the selection when the selected item is hidden due to a parent collapsing .AllowInvisibleItemSelection(true) #if UE_SLATE_WITH_DYNAMIC_INVALIDATION ] #endif ] ]
337 Если (Mode->ShowStatusBar())
339   Операция — VerticalBox->AddSlot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush("Brushes.Header") ) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(14, 9)) [ SNew( STextBlock ) .Text(this, &SSceneOutliner::GetFilterStatusText) .ColorAndOpacity(this, &SSceneOutliner::GetFilterStatusTextColor) ] ]
356 Вызывает HeaderRowWidget->EnableToolTipForceField( true )
359 Вызывает Populate()
362 Вызывает GEditor->RegisterForUndo( this )
365 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddRaw(this, &SSceneOutliner::OnAssetReloaded)
367 Записывает в SourceControlHandler значение TSharedPtr<FSceneOutlinerSCCHandler>(new FSceneOutlinerSCCHandler())
```

<a id="sym-1085203"></a>

## SSceneOutliner::Construct::__anon4280e2b80102

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 158 · function

```
SSceneOutliner::Construct::__anon4280e2b80102()
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [this]
158 Возвращает Mode->HasErrors() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1085204"></a>

## SSceneOutliner::Construct::__anon4280e2b80202

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 168 · function

```
SSceneOutliner::Construct::__anon4280e2b80202
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [this]
168 Вызывает Mode->RepairErrors()
168 Возвращает FReply::Handled()
```

<a id="sym-1085205"></a>

## SSceneOutliner::Construct::__anon4280e2b80302

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 169 · function

```
SSceneOutliner::Construct::__anon4280e2b80302()
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает Mode->HasErrors() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1085206"></a>

## SSceneOutliner::HandleHiddenColumnsChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 370 · function

```
void SSceneOutliner::HandleHiddenColumnsChanged()
```

AST · строки 370–408

```
372 Если (!bShouldCacheColumnVisibility)
374   Завершает вызов без значения
377 Объявляет — TSet<FName> HiddenColumns = TSet(HeaderRowWidget->GetHiddenColumnIds());
378 Объявляет — FSceneOutlinerConfig* OutlinerConfig = GetMutableConfig();
380 Если (OutlinerConfig != nullptr)
382   Объявляет — TMap<FName, bool> ColumnVisibilities = OutlinerConfig->ColumnVisibilities;
384   Объявляет — bool bAnyColumnVisibilityChanged = false;
386   Перебор — for (const TPair<FName, TSharedPtr<ISceneOutlinerColumn>>& Pair : Columns)
388     Объявляет — const bool bWasColumnVisible = CacheHiddenColumns.Find(Pair.Key) == nullptr;
389     Объявляет — const bool bIsColumnVisible = HiddenColumns.Find(Pair.Key) == nullptr;
392     Если (bWasColumnVisible != bIsColumnVisible)
394       Записывает в ColumnVisibilities.FindOrAdd(Pair.Key) значение bIsColumnVisible
395       Записывает в bAnyColumnVisibilityChanged значение true
400   Если (bAnyColumnVisibilityChanged)
402     Записывает в OutlinerConfig->ColumnVisibilities значение ColumnVisibilities
403     Вызывает SaveConfig()
407 Записывает в CacheHiddenColumns значение MoveTemp(HiddenColumns)
```

<a id="sym-1085207"></a>

## SSceneOutliner::GetSortedColumnIDs

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 410 · function

```
void SSceneOutliner::GetSortedColumnIDs(TArray<FName> & OutColumnIDs) const
```

AST · строки 410–432

```
412 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
414 Объявляет — TMap<FName, FSceneOutlinerColumnInfo> FilteredColumnMap;
415 Цикл — for(auto It(SharedData->ColumnMap.CreateIterator()); It; ++It)
417   Если (SceneOutlinerModule.GetColumnPermissionList()->PassesFilter(It.Key()))
419     Вызывает FilteredColumnMap.Add(It.Key(), It.Value())
424 Вызывает OutColumnIDs.Empty()
426 Вызывает OutColumnIDs.Reserve(FilteredColumnMap.Num())
427 Вызывает FilteredColumnMap.GenerateKeyArray(OutColumnIDs)
429 Вызывает OutColumnIDs.Sort([&](const FName& A, const FName& B) { return FilteredColumnMap[A].PriorityIndex < FilteredColumnMap[B].PriorityIndex; })
```

<a id="sym-1085208"></a>

## SSceneOutliner::GetSortedColumnIDs::__anon4280e2b80402

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 429 · function

```
SSceneOutliner::GetSortedColumnIDs::__anon4280e2b80402(const FName& A, const FName& B)
```

Лямбда AST · строки 429–431

```
429 Захват лямбды — [&]
430 Возвращает FilteredColumnMap[A].PriorityIndex < FilteredColumnMap[B].PriorityIndex
```

<a id="sym-1085209"></a>

## SSceneOutliner::AddColumn_Internal

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 434 · function

```
void SSceneOutliner::AddColumn_Internal(const FName & ColumnId,const FSceneOutlinerColumnInfo & ColumnInfo,const TMap<FName,bool> & ColumnVisibilities,int32 InsertPosition)
```

AST · строки 434–532

```
436 Если (!HeaderRowWidget)
438   Завершает вызов без значения
441 Объявляет — SHeaderRow& HeaderRow = *HeaderRowWidget;
443 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
446 Объявляет — bool const bPreviousShouldCacheColumnVisibility = bShouldCacheColumnVisibility;
447 Записывает в bShouldCacheColumnVisibility значение false
449 Объявляет — bool bIsVisible = true;
452 Если (const bool *ColumnVisibility = ColumnVisibilities.Find(ColumnId))
454   Записывает в bIsVisible значение *ColumnVisibility
456 Иначе
456   Если (ColumnInfo.Visibility == ESceneOutlinerColumnVisibility::Invisible)
458     Записывает в bIsVisible значение false
461 Объявляет — TSharedPtr<ISceneOutlinerColumn> Column;
463 Если (ColumnInfo.Factory.IsBound())
465   Записывает в Column значение ColumnInfo.Factory.Execute(*this)
467 Иначе
469   Записывает в Column значение SceneOutlinerModule.FactoryColumn(ColumnId, *this)
472 Если (ensure(Column.IsValid()))
474   Вызывает Columns.Add(ColumnId, Column)
476   Объявляет — auto ColumnArgs = Column->ConstructHeaderRowColumn();
478   Если (Column->SupportsSorting())
480     Вызывает ColumnArgs .SortMode(this, &SSceneOutliner::GetColumnSortMode, ColumnId) .OnSort(this, &SSceneOutliner::OnColumnSortModeChanged)
485   Если (ColumnInfo.ColumnLabel.IsSet())
487     Вызывает ColumnArgs.DefaultLabel(ColumnInfo.ColumnLabel)
489   Иначе
491     Если (HeaderRow.GetVisibility() == EVisibility::Visible)
493       Вызывает UE_LOGF(LogSceneOutliner, Log, "Outliner Column %ls does not have a localizable name, please specify one to FSceneOutlinerColumnInfo", *ColumnId.ToString())
496     Вызывает ColumnArgs.DefaultLabel(FText::FromName(ColumnId))
499   Если (!ColumnInfo.bCanBeHidden)
501     Вызывает ColumnArgs.ShouldGenerateWidget(true)
504   Если (ColumnInfo.FillSize.IsSet())
506     Вызывает ColumnArgs.FillWidth(ColumnInfo.FillSize.GetValue())
509   Если (ColumnInfo.OnGetHeaderContextMenuContent.IsBound())
511     Операция — ColumnArgs.MenuContent() [ ColumnInfo.OnGetHeaderContextMenuContent.Execute() ]
517   Вызывает ColumnArgs.HeaderComboVisibility(ColumnInfo.HeaderComboVisibility)
519   Если (InsertPosition == INDEX_NONE)
521     Вызывает HeaderRow.AddColumn(ColumnArgs)
523   Иначе
525     Вызывает HeaderRow.InsertColumn(ColumnArgs, InsertPosition)
528   Вызывает HeaderRow.SetShowGeneratedColumn(ColumnId, bIsVisible)
531 Записывает в bShouldCacheColumnVisibility значение bPreviousShouldCacheColumnVisibility
```

<a id="sym-1085210"></a>

## SSceneOutliner::RemoveColumn_Internal

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 534 · function

```
void SSceneOutliner::RemoveColumn_Internal(const FName & ColumnId)
```

AST · строки 534–538

```
536 Вызывает Columns.Remove(ColumnId)
537 Вызывает HeaderRowWidget->RemoveColumn(ColumnId)
```

<a id="sym-1085211"></a>

## SSceneOutliner::SetupColumns

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 540 · function

```
void SSceneOutliner::SetupColumns()
```

AST · строки 540–585

```
542 Если (!HeaderRowWidget)
544   Завершает вызов без значения
547 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
549 Если (SharedData->ColumnMap.Num() == 0)
551   Вызывает SharedData->UseDefaultColumns()
554 Объявляет — TMap<FName, FSceneOutlinerColumnInfo> FilteredColumnMap;
555 Цикл — for (auto It(SharedData->ColumnMap.CreateIterator()); It; ++It)
557   Если (SceneOutlinerModule.GetColumnPermissionList()->PassesFilter(It.Key()))
559     Вызывает FilteredColumnMap.Add(It.Key(), It.Value())
563 Вызывает Columns.Empty(FilteredColumnMap.Num())
564 Вызывает HeaderRowWidget->ClearColumns()
566 Объявляет — TArray<FName> SortedIDs;
567 Вызывает GetSortedColumnIDs(SortedIDs)
569 Объявляет — TMap<FName, bool> ColumnVisibilities;
570 Объявляет — const FSceneOutlinerConfig* OutlinerConfig = GetConstConfig();
573 Если (OutlinerConfig)
575   Записывает в ColumnVisibilities значение OutlinerConfig->ColumnVisibilities
578 Перебор — for (const FName& ID : SortedIDs)
580   Вызывает AddColumn_Internal(ID, FilteredColumnMap[ID], ColumnVisibilities)
583 Вызывает Columns.Shrink()
584 Записывает в bNeedsColumRefresh значение false
```

<a id="sym-1085212"></a>

## SSceneOutliner::RefreshColumns

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 587 · function

```
void SSceneOutliner::RefreshColumns()
```

Выполняет присваивание bNeedsColumRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 587–590

```
589 Записывает в bNeedsColumRefresh значение true
```

<a id="sym-1085213"></a>

## SSceneOutliner::OnColumnPermissionListChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 592 · function

```
void SSceneOutliner::OnColumnPermissionListChanged()
```

AST · строки 592–596

```
594 Вызывает RefreshColumns()
595 Вызывает FullRefresh()
```

<a id="sym-1085214"></a>

## SSceneOutliner::~SSceneOutliner

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 598 · function

```
SSceneOutliner::~SSceneOutliner()
```

AST · строки 598–617

```
600 Если (FSceneOutlinerModule* SceneOutlinerModule = FModuleManager::GetModulePtr<FSceneOutlinerModule>("SceneOutliner"))
602   Вызывает SceneOutlinerModule->OnColumnPermissionListChanged().RemoveAll(this)
605 Вызывает Mode->GetHierarchy()->OnHierarchyChanged().RemoveAll(this)
606 Операция — delete Mode
608 Если (GEngine)
610   Вызывает GEditor->UnregisterForUndo(this)
613 Вызывает SearchBoxFilter->OnChanged().RemoveAll( this )
614 Вызывает Filters->OnChanged().RemoveAll(this)
616 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
```

<a id="sym-1085215"></a>

## SSceneOutliner::OnItemAdded

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 619 · function

```
void SSceneOutliner::OnItemAdded(const FSceneOutlinerTreeItemID & ItemID,uint8 ActionMask)
```

Передаёт управление NewItemActions.Add с аргументами ItemID, ActionMask. Сам вызов записан как отдельная инструкция.

AST · строки 619–622

```
621 Вызывает NewItemActions.Add(ItemID, ActionMask)
```

<a id="sym-1085216"></a>

## SSceneOutliner::GetViewButtonForegroundColor

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 624 · function

```
FSlateColor SSceneOutliner::GetViewButtonForegroundColor() const
```

AST · строки 624–630

```
626 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
627 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
629 Возвращает ViewOptionsComboButton->IsHovered() ? FAppStyle::GetSlateColor(InvertedForegroundName) : FAppStyle::GetSlateColor(DefaultForegroundName)
```

<a id="sym-1085217"></a>

## SSceneOutliner::GetViewButtonContent

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 632 · function

```
TSharedRef<SWidget> SSceneOutliner::GetViewButtonContent(bool bShowFilters)
```

AST · строки 632–683

```
635 Объявляет — TSharedPtr<FExtender> MenuExtender = MakeShared<FExtender>();
636 Вызывает Mode->InitializeViewMenuExtender(MenuExtender)
637 Объявляет — FMenuBuilder MenuBuilder(bShowFilters, nullptr, MenuExtender);
639 Вызывает MenuBuilder.BeginSection(SceneOutliner::ExtensionHooks::Hierarchy, LOCTEXT("HierarchyHeading", "Hierarchy"))
641 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExpandAll", "Expand All"), LOCTEXT("ExpandAllToolTip", "Expand All Items in the Hierarchy"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSceneOutliner::ExpandAll)))
647 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseAll", "Collapse All"), LOCTEXT("CollapseAllToolTip", "Collapse All Items in the Hierarchy"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSceneOutliner::CollapseAll)))
653 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowHierarchy", "Stack Hierarchy Headers"), LOCTEXT("ShowHierarchyToolTip", "Toggle pinning of the hierarchy of items at the top of the outliner"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SSceneOutliner::ToggleStackHierarchyHeaders), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &SSceneOutliner::ShouldStackHierarchyHeaders) ), NAME_None, EUserInterfaceActionType::ToggleButton )
666 Вызывает MenuBuilder.EndSection()
668 Если (bShowFilters)
670   Вызывает MenuBuilder.BeginSection(SceneOutliner::ExtensionHooks::Show, LOCTEXT("ShowHeading", "Show"))
673   Перебор — for (auto& ModeFilterInfo : Mode->GetFilterInfos())
675     Вызывает ModeFilterInfo.Value.AddMenu(MenuBuilder)
678   Вызывает MenuBuilder.EndSection()
680 Вызывает Mode->CreateViewContent(MenuBuilder)
682 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1085218"></a>

## SSceneOutliner::GetSelectionMode

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 685 · function

```
ESelectionMode::Type SSceneOutliner::GetSelectionMode() const
```

Возвращает результат Mode->GetSelectionMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает Mode->GetSelectionMode()
```

<a id="sym-1085219"></a>

## SSceneOutliner::Refresh

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 690 · function

```
void SSceneOutliner::Refresh()
```

AST · строки 690–694

```
692 Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "Refresh requested, current refresh delay: %f SceneOutliner = %p", UIRefreshDelay, this)
693 Записывает в bNeedsRefresh значение true
```

<a id="sym-1085220"></a>

## SSceneOutliner::CustomAddToToolbar

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 696 · function

```
void SSceneOutliner::CustomAddToToolbar(TSharedPtr<SHorizontalBox> Toolbar)
```

Передаёт управление Mode->CustomAddToToolbar с аргументами Toolbar. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает Mode->CustomAddToToolbar(Toolbar)
```

<a id="sym-1085221"></a>

## SSceneOutliner::FullRefresh

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 701 · function

```
void SSceneOutliner::FullRefresh()
```

AST · строки 701–708

```
703 Вызывает UE_LOGF(LogSceneOutliner, Verbose, "Full Refresh")
704 Записывает в bDisableIntermediateSorting значение true
705 Записывает в bFullRefresh значение true
706 Вызывает RefreshSelection()
707 Вызывает Refresh()
```

<a id="sym-1085222"></a>

## SSceneOutliner::RefreshSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 710 · function

```
void SSceneOutliner::RefreshSelection()
```

Выполняет присваивание bSelectionDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 710–713

```
712 Записывает в bSelectionDirty значение true
```

<a id="sym-1085223"></a>

## SSceneOutliner::Populate

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 715 · function

```
void SSceneOutliner::Populate()
```

AST · строки 715–841

```
717 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSceneOutliner::Populate)
720 Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
722 Объявляет — bool bMadeAnySignificantChanges = false;
723 Если (bFullRefresh)
726   Объявляет — TArray<TSharedPtr<ISceneOutlinerTreeItem>> SelectedItems = OutlinerTreeView->GetSelectedItems();
727   Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& SelectedItem : SelectedItems)
729     Если (const FFolderTreeItem* FolderItem = SelectedItem->CastTo<FFolderTreeItem>())
731       Вызывает PendingFoldersSelect.Add(FolderItem->GetFolder())
736   Вызывает OutlinerTreeView->ClearSelection()
738   Вызывает RepopulateEntireTree()
740   Записывает в bMadeAnySignificantChanges значение true
741   Записывает в bFullRefresh значение false
744 Объявляет — const double StartTime = FPlatformTime::Seconds();
746 Объявляет — const int32 CheckBudgetEveryNthItem = 100;
747 Объявляет — int32 Index = 0;
748 Цикл с условием — while (Index < PendingOperations.Num())
750   Объявляет — auto& PendingOp = PendingOperations[Index];
751   Выбор ветви — switch (PendingOp.Type)
753     Ветка SceneOutliner::FPendingTreeOperation::Added
754       Записывает в bMadeAnySignificantChanges значение AddItemToTree(PendingOp.Item) || bMadeAnySignificantChanges
755       Выходит из ближайшего цикла или switch — break;
757     Ветка SceneOutliner::FPendingTreeOperation::Moved
758       Записывает в bMadeAnySignificantChanges значение true
759       Вызывает OnItemMoved(PendingOp.Item)
760       Выходит из ближайшего цикла или switch — break;
762     Ветка SceneOutliner::FPendingTreeOperation::Removed
763       Записывает в bMadeAnySignificantChanges значение true
764       Вызывает RemoveItemFromTree(PendingOp.Item)
765       Выходит из ближайшего цикла или switch — break;
767     Ветка default
768       Вызывает check(false)
769       Выходит из ближайшего цикла или switch — break;
772   Операция — ++Index
774   Если ((Index % CheckBudgetEveryNthItem) == 0)
776     Объявляет — const double TimeSpentInMs = (FPlatformTime::Seconds() - StartTime) * 1000.0;
777     Если (TimeSpentInMs > GSceneOutlinerProcessingBudgetPerFrame)
779       Вызывает UE_LOGF(LogSceneOutliner, Verbose, "Processing out of budget (%.2f ms) : %.2f ms", GSceneOutlinerProcessingBudgetPerFrame, (float)TimeSpentInMs)
780       Выходит из ближайшего цикла или switch — break;
785 Вызывает UE_LOGF(LogSceneOutliner, Verbose, "%d Items Processed", Index)
786 Вызывает PendingOperations.RemoveAt(0, Index)
788 Перебор — for (const FFolder& Folder : PendingFoldersSelect)
790   Если (FSceneOutlinerTreeItemPtr* Item = TreeItemMap.Find(Folder))
792     Вызывает AddToSelection(*Item)
795 Вызывает PendingFoldersSelect.Empty()
797 Объявляет — bool bFullRefreshDone = false;
800 Объявляет — bool bFinalSort = false;
801 Если (PendingOperations.Num() == 0)
805   Если (bProcessingFullRefresh)
807     Объявляет — FSceneOutlinerItemSelection ItemSelection(*OutlinerTreeView);
808     Если (ItemSelection.Num() > 0)
810       Объявляет — FSceneOutlinerTreeItemPtr ItemToScroll = ItemSelection.SelectedItems[0].Pin();
811       Если (ItemToScroll)
813         Вызывает ScrollItemIntoView(ItemToScroll)
817     Записывает в bFullRefreshDone значение true
820   Записывает в bProcessingFullRefresh значение false
822   Вызывает NewItemActions.Empty()
823   Записывает в bNeedsRefresh значение false
824   Если (bDisableIntermediateSorting)
826     Записывает в bDisableIntermediateSorting значение false
827     Записывает в bFinalSort значение true
832 Если ((bMadeAnySignificantChanges && !bDisableIntermediateSorting) || bFinalSort)
834   Вызывает RequestSort()
837 Если (bFullRefreshDone)
839   Вызывает OnFullRefreshDone.Broadcast()
```

<a id="sym-1085224"></a>

## SSceneOutliner::ShouldShowFolders

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 843 · function

```
bool SSceneOutliner::ShouldShowFolders() const
```

Возвращает результат Mode->ShouldShowFolders без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает Mode->ShouldShowFolders()
```

<a id="sym-1085225"></a>

## SSceneOutliner::EmptyTreeItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 848 · function

```
void SSceneOutliner::EmptyTreeItems()
```

AST · строки 848–855

```
850 Вызывает PendingOperations.Empty()
851 Вызывает TreeItemMap.Reset()
852 Вызывает PendingTreeItemMap.Empty()
854 Вызывает RootTreeItems.Empty()
```

<a id="sym-1085226"></a>

## SSceneOutliner::AddPendingItem

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 857 · function

```
void SSceneOutliner::AddPendingItem(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 857–861

```
859 Вызывает PendingTreeItemMap.Add(Item->GetID(), Item)
860 Вызывает PendingOperations.Emplace(SceneOutliner::FPendingTreeOperation::Added, Item.ToSharedRef())
```

<a id="sym-1085227"></a>

## SSceneOutliner::AddPendingItemAndChildren

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 863 · function

```
void SSceneOutliner::AddPendingItemAndChildren(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 863–886

```
865 Если (!Item.IsValid())
867   Завершает вызов без значения
871 Если (PendingTreeItemMap.Contains(Item->GetID()))
873   Завершает вызов без значения
876 Вызывает AddPendingItem(Item)
878 Объявляет — TArray<FSceneOutlinerTreeItemPtr> Children;
879 Вызывает Mode->GetHierarchy()->CreateChildren(Item, Children)
880 Перебор — for (auto& Child : Children)
882   Вызывает AddPendingItem(Child)
885 Вызывает Refresh()
```

<a id="sym-1085228"></a>

## SSceneOutliner::RepopulateEntireTree

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 888 · function

```
void SSceneOutliner::RepopulateEntireTree()
```

AST · строки 888–910

```
890 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSceneOutliner::RepopulateEntireTree)
892 Вызывает EmptyTreeItems()
895 Вызывает Mode->Rebuild()
896 Вызывает Mode->GetHierarchy()->OnHierarchyChanged().AddSP(this, &SSceneOutliner::OnHierarchyChangedEvent)
900 Объявляет — TArray<FSceneOutlinerTreeItemPtr> Items;
901 Вызывает Mode->GetHierarchy()->CreateItems(Items)
903 Перебор — for (FSceneOutlinerTreeItemPtr& Item : Items)
905   Вызывает AddPendingItem(Item)
907 Записывает в bProcessingFullRefresh значение PendingOperations.Num() > 0
909 Вызывает Refresh()
```

<a id="sym-1085229"></a>

## SSceneOutliner::OnChildRemovedFromParent

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 912 · function

```
void SSceneOutliner::OnChildRemovedFromParent(ISceneOutlinerTreeItem & Parent)
```

AST · строки 912–922

```
914 Если (!Parent.GetChildren().Num())
916   Если (Parent.ShouldRemoveOnceLastChildRemoved())
919     Вызывает RemoveItemFromTree(Parent.AsShared())
```

<a id="sym-1085230"></a>

## SSceneOutliner::OnItemMoved

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 924 · function

```
void SSceneOutliner::OnItemMoved(const FSceneOutlinerTreeItemRef & ReferenceItem)
```

AST · строки 924–959

```
927 Если (!ReferenceItem->Flags.bIsFilteredOut && !PassesAllFilters(ReferenceItem))
930   Вызывает RemoveItemFromTree(ReferenceItem)
932 Иначе
932   Если (const FSceneOutlinerTreeItemPtr* ItemInTree = TreeItemMap.Find(ReferenceItem->GetID()))
934     Объявляет — FSceneOutlinerTreeItemRef Item = ItemInTree->ToSharedRef();
937     Объявляет — FSceneOutlinerTreeItemPtr Parent = Item->GetParent();
938     Если (Parent.IsValid())
940       Вызывает Parent->RemoveChild(Item)
941       Вызывает OnChildRemovedFromParent(*Parent)
943     Иначе
945       Вызывает RootTreeItems.Remove(Item)
948     Записывает в Parent значение EnsureParentForItem(Item)
949     Если (Parent.IsValid())
951       Вызывает Parent->AddChild(Item)
952       Вызывает OutlinerTreeView->SetItemExpansion(Parent, true)
954     Иначе
956       Вызывает RootTreeItems.Add(Item)
```

<a id="sym-1085231"></a>

## SSceneOutliner::GetTreeItem

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 961 · function

```
FSceneOutlinerTreeItemPtr SSceneOutliner::GetTreeItem(FSceneOutlinerTreeItemID ItemID,bool bIncludePending)
```

AST · строки 961–969

```
963 Объявляет — FSceneOutlinerTreeItemPtr Result = TreeItemMap.FindRef(ItemID);
964 Если (bIncludePending && !Result.IsValid())
966   Записывает в Result значение PendingTreeItemMap.FindRef(ItemID)
968 Возвращает Result
```

<a id="sym-1085232"></a>

## SSceneOutliner::SetNextUIRefreshDelay

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 971 · function

```
void SSceneOutliner::SetNextUIRefreshDelay(float InDelay)
```

AST · строки 971–975

```
973 Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "UI refresh delay set to %f, previously %f Scene Outliner = %p", InDelay, UIRefreshDelay, this)
974 Записывает в UIRefreshDelay значение InDelay
```

<a id="sym-1085233"></a>

## SSceneOutliner::RemoveItemFromTree

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 977 · function

```
void SSceneOutliner::RemoveItemFromTree(FSceneOutlinerTreeItemRef ReferenceItem)
```

AST · строки 977–1007

```
979 Если (const FSceneOutlinerTreeItemPtr* ItemInTree = TreeItemMap.Find(ReferenceItem->GetID()))
981   Объявляет — FSceneOutlinerTreeItemRef Item = ItemInTree->ToSharedRef();
984   Если (OutlinerTreeView->GetSelectedItems().Contains(Item))
986     Вызывает RefreshSelection()
989   Объявляет — auto Parent = Item->GetParent();
991   Если (Parent.IsValid())
993     Вызывает Parent->RemoveChild(Item)
994     Вызывает OnChildRemovedFromParent(*Parent)
996   Иначе
998     Вызывает RootTreeItems.Remove(Item)
1001   Вызывает PendingTreeItemMap_Removal.Remove(Item->GetID())
1003   Вызывает TreeItemMap.Remove(Item->GetID())
1005   Вызывает Mode->OnItemRemoved(Item)
```

<a id="sym-1085234"></a>

## SSceneOutliner::EnsureParentForItem

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1009 · function

```
FSceneOutlinerTreeItemPtr SSceneOutliner::EnsureParentForItem(FSceneOutlinerTreeItemRef Item)
```

AST · строки 1009–1032

```
1011 Если (SharedData->bShowParentTree)
1013   Объявляет — FSceneOutlinerTreeItemPtr Parent = Mode->GetHierarchy()->FindOrCreateParentItem(*Item, TreeItemMap, /*bCreate=*/false);
1014   Если (Parent.IsValid())
1016     Возвращает Parent
1018   Иначе
1021     Записывает в Parent значение Mode->GetHierarchy()->FindOrCreateParentItem(*Item, PendingTreeItemMap, /*bCreate=*/true)
1022     Если (Parent.IsValid())
1024       Вызывает AddUnfilteredItemToTree(Parent.ToSharedRef())
1026       Возвращает Parent
1031 Возвращает nullptr
```

<a id="sym-1085235"></a>

## SSceneOutliner::AddItemToTree

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1034 · function

```
bool SSceneOutliner::AddItemToTree(FSceneOutlinerTreeItemRef Item)
```

AST · строки 1034–1074

```
1036 Объявляет — const auto ItemID = Item->GetID();
1038 Вызывает PendingTreeItemMap.Remove(ItemID)
1041 Если (TreeItemMap.Find(ItemID) || !Item->IsValid())
1043   Возвращает false
1047 Записывает в Item->Flags.bIsFilteredOut значение !PassesAllFilters(Item)
1049 Если (!Item->Flags.bIsFilteredOut)
1051   Вызывает AddUnfilteredItemToTree(Item)
1054   Если (uint8* ActionMask = NewItemActions.Find(ItemID))
1056     Если (*ActionMask & SceneOutliner::ENewItemAction::Select)
1058       Вызывает SetItemSelection(Item, true)
1061     Если (*ActionMask & SceneOutliner::ENewItemAction::Rename && CanExecuteRenameRequest(*Item))
1063       Записывает в PendingRenameItem значение Item
1066     Если (*ActionMask & (SceneOutliner::ENewItemAction::ScrollIntoView | SceneOutliner::ENewItemAction::Rename))
1068       Вызывает ScrollItemIntoView(Item)
1073 Возвращает true
```

<a id="sym-1085236"></a>

## SSceneOutliner::AddUnfilteredItemToTree

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1076 · function

```
void SSceneOutliner::AddUnfilteredItemToTree(FSceneOutlinerTreeItemRef Item)
```

AST · строки 1076–1107

```
1078 Объявляет — FSceneOutlinerTreeItemPtr Parent = EnsureParentForItem(Item);
1080 Объявляет — const FSceneOutlinerTreeItemID ItemID = Item->GetID();
1081 Если (TreeItemMap.Contains(ItemID))
1083   Вызывает UE_LOGF(LogSceneOutliner, Error, "(%d | %ls) already exists in tree.  Dumping map...", GetTypeHash(ItemID), *Item->GetDisplayString() )
1084   Перебор — for(TPair<FSceneOutlinerTreeItemID, FSceneOutlinerTreeItemPtr>& Entry : TreeItemMap)
1086     Вызывает UE_LOGF(LogSceneOutliner, Log, "(%d | %ls)", GetTypeHash(Entry.Key), *Entry.Value->GetDisplayString())
1090   Вызывает check(false)
1093 Вызывает TreeItemMap.Add(ItemID, Item)
1095 Если (Parent.IsValid())
1097   Вызывает Parent->AddChild(Item)
1099 Иначе
1101   Вызывает RootTreeItems.Add(Item)
1104 Записывает в Item->Flags.bIsExpanded значение CachedExpansionStateInfo.FindOrAdd(Item->GetID(), Item->Flags.bIsExpanded)
1106 Вызывает Mode->OnItemAdded(Item)
```

<a id="sym-1085237"></a>

## SSceneOutliner::PopulateSearchStrings

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1109 · function

```
void SSceneOutliner::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 1109–1115

```
1111 Перебор — for (const auto& Pair : Columns)
1113   Вызывает Pair.Value->PopulateSearchStrings(Item, OutSearchStrings)
```

<a id="sym-1085238"></a>

## SSceneOutliner::CreateTextFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1118 · function

```
TSharedPtr<SceneOutliner::TreeItemTextFilter> SSceneOutliner::CreateTextFilter() const
```

AST · строки 1118–1123

```
1120 Объявляет — auto Delegate = SceneOutliner::TreeItemTextFilter::FItemToStringArray::CreateSP( this, &SSceneOutliner::PopulateSearchStrings );
1122 Возвращает MakeShareable( new SceneOutliner::TreeItemTextFilter( Delegate ) )
```

<a id="sym-1085239"></a>

## SSceneOutliner::GetSelectedFolders

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1125 · function

```
void SSceneOutliner::GetSelectedFolders(TArray<FFolderTreeItem * > & OutFolders) const
```

AST · строки 1125–1128

```
1127 Возвращает FSceneOutlinerItemSelection(*OutlinerTreeView).Get<FFolderTreeItem>(OutFolders)
```

<a id="sym-1085240"></a>

## SSceneOutliner::OnOpenContextMenu

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1130 · function

```
TSharedPtr<SWidget> SSceneOutliner::OnOpenContextMenu()
```

Возвращает результат Mode->CreateContextMenu без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1133

```
1132 Возвращает Mode->CreateContextMenu()
```

<a id="sym-1085241"></a>

## SSceneOutliner::Delete_CanExecute

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1135 · function

```
bool SSceneOutliner::Delete_CanExecute()
```

Возвращает результат Mode->CanDelete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1135–1138

```
1137 Возвращает Mode->CanDelete()
```

<a id="sym-1085242"></a>

## SSceneOutliner::Rename_CanExecute

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1139 · function

```
bool SSceneOutliner::Rename_CanExecute()
```

Возвращает результат Mode->CanRename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1142

```
1141 Возвращает Mode->CanRename()
```

<a id="sym-1085243"></a>

## SSceneOutliner::Rename_Execute

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1144 · function

```
void SSceneOutliner::Rename_Execute()
```

AST · строки 1144–1159

```
1146 Объявляет — FSceneOutlinerItemSelection ItemSelection(*OutlinerTreeView);
1147 Объявляет — FSceneOutlinerTreeItemPtr ItemToRename;
1149 Если (Mode->CanRename())
1151   Записывает в ItemToRename значение OutlinerTreeView->GetSelectedItems()[0]
1154 Если (ItemToRename.IsValid() && CanExecuteRenameRequest(*ItemToRename) && ItemToRename->CanInteract())
1156   Записывает в PendingRenameItem значение ItemToRename->AsShared()
1157   Вызывает ScrollItemIntoView(ItemToRename)
```

<a id="sym-1085244"></a>

## SSceneOutliner::Cut_CanExecute

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1161 · function

```
bool SSceneOutliner::Cut_CanExecute()
```

Возвращает результат Mode->CanCut без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1164

```
1163 Возвращает Mode->CanCut()
```

<a id="sym-1085245"></a>

## SSceneOutliner::Copy_CanExecute

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1166 · function

```
bool SSceneOutliner::Copy_CanExecute()
```

Возвращает результат Mode->CanCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1166–1169

```
1168 Возвращает Mode->CanCopy()
```

<a id="sym-1085246"></a>

## SSceneOutliner::Paste_CanExecute

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1171 · function

```
bool SSceneOutliner::Paste_CanExecute()
```

Возвращает результат Mode->CanPaste без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1171–1174

```
1173 Возвращает Mode->CanPaste()
```

<a id="sym-1085247"></a>

## SSceneOutliner::CanSupportDragAndDrop

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1176 · function

```
bool SSceneOutliner::CanSupportDragAndDrop() const
```

Возвращает результат Mode->CanSupportDragAndDrop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1179

```
1178 Возвращает Mode->CanSupportDragAndDrop()
```

<a id="sym-1085248"></a>

## SSceneOutliner::CanExecuteRenameRequest

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1181 · function

```
bool SSceneOutliner::CanExecuteRenameRequest(const ISceneOutlinerTreeItem & ItemPtr) const
```

Возвращает результат Mode->CanRenameItem с аргументами ItemPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1181–1184

```
1183 Возвращает Mode->CanRenameItem(ItemPtr)
```

<a id="sym-1085249"></a>

## SSceneOutliner::AddFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1186 · function

```
int32 SSceneOutliner::AddFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

Возвращает результат Filters->Add с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1186–1189

```
1188 Возвращает Filters->Add(Filter)
```

<a id="sym-1085250"></a>

## SSceneOutliner::AddFilterToFilterBar

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1191 · function

```
void SSceneOutliner::AddFilterToFilterBar(const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> & InFilter)
```

AST · строки 1191–1198

```
1193 Если (FilterBar)
1195   Вызывает FilterBar->AddFilter(InFilter)
```

<a id="sym-1085251"></a>

## SSceneOutliner::DisableAllFilterBarFilters

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1200 · function

```
void SSceneOutliner::DisableAllFilterBarFilters(bool bRemove)
```

AST · строки 1200–1206

```
1202 Если (FilterBar)
1204   Операция — bRemove ? FilterBar->RemoveAllFilters() : FilterBar->DisableAllFilters()
```

<a id="sym-1085252"></a>

## SSceneOutliner::RemoveFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1208 · function

```
bool SSceneOutliner::RemoveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

AST · строки 1208–1211

```
1210 Возвращает Filters->Remove(Filter) > 0
```

<a id="sym-1085253"></a>

## SSceneOutliner::AddInteractiveFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1213 · function

```
int32 SSceneOutliner::AddInteractiveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

Возвращает результат InteractiveFilters->Add с аргументами Filter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1216

```
1215 Возвращает InteractiveFilters->Add(Filter)
```

<a id="sym-1085254"></a>

## SSceneOutliner::RemoveInteractiveFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1218 · function

```
bool SSceneOutliner::RemoveInteractiveFilter(const TSharedRef<FSceneOutlinerFilter> & Filter)
```

AST · строки 1218–1221

```
1220 Возвращает InteractiveFilters->Remove(Filter) > 0
```

<a id="sym-1085255"></a>

## SSceneOutliner::GetFilterAtIndex

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1223 · function

```
TSharedPtr<FSceneOutlinerFilter> SSceneOutliner::GetFilterAtIndex(int32 Index)
```

AST · строки 1223–1226

```
1225 Возвращает StaticCastSharedPtr<FSceneOutlinerFilter>(Filters->GetFilterAtIndex(Index))
```

<a id="sym-1085256"></a>

## SSceneOutliner::GetFilterCount

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1228 · function

```
int32 SSceneOutliner::GetFilterCount() const
```

Возвращает результат Filters->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1231

```
1230 Возвращает Filters->Num()
```

<a id="sym-1085257"></a>

## SSceneOutliner::AddColumn

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1233 · function

```
void SSceneOutliner::AddColumn(FName ColumnId,const FSceneOutlinerColumnInfo & ColumnInfo)
```

AST · строки 1233–1252

```
1235 Если (!SharedData->ColumnMap.Contains(ColumnId))
1237   Вызывает SharedData->ColumnMap.Add(ColumnId, ColumnInfo)
1240   Объявляет — TArray<FName> SortedColumnIDs;
1241   Вызывает GetSortedColumnIDs(SortedColumnIDs)
1243   Объявляет — TMap<FName, bool> ColumnVisibilities;
1244   Объявляет — const FSceneOutlinerConfig* OutlinerConfig = GetConstConfig();
1245   Если (OutlinerConfig)
1247     Записывает в ColumnVisibilities значение OutlinerConfig->ColumnVisibilities
1250   Вызывает AddColumn_Internal(ColumnId, ColumnInfo, ColumnVisibilities, SortedColumnIDs.Find(ColumnId))
```

<a id="sym-1085258"></a>

## SSceneOutliner::RemoveColumn

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1254 · function

```
void SSceneOutliner::RemoveColumn(FName ColumnId)
```

AST · строки 1254–1261

```
1256 Если (SharedData->ColumnMap.Contains(ColumnId))
1258   Вызывает SharedData->ColumnMap.Remove(ColumnId)
1259   Вызывает RemoveColumn_Internal(ColumnId)
```

<a id="sym-1085259"></a>

## SSceneOutliner::SetColumnVisibility

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1263 · function

```
void SSceneOutliner::SetColumnVisibility(FName ColumnId,bool bIsVisible)
```

AST · строки 1263–1269

```
1265 Если (Columns.Contains(ColumnId))
1267   Вызывает HeaderRowWidget->SetShowGeneratedColumn(ColumnId, bIsVisible)
```

<a id="sym-1085260"></a>

## SSceneOutliner::GetColumnIds

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1271 · function

```
TArray<FName> SSceneOutliner::GetColumnIds() const
```

AST · строки 1271–1276

```
1273 Объявляет — TArray<FName> ColumnsName;
1274 Вызывает SharedData->ColumnMap.GenerateKeyArray(ColumnsName)
1275 Возвращает ColumnsName
```

<a id="sym-1085261"></a>

## SSceneOutliner::SetSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1278 · function

```
void SSceneOutliner::SetSelection(const TFunctionRef<bool (ISceneOutlinerTreeItem &)> Selector)
```

AST · строки 1278–1294

```
1280 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ItemsToAdd;
1281 Перебор — for (const auto& Pair : TreeItemMap)
1283   Объявляет — FSceneOutlinerTreeItemPtr ItemPtr = Pair.Value;
1284   Если (ISceneOutlinerTreeItem* Item = ItemPtr.Get())
1286     Если (Selector(*Item))
1288       Вызывает ItemsToAdd.Add(ItemPtr)
1293 Вызывает SetItemSelection(ItemsToAdd, true)
```

<a id="sym-1085262"></a>

## SSceneOutliner::SetItemSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1296 · function

```
void SSceneOutliner::SetItemSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems,bool bSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 1296–1300

```
1298 Вызывает OutlinerTreeView->ClearSelection()
1299 Вызывает OutlinerTreeView->SetItemSelection(InItems, bSelected, SelectInfo)
```

<a id="sym-1085263"></a>

## SSceneOutliner::SetItemSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1302 · function

```
void SSceneOutliner::SetItemSelection(const FSceneOutlinerTreeItemPtr & InItem,bool bSelected,ESelectInfo::Type SelectInfo)
```

AST · строки 1302–1306

```
1304 Вызывает OutlinerTreeView->ClearSelection()
1305 Вызывает OutlinerTreeView->SetItemSelection(InItem, bSelected, SelectInfo)
```

<a id="sym-1085264"></a>

## SSceneOutliner::AddToSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1308 · function

```
void SSceneOutliner::AddToSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems,ESelectInfo::Type SelectInfo)
```

Передаёт управление OutlinerTreeView->SetItemSelection с аргументами InItems, true, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1308–1311

```
1310 Вызывает OutlinerTreeView->SetItemSelection(InItems, true, SelectInfo)
```

<a id="sym-1085265"></a>

## SSceneOutliner::AddToSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1313 · function

```
void SSceneOutliner::AddToSelection(const FSceneOutlinerTreeItemPtr & InItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление OutlinerTreeView->SetItemSelection с аргументами InItem, true, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1313–1316

```
1315 Вызывает OutlinerTreeView->SetItemSelection(InItem, true, SelectInfo)
```

<a id="sym-1085266"></a>

## SSceneOutliner::RemoveFromSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1318 · function

```
void SSceneOutliner::RemoveFromSelection(const TArray<FSceneOutlinerTreeItemPtr> & InItems,ESelectInfo::Type SelectInfo)
```

Передаёт управление OutlinerTreeView->SetItemSelection с аргументами InItems, false, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1318–1321

```
1320 Вызывает OutlinerTreeView->SetItemSelection(InItems, false, SelectInfo)
```

<a id="sym-1085267"></a>

## SSceneOutliner::RemoveFromSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1323 · function

```
void SSceneOutliner::RemoveFromSelection(const FSceneOutlinerTreeItemPtr & InItem,ESelectInfo::Type SelectInfo)
```

Передаёт управление OutlinerTreeView->SetItemSelection с аргументами InItem, false, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1323–1326

```
1325 Вызывает OutlinerTreeView->SetItemSelection(InItem, false, SelectInfo)
```

<a id="sym-1085268"></a>

## SSceneOutliner::AddFolderToSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1328 · function

```
void SSceneOutliner::AddFolderToSelection(const FName & FolderName)
```

AST · строки 1328–1339

```
1331 Объявляет — FFolder::FRootObject RootObject = Mode->GetRootObject();
1332 Если (FFolder::IsRootObjectValid(RootObject))
1334   Если (FSceneOutlinerTreeItemPtr* ItemPtr = TreeItemMap.Find(FFolder(RootObject, FolderName)))
1336     Вызывает AddToSelection(*ItemPtr)
```

<a id="sym-1085269"></a>

## SSceneOutliner::RemoveFolderFromSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1341 · function

```
void SSceneOutliner::RemoveFolderFromSelection(const FName & FolderName)
```

AST · строки 1341–1352

```
1344 Объявляет — FFolder::FRootObject RootObject = Mode->GetRootObject();
1345 Если (FFolder::IsRootObjectValid(RootObject))
1347   Если (FSceneOutlinerTreeItemPtr* ItemPtr = TreeItemMap.Find(FFolder(RootObject, FolderName)))
1349     Вызывает RemoveFromSelection(*ItemPtr)
```

<a id="sym-1085270"></a>

## SSceneOutliner::ClearSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1354 · function

```
void SSceneOutliner::ClearSelection()
```

AST · строки 1354–1360

```
1356 Если (!bIsReentrant)
1358   Вызывает OutlinerTreeView->ClearSelection()
```

<a id="sym-1085271"></a>

## SSceneOutliner::FillFoldersSubMenu

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1362 · function

```
void SSceneOutliner::FillFoldersSubMenu(UToolMenu * Menu) const
```

AST · строки 1362–1375

```
1364 Объявляет — FFolder::FRootObject TargetRootObject;
1365 Если (!GetCommonRootObjectFromSelection(TargetRootObject))
1367   Завершает вызов без значения
1370 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
1371 Вызывает Section.AddMenuEntry("CreateNew", LOCTEXT( "CreateNew", "Create New Folder" ), LOCTEXT( "CreateNew_ToolTip", "Move to a new folder" ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.NewFolderIcon"), FExecuteAction::CreateSP(const_cast<SSceneOutliner*>(this), &SSceneOutliner::CreateFolder))
1374 Вызывает AddMoveToFolderOutliner(Menu)
```

<a id="sym-1085272"></a>

## SSceneOutliner::GatherInvalidMoveToDestinations

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1377 · function

```
TSharedRef<TSet<FFolder>> SSceneOutliner::GatherInvalidMoveToDestinations() const
```

AST · строки 1377–1423

```
1380 Объявляет — TSharedRef<TSet<FFolder>> ExcludedParents(new TSet<FFolder>());
1382 Перебор — for (const auto& Item : OutlinerTreeView->GetSelectedItems())
1384   Объявляет — const FSceneOutlinerTreeItemPtr Parent = Item->GetParent();
1385   Объявляет — const FFolderTreeItem* ParentFolderItem = Parent.IsValid() ? Parent->CastTo<FFolderTreeItem>() : nullptr;
1387   Если (ParentFolderItem)
1389     Объявляет — auto FolderHasOtherSubFolders = [&Item](const TWeakPtr<ISceneOutlinerTreeItem>& WeakItem) { if (WeakItem.Pin()->IsA<FFolderTreeItem>() && WeakItem.Pin() != Item) { return true; } return false; };
1399     Объявляет — bool bFolderHasSubFolders = false;
1400     Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ItemPtr : ParentFolderItem->GetChildren())
1402       Если (FolderHasOtherSubFolders(ItemPtr))
1404         Записывает в bFolderHasSubFolders значение true
1405         Выходит из ближайшего цикла или switch — break;
1409     Если (!bFolderHasSubFolders)
1411       Вызывает ExcludedParents->Add(ParentFolderItem->GetFolder())
1415   Если (FFolderTreeItem* FolderItem = Item->CastTo<FFolderTreeItem>())
1418     Вызывает ExcludedParents->Add(FolderItem->GetFolder())
1422 Возвращает ExcludedParents
```

<a id="sym-1085273"></a>

## SSceneOutliner::GatherInvalidMoveToDestinations::__anon4280e2b80502

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1390 · function

```
SSceneOutliner::GatherInvalidMoveToDestinations::__anon4280e2b80502(const TWeakPtr<ISceneOutlinerTreeItem>& WeakItem)
```

Лямбда AST · строки 1390–1396

```
1389 Захват лямбды — [&Item]
1391 Если (WeakItem.Pin()->IsA<FFolderTreeItem>() && WeakItem.Pin() != Item)
1393   Возвращает true
1395 Возвращает false
```

<a id="sym-1085274"></a>

## SSceneOutliner::AddMoveToFolderOutliner

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1425 · function

```
void SSceneOutliner::AddMoveToFolderOutliner(UToolMenu * Menu) const
```

AST · строки 1425–1514

```
1428 Если (!Mode->ShouldShowFolders())
1430   Завершает вызов без значения
1433 Объявляет — FFolder::FRootObject TargetRootObject;
1434 Если (!GetCommonRootObjectFromSelection(TargetRootObject))
1436   Завершает вызов без значения
1440 Объявляет — FSceneOutlinerInitializationOptions MiniSceneOutlinerInitOptions;
1441 Записывает в MiniSceneOutlinerInitOptions.bShowHeaderRow значение false
1442 Записывает в MiniSceneOutlinerInitOptions.bFocusSearchBoxWhenOpened значение true
1445 Объявляет — auto ExcludedParents = GatherInvalidMoveToDestinations();
1446 Если (ExcludedParents->Num())
1449   Объявляет — auto FilterOutChildFolders = [](const FFolder& Folder, TSharedRef<TSet<FFolder>> ExcludedParents) { for (const auto& Parent : *ExcludedParents) { if (Folder == Parent || Folder.IsChildOf(Parent)) { return false; } } return true; };
1461   Вызывает MiniSceneOutlinerInitOptions.Filters->AddFilterPredicate<FFolderTreeItem>(FFolderTreeItem::FFilterPredicate::CreateStatic(FilterOutChildFolders, ExcludedParents), FSceneOutlinerFilter::EDefaultBehaviour::Pass)
1465 Операция — struct FFilterRoot : public FSceneOutlinerFilter { FFilterRoot(const SSceneOutliner& InSceneOutliner) : FSceneOutlinerFilter(FSceneOutlinerFilter::EDefaultBehaviour::Pass) , SceneOutliner(InSceneOutliner) {} virtual bool PassesFilter(const ISceneOutlinerTreeItem& Item) const override { FSceneOutlinerTreeItemPtr Parent = SceneOutliner.FindParent(Item); // if item has no parent, it is a root item and should be filtered out if (!Parent.IsValid()) { return false; } return DefaultBehaviour == FSceneOutlinerFilter::EDefaultBehaviour::Pass; } const SSceneOutliner& SceneOutliner; }
1486 Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(OutlinerTreeView->GetSelectedItems());
1487 Объявляет — const bool bMoveToRootValid = Mode->ValidateDrop(FFolderTreeItem(FFolder(TargetRootObject, FFolder::GetEmptyPath())), DraggedObjects).IsValid();
1488 Если (!bMoveToRootValid)
1490   Вызывает MiniSceneOutlinerInitOptions.Filters->Add(MakeShared<FFilterRoot>(*this))
1496 Записывает в MiniSceneOutlinerInitOptions.ModeFactory значение Mode->CreateFolderPickerMode(TargetRootObject)
1498 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
1499 Объявляет — TSharedRef< SWidget > MiniSceneOutliner = SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(400.0f) [ SNew(SSceneOutliner, MiniSceneOutlinerInitOptions) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) ];
1508 Объявляет — FToolMenuSection& Section = Menu->AddSection(FName(), LOCTEXT("ExistingFolders", "Existing:"));
1509 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "MiniSceneOutliner", MiniSceneOutliner, FText::GetEmpty(), false))
```

<a id="sym-1085275"></a>

## SSceneOutliner::AddMoveToFolderOutliner::__anon4280e2b80602

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1450 · function

```
SSceneOutliner::AddMoveToFolderOutliner::__anon4280e2b80602(const FFolder& Folder, TSharedRef<TSet<FFolder>> ExcludedParents)
```

Лямбда AST · строки 1450–1459

```
1449 Захват лямбды — []
1451 Перебор — for (const auto& Parent : *ExcludedParents)
1453   Если (Folder == Parent || Folder.IsChildOf(Parent))
1455     Возвращает false
1458 Возвращает true
```

<a id="sym-1085276"></a>

## SSceneOutliner::AddMoveToFolderOutliner::FFilterRoot::FFilterRoot

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1467 · function

```
SSceneOutliner::AddMoveToFolderOutliner::FFilterRoot::FFilterRoot(const SSceneOutliner & InSceneOutliner)
```

AST · строки 1467–1470

```
1468 Инициализирует — : FSceneOutlinerFilter(FSceneOutlinerFilter::EDefaultBehaviour::Pass) , SceneOutliner(InSceneOutliner)
1470 Пустое тело функции.
```

<a id="sym-1085277"></a>

## SSceneOutliner::AddMoveToFolderOutliner::FFilterRoot::PassesFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1471 · function

```
bool SSceneOutliner::AddMoveToFolderOutliner::FFilterRoot::PassesFilter(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 1471–1480

```
1473 Объявляет — FSceneOutlinerTreeItemPtr Parent = SceneOutliner.FindParent(Item);
1475 Если (!Parent.IsValid())
1477   Возвращает false
1479 Возвращает DefaultBehaviour == FSceneOutlinerFilter::EDefaultBehaviour::Pass
```

<a id="sym-1085278"></a>

## SSceneOutliner::FillSelectionSubMenu

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1516 · function

```
void SSceneOutliner::FillSelectionSubMenu(UToolMenu * Menu) const
```

AST · строки 1516–1531

```
1518 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
1519 Вызывает Section.AddMenuEntry( "AddChildrenToSelection", LOCTEXT( "AddChildrenToSelection", "Immediate Children" ), LOCTEXT( "AddChildrenToSelection_ToolTip", "Select all immediate children of the selected folders" ), FSlateIcon(), FExecuteAction::CreateSP(const_cast<SSceneOutliner*>(this), &SSceneOutliner::SelectFoldersDescendants, /*bSelectImmediateChildrenOnly=*/ true))
1525 Вызывает Section.AddMenuEntry( "AddDescendantsToSelection", LOCTEXT( "AddDescendantsToSelection", "All Descendants" ), LOCTEXT( "AddDescendantsToSelection_ToolTip", "Select all descendants of the selected folders" ), FSlateIcon(), FExecuteAction::CreateSP(const_cast<SSceneOutliner*>(this), &SSceneOutliner::SelectFoldersDescendants, /*bSelectImmediateChildrenOnly=*/ false))
```

<a id="sym-1085279"></a>

## SSceneOutliner::SelectFoldersDescendants

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1533 · function

```
void SSceneOutliner::SelectFoldersDescendants(bool bSelectImmediateChildrenOnly)
```

AST · строки 1533–1545

```
1535 Объявляет — TArray<FFolderTreeItem*> SelectedFolders;
1536 Вызывает GetSelectedFolders(SelectedFolders)
1537 Вызывает OutlinerTreeView->ClearSelection()
1539 Если (SelectedFolders.Num())
1541   Вызывает Mode->SelectFoldersDescendants(SelectedFolders, bSelectImmediateChildrenOnly)
1544 Вызывает Refresh()
```

<a id="sym-1085280"></a>

## SSceneOutliner::MoveSelectionTo

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1547 · function

```
void SSceneOutliner::MoveSelectionTo(const FFolder & NewParent)
```

AST · строки 1547–1568

```
1549 Вызывает FSlateApplication::Get().DismissAllMenus()
1551 Объявляет — FFolderTreeItem DropTarget(NewParent);
1552 Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(OutlinerTreeView->GetSelectedItems());
1554 Объявляет — FSceneOutlinerDragValidationInfo Validation = Mode->ValidateDrop(DropTarget, DraggedObjects);
1555 Если (!Validation.IsValid())
1557   Объявляет — FNotificationInfo Info(Validation.ValidationText);
1558   Записывает в Info.ExpireDuration значение 3.0f
1559   Записывает в Info.bUseLargeFont значение false
1560   Записывает в Info.bFireAndForget значение true
1561   Записывает в Info.bUseSuccessFailIcons значение true
1562   Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
1563   Завершает вызов без значения
1566 Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveOutlinerItems", "Move Outliner Items"));
1567 Вызывает Mode->OnDrop(DropTarget, DraggedObjects, Validation)
```

<a id="sym-1085281"></a>

## SSceneOutliner::OnCreateFolderClicked

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1570 · function

```
FReply SSceneOutliner::OnCreateFolderClicked()
```

AST · строки 1570–1574

```
1572 Вызывает CreateFolder()
1573 Возвращает FReply::Handled()
```

<a id="sym-1085282"></a>

## SSceneOutliner::CreateFolder

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1576 · function

```
void SSceneOutliner::CreateFolder()
```

AST · строки 1576–1601

```
1578 Объявляет — const FFolder& NewFolderName = Mode->CreateNewFolder();
1580 Если (!NewFolderName.IsNone())
1583   Объявляет — auto PreviouslySelectedItems = OutlinerTreeView->GetSelectedItems();
1584   Перебор — for (const auto& Item : PreviouslySelectedItems)
1586     Если (FFolderTreeItem* FolderItem = Item->CastTo<FFolderTreeItem>())
1590       Если (FolderItem->GetRootObject() == NewFolderName.GetRootObject())
1592         Вызывает FolderItem->MoveTo(NewFolderName)
1598   Вызывает NewItemActions.Add(NewFolderName, SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename)
1599   Вызывает RequestSort()
```

<a id="sym-1085283"></a>

## SSceneOutliner::CopyFoldersBegin

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1603 · function

```
void SSceneOutliner::CopyFoldersBegin()
```

AST · строки 1603–1612

```
1605 Вызывает CacheFoldersEdit.Reset()
1606 Записывает в CacheFoldersEditRootObject значение FFolder::GetInvalidRootObject()
1608 Объявляет — TArray<FFolder> SelectedFolders = GetSelection().GetData<FFolder>(SceneOutliner::FFolderPathSelector());
1609 Вызывает FFolder::GetFolderPathsAndCommonRootObject(SelectedFolders, CacheFoldersEdit, CacheFoldersEditRootObject)
1611 Вызывает FPlatformApplicationMisc::ClipboardPaste(CacheClipboardContents)
```

<a id="sym-1085284"></a>

## SSceneOutliner::CopyFoldersEnd

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1614 · function

```
void SSceneOutliner::CopyFoldersEnd()
```

AST · строки 1614–1622

```
1616 Если (CacheFoldersEdit.Num() > 0)
1618   Вызывает CopyFoldersToClipboard(CacheFoldersEdit, CacheClipboardContents)
1619   Вызывает CacheFoldersEdit.Reset()
1620   Записывает в CacheFoldersEditRootObject значение FFolder::GetInvalidRootObject()
```

<a id="sym-1085285"></a>

## SSceneOutliner::CopyFoldersToClipboard

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1624 · function

```
void SSceneOutliner::CopyFoldersToClipboard(const TArray<FName> & InFolders,const FString & InPrevClipboardContents)
```

AST · строки 1624–1649

```
1626 Если (InFolders.Num() > 0)
1630   Объявляет — FString CurrClipboardContents;
1631   Вызывает FPlatformApplicationMisc::ClipboardPaste(CurrClipboardContents)
1633   Объявляет — FString Buffer = ExportFolderList(InFolders);
1635   Объявляет — FString* SourceData = (CurrClipboardContents != InPrevClipboardContents ? &CurrClipboardContents : nullptr);
1637   Если (SourceData)
1639     Вызывает SourceData->Append(Buffer)
1641   Иначе
1643     Записывает в SourceData значение &Buffer
1647   Вызывает FPlatformApplicationMisc::ClipboardCopy(**SourceData)
```

<a id="sym-1085286"></a>

## SSceneOutliner::GetCommonRootObjectFromSelection

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1651 · function

```
bool SSceneOutliner::GetCommonRootObjectFromSelection(FFolder::FRootObject & OutCommonRootObject) const
```

AST · строки 1651–1672

```
1653 Объявляет — TOptional<FFolder::FRootObject> CommonRootObject;
1655 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : GetSelection().SelectedItems)
1657   Если (auto TreeItem = Item.Pin())
1659     Если (!CommonRootObject.IsSet())
1661       Записывает в CommonRootObject значение TreeItem->GetRootObject()
1663     Иначе
1663       Если (CommonRootObject.GetValue() != TreeItem->GetRootObject())
1665         Записывает в OutCommonRootObject значение FFolder::GetInvalidRootObject()
1666         Выходит из ближайшего цикла или switch — break;
1670 Записывает в OutCommonRootObject значение CommonRootObject.Get(FFolder::GetInvalidRootObject())
1671 Возвращает FFolder::IsRootObjectValid(OutCommonRootObject)
```

<a id="sym-1085287"></a>

## SSceneOutliner::PasteFoldersBegin

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1674 · function

```
void SSceneOutliner::PasteFoldersBegin(TArray<FName> InFolders)
```

AST · строки 1674–1730

```
1676 Объявляет — auto CacheExistingChildrenAction = [this](const FSceneOutlinerTreeItemPtr& Item, const FFolder::FRootObject& InTargetRootObject) { if (FFolderTreeItem* FolderItem = Item->CastTo<FFolderTreeItem>()) { TArray<FSceneOutlinerTreeItemID> ExistingChildren; for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : FolderItem->GetChildren()) { if (Child.IsValid()) { ExistingChildren.Add(Child.Pin()->GetID()); } } check(FolderItem->GetRootObject() == InTargetRootObject); CachePasteFolderExistingChildrenMap.Add(FolderItem->GetFolder(), ExistingChildren); } };
1694 Вызывает CacheFoldersEdit.Reset()
1695 Записывает в CacheFoldersEditRootObject значение Mode->GetPasteTargetRootObject()
1696 Вызывает CachePasteFolderExistingChildrenMap.Reset()
1697 Вызывает PendingFoldersSelect.Reset()
1699 Записывает в CacheFoldersEdit значение InFolders
1702 Вызывает CacheFoldersEdit.Sort(FNameLexicalLess())
1705 Перебор — for (FName Folder : CacheFoldersEdit)
1707   Если (FSceneOutlinerTreeItemPtr* TreeItem = TreeItemMap.Find(FFolder(CacheFoldersEditRootObject, Folder)))
1709     Вызывает CacheExistingChildrenAction(*TreeItem, CacheFoldersEditRootObject)
1714 Вызывает CacheFolderMap.Reset()
1715 Перебор — for (FName Folder : CacheFoldersEdit)
1717   Объявляет — FName ParentPath = FEditorFolderUtils::GetParentPath(Folder);
1718   Объявляет — FName LeafName = FEditorFolderUtils::GetLeafName(Folder);
1719   Если (LeafName != TEXT(""))
1721     Если (FName* NewParentPath = CacheFolderMap.Find(ParentPath))
1723       Записывает в ParentPath значение *NewParentPath
1726     Объявляет — FFolder NewFolderPath = Mode->GetFolder(FFolder(CacheFoldersEditRootObject, ParentPath), LeafName);
1727     Вызывает CacheFolderMap.Add(Folder, NewFolderPath.GetPath())
```

<a id="sym-1085288"></a>

## SSceneOutliner::PasteFoldersBegin::__anon4280e2b80702

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1677 · function

```
SSceneOutliner::PasteFoldersBegin::__anon4280e2b80702(const FSceneOutlinerTreeItemPtr& Item, const FFolder::FRootObject& InTargetRootObject)
```

Лямбда AST · строки 1677–1692

```
1676 Захват лямбды — [this]
1678 Если (FFolderTreeItem* FolderItem = Item->CastTo<FFolderTreeItem>())
1680   Объявляет — TArray<FSceneOutlinerTreeItemID> ExistingChildren;
1681   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : FolderItem->GetChildren())
1683     Если (Child.IsValid())
1685       Вызывает ExistingChildren.Add(Child.Pin()->GetID())
1689   Вызывает check(FolderItem->GetRootObject() == InTargetRootObject)
1690   Вызывает CachePasteFolderExistingChildrenMap.Add(FolderItem->GetFolder(), ExistingChildren)
```

<a id="sym-1085289"></a>

## SSceneOutliner::PasteFoldersEnd

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1732 · function

```
void SSceneOutliner::PasteFoldersEnd()
```

AST с фрагментами · строки 1732–1794

```
1734 Операция — ON_SCOPE_EXIT { CacheFoldersEdit.Reset()
1737 Записывает в CacheFoldersEditRootObject значение FFolder::GetInvalidRootObject()
1738 Вызывает CacheFolderMap.Reset()
1739 Вызывает CachePasteFolderExistingChildrenMap.Reset()
```

<a id="sym-1085290"></a>

## SSceneOutliner::DuplicateFoldersHierarchy

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1796 · function

```
void SSceneOutliner::DuplicateFoldersHierarchy()
```

AST · строки 1796–1829

```
1798 Объявляет — TFunction<void(const FSceneOutlinerTreeItemPtr&)> RecursiveFolderSelect = [&](const FSceneOutlinerTreeItemPtr& Item) { if (Item->IsA<FFolderTreeItem>()) { AddToSelection(Item); } for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : Item->GetChildren()) { RecursiveFolderSelect(Child.Pin()); } };
1810 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "DuplicateFoldersHierarchy", "Duplicate Folders Hierarchy"));
1812 Объявляет — TArray<FFolderTreeItem*> SelectedFolders;
1813 Вызывает GetSelectedFolders(SelectedFolders)
1815 Если (SelectedFolders.Num() > 0)
1818   Вызывает SelectFoldersDescendants()
1821   Перебор — for (FFolderTreeItem* Folder : SelectedFolders)
1823     Вызывает RecursiveFolderSelect(Folder->AsShared())
1827   Вызывает Mode->OnDuplicateSelected()
```

<a id="sym-1085291"></a>

## SSceneOutliner::DuplicateFoldersHierarchy::__anon4280e2b80802

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1799 · function

```
SSceneOutliner::DuplicateFoldersHierarchy::__anon4280e2b80802(const FSceneOutlinerTreeItemPtr& Item)
```

Лямбда AST · строки 1799–1808

```
1798 Захват лямбды — [&]
1800 Если (Item->IsA<FFolderTreeItem>())
1802   Вызывает AddToSelection(Item)
1804 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : Item->GetChildren())
1806   Вызывает RecursiveFolderSelect(Child.Pin())
```

<a id="sym-1085292"></a>

## SSceneOutliner::GetPrimaryColumnName

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1831 · function

```
FName SSceneOutliner::GetPrimaryColumnName() const
```

AST · строки 1831–1834

```
1833 Возвращает PrimaryColumnName
```

<a id="sym-1085293"></a>

## SSceneOutliner::DeleteFoldersBegin

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1836 · function

```
void SSceneOutliner::DeleteFoldersBegin()
```

AST · строки 1836–1840

```
1838 Вызывает CacheFoldersDelete.Empty()
1839 Вызывает GetSelectedFolders(CacheFoldersDelete)
```

<a id="sym-1085294"></a>

## SSceneOutliner::DeleteFoldersEnd

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1842 · function

```
void SSceneOutliner::DeleteFoldersEnd()
```

AST · строки 1842–1883

```
1844 Операция — struct FMatchFolder { FMatchFolder(const FFolder& InFolder) : Folder(InFolder) {} const FFolder Folder; bool operator()(const FFolderTreeItem *Entry) { return Folder == Entry->GetFolder(); } }
1857 Если (CacheFoldersDelete.Num() > 0)
1860   Вызывает CacheFoldersDelete.Sort([](const FFolderTreeItem& FolderA, const FFolderTreeItem& FolderB) { return FolderB.GetPath().LexicalLess(FolderA.GetPath()); })
1865   Перебор — for (FFolderTreeItem* FolderItem : CacheFoldersDelete)
1867     Если (FolderItem)
1870       Объявляет — FFolder NewParentPath = FolderItem->GetFolder().GetParent();
1871       Цикл с условием — while (!NewParentPath.IsNone() && CacheFoldersDelete.FindByPredicate(FMatchFolder(NewParentPath)))
1873         Записывает в NewParentPath значение NewParentPath.GetParent()
1876       Вызывает FolderItem->Delete(NewParentPath)
1880   Вызывает CacheFoldersDelete.Reset()
1881   Вызывает FullRefresh()
```

<a id="sym-1085295"></a>

## SSceneOutliner::DeleteFoldersEnd::FMatchFolder::FMatchFolder

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1846 · function

```
SSceneOutliner::DeleteFoldersEnd::FMatchFolder::FMatchFolder(const FFolder & InFolder)
```

AST · строки 1846–1847

```
1847 Инициализирует — : Folder(InFolder)
1847 Пустое тело функции.
```

<a id="sym-1085296"></a>

## SSceneOutliner::DeleteFoldersEnd::FMatchFolder::operator ()

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1851 · function

```
bool SSceneOutliner::DeleteFoldersEnd::FMatchFolder::operator ()(const FFolderTreeItem * Entry)
```

AST · строки 1851–1854

```
1853 Возвращает Folder == Entry->GetFolder()
```

<a id="sym-1085297"></a>

## SSceneOutliner::DeleteFoldersEnd::__anon4280e2b80902

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1861 · function

```
SSceneOutliner::DeleteFoldersEnd::__anon4280e2b80902(const FFolderTreeItem& FolderA, const FFolderTreeItem& FolderB)
```

Лямбда AST · строки 1861–1863

```
1860 Захват лямбды — []
1862 Возвращает FolderB.GetPath().LexicalLess(FolderA.GetPath())
```

<a id="sym-1085298"></a>

## SSceneOutliner::GetClipboardPasteFolders

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1885 · function

```
TArray<FName> SSceneOutliner::GetClipboardPasteFolders() const
```

AST · строки 1885–1890

```
1887 Объявляет — FString PasteString;
1888 Вызывает FPlatformApplicationMisc::ClipboardPaste(PasteString)
1889 Возвращает ImportFolderList(*PasteString)
```

<a id="sym-1085299"></a>

## SSceneOutliner::ExportFolderList

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1892 · function

```
FString SSceneOutliner::ExportFolderList(TArray<FName> InFolders) const
```

AST · строки 1892–1904

```
1894 Объявляет — FString Buffer = FString(TEXT("Begin FolderList\n"));
1896 Перебор — for (auto& FolderName : InFolders)
1898   Вызывает Buffer.Append(FString(TEXT("\tFolder=")) + FolderName.ToString() + FString(TEXT("\n")))
1901 Обновляет Buffer операцией += с FString(TEXT("End FolderList\n"))
1903 Возвращает Buffer
```

<a id="sym-1085300"></a>

## SSceneOutliner::ImportFolderList

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1906 · function

```
TArray<FName> SSceneOutliner::ImportFolderList(const FString & InStrBuffer) const
```

AST · строки 1906–1937

```
1908 Объявляет — TArray<FName> Folders;
1910 Объявляет — int32 Index = InStrBuffer.Find(TEXT("Begin FolderList"));
1911 Если (Index != INDEX_NONE)
1913   Объявляет — FString TmpStr = InStrBuffer.RightChop(Index);
1914   Объявляет — const TCHAR* Buffer = *TmpStr;
1916   Объявляет — FString StrLine;
1917   Цикл с условием — while (FParse::Line(&Buffer, StrLine))
1919     Объявляет — const TCHAR* Str = *StrLine;
1920     Объявляет — FString FolderName;
1922     Если (FParse::Command(&Str, TEXT("Begin")) && FParse::Command(&Str, TEXT("FolderList")))
1924       Переходит к следующей итерации — continue;
1926     Иначе
1926       Если (FParse::Command(&Str, TEXT("End")) && FParse::Command(&Str, TEXT("FolderList")))
1928         Выходит из ближайшего цикла или switch — break;
1930       Иначе
1930         Если (FParse::Value(Str, TEXT("Folder="), FolderName))
1932           Вызывает Folders.Add(FName(*FolderName))
1936 Возвращает Folders
```

<a id="sym-1085301"></a>

## SSceneOutliner::ScrollItemIntoView

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1939 · function

```
void SSceneOutliner::ScrollItemIntoView(const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 1939–1948

```
1941 Объявляет — auto Parent = Item->GetParent();
1942 Цикл с условием — while (Parent.IsValid())
1944   Вызывает OutlinerTreeView->SetItemExpansion(Parent->AsShared(), true)
1945   Записывает в Parent значение Parent->GetParent()
1947 Вызывает OutlinerTreeView->RequestScrollIntoView(Item)
```

<a id="sym-1085302"></a>

## SSceneOutliner::SetItemExpansion

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1950 · function

```
void SSceneOutliner::SetItemExpansion(const FSceneOutlinerTreeItemPtr & Item,bool bIsExpanded)
```

Передаёт управление OutlinerTreeView->SetItemExpansion с аргументами Item, bIsExpanded. Сам вызов записан как отдельная инструкция.

AST · строки 1950–1953

```
1952 Вызывает OutlinerTreeView->SetItemExpansion(Item, bIsExpanded)
```

<a id="sym-1085303"></a>

## SSceneOutliner::IsItemExpanded

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1955 · function

```
bool SSceneOutliner::IsItemExpanded(const FSceneOutlinerTreeItemPtr & Item) const
```

Возвращает результат OutlinerTreeView->IsItemExpanded с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1955–1958

```
1957 Возвращает OutlinerTreeView->IsItemExpanded(Item)
```

<a id="sym-1085304"></a>

## SSceneOutliner::OnGenerateRowForOutlinerTree

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1960 · function

```
TSharedRef<ITableRow> SSceneOutliner::OnGenerateRowForOutlinerTree(FSceneOutlinerTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1960–1963

```
1962 Возвращает SNew( SSceneOutlinerTreeRow, OutlinerTreeView.ToSharedRef(), SharedThis(this) ).Item( Item )
```

<a id="sym-1085305"></a>

## SSceneOutliner::OnGeneratePinnedRowForOutlinerTree

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1965 · function

```
TSharedRef<ITableRow> SSceneOutliner::OnGeneratePinnedRowForOutlinerTree(FSceneOutlinerTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1965–1968

```
1967 Возвращает SNew(SSceneOutlinerPinnedTreeRow, OutlinerTreeView.ToSharedRef(), SharedThis(this)).Item(Item)
```

<a id="sym-1085306"></a>

## SSceneOutliner::OnGetChildrenForOutlinerTree

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 1970 · function

```
void SSceneOutliner::OnGetChildrenForOutlinerTree(FSceneOutlinerTreeItemPtr InParent,TArray<FSceneOutlinerTreeItemPtr> & OutChildren)
```

AST · строки 1970–2000

```
1972 Если ( SharedData->bShowParentTree )
1974   Перебор — for (auto& WeakChild : InParent->GetChildren())
1976     Объявляет — auto Child = WeakChild.Pin();
1978     Вызывает check(Child.IsValid())
1979     Вызывает OutChildren.Add(Child)
1983   Если (OutChildren.Num() && InParent->Flags.bChildrenRequireSort)
1986     Вызывает SortItems(OutChildren)
1989     Вызывает InParent->Children.Empty()
1990     Вызывает InParent->Children.Reserve(OutChildren.Num())
1991     Перебор — for (auto& Child : OutChildren)
1993       Вызывает InParent->Children.Emplace(Child)
1997     Записывает в InParent->Flags.bChildrenRequireSort значение false
```

<a id="sym-1085307"></a>

## SSceneOutliner::OnOutlinerTreeSelectionChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2002 · function

```
void SSceneOutliner::OnOutlinerTreeSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectInfo)
```

AST · строки 2002–2016

```
2004 Если (SelectInfo == ESelectInfo::Direct)
2006   Завершает вызов без значения
2009 Если (!bIsReentrant)
2011   Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
2012   Вызывает Mode->OnItemSelectionChanged(TreeItem, SelectInfo, FSceneOutlinerItemSelection(*OutlinerTreeView))
2014   Вызывает OnItemSelectionChanged.Broadcast(TreeItem, SelectInfo)
```

<a id="sym-1085308"></a>

## SSceneOutliner::OnOutlinerTreeDoubleClick

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2018 · function

```
void SSceneOutliner::OnOutlinerTreeDoubleClick(FSceneOutlinerTreeItemPtr TreeItem)
```

AST · строки 2018–2031

```
2020 Если (!Mode->HasCustomFolderDoubleClick())
2022   Если (TreeItem->IsA<FFolderTreeItem>())
2024     Вызывает SetItemExpansion(TreeItem, !IsItemExpanded(TreeItem))
2028 Вызывает Mode->OnItemDoubleClick(TreeItem)
2030 Вызывает OnDoubleClickOnTreeEvent.Broadcast(TreeItem)
```

<a id="sym-1085309"></a>

## SSceneOutliner::OnOutlinerTreeSingleClick

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2033 · function

```
void SSceneOutliner::OnOutlinerTreeSingleClick(FSceneOutlinerTreeItemPtr TreeItem) const
```

Передаёт управление Mode->OnItemClicked с аргументами TreeItem. Сам вызов записан как отдельная инструкция.

AST · строки 2033–2036

```
2035 Вызывает Mode->OnItemClicked(TreeItem)
```

<a id="sym-1085310"></a>

## SSceneOutliner::OnOutlinerTreeItemScrolledIntoView

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2038 · function

```
void SSceneOutliner::OnOutlinerTreeItemScrolledIntoView(FSceneOutlinerTreeItemPtr TreeItem,const TSharedPtr<ITableRow> & Widget)
```

AST · строки 2038–2045

```
2040 Если (TreeItem == PendingRenameItem.Pin())
2042   Записывает в PendingRenameItem значение nullptr
2043   Вызывает TreeItem->RenameRequestEvent.ExecuteIfBound()
```

<a id="sym-1085311"></a>

## SSceneOutliner::OnItemExpansionChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2047 · function

```
void SSceneOutliner::OnItemExpansionChanged(FSceneOutlinerTreeItemPtr TreeItem,bool bIsExpanded) const
```

AST · строки 2047–2069

```
2049 Если (bForceParentItemsExpanded)
2051   Завершает вызов без значения
2054 Записывает в TreeItem->Flags.bIsExpanded значение bIsExpanded
2055 Вызывает TreeItem->OnExpansionChanged()
2058 Перебор — for (auto WeakChild : TreeItem->GetChildren())
2060   Объявляет — auto Child = WeakChild.Pin();
2061   Если (Child.IsValid() && Child->Flags.bIsExpanded)
2063     Вызывает OutlinerTreeView->SetItemExpansion(Child, true)
2068 Вызывает CachedExpansionStateInfo.Add(TreeItem->GetID(), TreeItem->Flags.bIsExpanded)
```

<a id="sym-1085312"></a>

## SSceneOutliner::OnHierarchyChangedEvent

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2071 · function

```
void SSceneOutliner::OnHierarchyChangedEvent(FSceneOutlinerHierarchyChangedData Event)
```

AST · строки 2071–2172

```
2073 Если (Event.Type == FSceneOutlinerHierarchyChangedData::Added)
2075   Перебор — for (const auto& TreeItemPtr : Event.Items)
2077     Если (!TreeItemPtr.IsValid())
2079       Переходит к следующей итерации — continue;
2083     Если (!TreeItemMap.Find(TreeItemPtr->GetID()) || PendingTreeItemMap_Removal.Find(TreeItemPtr->GetID()))
2085       Вызывает AddPendingItemAndChildren(TreeItemPtr)
2086       Если (Event.ItemActions)
2088         Вызывает NewItemActions.Add(TreeItemPtr->GetID(), Event.ItemActions)
2093 Иначе
2093   Если (Event.Type == FSceneOutlinerHierarchyChangedData::Removed)
2095     Перебор — for (const auto& TreeItemID : Event.ItemIDs)
2097       Объявляет — FSceneOutlinerTreeItemPtr* Item = TreeItemMap.Find(TreeItemID);
2098       Если (!Item)
2100         Записывает в Item значение PendingTreeItemMap.Find(TreeItemID)
2103       Если (Item)
2105         Вызывает PendingOperations.Emplace(SceneOutliner::FPendingTreeOperation::Removed, Item->ToSharedRef())
2106         Вызывает PendingTreeItemMap_Removal.Add(TreeItemID, Item->ToSharedRef())
2110     Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "Refresh requested by FSceneOutlinerHierarchyChangedData::Removed")
2112     Вызывает Refresh()
2114   Иначе
2114     Если (Event.Type == FSceneOutlinerHierarchyChangedData::Moved)
2116       Перебор — for (const auto& TreeItemID : Event.ItemIDs)
2118         Объявляет — FSceneOutlinerTreeItemPtr* Item = TreeItemMap.Find(TreeItemID);
2119         Если (!Item)
2121           Записывает в Item значение PendingTreeItemMap.Find(TreeItemID)
2124         Если (Item)
2126           Вызывает PendingOperations.Emplace(SceneOutliner::FPendingTreeOperation::Moved, Item->ToSharedRef())
2130       Перебор — for (const auto& TreeItemPtr : Event.Items)
2132         Если (TreeItemPtr.IsValid())
2134           Вызывает PendingOperations.Emplace(SceneOutliner::FPendingTreeOperation::Moved, TreeItemPtr.ToSharedRef())
2137       Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "Refresh requested by FSceneOutlinerHierarchyChangedData::Moved")
2139       Вызывает Refresh()
2141     Иначе
2141       Если (Event.Type == FSceneOutlinerHierarchyChangedData::FolderMoved)
2143         Вызывает check (Event.ItemIDs.Num() == Event.NewPaths.Num())
2144         Цикл — for (int32 i = 0; i < Event.ItemIDs.Num(); ++i)
2146           Объявляет — FSceneOutlinerTreeItemPtr Item = TreeItemMap.FindRef(Event.ItemIDs[i]);
2147           Если (Item.IsValid())
2150             Вызывает TreeItemMap.Remove(Item->GetID())
2153             Объявляет — auto Folder = StaticCastSharedPtr<FFolderTreeItem>(Item);
2154             Вызывает check(Event.NewPaths[i].GetRootObject() == Folder->GetRootObject())
2155             Вызывает Folder->SetPath(Event.NewPaths[i].GetPath())
2157             Вызывает TreeItemMap.Add(Item->GetID(), Item)
2160             Вызывает PendingOperations.Emplace(SceneOutliner::FPendingTreeOperation::Moved, Item.ToSharedRef())
2164         Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "Refresh requested by FSceneOutlinerHierarchyChangedData::FolderMoved")
2165         Вызывает Refresh()
2167       Иначе
2167         Если (Event.Type == FSceneOutlinerHierarchyChangedData::FullRefresh)
2169           Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "Full Refresh requested by FSceneOutlinerHierarchyChangedData::FullRefresh")
2170           Вызывает FullRefresh()
```

<a id="sym-1085313"></a>

## SSceneOutliner::PostUndo

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2174 · function

```
void SSceneOutliner::PostUndo(bool bSuccess)
```

AST · строки 2174–2182

```
2177 Если ( !bIsReentrant )
2179   Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "FullRefresh requested by SSceneOutliner::PostUndo")
2180   Вызывает FullRefresh()
```

<a id="sym-1085314"></a>

## SSceneOutliner::OnItemLabelChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2184 · function

```
void SSceneOutliner::OnItemLabelChanged(FSceneOutlinerTreeItemPtr ChangedItem,bool bFlashHighlight)
```

AST · строки 2184–2220

```
2187 Если (FSceneOutlinerTreeItemPtr* ExistingItem = TreeItemMap.Find(ChangedItem->GetID()))
2189   Вызывает (*ExistingItem)->OnLabelChanged()
2192   Если (!ChangedItem->Flags.bIsFilteredOut)
2194     Если (bFlashHighlight)
2196       Вызывает OutlinerTreeView->FlashHighlightOnItem(*ExistingItem)
2198     Вызывает RequestSort()
2200   Иначе
2203     Вызывает PendingOperations.Emplace(SceneOutliner::FPendingTreeOperation::Removed, ExistingItem->ToSharedRef())
2204     Вызывает PendingTreeItemMap_Removal.Add(ChangedItem->GetID(), ExistingItem->ToSharedRef())
2205     Вызывает Refresh()
2208 Иначе
2208   Если (FSceneOutlinerTreeItemPtr* PendingItem = PendingTreeItemMap.Find(ChangedItem->GetID()))
2210     Вызывает (*PendingItem)->OnLabelChanged()
2212   Иначе
2215     Если (ChangedItem && !ChangedItem->Flags.bIsFilteredOut)
2217       Вызывает AddPendingItemAndChildren(ChangedItem)
```

<a id="sym-1085315"></a>

## SSceneOutliner::BindCommands

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2222 · function

```
void SSceneOutliner::BindCommands(const TSharedPtr<FUICommandList> & InCommandListToAppend)
```

AST · строки 2222–2237

```
2224 Записывает в CommandList значение MakeShared<FUICommandList>()
2227 Если (Mode)
2229   Вызывает Mode->BindCommands(CommandList.ToSharedRef())
2233 Если (InCommandListToAppend.IsValid())
2235   Вызывает CommandList->Append(InCommandListToAppend.ToSharedRef())
```

<a id="sym-1085316"></a>

## SSceneOutliner::OnAssetReloaded

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2239 · function

```
void SSceneOutliner::OnAssetReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 2239–2247

```
2241 Если (InPackageReloadPhase == EPackageReloadPhase::PostBatchPostGC)
2244   Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "FullRefresh requested by SSceneOutliner::OnAssetReloaded")
2245   Вызывает FullRefresh()
```

<a id="sym-1085317"></a>

## SSceneOutliner::OnFilterTextChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2249 · function

```
void SSceneOutliner::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 2249–2255

```
2251 Вызывает SearchBoxFilter->SetRawFilterText( InFilterText )
2252 Вызывает FilterTextBoxWidget->SetError( SearchBoxFilter->GetFilterErrorText() )
2254 Вызывает Mode->OnFilterTextChanged(InFilterText)
```

<a id="sym-1085318"></a>

## SSceneOutliner::OnFilterTextCommitted

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2257 · function

```
void SSceneOutliner::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

AST · строки 2257–2286

```
2259 Объявляет — const FString CurrentFilterText = InFilterText.ToString();
2262 Если ( CommitInfo == ETextCommit::OnEnter )
2265   Если ( !CurrentFilterText.IsEmpty() )
2267     Объявляет — FSceneOutlinerItemSelection Selection;
2270     Перебор — for (auto& Pair : TreeItemMap)
2272       Записывает в Pair.Value->Flags.bIsFilteredOut значение !PassesAllFilters(Pair.Value)
2273       Если (!Pair.Value->Flags.bIsFilteredOut)
2275         Вызывает Selection.Add(Pair.Value)
2279     Вызывает Mode->OnFilterTextCommited(Selection, CommitInfo)
2282 Иначе
2282   Если (CommitInfo == ETextCommit::OnCleared)
2284     Вызывает OnFilterTextChanged(InFilterText)
```

<a id="sym-1085319"></a>

## SSceneOutliner::GetFilterStatusVisibility

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2288 · function

```
EVisibility SSceneOutliner::GetFilterStatusVisibility() const
```

AST · строки 2288–2291

```
2290 Возвращает IsTextFilterActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1085320"></a>

## SSceneOutliner::GetEmptyLabelVisibility

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2293 · function

```
EVisibility SSceneOutliner::GetEmptyLabelVisibility() const
```

AST · строки 2293–2296

```
2295 Возвращает ( IsTextFilterActive() || RootTreeItems.Num() > 0 ) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1085321"></a>

## SSceneOutliner::GetFilterStatusText

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2298 · function

```
FText SSceneOutliner::GetFilterStatusText() const
```

Возвращает результат Mode->GetStatusText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2298–2301

```
2300 Возвращает Mode->GetStatusText()
```

<a id="sym-1085322"></a>

## SSceneOutliner::GetFilterStatusTextColor

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2303 · function

```
FSlateColor SSceneOutliner::GetFilterStatusTextColor() const
```

Возвращает результат Mode->GetStatusTextColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2303–2306

```
2305 Возвращает Mode->GetStatusTextColor()
```

<a id="sym-1085323"></a>

## SSceneOutliner::IsTextFilterActive

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2308 · function

```
bool SSceneOutliner::IsTextFilterActive() const
```

AST · строки 2308–2311

```
2310 Возвращает FilterTextBoxWidget->GetText().ToString().Len() > 0
```

<a id="sym-1085324"></a>

## SSceneOutliner::GetFilterButtonGlyph

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2313 · function

```
const FSlateBrush * SSceneOutliner::GetFilterButtonGlyph() const
```

AST · строки 2313–2323

```
2315 Если ( IsTextFilterActive() )
2317   Возвращает FAppStyle::GetBrush(TEXT("SceneOutliner.FilterCancel"))
2319 Иначе
2321   Возвращает FAppStyle::GetBrush(TEXT("SceneOutliner.FilterSearch"))
```

<a id="sym-1085325"></a>

## SSceneOutliner::GetFilterButtonToolTip

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2325 · function

```
FString SSceneOutliner::GetFilterButtonToolTip() const
```

AST · строки 2325–2329

```
2327 Возвращает IsTextFilterActive() ? LOCTEXT("ClearSearchFilter", "Clear search filter").ToString() : LOCTEXT("StartSearching", "Search").ToString()
```

<a id="sym-1085326"></a>

## SSceneOutliner::GetFilterHighlightText

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2331 · function

```
TAttribute<FText> SSceneOutliner::GetFilterHighlightText() const
```

AST · строки 2331–2337

```
2333 Возвращает TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic([](TWeakPtr<SceneOutliner::TreeItemTextFilter> Filter){ auto FilterPtr = Filter.Pin(); return FilterPtr.IsValid() ? FilterPtr->GetRawFilterText() : FText(); }, TWeakPtr<SceneOutliner::TreeItemTextFilter>(SearchBoxFilter)))
```

<a id="sym-1085327"></a>

## SSceneOutliner::GetFilterHighlightText::__anon4280e2b80a02

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2333 · function

```
SSceneOutliner::GetFilterHighlightText::__anon4280e2b80a02(TWeakPtr<SceneOutliner::TreeItemTextFilter> Filter)
```

Лямбда AST · строки 2333–2336

```
2333 Захват лямбды — []
2334 Объявляет — auto FilterPtr = Filter.Pin();
2335 Возвращает FilterPtr.IsValid() ? FilterPtr->GetRawFilterText() : FText()
```

<a id="sym-1085328"></a>

## SSceneOutliner::OnTextFilterChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2339 · function

```
SceneOutliner::TreeItemTextFilter::FChangedEvent & SSceneOutliner::OnTextFilterChanged() const
```

Границы Ctags · строки 2339–2343

```
2341 Вызывает check(SearchBoxFilter.IsValid())
2342 Возвращает SearchBoxFilter->OnChanged()
```

<a id="sym-1085329"></a>

## SSceneOutliner::SetKeyboardFocus

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2345 · function

```
void SSceneOutliner::SetKeyboardFocus()
```

AST · строки 2345–2354

```
2347 Если (SupportsKeyboardFocus())
2349   Объявляет — FWidgetPath OutlinerTreeViewWidgetPath;
2351   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( OutlinerTreeView.ToSharedRef(), OutlinerTreeViewWidgetPath )
2352   Вызывает FSlateApplication::Get().SetKeyboardFocus( OutlinerTreeViewWidgetPath, EFocusCause::SetDirectly )
```

<a id="sym-1085330"></a>

## SSceneOutliner::GetCachedIconForClass

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2356 · function

```
const FSlateBrush * SSceneOutliner::GetCachedIconForClass(FName InClassName) const
```

AST · строки 2356–2366

```
2358 Если (CachedIcons.Find(InClassName))
2360   Возвращает *CachedIcons.Find(InClassName)
2362 Иначе
2364   Возвращает nullptr
```

<a id="sym-1085331"></a>

## SSceneOutliner::CacheIconForClass

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2368 · function

```
void SSceneOutliner::CacheIconForClass(FName InClassName,const FSlateBrush * InSlateBrush)
```

Передаёт управление CachedIcons.Emplace с аргументами InClassName, InSlateBrush. Сам вызов записан как отдельная инструкция.

AST · строки 2368–2371

```
2370 Вызывает CachedIcons.Emplace(InClassName, InSlateBrush)
```

<a id="sym-1085332"></a>

## SSceneOutliner::SupportsKeyboardFocus

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2373 · function

```
bool SSceneOutliner::SupportsKeyboardFocus() const
```

Возвращает результат Mode->SupportsKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2373–2376

```
2375 Возвращает Mode->SupportsKeyboardFocus()
```

<a id="sym-1085333"></a>

## SSceneOutliner::OnKeyDown

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2378 · function

```
FReply SSceneOutliner::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 2378–2390

```
2380 Если (CommandList.IsValid())
2382   Если (CommandList->ProcessCommandBindings(InKeyEvent))
2384     Возвращает FReply::Handled()
2389 Возвращает Mode->OnKeyDown(InKeyEvent)
```

<a id="sym-1085334"></a>

## SSceneOutliner::Tick

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2392 · function

```
void SSceneOutliner::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 2392–2491

```
2394 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSceneOutliner::Tick)
2396 Вызывает Mode->Tick()
2398 Перебор — for (auto& Pair : Columns)
2400   Вызывает Pair.Value->Tick(InCurrentTime, InDeltaTime)
2403 Если ( bPendingFocusNextFrame && FilterTextBoxWidget->GetVisibility() == EVisibility::Visible )
2405   Объявляет — FWidgetPath WidgetToFocusPath;
2406   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( FilterTextBoxWidget.ToSharedRef(), WidgetToFocusPath )
2407   Вызывает FSlateApplication::Get().SetKeyboardFocus( WidgetToFocusPath, EFocusCause::SetDirectly )
2408   Записывает в bPendingFocusNextFrame значение false
2411 Если ( bNeedsColumRefresh )
2413   Вызывает SetupColumns()
2416 Если ( bNeedsRefresh )
2418   Если ( !bIsReentrant )
2420     Если (Mode->CanPopulate())
2422       Вызывает Populate()
2428 Если (bSortDirty)
2430   Объявляет — bool bExecuteSort = false;
2432   Обновляет SortOutlinerTimer операцией -= с InDeltaTime
2433   Обновляет UIRefreshDelay операцией -= с InDeltaTime
2436   Если (GEditor->PlayWorld)
2438     Если (SortOutlinerTimer <= 0)
2440       Записывает в bExecuteSort значение true
2444   Иначе
2446     Если (UIRefreshDelay <= 0)
2448       Записывает в bExecuteSort значение true
2453   Если (TSharedPtr<ISceneOutlinerColumn> Column = Columns.FindRef(SortByColumn))
2455     Обновляет bExecuteSort операцией &= с Column->IsSortReady()
2458   Если (bExecuteSort)
2460     Вызывает UE_LOGF(LogSceneOutliner, VeryVerbose, "Sort Executed")
2462     Вызывает SortItems(RootTreeItems)
2466     Записывает в bForceParentItemsExpanded значение !SearchBoxFilter->GetRawFilterText().IsEmpty()
2468     Перебор — for (const auto& Pair : TreeItemMap)
2470       Записывает в Pair.Value->Flags.bChildrenRequireSort значение true
2471       Если (Pair.Value->GetChildren().Num())
2473         Вызывает OutlinerTreeView->SetItemExpansion(Pair.Value, bForceParentItemsExpanded || Pair.Value->Flags.bIsExpanded)
2477     Вызывает OutlinerTreeView->RequestTreeRefresh()
2478     Записывает в bSortDirty значение false
2481     Записывает в SortOutlinerTimer значение SCENE_OUTLINER_RESORT_TIMER
2482     Записывает в UIRefreshDelay значение 0.0f
2486 Если (bSelectionDirty)
2488   Вызывает Mode->SynchronizeSelection()
2489   Записывает в bSelectionDirty значение false
```

<a id="sym-1085335"></a>

## SSceneOutliner::GetColumnSortMode

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2493 · function

```
EColumnSortMode::Type SSceneOutliner::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 2493–2505

```
2495 Если (SortByColumn == ColumnId)
2497   Объявляет — auto Column = Columns.FindRef(ColumnId);
2498   Если (Column.IsValid() && Column->SupportsSorting())
2500     Возвращает SortMode
2504 Возвращает EColumnSortMode::None
```

<a id="sym-1085336"></a>

## SSceneOutliner::OnColumnSortModeChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2507 · function

```
void SSceneOutliner::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 2507–2519

```
2509 Объявляет — auto Column = Columns.FindRef(ColumnId);
2510 Если (!Column.IsValid() || !Column->SupportsSorting())
2512   Завершает вызов без значения
2515 Записывает в SortByColumn значение ColumnId
2516 Записывает в SortMode значение InSortMode
2518 Вызывает RequestSort()
```

<a id="sym-1085337"></a>

## SSceneOutliner::RequestSort

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2521 · function

```
void SSceneOutliner::RequestSort()
```

AST · строки 2521–2529

```
2523 Записывает в bSortDirty значение true
2525 Если (TSharedPtr<ISceneOutlinerColumn> Column = Columns.FindRef(SortByColumn))
2527   Вызывает Column->OnSortRequested(EColumnSortPriority::Primary, SortMode)
```

<a id="sym-1085338"></a>

## SSceneOutliner::SortItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2531 · function

```
void SSceneOutliner::SortItems(TArray<FSceneOutlinerTreeItemPtr> & Items) const
```

AST · строки 2531–2540

```
2533 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SSceneOutliner::SortItems)
2535 Объявляет — auto Column = Columns.FindRef(SortByColumn);
2536 Если (Column.IsValid())
2538   Вызывает Column->SortItems(Items, SortMode)
```

<a id="sym-1085339"></a>

## SSceneOutliner::GetTypeSortPriority

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2542 · function

```
uint32 SSceneOutliner::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

Возвращает результат Mode->GetTypeSortPriority с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2542–2545

```
2544 Возвращает Mode->GetTypeSortPriority(Item)
```

<a id="sym-1085340"></a>

## SSceneOutliner::ExpandAll

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2547 · function

```
void SSceneOutliner::ExpandAll()
```

AST · строки 2547–2553

```
2549 Перебор — for (FSceneOutlinerTreeItemPtr& Item : RootTreeItems)
2551   Вызывает SetItemExpansionRecursive(Item, true)
```

<a id="sym-1085341"></a>

## SSceneOutliner::CollapseAll

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2555 · function

```
void SSceneOutliner::CollapseAll()
```

AST · строки 2555–2561

```
2557 Перебор — for (FSceneOutlinerTreeItemPtr& Item : RootTreeItems)
2559   Вызывает SetItemExpansionRecursive(Item, false)
```

<a id="sym-1085342"></a>

## SSceneOutliner::SetItemExpansionRecursive

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2563 · function

```
void SSceneOutliner::SetItemExpansionRecursive(FSceneOutlinerTreeItemPtr Model,bool bInExpansionState)
```

AST · строки 2563–2576

```
2565 Если (Model.IsValid())
2567   Вызывает OutlinerTreeView->SetItemExpansion(Model, bInExpansionState)
2568   Перебор — for (auto& Child : Model->Children)
2570     Если (Child.IsValid())
2572       Вызывает SetItemExpansionRecursive(Child.Pin(), bInExpansionState)
```

<a id="sym-1085343"></a>

## SSceneOutliner::CreateDragDropOperation

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2578 · function

```
TSharedPtr<FDragDropOperation> SSceneOutliner::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

Возвращает результат Mode->CreateDragDropOperation с аргументами MouseEvent, InTreeItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2578–2581

```
2580 Возвращает Mode->CreateDragDropOperation(MouseEvent, InTreeItems)
```

<a id="sym-1085344"></a>

## SSceneOutliner::ParseDragDrop

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2584 · function

```
bool SSceneOutliner::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

Возвращает результат Mode->ParseDragDrop с аргументами OutPayload, Operation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2584–2587

```
2586 Возвращает Mode->ParseDragDrop(OutPayload, Operation)
```

<a id="sym-1085345"></a>

## SSceneOutliner::ValidateDrop

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2590 · function

```
FSceneOutlinerDragValidationInfo SSceneOutliner::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

Возвращает результат Mode->ValidateDrop с аргументами DropTarget, Payload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2590–2593

```
2592 Возвращает Mode->ValidateDrop(DropTarget, Payload)
```

<a id="sym-1085346"></a>

## SSceneOutliner::OnDropPayload

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2596 · function

```
void SSceneOutliner::OnDropPayload(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

Возвращает результат Mode->OnDrop с аргументами DropTarget, Payload, ValidationInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2596–2599

```
2598 Возвращает Mode->OnDrop(DropTarget, Payload, ValidationInfo)
```

<a id="sym-1085347"></a>

## SSceneOutliner::OnDragOverItem

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2602 · function

```
FReply SSceneOutliner::OnDragOverItem(const FDragDropEvent & Event,const ISceneOutlinerTreeItem & Item) const
```

Возвращает результат Mode->OnDragOverItem с аргументами Event, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2602–2605

```
2604 Возвращает Mode->OnDragOverItem(Event, Item)
```

<a id="sym-1085348"></a>

## SSceneOutliner::UpdateOperationDecorator

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2607 · function

```
bool SSceneOutliner::UpdateOperationDecorator(const FDragDropEvent & Event,const FSceneOutlinerDragValidationInfo * ValidationInfo) const
```

Возвращает результат Mode->UpdateOperationDecorator с аргументами Event, ValidationInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2607–2610

```
2609 Возвращает Mode->UpdateOperationDecorator(Event, ValidationInfo)
```

<a id="sym-1085349"></a>

## SSceneOutliner::PinItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2612 · function

```
void SSceneOutliner::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

Передаёт управление Mode->PinItems с аргументами InItems. Сам вызов записан как отдельная инструкция.

AST · строки 2612–2615

```
2614 Вызывает Mode->PinItems(InItems)
```

<a id="sym-1085350"></a>

## SSceneOutliner::UnpinItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2617 · function

```
void SSceneOutliner::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

Передаёт управление Mode->UnpinItems с аргументами InItems. Сам вызов записан как отдельная инструкция.

AST · строки 2617–2620

```
2619 Вызывает Mode->UnpinItems(InItems)
```

<a id="sym-1085351"></a>

## SSceneOutliner::CanPinItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2622 · function

```
bool SSceneOutliner::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Возвращает результат Mode->CanPinItems с аргументами InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2622–2625

```
2624 Возвращает Mode->CanPinItems(InItems)
```

<a id="sym-1085352"></a>

## SSceneOutliner::CanUnpinItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2627 · function

```
bool SSceneOutliner::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Возвращает результат Mode->CanUnpinItems с аргументами InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2627–2630

```
2629 Возвращает Mode->CanUnpinItems(InItems)
```

<a id="sym-1085353"></a>

## SSceneOutliner::PinSelectedItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2632 · function

```
void SSceneOutliner::PinSelectedItems()
```

AST · строки 2632–2637

```
2634 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
2635 Вызывает GetSelection().Get(SelectedItems)
2636 Вызывает PinItems(SelectedItems)
```

<a id="sym-1085354"></a>

## SSceneOutliner::UnpinSelectedItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2639 · function

```
void SSceneOutliner::UnpinSelectedItems()
```

AST · строки 2639–2644

```
2641 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
2642 Вызывает GetSelection().Get(SelectedItems)
2643 Вызывает UnpinItems(SelectedItems)
```

<a id="sym-1085355"></a>

## SSceneOutliner::CanPinSelectedItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2646 · function

```
bool SSceneOutliner::CanPinSelectedItems() const
```

AST · строки 2646–2651

```
2648 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
2649 Вызывает GetSelection().Get(SelectedItems)
2650 Возвращает CanPinItems(SelectedItems)
```

<a id="sym-1085356"></a>

## SSceneOutliner::CanUnpinSelectedItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2653 · function

```
bool SSceneOutliner::CanUnpinSelectedItems() const
```

AST · строки 2653–2658

```
2655 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
2656 Вызывает GetSelection().Get(SelectedItems)
2657 Возвращает CanUnpinItems(SelectedItems)
```

<a id="sym-1085357"></a>

## SSceneOutliner::FrameSelectedItems

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2660 · function

```
void SSceneOutliner::FrameSelectedItems()
```

AST · строки 2660–2667

```
2662 Объявляет — TArray<TSharedPtr<ISceneOutlinerTreeItem>> SelectedItems = GetSelectedItems();
2663 Если (!SelectedItems.IsEmpty())
2665   Вызывает ScrollItemIntoView(SelectedItems.Last())
```

<a id="sym-1085358"></a>

## SSceneOutliner::FrameItem

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2669 · function

```
void SSceneOutliner::FrameItem(const FSceneOutlinerTreeItemID & Item)
```

AST · строки 2669–2675

```
2671 Если (const TSharedPtr<ISceneOutlinerTreeItem>* TreeItem = TreeItemMap.Find(Item))
2673   Вызывает ScrollItemIntoView(*TreeItem)
```

<a id="sym-1085359"></a>

## SSceneOutliner::FindParent

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2677 · function

```
FSceneOutlinerTreeItemPtr SSceneOutliner::FindParent(const ISceneOutlinerTreeItem & InItem) const
```

AST · строки 2677–2685

```
2679 Объявляет — FSceneOutlinerTreeItemPtr Parent = Mode->GetHierarchy()->FindOrCreateParentItem(InItem, TreeItemMap, /*bCreate=*/false);
2680 Если (!Parent.IsValid())
2682   Записывает в Parent значение Mode->GetHierarchy()->FindOrCreateParentItem(InItem, PendingTreeItemMap, /*bCreate=*/false)
2684 Возвращает Parent
```

<a id="sym-1085360"></a>

## SSceneOutliner::ToggleStackHierarchyHeaders

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2687 · function

```
void SSceneOutliner::ToggleStackHierarchyHeaders()
```

AST · строки 2687–2700

```
2689 Записывает в bShouldStackHierarchyHeaders значение !bShouldStackHierarchyHeaders
2691 Объявляет — FSceneOutlinerConfig* OutlinerConfig = GetMutableConfig();
2693 Если (OutlinerConfig != nullptr)
2695   Записывает в OutlinerConfig->bShouldStackHierarchyHeaders значение bShouldStackHierarchyHeaders
2696   Вызывает SaveConfig()
2699 Вызывает FullRefresh()
```

<a id="sym-1085361"></a>

## SSceneOutliner::ShouldStackHierarchyHeaders

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2702 · function

```
bool SSceneOutliner::ShouldStackHierarchyHeaders() const
```

AST · строки 2702–2705

```
2704 Возвращает bShouldStackHierarchyHeaders
```

<a id="sym-1085362"></a>

## SSceneOutliner::GetMutableConfig

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2707 · function

```
struct:FSceneOutlinerConfig * SSceneOutliner::GetMutableConfig()
```

AST · строки 2707–2715

```
2709 Если (OutlinerIdentifier.IsNone())
2711   Возвращает nullptr
2714 Возвращает &UOutlinerConfig::Get()->Outliners.FindOrAdd(OutlinerIdentifier)
```

<a id="sym-1085363"></a>

## SSceneOutliner::GetConstConfig

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2718 · function

```
const FSceneOutlinerConfig * SSceneOutliner::GetConstConfig() const
```

AST · строки 2718–2726

```
2720 Если (OutlinerIdentifier.IsNone())
2722   Возвращает nullptr
2725 Возвращает UOutlinerConfig::Get()->Outliners.Find(OutlinerIdentifier)
```

<a id="sym-1085364"></a>

## SSceneOutliner::SaveConfig

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2728 · function

```
void SSceneOutliner::SaveConfig()
```

AST · строки 2728–2731

```
2730 Вызывает UOutlinerConfig::Get()->SaveEditorConfig()
```

<a id="sym-1085365"></a>

## FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2733 · function

```
void FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(FToolMenuSection & InSection,SSceneOutliner & InOutliner)
```

AST · строки 2733–2737

```
2735 Объявляет — const FSlateIcon NewFolderIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.NewFolderIcon");
2736 Вызывает InSection.AddMenuEntry("CreateFolder", LOCTEXT("CreateFolder", "Create Folder"), LOCTEXT("CreateFolderTooltip", "Create Folder"), NewFolderIcon, FUIAction(FExecuteAction::CreateSP(&InOutliner, &SSceneOutliner::CreateFolder)))
```

<a id="sym-1085366"></a>

## FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2739 · function

```
void FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders(FToolMenuSection & InSection,ULevel * InLevel)
```

AST · строки 2739–2750

```
2741 Если (InLevel && InLevel->IsUsingActorFolders())
2743   Объявляет — const FSlateIcon CleanupFoldersIcon(FAppStyle::GetAppStyleSetName(), "SceneOutliner.CleanupActorFoldersIcon");
2744   Вызывает InSection.AddMenuEntry("CleanupFolders", LOCTEXT("CleanupFolders", "Cleanup Folders"), LOCTEXT("CleanupFoldersTooltip", "Cleanup unreferenced and deleted actor folders"), CleanupFoldersIcon, FExecuteAction::CreateLambda([InLevel]() { const FScopedTransaction Transaction(LOCTEXT("CleanupFolders", "Cleanup Folders")); InLevel->CleanupDeletedAndUnreferencedActorFolders(); }))
```

<a id="sym-1085367"></a>

## FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders::__anon4280e2b80b02

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2745 · function

```
FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders::__anon4280e2b80b02()
```

Лямбда AST · строки 2745–2748

```
2744 Захват лямбды — [InLevel]
2746 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CleanupFolders", "Cleanup Folders"));
2747 Вызывает InLevel->CleanupDeletedAndUnreferencedActorFolders()
```

<a id="sym-1085368"></a>

## SSceneOutliner::GetItemSourceControl

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2752 · function

```
TSharedPtr<FSceneOutlinerTreeItemSCC> SSceneOutliner::GetItemSourceControl(const FSceneOutlinerTreeItemPtr & InItem)
```

Возвращает результат SourceControlHandler->GetItemSourceControl с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2752–2755

```
2754 Возвращает SourceControlHandler->GetItemSourceControl(InItem)
```

<a id="sym-1085369"></a>

## SSceneOutliner::AddSourceControlMenuOptions

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2757 · function

```
void SSceneOutliner::AddSourceControlMenuOptions(UToolMenu * Menu)
```

AST · строки 2757–2761

```
2759 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = GetTree().GetSelectedItems();
2760 Вызывает SourceControlHandler->AddSourceControlMenuOptions(Menu, SelectedItems)
```

<a id="sym-1085370"></a>

## SSceneOutliner::FilterByType

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2763 · function

```
void SSceneOutliner::FilterByType(TSharedPtr<FCustomClassFilterData> CustomClassFilterData)
```

AST · строки 2763–2769

```
2765 Если (FilterBar)
2767   Вызывает FilterBar->FilterByType(CustomClassFilterData)
```

<a id="sym-1085371"></a>

## SSceneOutliner::FilterByTypeCategory

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2771 · function

```
void SSceneOutliner::FilterByTypeCategory(TSharedPtr<FFilterCategory> TypeCategory,TArray<TSharedPtr<FCustomClassFilterData>> Classes)
```

AST · строки 2771–2777

```
2773 Если (FilterBar)
2775   Вызывает FilterBar->FilterByTypeCategory(TypeCategory, Classes)
```

<a id="sym-1085372"></a>

## SSceneOutliner::NeedsRefresh

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2779 · function

```
bool SSceneOutliner::NeedsRefresh() const
```

AST · строки 2779–2782

```
2781 Возвращает bNeedsRefresh || bFullRefresh
```

<a id="sym-1085373"></a>

## SSceneOutliner::AddTypeFilterToFilterBar

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2784 · function

```
void SSceneOutliner::AddTypeFilterToFilterBar(const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> & InFilter,TArrayView<const TSharedPtr<FFilterCategory>> InAdditionalCategories) const
```

AST · строки 2784–2794

```
2787 Если (FilterBar)
2789   Если (TSharedPtr<SSceneOutlinerFilterBar> OutlinerFilterBar = StaticCastSharedPtr<SSceneOutlinerFilterBar>(FilterBar))
2791     Вызывает OutlinerFilterBar->AddTypeFilter(InFilter, InAdditionalCategories)
```

<a id="sym-1085374"></a>

## SSceneOutliner::CreateCustomTextFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2796 · function

```
void SSceneOutliner::CreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

AST · строки 2796–2805

```
2798 Если (FilterBar)
2800   Если (TSharedPtr<SSceneOutlinerFilterBar> OutlinerFilterBar = StaticCastSharedPtr<SSceneOutlinerFilterBar>(FilterBar))
2802     Вызывает OutlinerFilterBar->OnCreateCustomTextFilter(InFilterData, bApplyFilter)
```

<a id="sym-1085375"></a>

## SSceneOutliner::ModifyCustomTextFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2807 · function

```
void SSceneOutliner::ModifyCustomTextFilter(const FCustomTextFilterData & InFilterData,const TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> & InFilter)
```

AST · строки 2807–2816

```
2809 Если (FilterBar)
2811   Если (TSharedPtr<SSceneOutlinerFilterBar> OutlinerFilterBar = StaticCastSharedPtr<SSceneOutlinerFilterBar>(FilterBar))
2813     Вызывает OutlinerFilterBar->OnModifyCustomTextFilter(InFilterData, InFilter)
```

<a id="sym-1085376"></a>

## SSceneOutliner::DeleteCustomTextFilter

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2818 · function

```
void SSceneOutliner::DeleteCustomTextFilter(const TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> & InFilter)
```

AST · строки 2818–2827

```
2820 Если (FilterBar)
2822   Если (TSharedPtr<SSceneOutlinerFilterBar> OutlinerFilterBar = StaticCastSharedPtr<SSceneOutlinerFilterBar>(FilterBar))
2824     Вызывает OutlinerFilterBar->OnDeleteCustomTextFilter(InFilter)
```

<a id="sym-1085377"></a>

## SSceneOutliner::OnFilterBarFilterChanged

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2829 · function

```
void SSceneOutliner::OnFilterBarFilterChanged()
```

AST · строки 2829–2835

```
2831 Записывает в FilterCollection значение FilterBar->GetAllActiveFilters()
2832 Вызывает FilterBar->SaveSettings()
2834 Вызывает FullRefresh()
```

<a id="sym-1085378"></a>

## SSceneOutliner::CompareItemWithClassName

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2837 · function

```
bool SSceneOutliner::CompareItemWithClassName(SceneOutliner::FilterBarType InItem,const TSet<FTopLevelAssetPath> & AssetClassPaths) const
```

Возвращает результат Mode->CompareItemWithClassName с аргументами InItem, AssetClassPaths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2837–2840

```
2839 Возвращает Mode->CompareItemWithClassName(InItem, AssetClassPaths)
```

<a id="sym-1085379"></a>

## SSceneOutliner::CreateFilterBar

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2842 · function

```
void SSceneOutliner::CreateFilterBar(const FSceneOutlinerFilterBarOptions & FilterBarOptions)
```

AST · строки 2842–2866

```
2844 Если (!FilterBarOptions.bHasFilterBar)
2846   Завершает вызов без значения
2849 Объявляет — FName FilterBarIdentifier = OutlinerIdentifier;
2851 Вызывает SAssignNew(FilterBar, SSceneOutlinerFilterBar) .OnCompareItemWithClassNames(this, &SSceneOutliner::CompareItemWithClassName) .OnFilterChanged(this, &SSceneOutliner::OnFilterBarFilterChanged) .CustomClassFilters(FilterBarOptions.CustomClassFilters) .CustomFilters(FilterBarOptions.CustomFilters) .FilterSearchBox(FilterTextBoxWidget) .FilterBarIdentifier(FilterBarIdentifier) .UseSharedSettings(FilterBarOptions.bUseSharedSettings) .CategoryToExpand(FilterBarOptions.CategoryToExpand) .CreateTextFilter(SSceneOutlinerFilterBar::FCreateTextFilter::CreateLambda([this]() { TSharedPtr< SceneOutliner::TreeItemTextFilter > Filter = this->CreateTextFilter(); return MakeShareable(new FCustomTextFilter<SceneOutliner::FilterBarType>(Filter)); }))
```

<a id="sym-1085380"></a>

## SSceneOutliner::CreateFilterBar::__anon4280e2b80c02

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2861 · function

```
SSceneOutliner::CreateFilterBar::__anon4280e2b80c02()
```

Лямбда AST · строки 2861–2865

```
2860 Захват лямбды — [this]
2862 Объявляет — TSharedPtr< SceneOutliner::TreeItemTextFilter > Filter = this->CreateTextFilter();
2864 Возвращает MakeShareable(new FCustomTextFilter<SceneOutliner::FilterBarType>(Filter))
```

<a id="sym-1085381"></a>

## SSceneOutliner::IsFilterActive

Source/Editor/SceneOutliner/Private/SSceneOutliner.cpp, строка 2868 · function

```
bool SSceneOutliner::IsFilterActive(const FString & FilterName) const
```

AST · строки 2868–2879

```
2870 Если (FilterBar.IsValid())
2872   Если (TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>> FoundFilter = FilterBar->GetFilter(FilterName))
2874     Возвращает FilterBar->IsFilterActive(FoundFilter)
2878 Возвращает false
```

<a id="sym-1085382"></a>

## SSourceControlWidget::Construct

Source/Editor/SceneOutliner/Private/SSourceControlWidget.cpp, строка 8 · function

```
void SSourceControlWidget::Construct(const FArguments & InArgs,TSharedPtr<FSceneOutlinerTreeItemSCC> InItemSourceControl)
```

AST · строки 8–36

```
10 Вызывает check(InItemSourceControl.IsValid())
12 Записывает в ItemSourceControl значение InItemSourceControl
14 Вызывает ItemSourceControl->OnSourceControlStateChanged.BindLambda([this, WeakThis = AsWeak()](FSourceControlStatePtr SourceControlState) { if (WeakThis.IsValid()) { UpdateSourceControlState(SourceControlState); } })
22 Вызывает ItemSourceControl->OnUncontrolledChangelistsStateChanged.BindLambda([this, WeakThis = AsWeak()](TSharedPtr<FUncontrolledChangelistState> UncontrolledChangelistState) { if (WeakThis.IsValid()) { UpdateUncontrolledChangelistState(UncontrolledChangelistState); } })
30 Вызывает SImage::Construct( SImage::FArguments() .ColorAndOpacity(this, &SSourceControlWidget::GetForegroundColor) .Image(FStyleDefaults::GetNoBrush()))
35 Вызывает UpdateSourceControlState(ItemSourceControl->GetSourceControlState())
```

<a id="sym-1085383"></a>

## SSourceControlWidget::Construct::__anon8fdbe6ae0102

Source/Editor/SceneOutliner/Private/SSourceControlWidget.cpp, строка 15 · function

```
SSourceControlWidget::Construct::__anon8fdbe6ae0102(FSourceControlStatePtr SourceControlState)
```

Лямбда AST · строки 15–20

```
14 Захват лямбды — [this, WeakThis = AsWeak()]
16 Если (WeakThis.IsValid())
18   Вызывает UpdateSourceControlState(SourceControlState)
```

<a id="sym-1085384"></a>

## SSourceControlWidget::Construct::__anon8fdbe6ae0202

Source/Editor/SceneOutliner/Private/SSourceControlWidget.cpp, строка 23 · function

```
SSourceControlWidget::Construct::__anon8fdbe6ae0202(TSharedPtr<FUncontrolledChangelistState> UncontrolledChangelistState)
```

Лямбда AST · строки 23–28

```
22 Захват лямбды — [this, WeakThis = AsWeak()]
24 Если (WeakThis.IsValid())
26   Вызывает UpdateUncontrolledChangelistState(UncontrolledChangelistState)
```

<a id="sym-1085385"></a>

## SSourceControlWidget::OnMouseButtonDoubleClick

Source/Editor/SceneOutliner/Private/SSourceControlWidget.cpp, строка 38 · function

```
FReply SSourceControlWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 38–45

```
40 Вызывает check(ItemSourceControl)
42 Объявляет — FSourceControlStatePtr SourceControlState = ItemSourceControl->RefreshSourceControlState();
43 Вызывает UpdateSourceControlState(SourceControlState)
44 Возвращает FReply::Handled()
```

<a id="sym-1085386"></a>

## SSourceControlWidget::UpdateSourceControlState

Source/Editor/SceneOutliner/Private/SSourceControlWidget.cpp, строка 47 · function

```
void SSourceControlWidget::UpdateSourceControlState(FSourceControlStatePtr SourceControlState)
```

AST · строки 47–52

```
49 Объявляет — TWeakPtr<FUncontrolledChangelistState> UncontrolledChangelistState = ItemSourceControl->GetUncontrolledChangelistState();
51 Вызывает UpdateWidget(SourceControlState, UncontrolledChangelistState.Pin())
```

<a id="sym-1085387"></a>

## SSourceControlWidget::UpdateUncontrolledChangelistState

Source/Editor/SceneOutliner/Private/SSourceControlWidget.cpp, строка 54 · function

```
void SSourceControlWidget::UpdateUncontrolledChangelistState(TSharedPtr<FUncontrolledChangelistState> UncontrolledChangelistState)
```

AST · строки 54–57

```
56 Вызывает UpdateWidget(ItemSourceControl->GetSourceControlState(), UncontrolledChangelistState)
```

<a id="sym-1085388"></a>

## SSourceControlWidget::UpdateWidget

Source/Editor/SceneOutliner/Private/SSourceControlWidget.cpp, строка 59 · function

```
void SSourceControlWidget::UpdateWidget(FSourceControlStatePtr SourceControlState,const TSharedPtr<FUncontrolledChangelistState> & UncontrolledChangelistState)
```

AST · строки 59–105

```
61 Вызывает RemoveAllLayers()
63 Объявляет — static const FName UncontrolledChangelistIconName = TEXT("Icons.Unlink");
66 Если (SourceControlState.IsValid() && UncontrolledChangelistState.IsValid())
69   Объявляет — const FSlateBrush* ImageBrush = FAppStyle::GetBrush(UncontrolledChangelistIconName);
72   Объявляет — const FSlateBrush* OverlayBrush = SourceControlState->GetIcon().GetOverlayIcon();
75   Объявляет — FSlateColor IconColor = SourceControlState->GetIcon().GetIcon()->TintColor;
77   Вызывает SetImage(ImageBrush)
79   Если (OverlayBrush)
81     Вызывает AddLayer(OverlayBrush)
84   Вызывает SetColorAndOpacity(IconColor)
86   Вызывает SetToolTipText(FText::Format(LOCTEXT("UncontrolledSourceControlCombinedTooltip", "{0}\nStatus in revision control: {1}"), UncontrolledChangelistState->GetDisplayTooltip(), SourceControlState->GetDisplayTooltip()))
90 Иначе
90   Если (SourceControlState.IsValid() && !UncontrolledChangelistState.IsValid())
92     Вызывает SetFromSlateIcon(SourceControlState->GetIcon())
93     Вызывает SetToolTipText(SourceControlState->GetDisplayTooltip())
95   Иначе
95     Если (!SourceControlState.IsValid() && UncontrolledChangelistState.IsValid())
97       Вызывает SetImage(FAppStyle::GetBrush(UncontrolledChangelistIconName))
98       Вызывает SetToolTipText(UncontrolledChangelistState->GetDisplayTooltip())
100     Иначе
102       Вызывает SetImage(nullptr)
103       Вызывает SetToolTipText(TAttribute<FText>())
```

<a id="sym-1085389"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/SSourceControlWidget.h, строка 12 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-1085390"></a>

## SSourceControlWidget::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/SSourceControlWidget.h, строка 18 · function

```
SSourceControlWidget::SLATE_BEGIN_ARGS(SSourceControlWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1085391"></a>

## SSourceControlWidget::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/SSourceControlWidget.h, строка 19 · prototype

```
SSourceControlWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1085392"></a>

## SSourceControlWidget::OnMouseButtonDoubleClick

Source/Editor/SceneOutliner/Private/SSourceControlWidget.h, строка 26 · prototype

```
FReply SSourceControlWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085385)

<a id="sym-1085393"></a>

## SSourceControlWidget::UpdateSourceControlState

Source/Editor/SceneOutliner/Private/SSourceControlWidget.h, строка 28 · prototype

```
void SSourceControlWidget::UpdateSourceControlState(FSourceControlStatePtr SourceControlState)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085386)

<a id="sym-1085394"></a>

## SSourceControlWidget::UpdateUncontrolledChangelistState

Source/Editor/SceneOutliner/Private/SSourceControlWidget.h, строка 29 · prototype

```
void SSourceControlWidget::UpdateUncontrolledChangelistState(TSharedPtr<FUncontrolledChangelistState> UncontrolledChangelistState)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085387)

<a id="sym-1085395"></a>

## SSourceControlWidget::UpdateWidget

Source/Editor/SceneOutliner/Private/SSourceControlWidget.h, строка 31 · prototype

```
void SSourceControlWidget::UpdateWidget(FSourceControlStatePtr SourceControlState,const TSharedPtr<FUncontrolledChangelistState> & UncontrolledChangelistState)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085388)

<a id="sym-1085396"></a>

## FGetInfo::operator ()

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 34 · function

```
FString FGetInfo::operator ()(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 34–71

```
36 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
38   Объявляет — AActor* Actor = ActorItem->Actor.Get();
39   Если (!Actor)
41     Возвращает FString()
44   Возвращает Actor->GetClass()->GetName()
46 Иначе
46   Если (Item.IsA<FFolderTreeItem>())
48     Возвращает LOCTEXT("FolderTypeName", "Folder").ToString()
50   Иначе
50     Если (Item.IsA<FWorldTreeItem>())
52       Возвращает LOCTEXT("WorldTypeName", "World").ToString()
54     Иначе
54       Если (Item.IsA<FLevelTreeItem>())
56         Возвращает LOCTEXT("LevelTypeName", "Level").ToString()
58       Иначе
58         Если (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>())
60           Возвращает LOCTEXT("ComponentTypeName", "Component").ToString()
62         Иначе
62           Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
64             Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
66               Возвращает ActorDescInstance->GetDisplayClassNameString()
70 Возвращает FString()
```

<a id="sym-1085397"></a>

## FTypeInfoColumn::FTypeInfoColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 74 · function

```
FTypeInfoColumn::FTypeInfoColumn(ISceneOutliner & Outliner)
```

AST · строки 74–78

```
75 Инициализирует — : SceneOutlinerWeak( StaticCastSharedRef<ISceneOutliner>(Outliner.AsShared()) )
76 Пустое тело функции.
```

<a id="sym-1085398"></a>

## FTypeInfoColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 81 · function

```
FName FTypeInfoColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetID()
```

<a id="sym-1085399"></a>

## FTypeInfoColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 87 · function

```
SHeaderRow::FColumn::FArguments FTypeInfoColumn::ConstructHeaderRowColumn()
```

AST · строки 87–105

```
90 Возвращает SHeaderRow::Column( GetColumnID() ) .FillWidth(2) .HeaderComboVisibility(EHeaderComboVisibility::OnHover) .DefaultTooltip(MakeComboToolTipText()) .HeaderContent() [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( this, &FTypeInfoColumn::GetSelectedMode ) ] ]
```

<a id="sym-1085400"></a>

## FTypeInfoColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 107 · function

```
const TSharedRef<SWidget> FTypeInfoColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 107–153

```
109 Объявляет — auto SceneOutliner = SceneOutlinerWeak.Pin();
110 Вызывает check(SceneOutliner.IsValid())
112 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
114 Объявляет — TSharedRef<STextBlock> MainText = SNew( STextBlock ) .Text( this, &FTypeInfoColumn::GetTextForItem, TWeakPtr<ISceneOutlinerTreeItem>(TreeItem) ) .HighlightText( SceneOutliner->GetFilterHighlightText() ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() );
119 Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ MainText ]
127 Объявляет — TSharedPtr<SWidget> Hyperlink = ConstructClassHyperlink(*TreeItem);
128 Если (Hyperlink.IsValid())
131   Вызывает MainText->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FTypeInfoColumn::GetColumnDataVisibility, false)))
132   Вызывает Hyperlink->SetVisibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSP(this, &FTypeInfoColumn::GetColumnDataVisibility, true)))
134   Операция — HorizontalBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(8, 0, 0, 0) [ // Make sure that the hyperlink shows as black (by multiplying black * desired color) when selected so it is readable against the orange background even if blue/green/etc... normally SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .ForegroundColor_Static([](TWeakPtr<const STableRow<FSceneOutlinerTreeItemPtr>> WeakRow)->FSlateColor{ auto TableRow = WeakRow.Pin(); return TableRow.IsValid() && TableRow->IsSelected() ? FStyleColors::ForegroundHover : FSlateColor::UseStyle(); }, TWeakPtr<const STableRow<FSceneOutlinerTreeItemPtr>>(StaticCastSharedRef<const STableRow<FSceneOutlinerTreeItemPtr>>(Row.AsShared()))) [ Hyperlink.ToSharedRef() ] ]
152 Возвращает HorizontalBox
```

<a id="sym-1085401"></a>

## FTypeInfoColumn::ConstructRowWidget::__anonc543cd980102

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 142 · function

```
FSlateColor FTypeInfoColumn::ConstructRowWidget::__anonc543cd980102(TWeakPtr<const STableRow<FSceneOutlinerTreeItemPtr>> WeakRow)
```

Лямбда AST · строки 142–145

```
142 Захват лямбды — []
143 Объявляет — auto TableRow = WeakRow.Pin();
144 Возвращает TableRow.IsValid() && TableRow->IsSelected() ? FStyleColors::ForegroundHover : FSlateColor::UseStyle()
```

<a id="sym-1085402"></a>

## FTypeInfoColumn::ConstructClassHyperlink

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 155 · function

```
TSharedPtr<SWidget> FTypeInfoColumn::ConstructClassHyperlink(ISceneOutlinerTreeItem & TreeItem)
```

AST · строки 155–166

```
157 Если (const FActorTreeItem* ActorItem = TreeItem.CastTo<FActorTreeItem>())
159   Если (AActor* Actor = ActorItem->Actor.Get())
161     Возвращает SceneOutliner::FSceneOutlinerHelpers::GetClassHyperlink(Actor)
165 Возвращает nullptr
```

<a id="sym-1085403"></a>

## FTypeInfoColumn::PopulateSearchStrings

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 168 · function

```
void FTypeInfoColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 168–177

```
171 Объявляет — FString String = FGetInfo()(Item);
172 Если (String.Len())
174   Вызывает OutSearchStrings.Add(MoveTemp(String))
```

<a id="sym-1085404"></a>

## FTypeInfoColumn::SupportsSorting

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 179 · function

```
bool FTypeInfoColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 179–182

```
181 Возвращает true
```

<a id="sym-1085405"></a>

## FTypeInfoColumn::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 184 · function

```
void FTypeInfoColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 184–189

```
186 Вызывает FSceneOutlinerSortHelper<FString>() .Primary(FGetInfo(), SortMode) .Sort(RootItems)
```

<a id="sym-1085406"></a>

## FTypeInfoColumn::GetColumnDataVisibility

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 191 · function

```
EVisibility FTypeInfoColumn::GetColumnDataVisibility(bool bIsClassHyperlink) const
```

Выбирает возвращаемое выражение по условию bIsClassHyperlink. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 191–194

```
193 Возвращает bIsClassHyperlink ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1085407"></a>

## FTypeInfoColumn::GetTextForItem

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 196 · function

```
FText FTypeInfoColumn::GetTextForItem(TWeakPtr<ISceneOutlinerTreeItem> TreeItem) const
```

AST · строки 196–200

```
198 Объявляет — auto Item = TreeItem.Pin();
199 Возвращает Item.IsValid() ? FText::FromString(FGetInfo()(*Item)) : FText::GetEmpty()
```

<a id="sym-1085408"></a>

## FTypeInfoColumn::GetSelectedMode

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 202 · function

```
FText FTypeInfoColumn::GetSelectedMode() const
```

Возвращает результат MakeComboText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает MakeComboText()
```

<a id="sym-1085409"></a>

## FTypeInfoColumn::MakeComboText

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 207 · function

```
FText FTypeInfoColumn::MakeComboText() const
```

AST · строки 207–212

```
209 Объявляет — FText ModeName = LOCTEXT("CustomColumnMode_Class", "Type");
211 Возвращает ModeName
```

<a id="sym-1085410"></a>

## FTypeInfoColumn::MakeComboToolTipText

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.cpp, строка 215 · function

```
FText FTypeInfoColumn::MakeComboToolTipText() const
```

AST · строки 215–219

```
217 Объявляет — FText ToolTipText = LOCTEXT("CustomColumnModeToolTip_Class", "Displays the name of each actor's type");
218 Возвращает ToolTipText
```

<a id="sym-1085411"></a>

## FTypeInfoColumn::FTypeInfoColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 30 · prototype

```
FTypeInfoColumn::FTypeInfoColumn(ISceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085397)

Комментарий исходника

```
Constructor
```

<a id="sym-1085412"></a>

## FTypeInfoColumn::~FTypeInfoColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 32 · prototype

```
FTypeInfoColumn::~FTypeInfoColumn()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1085413"></a>

## FTypeInfoColumn::GetID

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 34 · function

```
FName FTypeInfoColumn::GetID()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::ActorInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FSceneOutlinerBuiltInColumnTypes::ActorInfo()
```

<a id="sym-1085414"></a>

## FTypeInfoColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 39 · prototype

```
FName FTypeInfoColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085398)

<a id="sym-1085415"></a>

## FTypeInfoColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 41 · prototype

```
SHeaderRow::FColumn::FArguments FTypeInfoColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085399)

<a id="sym-1085416"></a>

## FTypeInfoColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 43 · prototype

```
const TSharedRef<SWidget> FTypeInfoColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085400)

<a id="sym-1085417"></a>

## FTypeInfoColumn::PopulateSearchStrings

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 45 · prototype

```
void FTypeInfoColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085403)

<a id="sym-1085418"></a>

## FTypeInfoColumn::SupportsSorting

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 47 · prototype

```
bool FTypeInfoColumn::SupportsSorting() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085404)

<a id="sym-1085419"></a>

## FTypeInfoColumn::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 49 · prototype

```
void FTypeInfoColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085405)

<a id="sym-1085420"></a>

## FTypeInfoColumn::GetTextForItem

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 54 · prototype

```
FText FTypeInfoColumn::GetTextForItem(const TWeakPtr<ISceneOutlinerTreeItem> TreeItem) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085407)

<a id="sym-1085421"></a>

## FTypeInfoColumn::ConstructClassHyperlink

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 58 · prototype

```
TSharedPtr<SWidget> FTypeInfoColumn::ConstructClassHyperlink(ISceneOutlinerTreeItem & TreeItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085402)

<a id="sym-1085422"></a>

## FTypeInfoColumn::GetColumnDataVisibility

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 60 · prototype

```
EVisibility FTypeInfoColumn::GetColumnDataVisibility(bool bIsClassHyperlink) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085406)

<a id="sym-1085423"></a>

## FTypeInfoColumn::MakeComboText

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 62 · prototype

```
FText FTypeInfoColumn::MakeComboText() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085409)

<a id="sym-1085424"></a>

## FTypeInfoColumn::MakeComboToolTipText

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 64 · prototype

```
FText FTypeInfoColumn::MakeComboToolTipText() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085410)

<a id="sym-1085425"></a>

## FTypeInfoColumn::GetSelectedMode

Source/Editor/SceneOutliner/Private/SceneOutlinerActorInfoColumn.h, строка 66 · prototype

```
FText FTypeInfoColumn::GetSelectedMode() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085408)

<a id="sym-1085426"></a>

## UOutlinerConfig::Initialize

Source/Editor/SceneOutliner/Private/SceneOutlinerConfig.cpp, строка 9 · function

```
void UOutlinerConfig::Initialize()
```

AST · строки 9–16

```
11 Если (!Instance)
13   Записывает в Instance значение NewObject<UOutlinerConfig>()
14   Вызывает Instance->AddToRoot()
```

<a id="sym-1085427"></a>

## UOutlinerConfig::Initialize

Source/Editor/SceneOutliner/Private/SceneOutlinerConfig.h, строка 40 · prototype

```
void UOutlinerConfig::Initialize()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085426)

<a id="sym-1085428"></a>

## UOutlinerConfig::Get

Source/Editor/SceneOutliner/Private/SceneOutlinerConfig.h, строка 41 · function

```
UOutlinerConfig * UOutlinerConfig::Get()
```

AST · строки 41–41

```
41 Возвращает Instance
```

<a id="sym-1085429"></a>

## FSceneOutlinerDragDropOp::FSceneOutlinerDragDropOp

Source/Editor/SceneOutliner/Private/SceneOutlinerDragDrop.cpp, строка 19 · function

```
FSceneOutlinerDragDropOp::FSceneOutlinerDragDropOp()
```

AST · строки 19–24

```
20 Инициализирует — : OverrideText() , OverrideIcon(nullptr)
22 Пустое тело функции.
```

<a id="sym-1085430"></a>

## FSceneOutlinerDragDropOp::GetOverrideVisibility

Source/Editor/SceneOutliner/Private/SceneOutlinerDragDrop.cpp, строка 26 · function

```
EVisibility FSceneOutlinerDragDropOp::GetOverrideVisibility() const
```

AST · строки 26–29

```
28 Возвращает OverrideText.IsEmpty() && OverrideIcon == nullptr ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1085431"></a>

## FSceneOutlinerDragDropOp::GetDefaultVisibility

Source/Editor/SceneOutliner/Private/SceneOutlinerDragDrop.cpp, строка 31 · function

```
EVisibility FSceneOutlinerDragDropOp::GetDefaultVisibility() const
```

AST · строки 31–34

```
33 Возвращает OverrideText.IsEmpty() && OverrideIcon == nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1085432"></a>

## FSceneOutlinerDragDropOp::GetDefaultDecorator

Source/Editor/SceneOutliner/Private/SceneOutlinerDragDrop.cpp, строка 36 · function

```
TSharedPtr<SWidget> FSceneOutlinerDragDropOp::GetDefaultDecorator() const
```

AST · строки 36–78

```
38 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
40 Операция — VerticalBox->AddSlot() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Graph.ConnectorFeedback.Border")) .Visibility(this, &FSceneOutlinerDragDropOp::GetOverrideVisibility) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 0.0f, 3.0f, 0.0f ) [ SNew( SImage ) .Image( this, &FSceneOutlinerDragDropOp::GetOverrideIcon ) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Center ) [ SNew(STextBlock) .Text( this, &FSceneOutlinerDragDropOp::GetOverrideText ) ] ] ]
67 Перебор — for (auto& SubOp : SubOps)
69   Объявляет — auto Content = SubOp->GetDefaultDecorator();
70   Если (Content.IsValid())
72     Вызывает Content->SetVisibility(TAttribute<EVisibility>(this, &FSceneOutlinerDragDropOp::GetDefaultVisibility))
73     Операция — VerticalBox->AddSlot()[Content.ToSharedRef()]
77 Возвращает VerticalBox
```

<a id="sym-1085433"></a>

## SSceneOutlinerFilterBar::Construct

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 10 · function

```
void SSceneOutlinerFilterBar::Construct(const FArguments & InArgs)
```

AST · строки 10–39

```
12 Записывает в bUseSharedSettings значение InArgs._UseSharedSettings
13 Записывает в this->CategoryToExpand значение InArgs._CategoryToExpand
15 Объявляет — SFilterBar<SceneOutliner::FilterBarType>::FArguments Args;
16 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
17 Записывает в Args._CustomFilters значение InArgs._CustomFilters
18 Записывает в Args._UseDefaultAssetFilters значение false
19 Записывает в Args._CustomClassFilters значение InArgs._CustomClassFilters
20 Записывает в Args._CreateTextFilter значение InArgs._CreateTextFilter
21 Записывает в Args._FilterSearchBox значение InArgs._FilterSearchBox
22 Записывает в Args._FilterBarIdentifier значение InArgs._FilterBarIdentifier
23 Записывает в Args._OnCompareItemWithClassNames значение InArgs._OnCompareItemWithClassNames
24 Записывает в Args._OnConvertItemToAssetData значение InArgs._OnConvertItemToAssetData
25 Записывает в Args._FilterPillStyle значение EFilterPillStyle::Basic
27 Вызывает SFilterBar<SceneOutliner::FilterBarType>::Construct(Args)
32 Если (bUseSharedSettings)
34   Вызывает UFilterBarConfig::Get()->FilterBars.FindOrAdd(SharedIdentifier)
37   Вызывает CustomTextFilterEvent.AddSP(this, &SSceneOutlinerFilterBar::OnExternalCustomTextFilterCreated)
```

<a id="sym-1085434"></a>

## SSceneOutlinerFilterBar::SaveSettings

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 41 · function

```
void SSceneOutlinerFilterBar::SaveSettings()
```

AST · строки 41–109

```
44 Если (!bUseSharedSettings)
46   Вызывает SAssetFilterBar<SceneOutliner::FilterBarType>::SaveSettings()
47   Завершает вызов без значения
50 Если (FilterBarIdentifier.IsNone())
52   Вызывает UE_LOGF(LogSlate, Error, "SSceneOutlinerFilterBar Requires that you specify a FilterBarIdentifier to save settings")
53   Завершает вызов без значения
57 Объявляет — FFilterBarSettings* InstanceSettings = &UFilterBarConfig::Get()->FilterBars.FindOrAdd(FilterBarIdentifier);
58 Объявляет — FFilterBarSettings* SharedSettings = &UFilterBarConfig::Get()->FilterBars.FindOrAdd(SharedIdentifier);
61 Вызывает InstanceSettings->Empty()
62 Вызывает SharedSettings->Empty()
65 Вызывает SaveFilters(InstanceSettings)
73 Перебор — for (const TSharedRef<ICustomTextFilter<SceneOutliner::FilterBarType>>& CustomTextFilter : this->CustomTextFilters)
76   Объявляет — TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> CustomFilter = CustomTextFilter->GetFilter().ToSharedRef();
79   Объявляет — bool bIsChecked = IsFrontendFilterInUse(CustomFilter);
82   Объявляет — bool bIsActive = IsFilterActive(CustomFilter);
85   Объявляет — FCustomTextFilterData FilterData = CustomTextFilter->CreateCustomTextFilterData();
88   Объявляет — FCustomTextFilterState SharedFilterState;
89   Записывает в SharedFilterState.FilterData значение FilterData
90   Вызывает SharedSettings->CustomTextFilters.Add(SharedFilterState)
92   Если (bIsChecked)
95     Объявляет — FCustomTextFilterData InstanceFilterData;
96     Записывает в InstanceFilterData.FilterLabel значение FilterData.FilterLabel
99     Объявляет — FCustomTextFilterState InstanceFilterState;
100     Записывает в InstanceFilterState.bIsChecked значение bIsChecked
101     Записывает в InstanceFilterState.bIsActive значение bIsActive
102     Записывает в InstanceFilterState.FilterData значение InstanceFilterData
104     Вызывает InstanceSettings->CustomTextFilters.Add(InstanceFilterState)
108 Вызывает SaveConfig()
```

<a id="sym-1085435"></a>

## SSceneOutlinerFilterBar::LoadSettings

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 111 · function

```
void SSceneOutlinerFilterBar::LoadSettings()
```

AST · строки 111–146

```
114 Если (!bUseSharedSettings)
116   Вызывает SAssetFilterBar<SceneOutliner::FilterBarType>::LoadSettings()
117   Завершает вызов без значения
120 Если (FilterBarIdentifier.IsNone())
122   Вызывает UE_LOGF(LogSlate, Error, "SSceneOutlinerFilterBar Requires that you specify a FilterBarIdentifier to load settings")
123   Завершает вызов без значения
127 Объявляет — const FFilterBarSettings* InstanceSettings = UFilterBarConfig::Get()->FilterBars.Find(FilterBarIdentifier);
128 Объявляет — const FFilterBarSettings* SharedSettings = UFilterBarConfig::Get()->FilterBars.Find(SharedIdentifier);
131 Вызывает LoadFilters(InstanceSettings)
134 Вызывает LoadCustomTextFilters(SharedSettings)
137 Перебор — for(const FCustomTextFilterState& FilterState : InstanceSettings->CustomTextFilters)
139   Если (!RestoreCustomTextFilterState(FilterState))
141     Вызывает UE_LOGF(LogSlate, Warning, "SSceneOutlinerFilterBar was unable to load the following custom text filter: %ls", *FilterState.FilterData.FilterLabel.ToString())
145 Вызывает this->OnFilterChanged.ExecuteIfBound()
```

<a id="sym-1085436"></a>

## SSceneOutlinerFilterBar::AddTypeFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 148 · function

```
void SSceneOutlinerFilterBar::AddTypeFilter(const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> & InFilter,TArrayView<const TSharedPtr<FFilterCategory>> InAdditionalCategories)
```

AST · строки 148–161

```
151 Объявляет — TArray<TSharedPtr<FFilterCategory>>& Categories = TypeFilters.FindOrAdd(InFilter.ToSharedPtr());
152 Если (!InAdditionalCategories.IsEmpty())
154   Перебор — for (const TSharedPtr<FFilterCategory>& Category : InAdditionalCategories)
156     Вызывает Categories.AddUnique(Category)
160 Вызывает AddFilter(InFilter)
```

<a id="sym-1085437"></a>

## SSceneOutlinerFilterBar::CreateTypeFiltersMenuSection

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 163 · function

```
void SSceneOutlinerFilterBar::CreateTypeFiltersMenuSection(UToolMenu * InMenu,TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>> InFilters)
```

AST · строки 163–185

```
166 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
167 Перебор — for (const TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>& Filter : InFilters)
169   Если (!Filter.IsValid())
171     Переходит к следующей итерации — continue;
173   Объявляет — const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> FilterRef = Filter.ToSharedRef();
174   Вызывает Section.AddMenuEntry( NAME_None, Filter->GetDisplayName(), Filter->GetToolTipText(), FSlateIcon(FAppStyle::GetAppStyleSetName(), Filter->GetIconName()), FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::FrontendFilterClicked, FilterRef), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SSceneOutlinerFilterBar::IsFrontendFilterInUse, FilterRef)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1085438"></a>

## SSceneOutlinerFilterBar::TypeFilterCategoryClicked

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 187 · function

```
void SSceneOutlinerFilterBar::TypeFilterCategoryClicked(TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>> InFilters)
```

AST · строки 187–203

```
190 Объявляет — const bool bFullCategoryInUse = IsTypeFilterCategoryChecked(InFilters) != ECheckBoxState::Unchecked;
191 Перебор — for (const TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>& Filter : InFilters)
193   Если (!Filter.IsValid())
195     Переходит к следующей итерации — continue;
197   Объявляет — const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> FilterRef = Filter.ToSharedRef();
198   Если (bFullCategoryInUse || !IsFrontendFilterInUse(FilterRef))
200     Вызывает FrontendFilterClicked(FilterRef)
```

<a id="sym-1085439"></a>

## SSceneOutlinerFilterBar::IsTypeFilterCategoryChecked

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 205 · function

```
ECheckBoxState SSceneOutlinerFilterBar::IsTypeFilterCategoryChecked(TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>> InFilters) const
```

AST · строки 205–236

```
208 Объявляет — bool bIsAnyActionInUse = false, bIsAnyActionNotInUse = false;
209 Перебор — for (const TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>& Filter : InFilters)
211   Если (!Filter.IsValid())
213     Переходит к следующей итерации — continue;
216   Если (IsFrontendFilterInUse(Filter.ToSharedRef()))
218     Записывает в bIsAnyActionInUse значение true
220   Иначе
222     Записывает в bIsAnyActionNotInUse значение true
225   Если (bIsAnyActionInUse && bIsAnyActionNotInUse)
227     Возвращает ECheckBoxState::Undetermined
231 Если (bIsAnyActionInUse)
233   Возвращает ECheckBoxState::Checked
235 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1085440"></a>

## SSceneOutlinerFilterBar::PopulateAddFilterMenu

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 238 · function

```
void SSceneOutlinerFilterBar::PopulateAddFilterMenu(UToolMenu * Menu,TSharedPtr<FFilterCategory> MenuExpansion,FOnFilterAssetType OnFilterAssetType)
```

AST · строки 238–385

```
240 Объявляет — using namespace UE::Editor::Widgets;
244 Объявляет — TMap<TSharedPtr<FFilterCategory>, FTypeFilterCategoryEntry> TypeFilterMap;
245 Вызывает PopulateTypeFilterMap(OnFilterAssetType, TypeFilterMap)
247 Вызывает PopulateCommonFilterSections(Menu)
249 Объявляет — auto BuildClassFilterDataEntry = [this](FToolMenuSection& Section, const TSharedPtr<FFilterCategory>& Category, const TArray<TSharedPtr<FCustomClassFilterData>>& Classes) { Section.AddSubMenu( FName(FText::AsCultureInvariant(Category->Title).ToString()), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateFiltersMenuCategory, Classes), FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::FilterByTypeCategory, Category, Classes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsTypeCategoryChecked, Category, Classes)), EUserInterfaceActionType::ToggleButton); };
264 Объявляет — auto BuildBaseFilterEntry = [this](FToolMenuSection& Section, const TSharedPtr<FFilterCategory>& Category) { Section.AddSubMenu( FName(FText::AsCultureInvariant(Category->Title).ToString()), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateOtherFiltersMenuCategory, Category), FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::FrontendFilterCategoryClicked, Category), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsFrontendFilterCategoryChecked, Category)), EUserInterfaceActionType::ToggleButton); };
279 Объявляет — auto BuildBaseFilterClassEntry = [this](FToolMenuSection& Section, const TSharedPtr<FFilterCategory>& Category, const TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>>& InFilters) { Section.AddSubMenu( FName(FText::AsCultureInvariant(Category->Title).ToString()), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateTypeFiltersMenuSection, InFilters), FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::TypeFilterCategoryClicked, InFilters), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsTypeFilterCategoryChecked, InFilters)), EUserInterfaceActionType::ToggleButton); };
295 Объявляет — TArray<TSharedPtr<FFilterCategory>> OtherCategories = AllFilterCategories;
298 Если (MenuExpansion)
300   Если (FTypeFilterCategoryEntry* ExpandedEntry = TypeFilterMap.Find(MenuExpansion))
302     Объявляет — FToolMenuSection& Section = Menu->AddSection(ExpandedEntry->SectionExtensionHook, ExpandedEntry->SectionHeading);
303     Объявляет — FUIAction EntryAction;
304     Объявляет — FNewToolMenuDelegate NewMenuDelegate;
305     Если (!ExpandedEntry->Classes.IsEmpty())
307       Записывает в EntryAction значение FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::FilterByTypeCategory, MenuExpansion, ExpandedEntry->Classes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsTypeCategoryChecked, MenuExpansion, ExpandedEntry->Classes))
311       Записывает в NewMenuDelegate значение FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateFiltersMenuCategory, ExpandedEntry->Classes)
313     Иначе
313       Если (!ExpandedEntry->Filters.IsEmpty())
315         Записывает в EntryAction значение FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::TypeFilterCategoryClicked, ExpandedEntry->Filters), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsTypeFilterCategoryChecked, ExpandedEntry->Filters))
319         Записывает в NewMenuDelegate значение FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateTypeFiltersMenuSection, ExpandedEntry->Filters)
321       Иначе
323         Записывает в EntryAction значение FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::FrontendFilterCategoryClicked, MenuExpansion), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsFrontendFilterCategoryChecked, MenuExpansion))
327         Записывает в NewMenuDelegate значение FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateOtherFiltersMenuCategory, MenuExpansion)
330     Вызывает Section.AddMenuEntry( FName(FText::AsCultureInvariant(ExpandedEntry->SectionHeading).ToString()), ExpandedEntry->SectionHeading, MenuExpansion->Tooltip, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.Basic"), EntryAction, EUserInterfaceActionType::ToggleButton)
338     Вызывает Section.AddSeparator("ExpandedCategorySeparator")
340     Вызывает NewMenuDelegate.Execute(Menu)
342     Вызывает TypeFilterMap.Remove(MenuExpansion)
343     Вызывает OtherCategories.Remove(MenuExpansion)
348 Вызывает TypeFilterMap.KeySort([](const TSharedPtr<FFilterCategory>& A, const TSharedPtr<FFilterCategory>& B) { return A->Title.CompareTo(B->Title) < 0; })
352 Перебор — for (TPair<TSharedPtr<FFilterCategory>, FTypeFilterCategoryEntry>& Pair : TypeFilterMap)
354   Вызывает Pair.Value.Classes.Sort([](const TSharedPtr<FCustomClassFilterData>& A, const TSharedPtr<FCustomClassFilterData>& B) { return A->GetName().CompareTo(B->GetName()) < 0; })
359 Объявляет — FToolMenuSection& TypeSection = Menu->AddSection("AssetFilterBarFilterAdvancedAsset", LOCTEXT("TypeFiltersHeading", "Type Filters"));
360 Перебор — for (const TPair<TSharedPtr<FFilterCategory>, FTypeFilterCategoryEntry>& Pair : TypeFilterMap)
362   Если (!Pair.Value.Classes.IsEmpty())
364     Вызывает BuildClassFilterDataEntry(TypeSection, Pair.Key, Pair.Value.Classes)
366   Иначе
366     Если (!Pair.Value.Filters.IsEmpty())
368       Вызывает BuildBaseFilterClassEntry(TypeSection, Pair.Key, Pair.Value.Filters)
371   Вызывает OtherCategories.Remove(Pair.Key)
374 Если (!OtherCategories.IsEmpty())
376   Объявляет — FToolMenuSection& OtherSection = Menu->AddSection( "BasicFilterBarFiltersMenu", LOCTEXT("OtherFiltersHeading", "Other Filters"));
380   Перебор — for (const TSharedPtr<FFilterCategory>& Category : OtherCategories)
382     Вызывает BuildBaseFilterEntry(OtherSection, Category)
```

<a id="sym-1085441"></a>

## SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400102

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 251 · function

```
SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400102(FToolMenuSection& Section, const TSharedPtr<FFilterCategory>& Category, const TArray<TSharedPtr<FCustomClassFilterData>>& Classes)
```

Лямбда AST · строки 251–262

```
249 Захват лямбды — [this]
252 Вызывает Section.AddSubMenu( FName(FText::AsCultureInvariant(Category->Title).ToString()), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateFiltersMenuCategory, Classes), FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::FilterByTypeCategory, Category, Classes), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsTypeCategoryChecked, Category, Classes)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1085442"></a>

## SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400202

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 265 · function

```
SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400202(FToolMenuSection& Section, const TSharedPtr<FFilterCategory>& Category)
```

Лямбда AST · строки 265–276

```
264 Захват лямбды — [this]
266 Вызывает Section.AddSubMenu( FName(FText::AsCultureInvariant(Category->Title).ToString()), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateOtherFiltersMenuCategory, Category), FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::FrontendFilterCategoryClicked, Category), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsFrontendFilterCategoryChecked, Category)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1085443"></a>

## SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400302

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 281 · function

```
SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400302(FToolMenuSection& Section, const TSharedPtr<FFilterCategory>& Category, const TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>>& InFilters)
```

Лямбда AST · строки 281–292

```
279 Захват лямбды — [this]
282 Вызывает Section.AddSubMenu( FName(FText::AsCultureInvariant(Category->Title).ToString()), Category->Title, Category->Tooltip, FNewToolMenuDelegate::CreateSP(this, &SSceneOutlinerFilterBar::CreateTypeFiltersMenuSection, InFilters), FUIAction( FExecuteAction::CreateSP(this, &SSceneOutlinerFilterBar::TypeFilterCategoryClicked, InFilters), FCanExecuteAction(), FGetActionCheckState::CreateSP(this, &SSceneOutlinerFilterBar::IsTypeFilterCategoryChecked, InFilters)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-1085444"></a>

## SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400402

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 348 · function

```
SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400402(const TSharedPtr<FFilterCategory>& A, const TSharedPtr<FFilterCategory>& B)
```

Лямбда AST · строки 348–350

```
348 Захват лямбды — []
349 Возвращает A->Title.CompareTo(B->Title) < 0
```

<a id="sym-1085445"></a>

## SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400502

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 354 · function

```
SSceneOutlinerFilterBar::PopulateAddFilterMenu::__anon125b98400502(const TSharedPtr<FCustomClassFilterData>& A, const TSharedPtr<FCustomClassFilterData>& B)
```

Лямбда AST · строки 354–356

```
354 Захват лямбды — []
355 Возвращает A->GetName().CompareTo(B->GetName()) < 0
```

<a id="sym-1085446"></a>

## SSceneOutlinerFilterBar::PopulateTypeFilterMap

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 387 · function

```
void SSceneOutlinerFilterBar::PopulateTypeFilterMap(const FOnFilterAssetType & OnFilterAssetType,TMap<TSharedPtr<FFilterCategory>,FTypeFilterCategoryEntry> & TypeFilterMap)
```

AST · строки 387–426

```
390 Объявляет — TMap<TSharedPtr<FFilterCategory>, UE::Editor::Widgets::FFilterCategoryMenu> ClassMap = UE::Editor::Widgets::BuildCategoryToMenuMap(AssetFilterCategories, CustomClassFilters, OnFilterAssetType);
392 Перебор — for (TPair<TSharedPtr<FFilterCategory>, UE::Editor::Widgets::FFilterCategoryMenu>& Pair : ClassMap)
394   Объявляет — FTypeFilterCategoryEntry& Entry = TypeFilterMap.FindOrAdd(Pair.Key);
395   Записывает в Entry.SectionExtensionHook значение Pair.Value.SectionExtensionHook
396   Записывает в Entry.SectionHeading значение Pair.Value.SectionHeading
397   Записывает в Entry.Classes значение MoveTemp(Pair.Value.Classes)
402 Перебор — for (TPair<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>, TArray<TSharedPtr<FFilterCategory>>>& TypeFilter : TypeFilters)
404   Объявляет — TArray<TSharedPtr<FFilterCategory>> AllCategories;
405   Если (TSharedPtr<FFilterCategory> PrimaryCategory = TypeFilter.Key->GetCategory())
407     Вызывает AllCategories.Add(PrimaryCategory)
410   Перебор — for (const TSharedPtr<FFilterCategory>& Category : TypeFilter.Value)
412     Вызывает AllCategories.AddUnique(Category)
415   Перебор — for (const TSharedPtr<FFilterCategory>& Category : AllCategories)
417     Объявляет — FTypeFilterCategoryEntry& Entry = TypeFilterMap.FindOrAdd(Category);
418     Если (Entry.SectionHeading.IsEmpty())
420       Записывает в Entry.SectionHeading значение FText::Format(LOCTEXT("ExpandedCategoryHeading", "{0} Filters"), Category->Title)
421       Записывает в Entry.SectionExtensionHook значение FName(FText::AsCultureInvariant(Entry.SectionHeading).ToString())
423     Вызывает Entry.Filters.AddUnique(TypeFilter.Key)
```

<a id="sym-1085447"></a>

## SSceneOutlinerFilterBar::CreateAssetFilterBarContext

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 428 · function

```
UAssetFilterBarContext * SSceneOutlinerFilterBar::CreateAssetFilterBarContext()
```

AST · строки 428–442

```
430 Объявляет — UAssetFilterBarContext* AssetFilterBarContext = SFilterBar<const ISceneOutlinerTreeItem&>::CreateAssetFilterBarContext();
431 Записывает в AssetFilterBarContext->MenuExpansion значение CategoryToExpand
436 Если (!TypeFilters.IsEmpty() || CategoryToExpand.IsValid())
438   Записывает в AssetFilterBarContext->PopulateFilterMenu значение FOnPopulateAddAssetFilterMenu::CreateSP(this, &SSceneOutlinerFilterBar::PopulateAddFilterMenu)
441 Возвращает AssetFilterBarContext
```

<a id="sym-1085448"></a>

## SSceneOutlinerFilterBar::OnCreateCustomTextFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 444 · function

```
void SSceneOutlinerFilterBar::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

AST · строки 444–455

```
446 Вызывает SAssetFilterBar<SceneOutliner::FilterBarType>::OnCreateCustomTextFilter(InFilterData, bApplyFilter)
449 Если (bUseSharedSettings)
452   Вызывает SaveSettings()
453   Вызывает CustomTextFilterEvent.Broadcast(AsShared())
```

<a id="sym-1085449"></a>

## SSceneOutlinerFilterBar::OnModifyCustomTextFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 457 · function

```
void SSceneOutlinerFilterBar::OnModifyCustomTextFilter(const FCustomTextFilterData & InFilterData,TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> InFilter)
```

AST · строки 457–468

```
459 Вызывает SAssetFilterBar<SceneOutliner::FilterBarType>::OnModifyCustomTextFilter(InFilterData, InFilter)
462 Если (bUseSharedSettings)
465   Вызывает SaveSettings()
466   Вызывает CustomTextFilterEvent.Broadcast(AsShared())
```

<a id="sym-1085450"></a>

## SSceneOutlinerFilterBar::OnDeleteCustomTextFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 470 · function

```
void SSceneOutlinerFilterBar::OnDeleteCustomTextFilter(const TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> InFilter)
```

AST · строки 470–481

```
472 Вызывает SAssetFilterBar<SceneOutliner::FilterBarType>::OnDeleteCustomTextFilter(InFilter)
475 Если (bUseSharedSettings)
478   Вызывает SaveSettings()
479   Вызывает CustomTextFilterEvent.Broadcast(AsShared())
```

<a id="sym-1085451"></a>

## SSceneOutlinerFilterBar::LoadCustomTextFilters

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 483 · function

```
void SSceneOutlinerFilterBar::LoadCustomTextFilters(const FFilterBarSettings * FilterBarConfig)
```

AST · строки 483–502

```
485 Вызывает CustomTextFilters.Empty()
488 Перебор — for(const FCustomTextFilterState& FilterState : FilterBarConfig->CustomTextFilters)
491   Объявляет — TSharedRef<ICustomTextFilter<SceneOutliner::FilterBarType>> NewTextFilter = this->CreateTextFilter.Execute().ToSharedRef();
494   Объявляет — TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> NewFilter = NewTextFilter->GetFilter().ToSharedRef();
497   Вызывает NewTextFilter->SetFromCustomTextFilterData(FilterState.FilterData)
500   Вызывает CustomTextFilters.Add(NewTextFilter)
```

<a id="sym-1085452"></a>

## SSceneOutlinerFilterBar::RestoreCustomTextFilterState

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 505 · function

```
bool SSceneOutlinerFilterBar::RestoreCustomTextFilterState(const FCustomTextFilterState & InFilterState)
```

AST · строки 505–530

```
508 Объявляет — TSharedRef< ICustomTextFilter<SceneOutliner::FilterBarType> >* Filter = CustomTextFilters.FindByPredicate([&InFilterState](const TSharedRef< ICustomTextFilter<SceneOutliner::FilterBarType> >& Element) { return Element->CreateCustomTextFilterData().FilterLabel.EqualTo(InFilterState.FilterData.FilterLabel); });
514 Если (!Filter)
516   Возвращает false
520 Объявляет — TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> ActualFilter = Filter->Get().GetFilter().ToSharedRef();
523 Объявляет — TSharedRef<SFilter> AddedFilter = this->AddFilterToBar(ActualFilter);
526 Вызывает AddedFilter->SetEnabled(InFilterState.bIsActive, false)
527 Вызывает this->SetFrontendFilterActive(ActualFilter, InFilterState.bIsActive)
529 Возвращает true
```

<a id="sym-1085453"></a>

## SSceneOutlinerFilterBar::RestoreCustomTextFilterState::__anon125b98400602

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 510 · function

```
SSceneOutlinerFilterBar::RestoreCustomTextFilterState::__anon125b98400602(const TSharedRef< ICustomTextFilter<SceneOutliner::FilterBarType> >& Element)
```

Лямбда AST · строки 510–512

```
509 Захват лямбды — [&InFilterState]
511 Возвращает Element->CreateCustomTextFilterData().FilterLabel.EqualTo(InFilterState.FilterData.FilterLabel)
```

<a id="sym-1085454"></a>

## SSceneOutlinerFilterBar::OnExternalCustomTextFilterCreated

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.cpp, строка 532 · function

```
void SSceneOutlinerFilterBar::OnExternalCustomTextFilterCreated(TSharedPtr<SWidget> BroadcastingFilterBar)
```

AST · строки 532–587

```
535 Если (!bUseSharedSettings || BroadcastingFilterBar == AsShared())
537   Завершает вызов без значения
545 Объявляет — TArray<FCustomTextFilterState> CurrentCustomTextFilterStates;
547 Перебор — for (const TSharedRef<ICustomTextFilter<SceneOutliner::FilterBarType>>& CustomTextFilter : this->CustomTextFilters)
550   Объявляет — TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> CustomFilter = CustomTextFilter->GetFilter().ToSharedRef();
553   Объявляет — bool bIsChecked = IsFrontendFilterInUse(CustomFilter);
556   Объявляет — bool bIsActive = IsFilterActive(CustomFilter);
559   Если (bIsChecked)
564     Вызывает SBasicFilterBar<SceneOutliner::FilterBarType>::RemoveFilter(CustomFilter, false)
566     Объявляет — FCustomTextFilterState FilterState;
567     Записывает в FilterState.FilterData значение CustomTextFilter->CreateCustomTextFilterData()
568     Записывает в FilterState.bIsChecked значение bIsChecked
569     Записывает в FilterState.bIsActive значение bIsActive
571     Вызывает CurrentCustomTextFilterStates.Add(FilterState)
576 Объявляет — FFilterBarSettings* SharedSettings = &UFilterBarConfig::Get()->FilterBars.FindOrAdd(SharedIdentifier);
577 Вызывает LoadCustomTextFilters(SharedSettings)
580 Перебор — for(const FCustomTextFilterState& SavedFilterState : CurrentCustomTextFilterStates)
582   Вызывает RestoreCustomTextFilterState(SavedFilterState)
586 Вызывает SaveSettings()
```

<a id="sym-1085455"></a>

## SSceneOutlinerFilterBar::DECLARE_EVENT_OneParam

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 16 · prototype

```
SSceneOutlinerFilterBar::DECLARE_EVENT_OneParam(SSceneOutlinerFilterBar,FCustomTextFilterEvent,TSharedPtr<SWidget>)
```

Явное объявление · строки 16–16

```
Объявляет событие. Аргументы объявления — (SSceneOutlinerFilterBar,FCustomTextFilterEvent,TSharedPtr<SWidget>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1085456"></a>

## SSceneOutlinerFilterBar::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 22 · function

```
SSceneOutlinerFilterBar::SLATE_BEGIN_ARGS(SSceneOutlinerFilterBar)
```

AST · строки 22–27

```
23 Инициализирует — : _FilterBarIdentifier(NAME_None) , _UseDefaultAssetFilters(true)
25 Пустое тело функции.
```

<a id="sym-1085457"></a>

## SSceneOutlinerFilterBar::SLATE_EVENT

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 30 · prototype

```
SSceneOutlinerFilterBar::SLATE_EVENT(FOnFilterChanged,OnFilterChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate for when filters have changed
```

<a id="sym-1085458"></a>

## SSceneOutlinerFilterBar::AddTypeFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 79 · prototype

```
void SSceneOutlinerFilterBar::AddTypeFilter(const TSharedRef<FFilterBase<SceneOutliner::FilterBarType>> & InFilter,TArrayView<const TSharedPtr<FFilterCategory>> InAdditionalCategories={})
```

[Разбор связанной реализации](symbols-1086.md#sym-1085436)

Комментарий исходника

```
Register a filter as a "type filter" so it appears as an entry in the "Type Filters" section of the Add Filter menu
rather than under "Other Filters". The filter will appear under its primary category (set in the Filter)
and each additional category in the "Add Filter" menu. Toggling from any category activates the same filter instance,
providing a shared state.
```

<a id="sym-1085459"></a>

## SSceneOutlinerFilterBar::PopulateAddFilterMenu

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 83 · prototype

```
void SSceneOutlinerFilterBar::PopulateAddFilterMenu(UToolMenu * Menu,TSharedPtr<FFilterCategory> MenuExpansion,FOnFilterAssetType OnFilterAssetType)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085440)

Комментарий исходника

```
Override from the AssetFilterBar to allow non-FCustomClassFilterData to populate the TypeFilter section
```

<a id="sym-1085460"></a>

## SSceneOutlinerFilterBar::SaveSettings

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 85 · prototype

```
void SSceneOutlinerFilterBar::SaveSettings()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085434)

<a id="sym-1085461"></a>

## SSceneOutlinerFilterBar::LoadSettings

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 86 · prototype

```
void SSceneOutlinerFilterBar::LoadSettings()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085435)

<a id="sym-1085462"></a>

## SSceneOutlinerFilterBar::OnCreateCustomTextFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 89 · prototype

```
void SSceneOutlinerFilterBar::OnCreateCustomTextFilter(const FCustomTextFilterData & InFilterData,bool bApplyFilter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085448)

Комментарий исходника

```
Handler for when a custom text filter is created
```

<a id="sym-1085463"></a>

## SSceneOutlinerFilterBar::OnModifyCustomTextFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 91 · prototype

```
void SSceneOutlinerFilterBar::OnModifyCustomTextFilter(const FCustomTextFilterData & InFilterData,TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> InFilter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085449)

Комментарий исходника

```
Handler for when a custom text filter is modified
```

<a id="sym-1085464"></a>

## SSceneOutlinerFilterBar::OnDeleteCustomTextFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 93 · prototype

```
void SSceneOutlinerFilterBar::OnDeleteCustomTextFilter(const TSharedPtr<ICustomTextFilter<SceneOutliner::FilterBarType>> InFilter)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085450)

Комментарий исходника

```
Handler for when a custom text filter is deleted
```

<a id="sym-1085465"></a>

## SSceneOutlinerFilterBar::CreateAssetFilterBarContext

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 96 · prototype

```
UAssetFilterBarContext * SSceneOutlinerFilterBar::CreateAssetFilterBarContext()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085447)

<a id="sym-1085466"></a>

## SSceneOutlinerFilterBar::OnExternalCustomTextFilterCreated

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 117 · prototype

```
void SSceneOutlinerFilterBar::OnExternalCustomTextFilterCreated(TSharedPtr<SWidget> BroadcastingFilterBar)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085454)

Комментарий исходника

```
Handler for when another Filter Bar using shared settings creates a custom text filter
```

<a id="sym-1085467"></a>

## SSceneOutlinerFilterBar::LoadCustomTextFilters

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 120 · prototype

```
void SSceneOutlinerFilterBar::LoadCustomTextFilters(const FFilterBarSettings * FilterBarConfig)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085451)

Комментарий исходника

```
Empty our list of custom text filters, and load from the given config
```

<a id="sym-1085468"></a>

## SSceneOutlinerFilterBar::RestoreCustomTextFilterState

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 125 · prototype

```
bool SSceneOutlinerFilterBar::RestoreCustomTextFilterState(const FCustomTextFilterState & InFilterState)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085452)

Комментарий исходника

```
Find the custom text filter corresponding to the specified state, and restore it's state to what is specified
 @return True if the filter was restored successfully, false if not
```

<a id="sym-1085469"></a>

## SSceneOutlinerFilterBar::PopulateTypeFilterMap

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 127 · prototype

```
void SSceneOutlinerFilterBar::PopulateTypeFilterMap(const FOnFilterAssetType & OnFilterAssetType,TMap<TSharedPtr<FFilterCategory>,FTypeFilterCategoryEntry> & TypeFilterMap)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085446)

<a id="sym-1085470"></a>

## SSceneOutlinerFilterBar::CreateTypeFiltersMenuSection

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 130 · prototype

```
void SSceneOutlinerFilterBar::CreateTypeFiltersMenuSection(UToolMenu * InMenu,TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>> InFilters)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085437)

Комментарий исходника

```
Populate a submenu section from an explicit filter list, bypassing GetCategory() matching.
```

<a id="sym-1085471"></a>

## SSceneOutlinerFilterBar::TypeFilterCategoryClicked

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 133 · prototype

```
void SSceneOutlinerFilterBar::TypeFilterCategoryClicked(TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>> InFilters)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085438)

Комментарий исходника

```
Toggle all filters in the explicit list on or off (analogous to FrontendFilterCategoryClicked).
```

<a id="sym-1085472"></a>

## SSceneOutlinerFilterBar::IsTypeFilterCategoryChecked

Source/Editor/SceneOutliner/Private/SceneOutlinerFilterBar.h, строка 136 · prototype

```
ECheckBoxState SSceneOutlinerFilterBar::IsTypeFilterCategoryChecked(TArray<TSharedPtr<FFilterBase<SceneOutliner::FilterBarType>>> InFilters) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085439)

Комментарий исходника

```
Return the tri-state check state for the category toggle button (analogous to IsFrontendFilterCategoryChecked).
```

<a id="sym-1085473"></a>

## FSceneOutlinerFilterInfo::InitFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilters.cpp, строка 11 · function

```
void FSceneOutlinerFilterInfo::InitFilter(TSharedPtr<FSceneOutlinerFilters> InFilters)
```

AST · строки 11–16

```
13 Записывает в Filters значение InFilters
15 Вызывает ApplyFilter(bActive)
```

<a id="sym-1085474"></a>

## FSceneOutlinerFilterInfo::AddMenu

Source/Editor/SceneOutliner/Private/SceneOutlinerFilters.cpp, строка 18 · function

```
void FSceneOutlinerFilterInfo::AddMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 18–32

```
20 Вызывает InMenuBuilder.AddMenuEntry( FilterTitle, FilterTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw( this, &FSceneOutlinerFilterInfo::ToggleFilterActive ), FCanExecuteAction(), FIsActionChecked::CreateRaw( this, &FSceneOutlinerFilterInfo::IsFilterActive ) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1085475"></a>

## FSceneOutlinerFilterInfo::ApplyFilter

Source/Editor/SceneOutliner/Private/SceneOutlinerFilters.cpp, строка 34 · function

```
void FSceneOutlinerFilterInfo::ApplyFilter(bool bInActive)
```

AST · строки 34–49

```
36 Если ( !Filter.IsValid() )
38   Записывает в Filter значение Factory.Execute()
41 Если ( bInActive )
43   Вызывает Filters.Pin()->Add( Filter )
45 Иначе
47   Вызывает Filters.Pin()->Remove( Filter )
```

<a id="sym-1085476"></a>

## FSceneOutlinerFilterInfo::ToggleFilterActive

Source/Editor/SceneOutliner/Private/SceneOutlinerFilters.cpp, строка 51 · function

```
void FSceneOutlinerFilterInfo::ToggleFilterActive()
```

AST · строки 51–58

```
53 Записывает в bActive значение !bActive
55 Вызывает ApplyFilter(bActive)
57 Вызывает OnToggleEvent.Broadcast(bActive)
```

<a id="sym-1085477"></a>

## FSceneOutlinerFilterInfo::IsFilterActive

Source/Editor/SceneOutliner/Private/SceneOutlinerFilters.cpp, строка 60 · function

```
bool FSceneOutlinerFilterInfo::IsFilterActive() const
```

AST · строки 60–63

```
62 Возвращает bActive
```

<a id="sym-1085478"></a>

## FSceneOutlinerVisibilityCache::RecurseChildren

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 16 · function

```
bool FSceneOutlinerVisibilityCache::RecurseChildren(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 16–38

```
18 Если (const bool* Info = VisibilityInfo.Find(&Item))
20   Возвращает *Info
22 Иначе
24   Объявляет — bool bIsVisible = false;
25   Перебор — for (const auto& ChildPtr : Item.GetChildren())
27     Объявляет — auto Child = ChildPtr.Pin();
28     Если (Child.IsValid() && GetVisibility(*Child))
30       Записывает в bIsVisible значение true
31       Выходит из ближайшего цикла или switch — break;
34   Вызывает VisibilityInfo.Add(&Item, bIsVisible)
36   Возвращает bIsVisible
```

<a id="sym-1085479"></a>

## FSceneOutlinerVisibilityCache::GetVisibility

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 40 · function

```
bool FSceneOutlinerVisibilityCache::GetVisibility(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 40–59

```
42 Если (Item.HasVisibilityInfo())
44   Если (const bool* Info = VisibilityInfo.Find(&Item))
46     Возвращает *Info
48   Иначе
50     Объявляет — const bool bIsVisible = Item.GetVisibility();
51     Вызывает VisibilityInfo.Add(&Item, bIsVisible)
52     Возвращает bIsVisible
55 Иначе
57   Возвращает RecurseChildren(Item)
```

<a id="sym-1085480"></a>

## FVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 65 · prototype

```
FVisibilityDragDropOp::DRAG_DROP_OPERATOR_TYPE(FVisibilityDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-1085481"></a>

## FVisibilityDragDropOp::GetDefaultDecorator

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 74 · function

```
TSharedPtr<SWidget> FVisibilityDragDropOp::GetDefaultDecorator() const
```

AST · строки 74–77

```
76 Возвращает SNullWidget::NullWidget
```

<a id="sym-1085482"></a>

## FVisibilityDragDropOp::New

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 80 · function

```
TSharedRef<FVisibilityDragDropOp> FVisibilityDragDropOp::New(const bool _bHidden,TUniquePtr<FScopedTransaction> & ScopedTransaction)
```

AST · строки 80–89

```
82 Объявляет — TSharedRef<FVisibilityDragDropOp> Operation = MakeShareable(new FVisibilityDragDropOp);
84 Записывает в Operation->bHidden значение _bHidden
85 Записывает в Operation->UndoTransaction значение MoveTemp(ScopedTransaction)
87 Вызывает Operation->Construct()
88 Возвращает Operation
```

<a id="sym-1085483"></a>

## SVisibilityWidget::Construct

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 96 · function

```
void SVisibilityWidget::Construct(const FArguments & InArgs,TWeakPtr<FSceneOutlinerGutter> InWeakColumn,TWeakPtr<ISceneOutliner> InWeakOutliner,TWeakPtr<ISceneOutlinerTreeItem> InWeakTreeItem,const STableRow<FSceneOutlinerTreeItemPtr> * InRow)
```

AST · строки 96–123

```
98 Записывает в WeakTreeItem значение InWeakTreeItem
99 Записывает в WeakOutliner значение InWeakOutliner
100 Записывает в WeakColumn значение InWeakColumn
102 Записывает в Row значение InRow
104 Вызывает SImage::Construct( SImage::FArguments() .IsEnabled(this, &SVisibilityWidget::IsEnabled) .ColorAndOpacity(this, &SVisibilityWidget::GetForegroundColor) .Image(this, &SVisibilityWidget::GetBrush) )
112 Объявляет — static const FName NAME_VisibleHoveredBrush = TEXT("Level.VisibleHighlightIcon16x");
113 Объявляет — static const FName NAME_VisibleNotHoveredBrush = TEXT("Level.VisibleIcon16x");
114 Объявляет — static const FName NAME_NotVisibleHoveredBrush = TEXT("Level.NotVisibleHighlightIcon16x");
115 Объявляет — static const FName NAME_NotVisibleNotHoveredBrush = TEXT("Level.NotVisibleIcon16x");
117 Записывает в VisibleHoveredBrush значение FAppStyle::Get().GetBrush(NAME_VisibleHoveredBrush)
118 Записывает в VisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(NAME_VisibleNotHoveredBrush)
120 Записывает в NotVisibleHoveredBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleHoveredBrush)
121 Записывает в NotVisibleNotHoveredBrush значение FAppStyle::Get().GetBrush(NAME_NotVisibleNotHoveredBrush)
```

<a id="sym-1085484"></a>

## SVisibilityWidget::OnDragDetected

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 125 · function

```
FReply SVisibilityWidget::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 125–135

```
127 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
129   Возвращает FReply::Handled().BeginDragDrop(FVisibilityDragDropOp::New(!IsVisible(), UndoTransaction))
131 Иначе
133   Возвращает FReply::Unhandled()
```

<a id="sym-1085485"></a>

## SVisibilityWidget::OnDragEnter

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 138 · function

```
void SVisibilityWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 138–145

```
140 Объявляет — auto VisibilityOp = DragDropEvent.GetOperationAs<FVisibilityDragDropOp>();
141 Если (VisibilityOp.IsValid())
143   Вызывает SetIsVisible(!VisibilityOp->bHidden)
```

<a id="sym-1085486"></a>

## SVisibilityWidget::HandleClick

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 147 · function

```
FReply SVisibilityWidget::HandleClick()
```

AST · строки 147–189

```
149 Если (!IsEnabled())
151   Возвращает FReply::Unhandled()
154 Объявляет — auto Outliner = WeakOutliner.Pin();
155 Объявляет — auto TreeItem = WeakTreeItem.Pin();
156 Объявляет — auto Column = WeakColumn.Pin();
158 Если (!Outliner.IsValid() || !TreeItem.IsValid() || !Column.IsValid())
160   Возвращает FReply::Unhandled()
164 Вызывает UndoTransaction.Reset(new FScopedTransaction(LOCTEXT("SetOutlinerItemVisibility", "Set Item Visibility")))
166 Объявляет — const auto& Tree = Outliner->GetTree();
168 Объявляет — const bool bVisible = !IsVisible();
171 Если (Tree.IsItemSelected(TreeItem.ToSharedRef()))
173   Перебор — for (auto& SelectedItem : Tree.GetSelectedItems())
175     Если (IsVisible(SelectedItem, Column) != bVisible)
177       Вызывает OnSetItemVisibility(*SelectedItem, bVisible)
181   Вызывает GEditor->RedrawAllViewports()
183 Иначе
185   Вызывает SetIsVisible(bVisible)
188 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1085487"></a>

## SVisibilityWidget::OnMouseButtonDoubleClick

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 191 · function

```
FReply SVisibilityWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает HandleClick()
```

<a id="sym-1085488"></a>

## SVisibilityWidget::OnMouseButtonDown

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 197 · function

```
FReply SVisibilityWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 197–205

```
199 Если (MouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
201   Возвращает FReply::Unhandled()
204 Возвращает HandleClick()
```

<a id="sym-1085489"></a>

## SVisibilityWidget::OnMouseButtonUp

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 208 · function

```
FReply SVisibilityWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 208–217

```
210 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
212   Вызывает UndoTransaction.Reset()
213   Возвращает FReply::Handled()
216 Возвращает FReply::Unhandled()
```

<a id="sym-1085490"></a>

## SVisibilityWidget::OnMouseCaptureLost

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 220 · function

```
void SVisibilityWidget::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

Передаёт управление UndoTransaction.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает UndoTransaction.Reset()
```

<a id="sym-1085491"></a>

## SVisibilityWidget::GetBrush

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 226 · function

```
const FSlateBrush * SVisibilityWidget::GetBrush() const
```

AST · строки 226–236

```
228 Если (IsVisible())
230   Возвращает IsHovered() ? VisibleHoveredBrush : VisibleNotHoveredBrush
232 Иначе
234   Возвращает IsHovered() ? NotVisibleHoveredBrush : NotVisibleNotHoveredBrush
```

<a id="sym-1085492"></a>

## SVisibilityWidget::GetForegroundColor

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 238 · function

```
FSlateColor SVisibilityWidget::GetForegroundColor() const
```

AST · строки 238–257

```
241 Объявляет — auto Outliner = WeakOutliner.Pin();
242 Объявляет — auto TreeItem = WeakTreeItem.Pin();
244 Объявляет — const bool bIsSelected = Outliner->GetTree().IsItemSelected(TreeItem.ToSharedRef());
247 Если (IsVisible() && !Row->IsHovered() && !bIsSelected)
249   Возвращает FLinearColor::Transparent
251 Иначе
251   Если (IsHovered() && !bIsSelected)
253     Возвращает FAppStyle::Get().GetSlateColor("Colors.ForegroundHover")
256 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1085493"></a>

## SVisibilityWidget::IsVisible

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 260 · function

```
bool SVisibilityWidget::IsVisible(const FSceneOutlinerTreeItemPtr & Item,const TSharedPtr<FSceneOutlinerGutter> & Column)
```

AST · строки 260–263

```
262 Возвращает Column.IsValid() && Item.IsValid() ? Column->IsItemVisible(*Item) : false
```

<a id="sym-1085494"></a>

## SVisibilityWidget::IsVisible

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 266 · function

```
bool SVisibilityWidget::IsVisible() const
```

AST · строки 266–269

```
268 Возвращает SVisibilityWidget::IsVisible(WeakTreeItem.Pin(), WeakColumn.Pin())
```

<a id="sym-1085495"></a>

## SVisibilityWidget::SetIsVisible

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 272 · function

```
void SVisibilityWidget::SetIsVisible(const bool bVisible)
```

AST · строки 272–285

```
274 Объявляет — TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakTreeItem.Pin();
275 Объявляет — TSharedPtr<ISceneOutliner> Outliner = WeakOutliner.Pin();
277 Если (TreeItem.IsValid() && Outliner.IsValid() && IsVisible() != bVisible)
279   Вызывает OnSetItemVisibility(*TreeItem, bVisible)
281   Вызывает Outliner->Refresh()
283   Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1085496"></a>

## SVisibilityWidget::OnSetItemVisibility

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 287 · function

```
void SVisibilityWidget::OnSetItemVisibility(ISceneOutlinerTreeItem & Item,const bool bNewVisibility)
```

AST · строки 287–303

```
290 Вызывает Item.OnVisibilityChanged(bNewVisibility)
292 Если (ShouldPropagateVisibilityChangeOnChildren())
294   Перебор — for (auto& ChildPtr : Item.GetChildren())
296     Объявляет — auto Child = ChildPtr.Pin();
297     Если (Child.IsValid())
299       Вызывает OnSetItemVisibility(*Child, bNewVisibility)
```

<a id="sym-1085497"></a>

## FSceneOutlinerGutter::FSceneOutlinerGutter

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 305 · function

```
FSceneOutlinerGutter::FSceneOutlinerGutter(ISceneOutliner & Outliner)
```

AST · строки 305–308

```
307 Записывает в WeakOutliner значение StaticCastSharedRef<ISceneOutliner>(Outliner.AsShared())
```

<a id="sym-1085498"></a>

## FSceneOutlinerGutter::Tick

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 310 · function

```
void FSceneOutlinerGutter::Tick(double InCurrentTime,float InDeltaTime)
```

Передаёт управление VisibilityCache.VisibilityInfo.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает VisibilityCache.VisibilityInfo.Empty()
```

<a id="sym-1085499"></a>

## FSceneOutlinerGutter::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 315 · function

```
FName FSceneOutlinerGutter::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает GetID()
```

<a id="sym-1085500"></a>

## FSceneOutlinerGutter::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 320 · function

```
SHeaderRow::FColumn::FArguments FSceneOutlinerGutter::ConstructHeaderRowColumn()
```

AST · строки 320–335

```
322 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(GetDisplayName()) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Level.VisibleIcon16x")) ]
```

<a id="sym-1085501"></a>

## FSceneOutlinerGutter::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 337 · function

```
const TSharedRef<SWidget> FSceneOutlinerGutter::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 337–351

```
339 Если (TreeItem->ShouldShowVisibilityState())
341   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SVisibilityWidget, SharedThis(this), WeakOutliner, TreeItem, &Row) .ToolTipText(LOCTEXT("SceneOutlinerVisibilityToggleTooltip", "Toggles the visibility of this object in the level editor.")) ]
350 Возвращает SNullWidget::NullWidget
```

<a id="sym-1085502"></a>

## FSceneOutlinerGutter::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 353 · function

```
void FSceneOutlinerGutter::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 353–361

```
355 Вызывает FSceneOutlinerSortHelper<int32, bool>() /** Sort by type first */ .Primary([this](const ISceneOutlinerTreeItem& Item){ return WeakOutliner.Pin()->GetMode()->GetTypeSortPriority(Item); }, SortMode) /** Then by visibility */ .Secondary([](const ISceneOutlinerTreeItem& Item) {return FSceneOutlinerVisibilityCache().GetVisibility(Item); }, SortMode) .Sort(RootItems)
```

<a id="sym-1085503"></a>

## FSceneOutlinerGutter::SortItems::__anonfbec9a800102

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 357 · function

```
FSceneOutlinerGutter::SortItems::__anonfbec9a800102(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 357–357

```
357 Захват лямбды — [this]
357 Возвращает WeakOutliner.Pin()->GetMode()->GetTypeSortPriority(Item)
```

<a id="sym-1085504"></a>

## FSceneOutlinerGutter::SortItems::__anonfbec9a800202

Source/Editor/SceneOutliner/Private/SceneOutlinerGutter.cpp, строка 359 · function

```
FSceneOutlinerGutter::SortItems::__anonfbec9a800202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — []
359 Возвращает FSceneOutlinerVisibilityCache().GetVisibility(Item)
```

<a id="sym-1085505"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetExternalPackageName

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 38 · function

```
FString SceneOutliner::FSceneOutlinerHelpers::GetExternalPackageName(const ISceneOutlinerTreeItem & TreeItem)
```

AST · строки 38–70

```
40 Если (const FActorTreeItem* ActorItem = TreeItem.CastTo<FActorTreeItem>())
42   Если (AActor* Actor = ActorItem->Actor.Get())
44     Если (Actor->IsPackageExternal())
46       Возвращает Actor->GetExternalPackage()->GetName()
51 Иначе
51   Если (const FActorFolderTreeItem* ActorFolderItem = TreeItem.CastTo<FActorFolderTreeItem>())
53     Если (const UActorFolder* ActorFolder = ActorFolderItem->GetActorFolder())
55       Если (ActorFolder->IsPackageExternal())
57         Возвращает ActorFolder->GetExternalPackage()->GetName()
61   Иначе
61     Если (const FActorDescTreeItem* ActorDescItem = TreeItem.CastTo<FActorDescTreeItem>())
63       Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
65         Возвращает ActorDescInstance->GetActorPackage().ToString()
69 Возвращает FString()
```

<a id="sym-1085506"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetExternalPackage

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 72 · function

```
UPackage * SceneOutliner::FSceneOutlinerHelpers::GetExternalPackage(const ISceneOutlinerTreeItem & TreeItem)
```

AST · строки 72–103

```
74 Если (const FActorTreeItem* ActorItem = TreeItem.CastTo<FActorTreeItem>())
76   Если (AActor* Actor = ActorItem->Actor.Get())
78     Если (Actor->IsPackageExternal())
80       Возвращает Actor->GetExternalPackage()
84 Иначе
84   Если (const FActorFolderTreeItem* ActorFolderItem = TreeItem.CastTo<FActorFolderTreeItem>())
86     Если (const UActorFolder* ActorFolder = ActorFolderItem->GetActorFolder())
88       Если (ActorFolder->IsPackageExternal())
90         Возвращает ActorFolder->GetExternalPackage()
94   Иначе
94     Если (const FActorDescTreeItem* ActorDescItem = TreeItem.CastTo<FActorDescTreeItem>())
96       Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
98         Возвращает FindPackage(nullptr, *ActorDescInstance->GetActorPackage().ToString())
102 Возвращает nullptr
```

<a id="sym-1085507"></a>

## SceneOutliner::FSceneOutlinerHelpers::ChooseRepresentingWorld

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 105 · function

```
void SceneOutliner::FSceneOutlinerHelpers::ChooseRepresentingWorld(TWeakObjectPtr<UWorld> & OutWorld,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay,const TWeakObjectPtr<UWorld> & InUserChosenWorld)
```

AST · строки 105–167

```
109 Объявляет — TWeakObjectPtr<UWorld> RepresentingWorld = nullptr;
112 Если (InSpecifiedWorldToDisplay.IsValid())
114   Записывает в RepresentingWorld значение InSpecifiedWorldToDisplay.Get()
119 Если (!RepresentingWorld.IsValid() && InUserChosenWorld.IsValid())
121   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
123     Если (InUserChosenWorld.Get() == Context.World())
125       Записывает в RepresentingWorld значение InUserChosenWorld.Get()
126       Выходит из ближайшего цикла или switch — break;
132 Если (!RepresentingWorld.IsValid())
135   Объявляет — int32 LowestPIEInstanceSeen = MAX_int32;
136   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
138     Объявляет — UWorld* World = Context.World();
139     Если (World && Context.WorldType == EWorldType::PIE)
141       Если (World->GetNetMode() == NM_Standalone)
143         Записывает в RepresentingWorld значение World
144         Выходит из ближайшего цикла или switch — break;
146       Иначе
146         Если ((World->GetNetMode() == ENetMode(GSceneOutlinerAutoRepresentingWorldNetMode)) && (Context.PIEInstance < LowestPIEInstanceSeen))
148           Записывает в RepresentingWorld значение World
149           Записывает в LowestPIEInstanceSeen значение Context.PIEInstance
155 Если (!RepresentingWorld.IsValid() && FModuleManager::Get().IsModuleLoaded("LevelEditor"))
158   Объявляет — const TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
160   Если (const TSharedPtr<ILevelEditor> LevelEditorPin = LevelEditor.Pin())
162     Записывает в RepresentingWorld значение LevelEditorPin->GetEditorModeManager().GetWorld()
166 Записывает в OutWorld значение RepresentingWorld
```

<a id="sym-1085508"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetClassHyperlink

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 169 · function

```
TSharedPtr<SWidget> SceneOutliner::FSceneOutlinerHelpers::GetClassHyperlink(UObject * InObject)
```

AST · строки 169–204

```
171 Если (InObject)
173   Если (UClass* Class = InObject->GetClass())
176     Объявляет — const bool bIsBlueprintClass = UBlueprint::GetBlueprintFromClass(Class) != nullptr;
179     Объявляет — bool bIsGameClass = false;
180     Если (!bIsBlueprintClass)
182       Объявляет — UPackage* Package = Class->GetOutermost();
183       Объявляет — const FString ModuleName = FPackageName::GetShortName(Package->GetFName());
185       Объявляет — FModuleStatus PackageModuleStatus;
186       Если (FModuleManager::Get().QueryModule(*ModuleName, /*out*/ PackageModuleStatus))
188         Записывает в bIsGameClass значение PackageModuleStatus.bIsGameModule
192     Если (bIsBlueprintClass || bIsGameClass)
194       Объявляет — FEditorClassUtils::FSourceLinkParams SourceLinkParams;
195       Записывает в SourceLinkParams.Object значение InObject
196       Записывает в SourceLinkParams.bUseDefaultFormat значение true
198       Возвращает FEditorClassUtils::GetSourceLink(Class, SourceLinkParams)
203 Возвращает nullptr
```

<a id="sym-1085509"></a>

## SceneOutliner::FSceneOutlinerHelpers::PopulateExtraSearchStrings

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 206 · function

```
void SceneOutliner::FSceneOutlinerHelpers::PopulateExtraSearchStrings(const ISceneOutlinerTreeItem & TreeItem,TArray<FString> & OutSearchStrings)
```

AST · строки 206–225

```
210 Если (const FComponentTreeItem* ComponentTreeItem = TreeItem.CastTo<FComponentTreeItem>())
212   Если (ComponentTreeItem->GetSearchComponentByActorName())
214     Если (const UActorComponent* Component = ComponentTreeItem->Component.Get())
216       Если (const AActor* Owner = Component->GetOwner())
218         Объявляет — constexpr bool bCreateIfNone = false;
219         Вызывает OutSearchStrings.Add(Owner->GetActorLabel(bCreateIfNone))
```

<a id="sym-1085510"></a>

## SceneOutliner::FSceneOutlinerHelpers::RenameFolder

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 227 · function

```
void SceneOutliner::FSceneOutlinerHelpers::RenameFolder(const FFolder & InFolder,const FText & NewFolderName,UWorld * World)
```

Передаёт управление FEditorFolderUtils::RenameFolder с аргументами InFolder, NewFolderName, World. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает FEditorFolderUtils::RenameFolder(InFolder, NewFolderName, World)
```

<a id="sym-1085511"></a>

## SceneOutliner::FSceneOutlinerHelpers::ValidateFolderName

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 232 · function

```
bool SceneOutliner::FSceneOutlinerHelpers::ValidateFolderName(const FFolder & InFolder,UWorld * World,const FText & InLabel,FText & OutErrorMessage)
```

AST · строки 232–282

```
234 Объявляет — const FText TrimmedLabel = FText::TrimPrecedingAndTrailing(InLabel);
236 Если (TrimmedLabel.IsEmpty())
238   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_LeftBlank", "Names cannot be left blank")
239   Возвращает false
242 Если (TrimmedLabel.ToString().Len() >= NAME_SIZE)
244   Объявляет — FFormatNamedArguments Arguments;
245   Вызывает Arguments.Add(TEXT("CharCount"), NAME_SIZE)
246   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("RenameFailed_TooLong", "Names must be less than {CharCount} characters long."), Arguments)
247   Возвращает false
250 Объявляет — const FString LabelString = TrimmedLabel.ToString();
251 Если (InFolder.GetLeafName().ToString() == LabelString)
253   Возвращает true
256 Объявляет — int32 Dummy = 0;
257 Если (LabelString.FindChar('/', Dummy) || LabelString.FindChar('\\', Dummy))
259   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_InvalidChar", "Folder names cannot contain / or \\.")
260   Возвращает false
264 Объявляет — FName NewPath = InFolder.GetParent().GetPath();
265 Если (NewPath.IsNone())
267   Записывает в NewPath значение FName(*LabelString)
269 Иначе
271   Записывает в NewPath значение FName(*(NewPath.ToString() / LabelString))
273 Объявляет — FFolder NewFolder(InFolder.GetRootObject(), NewPath);
275 Если (World && FActorFolders::Get().ContainsFolder(*World, NewFolder))
277   Записывает в OutErrorMessage значение LOCTEXT("RenameFailed_AlreadyExists", "A folder with this name already exists at this level")
278   Возвращает false
281 Возвращает true
```

<a id="sym-1085512"></a>

## SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 284 · function

```
bool SceneOutliner::FSceneOutlinerHelpers::IsFolderCurrent(const FFolder & InFolder,UWorld * World)
```

AST · строки 284–291

```
286 Если (World)
288   Возвращает FActorFolders::Get().GetActorEditorContextFolder(*World) == InFolder
290 Возвращает false
```

<a id="sym-1085513"></a>

## SceneOutliner::FSceneOutlinerHelpers::GetActorFromOutlinerTreeItem

Source/Editor/SceneOutliner/Private/SceneOutlinerHelpers.cpp, строка 293 · function

```
TWeakObjectPtr<AActor> SceneOutliner::FSceneOutlinerHelpers::GetActorFromOutlinerTreeItem(const ISceneOutlinerTreeItem & TreeItem,const TSharedPtr<ISceneOutliner> & Outliner)
```

AST · строки 293–328

```
295 Объявляет — TWeakObjectPtr<AActor> Actor;
297 Если (const FActorTreeItem* ActorItem = TreeItem.CastTo<FActorTreeItem>())
299   Записывает в Actor значение ActorItem->Actor
302 Иначе
302   Если (TreeItem.IsA<FComponentTreeItem>() || TreeItem.IsA<FFolderTreeItem>() || TreeItem.IsA<FActorDescTreeItem>() || TreeItem.IsA<FActorFolderTreeItem>() || TreeItem.IsA<FLevelTreeItem>() || TreeItem.IsA<FWorldTreeItem>())
305     Возвращает Actor
308 Если (!Actor.IsValid() && Outliner)
310   Объявляет — using namespace UE::Editor::DataStorage;
311   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
313     Объявляет — const RowHandle OutlinerRow = Storage->LookupMappedRow(UE::Editor::Outliner::OutlinerMappingDomain, FMapKey(Outliner->GetOutlinerIdentifier()));
315     Если (const FTedsOutlinerRowHandleDealiaserColumn* Dealiaser = Storage->GetColumn<FTedsOutlinerRowHandleDealiaserColumn>(OutlinerRow); Dealiaser && Dealiaser->GetRowHandle.IsBound())
318       Объявляет — const RowHandle ItemRow = Dealiaser->GetRowHandle.Execute(TreeItem);
319       Если (const FTypedElementUObjectColumn* ObjectColumn = Storage->GetColumn<FTypedElementUObjectColumn>(ItemRow))
321         Записывает в Actor значение Cast<AActor>(ObjectColumn->Object.Get())
327 Возвращает Actor
```

<a id="sym-1085514"></a>

## FSceneOutlinerItemLabelColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.cpp, строка 25 · function

```
FName FSceneOutlinerItemLabelColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetID()
```

<a id="sym-1085515"></a>

## FSceneOutlinerItemLabelColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.cpp, строка 30 · function

```
SHeaderRow::FColumn::FArguments FSceneOutlinerItemLabelColumn::ConstructHeaderRowColumn()
```

AST · строки 30–34

```
32 Возвращает SHeaderRow::Column(GetColumnID()) .FillWidth( 5.0f )
```

<a id="sym-1085516"></a>

## FSceneOutlinerItemLabelColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.cpp, строка 35 · function

```
const TSharedRef<SWidget> FSceneOutlinerItemLabelColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 35–40

```
37 Объявляет — ISceneOutliner* Outliner = WeakSceneOutliner.Pin().Get();
38 Вызывает check(Outliner)
39 Возвращает TreeItem->GenerateLabelWidget(*Outliner, Row)
```

<a id="sym-1085517"></a>

## FSceneOutlinerItemLabelColumn::PopulateSearchStrings

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.cpp, строка 42 · function

```
void FSceneOutlinerItemLabelColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 42–46

```
44 Вызывает OutSearchStrings.Add(Item.GetDisplayString())
45 Вызывает SceneOutliner::FSceneOutlinerHelpers::PopulateExtraSearchStrings(Item, OutSearchStrings)
```

<a id="sym-1085518"></a>

## FSceneOutlinerItemLabelColumn::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.cpp, строка 48 · function

```
void FSceneOutlinerItemLabelColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 48–56

```
50 Операция — typedef FSceneOutlinerSortHelper<int32, SceneOutliner::FNumericStringWrapper> FSort;
52 Вызывает FSort() .Primary([this](const ISceneOutlinerTreeItem& Item){ return WeakSceneOutliner.Pin()->GetTypeSortPriority(Item); }, SortMode) .Secondary([](const ISceneOutlinerTreeItem& Item){ return SceneOutliner::FNumericStringWrapper(Item.GetDisplayString()); }, SortMode) .Sort(OutItems)
```

<a id="sym-1085519"></a>

## FSceneOutlinerItemLabelColumn::SortItems::__anon404de7420102

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.cpp, строка 53 · function

```
FSceneOutlinerItemLabelColumn::SortItems::__anon404de7420102(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — [this]
53 Возвращает WeakSceneOutliner.Pin()->GetTypeSortPriority(Item)
```

<a id="sym-1085520"></a>

## FSceneOutlinerItemLabelColumn::SortItems::__anon404de7420202

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.cpp, строка 54 · function

```
FSceneOutlinerItemLabelColumn::SortItems::__anon404de7420202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает SceneOutliner::FNumericStringWrapper(Item.GetDisplayString())
```

<a id="sym-1085521"></a>

## FSceneOutlinerItemLabelColumn::FSceneOutlinerItemLabelColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 19 · function

```
FSceneOutlinerItemLabelColumn::FSceneOutlinerItemLabelColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 19–19

```
19 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
19 Пустое тело функции.
```

<a id="sym-1085522"></a>

## FSceneOutlinerItemLabelColumn::~FSceneOutlinerItemLabelColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 21 · prototype

```
FSceneOutlinerItemLabelColumn::~FSceneOutlinerItemLabelColumn()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1085523"></a>

## FSceneOutlinerItemLabelColumn::GetID

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 23 · function

```
FName FSceneOutlinerItemLabelColumn::GetID()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::Label без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FSceneOutlinerBuiltInColumnTypes::Label()
```

<a id="sym-1085524"></a>

## FSceneOutlinerItemLabelColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 28 · prototype

```
FName FSceneOutlinerItemLabelColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085514)

<a id="sym-1085525"></a>

## FSceneOutlinerItemLabelColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 30 · prototype

```
SHeaderRow::FColumn::FArguments FSceneOutlinerItemLabelColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085515)

<a id="sym-1085526"></a>

## FSceneOutlinerItemLabelColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 32 · prototype

```
const TSharedRef<SWidget> FSceneOutlinerItemLabelColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085516)

<a id="sym-1085527"></a>

## FSceneOutlinerItemLabelColumn::PopulateSearchStrings

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 34 · prototype

```
void FSceneOutlinerItemLabelColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085517)

<a id="sym-1085528"></a>

## FSceneOutlinerItemLabelColumn::SupportsSorting

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 36 · function

```
bool FSceneOutlinerItemLabelColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1085529"></a>

## FSceneOutlinerItemLabelColumn::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerItemLabelColumn.h, строка 38 · prototype

```
void FSceneOutlinerItemLabelColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085518)

<a id="sym-1085530"></a>

## FSceneOutlinerModule::FSceneOutlinerModule

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 47 · function

```
FSceneOutlinerModule::FSceneOutlinerModule()
```

AST · строки 47–51

```
48 Инициализирует — : ColumnPermissionList(MakeShareable(new FNamePermissionList()))
50 Вызывает ColumnPermissionList->OnFilterChanged().AddLambda([this]() { ColumnPermissionListChanged.Broadcast(); })
```

<a id="sym-1085531"></a>

## FSceneOutlinerModule::FSceneOutlinerModule::__anonf18727cb0102

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 50 · function

```
FSceneOutlinerModule::FSceneOutlinerModule::__anonf18727cb0102()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — [this]
50 Вызывает ColumnPermissionListChanged.Broadcast()
```

<a id="sym-1085532"></a>

## FSceneOutlinerModule::StartupModule

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 53 · function

```
void FSceneOutlinerModule::StartupModule()
```

AST · строки 53–66

```
55 Вызывает RegisterDefaultColumnType< FSceneOutlinerItemLabelColumn >(FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
58 Вызывает RegisterColumnType<FSceneOutlinerGutter>()
59 Вызывает RegisterColumnType<FTypeInfoColumn>()
60 Вызывает RegisterColumnType<FSceneOutlinerSourceControlColumn>()
61 Вызывает RegisterColumnType<FSceneOutlinerPinnedColumn>()
62 Вызывает RegisterColumnType<FSceneOutlinerActorUnsavedColumn>()
65 Вызывает FActorBrowsingModeCommands::Register()
```

<a id="sym-1085533"></a>

## FSceneOutlinerModule::ShutdownModule

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 69 · function

```
void FSceneOutlinerModule::ShutdownModule()
```

AST · строки 69–80

```
71 Вызывает UnRegisterColumnType<FSceneOutlinerGutter>()
72 Вызывает UnRegisterColumnType<FSceneOutlinerItemLabelColumn>()
73 Вызывает UnRegisterColumnType<FTypeInfoColumn>()
74 Вызывает UnRegisterColumnType<FSceneOutlinerSourceControlColumn>()
75 Вызывает UnRegisterColumnType<FSceneOutlinerPinnedColumn>()
76 Вызывает UnRegisterColumnType<FSceneOutlinerActorUnsavedColumn>()
79 Вызывает FActorBrowsingModeCommands::Unregister()
```

<a id="sym-1085534"></a>

## FSceneOutlinerModule::CreateSceneOutliner

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 82 · function

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateSceneOutliner(const FSceneOutlinerInitializationOptions & InitOptions) const
```

AST · строки 82–88

```
84 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneOutlinerModule::CreateSceneOutliner)
86 Возвращает SNew(SSceneOutliner, InitOptions) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
```

<a id="sym-1085535"></a>

## FSceneOutlinerModule::CreateActorPicker

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 90 · function

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateActorPicker(const FSceneOutlinerInitializationOptions & InInitOptions,const FOnActorPicked & OnActorPickedDelegate,TWeakObjectPtr<UWorld> SpecifiedWorld,bool bInHideLevelInstanceHierarchy) const
```

AST · строки 90–130

```
92 Объявляет — FSceneOutlinerInitializationOptions InitOptions(InInitOptions);
93 Если (!InitOptions.ModeFactory.IsBound())
95   Объявляет — auto OnItemPicked = FOnSceneOutlinerItemPicked::CreateLambda([OnActorPickedDelegate](TSharedRef<ISceneOutlinerTreeItem> Item) { if (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>()) { if (ActorItem->IsValid()) { OnActorPickedDelegate.ExecuteIfBound(ActorItem->Actor.Get()); } } });
107   Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([OnItemPicked, SpecifiedWorld, bInHideLevelInstanceHierarchy](SSceneOutliner* Outliner) { FActorModeParams Params; Params.SceneOutliner = Outliner; Params.SpecifiedWorldToDisplay = SpecifiedWorld; Params.bHideComponents = true; Params.bHideLevelInstanceHierarchy = bInHideLevelInstanceHierarchy; Params.bHideUnloadedActors = true; Params.bHideEmptyFolders = true; return new FActorPickingMode(Params, OnItemPicked); });
119   Записывает в InitOptions.ModeFactory значение ModeFactory
122 Если (InitOptions.ColumnMap.Num() == 0)
124   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
125   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::ActorInfo_Localized()))
126   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Pinned(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Invisible, 5, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Pinned_Localized()))
127   Вызывает CreateActorInfoColumns(InitOptions)
129 Возвращает CreateSceneOutliner(InitOptions)
```

<a id="sym-1085536"></a>

## FSceneOutlinerModule::CreateActorPicker::__anonf18727cb0202

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 96 · function

```
FSceneOutlinerModule::CreateActorPicker::__anonf18727cb0202(TSharedRef<ISceneOutlinerTreeItem> Item)
```

Лямбда AST · строки 96–105

```
95 Захват лямбды — [OnActorPickedDelegate]
97 Если (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
99   Если (ActorItem->IsValid())
101     Вызывает OnActorPickedDelegate.ExecuteIfBound(ActorItem->Actor.Get())
```

<a id="sym-1085537"></a>

## FSceneOutlinerModule::CreateActorPicker::__anonf18727cb0302

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 108 · function

```
FSceneOutlinerModule::CreateActorPicker::__anonf18727cb0302(SSceneOutliner* Outliner)
```

Лямбда AST · строки 108–117

```
107 Захват лямбды — [OnItemPicked, SpecifiedWorld, bInHideLevelInstanceHierarchy]
109 Объявляет — FActorModeParams Params;
110 Записывает в Params.SceneOutliner значение Outliner
111 Записывает в Params.SpecifiedWorldToDisplay значение SpecifiedWorld
112 Записывает в Params.bHideComponents значение true
113 Записывает в Params.bHideLevelInstanceHierarchy значение bInHideLevelInstanceHierarchy
114 Записывает в Params.bHideUnloadedActors значение true
115 Записывает в Params.bHideEmptyFolders значение true
116 Возвращает new FActorPickingMode(Params, OnItemPicked)
```

<a id="sym-1085538"></a>

## FSceneOutlinerModule::CreateComponentPicker

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 132 · function

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateComponentPicker(const FSceneOutlinerInitializationOptions & InInitOptions,const FOnComponentPicked & OnComponentPickedDelegate,TWeakObjectPtr<UWorld> SpecifiedWorld) const
```

AST · строки 132–168

```
134 Объявляет — auto OnItemPicked = FOnSceneOutlinerItemPicked::CreateLambda([OnComponentPickedDelegate](TSharedRef<ISceneOutlinerTreeItem> Item) { if (FComponentTreeItem* ComponentItem = Item->CastTo<FComponentTreeItem>()) { if (ComponentItem->IsValid()) { OnComponentPickedDelegate.ExecuteIfBound(ComponentItem->Component.Get()); } } });
145 Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([&OnItemPicked, &SpecifiedWorld](SSceneOutliner* Outliner) { FActorModeParams Params; Params.SceneOutliner = Outliner; Params.SpecifiedWorldToDisplay = SpecifiedWorld; Params.bHideComponents = false; Params.bHideActorWithNoComponent = true; Params.bHideLevelInstanceHierarchy = true; Params.bHideUnloadedActors = true; Params.bHideEmptyFolders = true; Params.bSearchComponentsByActorName = true; return new FActorPickingMode(Params, OnItemPicked); });
159 Объявляет — FSceneOutlinerInitializationOptions InitOptions(InInitOptions);
160 Записывает в InitOptions.ModeFactory значение ModeFactory
161 Если (InitOptions.ColumnMap.Num() == 0)
163   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn(), false, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Label_Localized()))
164   Вызывает InitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 10, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::ActorInfo_Localized()))
165   Вызывает CreateActorInfoColumns(InitOptions)
167 Возвращает CreateSceneOutliner(InitOptions)
```

<a id="sym-1085539"></a>

## FSceneOutlinerModule::CreateComponentPicker::__anonf18727cb0402

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 135 · function

```
FSceneOutlinerModule::CreateComponentPicker::__anonf18727cb0402(TSharedRef<ISceneOutlinerTreeItem> Item)
```

Лямбда AST · строки 135–143

```
134 Захват лямбды — [OnComponentPickedDelegate]
136 Если (FComponentTreeItem* ComponentItem = Item->CastTo<FComponentTreeItem>())
138   Если (ComponentItem->IsValid())
140     Вызывает OnComponentPickedDelegate.ExecuteIfBound(ComponentItem->Component.Get())
```

<a id="sym-1085540"></a>

## FSceneOutlinerModule::CreateComponentPicker::__anonf18727cb0502

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 146 · function

```
FSceneOutlinerModule::CreateComponentPicker::__anonf18727cb0502(SSceneOutliner* Outliner)
```

Лямбда AST · строки 146–157

```
145 Захват лямбды — [&OnItemPicked, &SpecifiedWorld]
147 Объявляет — FActorModeParams Params;
148 Записывает в Params.SceneOutliner значение Outliner
149 Записывает в Params.SpecifiedWorldToDisplay значение SpecifiedWorld
150 Записывает в Params.bHideComponents значение false
151 Записывает в Params.bHideActorWithNoComponent значение true
152 Записывает в Params.bHideLevelInstanceHierarchy значение true
153 Записывает в Params.bHideUnloadedActors значение true
154 Записывает в Params.bHideEmptyFolders значение true
155 Записывает в Params.bSearchComponentsByActorName значение true
156 Возвращает new FActorPickingMode(Params, OnItemPicked)
```

<a id="sym-1085541"></a>

## FSceneOutlinerModule::CreateActorBrowser

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 170 · function

```
TSharedRef<ISceneOutliner> FSceneOutlinerModule::CreateActorBrowser(const FSceneOutlinerInitializationOptions & InInitOptions,TWeakObjectPtr<UWorld> SpecifiedWorld) const
```

AST · строки 170–186

```
172 Объявляет — FCreateSceneOutlinerMode ModeFactory = FCreateSceneOutlinerMode::CreateLambda([&SpecifiedWorld](SSceneOutliner* Outliner) { return new FActorBrowsingMode(Outliner, SpecifiedWorld); });
177 Объявляет — FSceneOutlinerInitializationOptions InitOptions(InInitOptions);
178 Записывает в InitOptions.ModeFactory значение ModeFactory
180 Если (InitOptions.ColumnMap.Num() == 0)
182   Вызывает CreateActorBrowserColumns(InitOptions)
185 Возвращает CreateSceneOutliner(InitOptions)
```

<a id="sym-1085542"></a>

## FSceneOutlinerModule::CreateActorBrowser::__anonf18727cb0602

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 173 · function

```
FSceneOutlinerModule::CreateActorBrowser::__anonf18727cb0602(SSceneOutliner* Outliner)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [&SpecifiedWorld]
174 Возвращает new FActorBrowsingMode(Outliner, SpecifiedWorld)
```

<a id="sym-1085543"></a>

## FSceneOutlinerModule::CreateCustomRegisteredOutliner

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 188 · function

```
TSharedPtr<ISceneOutliner> FSceneOutlinerModule::CreateCustomRegisteredOutliner(FName ID,FSceneOutlinerInitializationOptions InInitOptions)
```

AST · строки 188–198

```
190 Объявляет — FSceneOutlinerFactory* FoundInitOptionsFactory = CustomOutlinerFactories.Find(ID);
192 Если (!FoundInitOptionsFactory)
194   Возвращает nullptr
197 Возвращает FoundInitOptionsFactory->Execute(InInitOptions)
```

<a id="sym-1085544"></a>

## FSceneOutlinerModule::RegisterCustomSceneOutlinerFactory

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 200 · function

```
void FSceneOutlinerModule::RegisterCustomSceneOutlinerFactory(FName ID,FSceneOutlinerFactory InOutlinerFactory)
```

Передаёт управление CustomOutlinerFactories.Add с аргументами ID, InOutlinerFactory. Сам вызов записан как отдельная инструкция.

AST · строки 200–204

```
203 Вызывает CustomOutlinerFactories.Add(ID, InOutlinerFactory)
```

<a id="sym-1085545"></a>

## FSceneOutlinerModule::UnregisterCustomSceneOutlinerFactory

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 206 · function

```
void FSceneOutlinerModule::UnregisterCustomSceneOutlinerFactory(FName ID)
```

Передаёт управление CustomOutlinerFactories.Remove с аргументами ID. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает CustomOutlinerFactories.Remove(ID)
```

<a id="sym-1085546"></a>

## FSceneOutlinerModule::IsCustomSceneOutlinerFactoryRegistered

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 211 · function

```
bool FSceneOutlinerModule::IsCustomSceneOutlinerFactoryRegistered(FName ID)
```

Возвращает результат CustomOutlinerFactories.Contains с аргументами ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает CustomOutlinerFactories.Contains(ID)
```

<a id="sym-1085547"></a>

## FSceneOutlinerModule::CreateActorBrowserColumns

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 216 · function

```
void FSceneOutlinerModule::CreateActorBrowserColumns(FSceneOutlinerInitializationOptions & InInitOptions,UWorld * InWorld) const
```

AST · строки 216–245

```
218 Если (!InWorld)
221   Объявляет — TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
222   Если (TSharedPtr<ILevelEditor> LevelEditorPin = LevelEditor.Pin())
224     Записывает в InWorld значение LevelEditorPin->GetEditorModeManager().GetWorld()
228 Вызывает InInitOptions.UseDefaultColumns()
230 Вызывает InInitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Gutter(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 0, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Gutter_Localized()))
231 Вызывает InInitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerColumnInfo(ESceneOutlinerColumnVisibility::Visible, 20, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::ActorInfo_Localized()))
233 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
235 Объявляет — ESceneOutlinerColumnVisibility SourceControlColumnVisibility = (SourceControlModule.IsEnabled() && InWorld && InWorld->PersistentLevel->IsUsingExternalActors()) ? ESceneOutlinerColumnVisibility::Visible : ESceneOutlinerColumnVisibility::Invisible;
236 Вызывает InInitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::SourceControl(), FSceneOutlinerColumnInfo(SourceControlColumnVisibility, 95, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::SourceControl_Localized()))
239 Объявляет — ESceneOutlinerColumnVisibility UnsavedColumnVisibility = (InWorld && InWorld->IsPartitionedWorld()) ? ESceneOutlinerColumnVisibility::Visible : ESceneOutlinerColumnVisibility::Invisible;
240 Вызывает InInitOptions.ColumnMap.Add(FSceneOutlinerBuiltInColumnTypes::Unsaved(), FSceneOutlinerColumnInfo(UnsavedColumnVisibility, 1, FCreateSceneOutlinerColumn(), true, TOptional<float>(), FSceneOutlinerBuiltInColumnTypes::Unsaved_Localized()))
242 Вызывает CreateActorInfoColumns(InInitOptions, InWorld)
244 Вызывает CreateActorBrowserColumnsDelegate.Broadcast(InInitOptions, InWorld)
```

<a id="sym-1085548"></a>

## FSceneOutlinerModule::CreateActorInfoColumns

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 247 · function

```
void FSceneOutlinerModule::CreateActorInfoColumns(FSceneOutlinerInitializationOptions & InInitOptions,UWorld * WorldPtr) const
```

AST · строки 247–575

```
249 Объявляет — FGetTextForItem MobilityInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (!Actor) { return FString(); } FString Result; USceneComponent* RootComponent = Actor->GetRootComponent(); if (RootComponent) { if (RootComponent->Mobility == EComponentMobility::Static) { Result = FString(TEXT("Static")); } if (RootComponent->Mobility == EComponentMobility::Stationary) { Result = FString(TEXT("Stationary")); } else if (RootComponent->Mobility == EComponentMobility::Movable) { Result = FString(TEXT("Movable")); } } return Result; } return FString(); });
281 Объявляет — FGetTextForItem LayerInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { FString Result; if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (!Actor) { return FString(); } for (const auto& Layer : Actor->Layers) { if (Result.Len()) { Result += TEXT(", "); } Result += Layer.ToString(); } } return Result; });
307 Объявляет — FGetTextForItem DataLayerInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { TStringBuilder<128> Builder; TSet<FString> DataLayerShortNames; auto BuildDataLayers = [&Builder, &DataLayerShortNames](const auto& DataLayerInstances, bool bPartOfOtherLevel) { if (const UDataLayerInstance* const* ExternalDataLayerInstance = !bPartOfOtherLevel ? Algo::FindByPredicate(DataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); }) : nullptr) { Builder += (*ExternalDataLayerInstance)->GetDataLayerShortName(); } for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances) { if (!DataLayerInstance->IsA<UExternalDataLayerInstance>()) { bool bIsAlreadyInSet = false; DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet); if (!bIsAlreadyInSet) { if (Builder.Len()) { Builder += TEXT(", "); } // Put a '*' in front of DataLayers that are not part of of the main world if (bPartOfOtherLevel) { Builder += "*"; } Builder += DataLayerInstance->GetDataLayerShortName(); } } } }; auto BuildDataLayersWithContext = [BuildDataLayers](const ISceneOutlinerTreeItem& Item, bool bUseLevelContext) { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { BuildDataLayers(bUseLevelContext ? Actor->GetDataLayerInstancesForLevel() : Actor->GetDataLayerInstances(), bUseLevelContext); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && !ActorDescInstance->GetDataLayerInstanceNames().IsEmpty()) { if (const UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance()) { const UWorld* OwningWorld = ActorDescContainerInstance->GetTopWorldPartition()->GetWorld(); if (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(OwningWorld)) { TSet<const UDataLayerInstance*> DataLayerInstances; DataLayerInstances.Append(DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray())); if (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld)) { UWorld* OuterWorld = ActorDescContainerInstance->GetTypedOuter<UWorld>(); // Add parent container Data Layer Instances AActor* CurrentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr; while (CurrentActor) { DataLayerInstances.Append(bUseLevelContext ? CurrentActor->GetDataLayerInstancesForLevel() : CurrentActor->GetDataLayerInstances()); CurrentActor = Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(CurrentActor)); }; } BuildDataLayers(DataLayerInstances, bUseLevelContext); } } } } }; // List Actor's DataLayers part of the owning world, then those only part of the actor level BuildDataLayersWithContext(Item, false); BuildDataLayersWithContext(Item, true); return Builder.ToString(); });
387 Объявляет — FGetTextForItem ContentBundleInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item)->FString { UContentBundleEngineSubsystem* ContentBundleEngineSubsystem = UContentBundleEngineSubsystem::Get(); if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get(); Actor && Actor->GetContentBundleGuid().IsValid()) { if (const UContentBundleDescriptor* Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(Actor->GetContentBundleGuid())) { return Descriptor->GetDisplayName(); } } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && ActorDescInstance->GetContentBundleGuid().IsValid()) { if (const UContentBundleDescriptor* Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(ActorDescInstance->GetContentBundleGuid())) { return Descriptor->GetDisplayName(); } } } return TEXT(""); });
414 Объявляет — FGetTextForItem SubPackageInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { if (const ILevelInstanceInterface* ActorAsLevelInstance = Cast<ILevelInstanceInterface>(Actor)) { return ActorAsLevelInstance->GetWorldAssetPackage(); } } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { if (FName LevelPackage = ActorDescInstance->GetChildContainerPackage(); !LevelPackage.IsNone()) { return ActorDescInstance->GetChildContainerPackage().ToString(); } } } return FString(); });
440 Объявляет — FGetTextForItem SocketInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (Actor) { return Actor->GetAttachParentSocketName().ToString(); } } return FString(); });
455 Объявляет — FGetTextForItem InternalNameInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { return Actor->GetName(); } } else if (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>()) { if (UActorComponent* Component = ComponentItem->Component.Get()) { return Component->GetName(); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { return ActorDescInstance->GetActorNameString(); } } else if (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>()) { if (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder())) { return ActorFolder->GetName(); } } return FString(); });
489 Объявляет — FGetTextForItem LevelInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { return FPackageName::GetShortName(Actor->GetPackage()->GetName()); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { return FPackageName::GetShortName(ActorDescInstance->GetActorPackage()); } } else if (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>()) { if (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder())) { return FPackageName::GetShortName(ActorFolder->GetPackage()->GetName()); } } return FString(); });
516 Объявляет — FGetTextForItem UncachedLightsInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (Actor) { return FString::Printf(TEXT("%7d"), Actor->GetNumUncachedStaticLightingInteractions()); } } return FString(); });
529 Объявляет — auto AddTextInfoColumn = [&InInitOptions](FName ColumnID, TAttribute<FText> ColumnName, FGetTextForItem ColumnInfo, const FText& ColumnTooltip = FText::GetEmpty()) { InInitOptions.ColumnMap.Add( ColumnID, FSceneOutlinerColumnInfo( ESceneOutlinerColumnVisibility::Invisible, 20, FCreateSceneOutlinerColumn::CreateStatic( &FTextInfoColumn::CreateTextInfoColumn, ColumnID, ColumnInfo, ColumnTooltip), true, TOptional<float>(), ColumnName)); };
547 Объявляет — FText LevelColumnName;
548 Если (WorldPtr && WorldPtr->PersistentLevel && WorldPtr->PersistentLevel->IsUsingExternalActors())
550   Записывает в LevelColumnName значение FSceneOutlinerBuiltInColumnTypes::PackageShortName_Localized()
552 Иначе
554   Записывает в LevelColumnName значение FSceneOutlinerBuiltInColumnTypes::Level_Localized()
557 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::Mobility(), FSceneOutlinerBuiltInColumnTypes::Mobility_Localized(), MobilityInfoText)
558 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::Level(), LevelColumnName, LevelInfoText)
559 Если (UWorldPartition* WorldPartition = WorldPtr ? WorldPtr->GetWorldPartition() : nullptr)
561   Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::DataLayer(), FSceneOutlinerBuiltInColumnTypes::DataLayer_Localized(), DataLayerInfoText)
562   Если (WorldPartition->IsContentBundleEnabled())
564     Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::ContentBundle(), FSceneOutlinerBuiltInColumnTypes::ContentBundle_Localized(), ContentBundleInfoText)
567 Иначе
569   Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::Layer(), FSceneOutlinerBuiltInColumnTypes::Layer_Localized(), LayerInfoText)
571 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::SubPackage(), FSceneOutlinerBuiltInColumnTypes::SubPackage_Localized(), SubPackageInfoText)
572 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::Socket(), FSceneOutlinerBuiltInColumnTypes::Socket_Localized(), SocketInfoText)
573 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::IDName(), FSceneOutlinerBuiltInColumnTypes::IDName_Localized(), InternalNameInfoText)
574 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::UncachedLights(), FSceneOutlinerBuiltInColumnTypes::UncachedLights_Localized(), UncachedLightsInfoText)
```

<a id="sym-1085549"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0702

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 250 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0702(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 250–279

```
249 Захват лямбды — []
251 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
253   Объявляет — AActor* Actor = ActorItem->Actor.Get();
254   Если (!Actor)
256     Возвращает FString()
259   Объявляет — FString Result;
260   Объявляет — USceneComponent* RootComponent = Actor->GetRootComponent();
261   Если (RootComponent)
263     Если (RootComponent->Mobility == EComponentMobility::Static)
265       Записывает в Result значение FString(TEXT("Static"))
267     Если (RootComponent->Mobility == EComponentMobility::Stationary)
269       Записывает в Result значение FString(TEXT("Stationary"))
271     Иначе
271       Если (RootComponent->Mobility == EComponentMobility::Movable)
273         Записывает в Result значение FString(TEXT("Movable"))
276   Возвращает Result
278 Возвращает FString()
```

<a id="sym-1085550"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0802

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 282 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0802(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 282–305

```
281 Захват лямбды — []
283 Объявляет — FString Result;
285 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
287   Объявляет — AActor* Actor = ActorItem->Actor.Get();
288   Если (!Actor)
290     Возвращает FString()
293   Перебор — for (const auto& Layer : Actor->Layers)
295     Если (Result.Len())
297       Обновляет Result операцией += с TEXT(", ")
300     Обновляет Result операцией += с Layer.ToString()
304 Возвращает Result
```

<a id="sym-1085551"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 308 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 308–385

```
307 Захват лямбды — []
309 Объявляет — TStringBuilder<128> Builder;
310 Объявляет — TSet<FString> DataLayerShortNames;
312 Объявляет — auto BuildDataLayers = [&Builder, &DataLayerShortNames](const auto& DataLayerInstances, bool bPartOfOtherLevel) { if (const UDataLayerInstance* const* ExternalDataLayerInstance = !bPartOfOtherLevel ? Algo::FindByPredicate(DataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); }) : nullptr) { Builder += (*ExternalDataLayerInstance)->GetDataLayerShortName(); } for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances) { if (!DataLayerInstance->IsA<UExternalDataLayerInstance>()) { bool bIsAlreadyInSet = false; DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet); if (!bIsAlreadyInSet) { if (Builder.Len()) { Builder += TEXT(", "); } // Put a '*' in front of DataLayers that are not part of of the main world if (bPartOfOtherLevel) { Builder += "*"; } Builder += DataLayerInstance->GetDataLayerShortName(); } } } };
342 Объявляет — auto BuildDataLayersWithContext = [BuildDataLayers](const ISceneOutlinerTreeItem& Item, bool bUseLevelContext) { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { BuildDataLayers(bUseLevelContext ? Actor->GetDataLayerInstancesForLevel() : Actor->GetDataLayerInstances(), bUseLevelContext); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && !ActorDescInstance->GetDataLayerInstanceNames().IsEmpty()) { if (const UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance()) { const UWorld* OwningWorld = ActorDescContainerInstance->GetTopWorldPartition()->GetWorld(); if (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(OwningWorld)) { TSet<const UDataLayerInstance*> DataLayerInstances; DataLayerInstances.Append(DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray())); if (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld)) { UWorld* OuterWorld = ActorDescContainerInstance->GetTypedOuter<UWorld>(); // Add parent container Data Layer Instances AActor* CurrentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr; while (CurrentActor) { DataLayerInstances.Append(bUseLevelContext ? CurrentActor->GetDataLayerInstancesForLevel() : CurrentActor->GetDataLayerInstances()); CurrentActor = Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(CurrentActor)); }; } BuildDataLayers(DataLayerInstances, bUseLevelContext); } } } } };
381 Вызывает BuildDataLayersWithContext(Item, false)
382 Вызывает BuildDataLayersWithContext(Item, true)
384 Возвращает Builder.ToString()
```

<a id="sym-1085552"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902::__anonf18727cb0a02

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 313 · function

```
FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902::__anonf18727cb0a02(const auto& DataLayerInstances, bool bPartOfOtherLevel)
```

Лямбда AST · строки 313–340

```
312 Захват лямбды — [&Builder, &DataLayerShortNames]
314 Если (const UDataLayerInstance* const* ExternalDataLayerInstance = !bPartOfOtherLevel ? Algo::FindByPredicate(DataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); }) : nullptr)
316   Обновляет Builder операцией += с (*ExternalDataLayerInstance)->GetDataLayerShortName()
319 Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
321   Если (!DataLayerInstance->IsA<UExternalDataLayerInstance>())
323     Объявляет — bool bIsAlreadyInSet = false;
324     Вызывает DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet)
325     Если (!bIsAlreadyInSet)
327       Если (Builder.Len())
329         Обновляет Builder операцией += с TEXT(", ")
332       Если (bPartOfOtherLevel)
334         Обновляет Builder операцией += с "*"
336       Обновляет Builder операцией += с DataLayerInstance->GetDataLayerShortName()
```

<a id="sym-1085553"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902::__anonf18727cb0a02::__anonf18727cb0b02

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 314 · function

```
FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902::__anonf18727cb0a02::__anonf18727cb0b02(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — []
314 Возвращает DataLayerInstance->IsA<UExternalDataLayerInstance>()
```

<a id="sym-1085554"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902::__anonf18727cb0c02

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 343 · function

```
FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0902::__anonf18727cb0c02(const ISceneOutlinerTreeItem& Item, bool bUseLevelContext)
```

Лямбда AST · строки 343–378

```
342 Захват лямбды — [BuildDataLayers]
344 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
346   Если (AActor* Actor = ActorItem->Actor.Get())
348     Вызывает BuildDataLayers(bUseLevelContext ? Actor->GetDataLayerInstancesForLevel() : Actor->GetDataLayerInstances(), bUseLevelContext)
351 Иначе
351   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
353     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && !ActorDescInstance->GetDataLayerInstanceNames().IsEmpty())
355       Если (const UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance())
357         Объявляет — const UWorld* OwningWorld = ActorDescContainerInstance->GetTopWorldPartition()->GetWorld();
358         Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(OwningWorld))
360           Объявляет — TSet<const UDataLayerInstance*> DataLayerInstances;
361           Вызывает DataLayerInstances.Append(DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray()))
362           Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld))
364             Объявляет — UWorld* OuterWorld = ActorDescContainerInstance->GetTypedOuter<UWorld>();
366             Объявляет — AActor* CurrentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr;
367             Цикл с условием — while (CurrentActor)
369               Вызывает DataLayerInstances.Append(bUseLevelContext ? CurrentActor->GetDataLayerInstancesForLevel() : CurrentActor->GetDataLayerInstances())
370               Записывает в CurrentActor значение Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(CurrentActor))
371             Операция — ;
373           Вызывает BuildDataLayers(DataLayerInstances, bUseLevelContext)
```

<a id="sym-1085555"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0d02

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 388 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0d02(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 388–412

```
387 Захват лямбды — []
389 Объявляет — UContentBundleEngineSubsystem* ContentBundleEngineSubsystem = UContentBundleEngineSubsystem::Get();
390 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
392   Если (AActor* Actor = ActorItem->Actor.Get(); Actor && Actor->GetContentBundleGuid().IsValid())
394     Если (const UContentBundleDescriptor* Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(Actor->GetContentBundleGuid()))
396       Возвращает Descriptor->GetDisplayName()
400 Иначе
400   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
402     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && ActorDescInstance->GetContentBundleGuid().IsValid())
404       Если (const UContentBundleDescriptor* Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(ActorDescInstance->GetContentBundleGuid()))
406         Возвращает Descriptor->GetDisplayName()
411 Возвращает TEXT("")
```

<a id="sym-1085556"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0e02

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 415 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0e02(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 415–438

```
414 Захват лямбды — []
416 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
418   Если (AActor* Actor = ActorItem->Actor.Get())
420     Если (const ILevelInstanceInterface* ActorAsLevelInstance = Cast<ILevelInstanceInterface>(Actor))
422       Возвращает ActorAsLevelInstance->GetWorldAssetPackage()
426 Иначе
426   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
428     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
430       Если (FName LevelPackage = ActorDescInstance->GetChildContainerPackage(); !LevelPackage.IsNone())
432         Возвращает ActorDescInstance->GetChildContainerPackage().ToString()
437 Возвращает FString()
```

<a id="sym-1085557"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0f02

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 441 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb0f02(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 441–453

```
440 Захват лямбды — []
442 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
444   Объявляет — AActor* Actor = ActorItem->Actor.Get();
446   Если (Actor)
448     Возвращает Actor->GetAttachParentSocketName().ToString()
452 Возвращает FString()
```

<a id="sym-1085558"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1002

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 456 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1002(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 456–487

```
455 Захват лямбды — []
457 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
459   Если (AActor* Actor = ActorItem->Actor.Get())
461     Возвращает Actor->GetName()
464 Иначе
464   Если (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>())
466     Если (UActorComponent* Component = ComponentItem->Component.Get())
468       Возвращает Component->GetName()
471   Иначе
471     Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
473       Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
475         Возвращает ActorDescInstance->GetActorNameString()
478     Иначе
478       Если (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>())
480         Если (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder()))
482           Возвращает ActorFolder->GetName()
486 Возвращает FString()
```

<a id="sym-1085559"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1102

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 490 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1102(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 490–514

```
489 Захват лямбды — []
491 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
493   Если (AActor* Actor = ActorItem->Actor.Get())
495     Возвращает FPackageName::GetShortName(Actor->GetPackage()->GetName())
498 Иначе
498   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
500     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
502       Возвращает FPackageName::GetShortName(ActorDescInstance->GetActorPackage())
505   Иначе
505     Если (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>())
507       Если (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder()))
509         Возвращает FPackageName::GetShortName(ActorFolder->GetPackage()->GetName())
513 Возвращает FString()
```

<a id="sym-1085560"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1202

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 517 · function

```
FString FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 517–527

```
516 Захват лямбды — []
518 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
520   Объявляет — AActor* Actor = ActorItem->Actor.Get();
521   Если (Actor)
523     Возвращает FString::Printf(TEXT("%7d"), Actor->GetNumUncachedStaticLightingInteractions())
526 Возвращает FString()
```

<a id="sym-1085561"></a>

## FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1302

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 530 · function

```
FSceneOutlinerModule::CreateActorInfoColumns::__anonf18727cb1302(FName ColumnID, TAttribute<FText> ColumnName, FGetTextForItem ColumnInfo, const FText& ColumnTooltip = FText::GetEmpty())
```

Лямбда AST · строки 530–544

```
529 Захват лямбды — [&InInitOptions]
531 Вызывает InInitOptions.ColumnMap.Add( ColumnID, FSceneOutlinerColumnInfo( ESceneOutlinerColumnVisibility::Invisible, 20, FCreateSceneOutlinerColumn::CreateStatic( &FTextInfoColumn::CreateTextInfoColumn, ColumnID, ColumnInfo, ColumnTooltip), true, TOptional<float>(), ColumnName))
```

<a id="sym-1085562"></a>

## IMPLEMENT_MODULE

Source/Editor/SceneOutliner/Private/SceneOutlinerModule.cpp, строка 577 · prototype

```
IMPLEMENT_MODULE(FSceneOutlinerModule,SceneOutliner)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1085563"></a>

## FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::CheckChildren

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 11 · function

```
bool FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::CheckChildren(const ISceneOutlinerTreeItem & Item) const
```

Границы Ctags · строки 11–31

```
13 Если (const bool* const State = PinnedStateInfo.Find(&Item))
15   Возвращает *State
18 Объявляет — bool bIsPinned = false;
19 Перебор — for (const auto& ChildPtr : Item.GetChildren())
21   Объявляет — FSceneOutlinerTreeItemPtr Child = ChildPtr.Pin();
22   Если (Child.IsValid() && GetPinnedState(*Child))
24     Записывает в bIsPinned значение true
25     Выходит из ближайшего цикла или switch — break;
28 Вызывает PinnedStateInfo.Add(&Item, bIsPinned)
30 Возвращает bIsPinned
```

<a id="sym-1085564"></a>

## FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::GetPinnedState

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 33 · function

```
bool FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::GetPinnedState(const ISceneOutlinerTreeItem & Item) const
```

Границы Ctags · строки 33–48

```
35 Если (Item.HasPinnedStateInfo())
37   Если (const bool* const State = PinnedStateInfo.Find(&Item))
39     Возвращает *State
42   Объявляет — const bool bIsPinned = Item.GetPinnedState();
43   Вызывает PinnedStateInfo.Add(&Item, bIsPinned)
44   Возвращает bIsPinned
47 Возвращает CheckChildren(Item)
```

<a id="sym-1085565"></a>

## FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::Empty

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 50 · function

```
void FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::Empty()
```

Передаёт управление PinnedStateInfo.Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 50–53

```
52 Вызывает PinnedStateInfo.Empty()
```

<a id="sym-1085566"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 58 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-1085567"></a>

## SPinnedWidget::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 64 · function

```
SPinnedWidget::SLATE_BEGIN_ARGS(SPinnedWidget)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1085568"></a>

## SPinnedWidget::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 65 · function

```
SPinnedWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 65–86

```
70 Записывает в WeakTreeItem значение InWeakTreeItem
71 Записывает в WeakOutliner значение InWeakOutliner
72 Записывает в WeakColumn значение InWeakColumn
73 Записывает в Row значение InRow
75 Вызывает SImage::Construct( SImage::FArguments() .ColorAndOpacity(this, &SPinnedWidget::GetForegroundColor) .Image(this, &SPinnedWidget::GetBrush) )
81 Объявляет — static const FName NAME_PinnedBrush = TEXT("Icons.Pinned");
82 Объявляет — static const FName NAME_UnpinnedBrush = TEXT("Icons.Unpinned");
84 Записывает в PinnedBrush значение FAppStyle::Get().GetBrush(NAME_PinnedBrush)
85 Записывает в UnpinnedBrush значение FAppStyle::Get().GetBrush(NAME_UnpinnedBrush)
```

<a id="sym-1085569"></a>

## SPinnedWidget::IsPinned

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 89 · function

```
bool SPinnedWidget::IsPinned() const
```

AST · строки 89–92

```
91 Возвращает WeakTreeItem.IsValid() && WeakColumn.IsValid() ? WeakColumn.Pin()->IsItemPinned(*WeakTreeItem.Pin()) : false
```

<a id="sym-1085570"></a>

## SPinnedWidget::HandleClick

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 94 · function

```
FReply SPinnedWidget::HandleClick() const
```

AST · строки 94–129

```
96 Если (!WeakTreeItem.IsValid() || !WeakOutliner.IsValid())
98   Возвращает FReply::Unhandled()
101 Объявляет — const auto Outliner = WeakOutliner.Pin();
102 Объявляет — const auto TreeItem = WeakTreeItem.Pin();
103 Объявляет — const auto& Tree = Outliner->GetTree();
105 Если (!IsPinned())
107   Если (Tree.IsItemSelected(TreeItem.ToSharedRef()))
109     Вызывает Outliner->PinSelectedItems()
111   Иначе
113     Вызывает Outliner->PinItems({ TreeItem })
116 Иначе
118   Если (Tree.IsItemSelected(TreeItem.ToSharedRef()))
120     Вызывает Outliner->UnpinSelectedItems()
122   Иначе
124     Вызывает Outliner->UnpinItems({ TreeItem })
128 Возвращает FReply::Handled()
```

<a id="sym-1085571"></a>

## SPinnedWidget::OnMouseButtonDoubleClick

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 131 · function

```
FReply SPinnedWidget::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат HandleClick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает HandleClick()
```

<a id="sym-1085572"></a>

## SPinnedWidget::OnMouseButtonDown

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 136 · function

```
FReply SPinnedWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 136–145

```
138 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
140   Объявляет — FReply Reply = HandleClick();
141   Возвращает Reply.PreventThrottling()
144 Возвращает FReply::Unhandled()
```

<a id="sym-1085573"></a>

## SPinnedWidget::GetBrush

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 147 · function

```
const FSlateBrush * SPinnedWidget::GetBrush() const
```

AST · строки 147–150

```
149 Возвращает IsPinned() ? PinnedBrush : UnpinnedBrush
```

<a id="sym-1085574"></a>

## SPinnedWidget::GetForegroundColor

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 152 · function

```
FSlateColor SPinnedWidget::GetForegroundColor() const
```

AST · строки 152–167

```
154 Объявляет — const auto Outliner = WeakOutliner.Pin();
155 Объявляет — const auto TreeItem = WeakTreeItem.Pin();
156 Объявляет — const bool bIsSelected = Outliner->GetTree().IsItemSelected(TreeItem.ToSharedRef());
158 Если (!IsPinned())
160   Если (!Row->IsHovered() && !bIsSelected)
162     Возвращает FLinearColor::Transparent
166 Возвращает IsHovered() ? FSlateColor::UseForeground() : FSlateColor::UseSubduedForeground()
```

<a id="sym-1085575"></a>

## FSceneOutlinerPinnedColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 184 · function

```
FName FSceneOutlinerPinnedColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает GetID()
```

<a id="sym-1085576"></a>

## FSceneOutlinerPinnedColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 189 · function

```
SHeaderRow::FColumn::FArguments FSceneOutlinerPinnedColumn::ConstructHeaderRowColumn()
```

AST · строки 189–203

```
191 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("SceneOutlinerForceLoadColumnToolTip", "Force Load: Keep the selected items loaded in the editor even when they don't overlap a loaded World Partition region."), nullptr, "Shared/MenuEntries/SceneOutliner_ActorBrowsingMode", "ForceLoadTooltip")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &FSceneOutlinerPinnedColumn::GetHeaderIcon) ]
```

<a id="sym-1085577"></a>

## FSceneOutlinerPinnedColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 205 · function

```
const TSharedRef<SWidget> FSceneOutlinerPinnedColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 205–219

```
207 Если (TreeItem->ShouldShowPinnedState())
209   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SPinnedWidget, WeakSceneOutliner, TreeItem, SharedThis(this), &Row) .ToolTip(IDocumentation::Get()->CreateToolTip(LOCTEXT("SceneOutlinerForceLoadWidgetTooltip", "Toggles Force Load: Keep the selected items loaded in the editor even when they don't overlap a loaded World Partition region."), nullptr, "Shared/MenuEntries/SceneOutliner_ActorBrowsingMode", "ForceLoadTooltip")) ]
218 Возвращает SNullWidget::NullWidget
```

<a id="sym-1085578"></a>

## FSceneOutlinerPinnedColumn::Tick

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 221 · function

```
void FSceneOutlinerPinnedColumn::Tick(double InCurrentTime,float InDeltaTime)
```

Передаёт управление PinnedStateCache.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–224

```
223 Вызывает PinnedStateCache.Empty()
```

<a id="sym-1085579"></a>

## FSceneOutlinerPinnedColumn::IsItemPinned

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 226 · function

```
bool FSceneOutlinerPinnedColumn::IsItemPinned(const ISceneOutlinerTreeItem & Item) const
```

Возвращает результат PinnedStateCache.GetPinnedState с аргументами Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает PinnedStateCache.GetPinnedState(Item)
```

<a id="sym-1085580"></a>

## FSceneOutlinerPinnedColumn::GetHeaderIcon

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.cpp, строка 231 · function

```
const FSlateBrush * FSceneOutlinerPinnedColumn::GetHeaderIcon() const
```

AST · строки 231–234

```
233 Возвращает FAppStyle::Get().GetBrush("Icons.Unpinned")
```

<a id="sym-1085581"></a>

## FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::CheckChildren

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 21 · prototype

```
bool FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::CheckChildren(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085563)

Комментарий исходника

```
Recursive over the children and check the pinned state
```

<a id="sym-1085582"></a>

## FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::GetPinnedState

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 23 · prototype

```
bool FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::GetPinnedState(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085564)

Комментарий исходника

```
Get or cache the pinned state of an item
```

<a id="sym-1085583"></a>

## FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::Empty

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 26 · prototype

```
void FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedStateCache::Empty()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085565)

Комментарий исходника

```
Clear the cache
```

<a id="sym-1085584"></a>

## FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 32 · function

```
FSceneOutlinerPinnedColumn::FSceneOutlinerPinnedColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 32–32

```
32 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
32 Пустое тело функции.
```

<a id="sym-1085585"></a>

## FSceneOutlinerPinnedColumn::~FSceneOutlinerPinnedColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 34 · prototype

```
FSceneOutlinerPinnedColumn::~FSceneOutlinerPinnedColumn()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1085586"></a>

## FSceneOutlinerPinnedColumn::GetID

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 36 · function

```
FName FSceneOutlinerPinnedColumn::GetID()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::Pinned без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает FSceneOutlinerBuiltInColumnTypes::Pinned()
```

<a id="sym-1085587"></a>

## FSceneOutlinerPinnedColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 39 · prototype

```
FName FSceneOutlinerPinnedColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085575)

Комментарий исходника

```
Begin ISceneOutlinerColumn Implementation
```

<a id="sym-1085588"></a>

## FSceneOutlinerPinnedColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 40 · prototype

```
SHeaderRow::FColumn::FArguments FSceneOutlinerPinnedColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085576)

<a id="sym-1085589"></a>

## FSceneOutlinerPinnedColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 41 · prototype

```
const TSharedRef<SWidget> FSceneOutlinerPinnedColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085577)

<a id="sym-1085590"></a>

## FSceneOutlinerPinnedColumn::Tick

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 42 · prototype

```
void FSceneOutlinerPinnedColumn::Tick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085578)

<a id="sym-1085591"></a>

## FSceneOutlinerPinnedColumn::SupportsSorting

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 43 · function

```
bool FSceneOutlinerPinnedColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1085592"></a>

## FSceneOutlinerPinnedColumn::IsItemPinned

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 46 · prototype

```
bool FSceneOutlinerPinnedColumn::IsItemPinned(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085579)

<a id="sym-1085593"></a>

## FSceneOutlinerPinnedColumn::GetHeaderIcon

Source/Editor/SceneOutliner/Private/SceneOutlinerPinnedColumn.h, строка 48 · prototype

```
const FSlateBrush * FSceneOutlinerPinnedColumn::GetHeaderIcon() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085580)

<a id="sym-1085594"></a>

## FSceneOutlinerSCCHandler::FSceneOutlinerSCCHandler

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 18 · function

```
FSceneOutlinerSCCHandler::FSceneOutlinerSCCHandler()
```

AST · строки 18–24

```
20 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::LoadModulePtr<FLevelEditorModule>("LevelEditor"))
22   Вызывает LevelEditorModule->OnMapChanged().AddRaw(this, &FSceneOutlinerSCCHandler::OnMapChanged)
```

<a id="sym-1085595"></a>

## FSceneOutlinerSCCHandler::~FSceneOutlinerSCCHandler

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 26 · function

```
FSceneOutlinerSCCHandler::~FSceneOutlinerSCCHandler()
```

AST · строки 26–32

```
28 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::LoadModulePtr<FLevelEditorModule>("LevelEditor"))
30   Вызывает LevelEditorModule->OnMapChanged().RemoveAll(this)
```

<a id="sym-1085596"></a>

## FSceneOutlinerSCCHandler::GetItemSourceControl

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 34 · function

```
TSharedPtr<FSceneOutlinerTreeItemSCC> FSceneOutlinerSCCHandler::GetItemSourceControl(const FSceneOutlinerTreeItemPtr & InItem) const
```

AST · строки 34–45

```
36 Объявляет — TSharedPtr<FSceneOutlinerTreeItemSCC>* Result = ItemSourceControls.Find(InItem);
37 Если (!Result)
39   Записывает в Result значение &ItemSourceControls.Add(InItem, MakeShared<FSceneOutlinerTreeItemSCC>(InItem))
40   Вызывает (*Result)->Initialize()
43 Вызывает check(Result)
44 Возвращает *Result
```

<a id="sym-1085597"></a>

## FSceneOutlinerSCCHandler::AddSourceControlMenuOptions

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 47 · function

```
bool FSceneOutlinerSCCHandler::AddSourceControlMenuOptions(UToolMenu * Menu,TArray<FSceneOutlinerTreeItemPtr> InSelectedItems)
```

AST · строки 47–93

```
49 Записывает в SelectedItems значение InSelectedItems
51 Вызывает CacheCanExecuteVars()
53 Если (ISourceControlModule::Get().IsEnabled() || FUncontrolledChangelistsModule::Get().IsEnabled())
55   Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetContextSourceControl");
57   Если (bCanExecuteSCC)
60     Вызывает Section.AddSubMenu( "SourceControlSubMenu", LOCTEXT("SourceControlSubMenuLabel", "Revision Control"), LOCTEXT("SourceControlSubMenuToolTip", "Revision control actions."), FNewToolMenuDelegate::CreateSP(this, &FSceneOutlinerSCCHandler::FillSourceControlSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::CanExecuteSourceControlActions ) ), EUserInterfaceActionType::Button, false, FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon", FRevisionControlStyleManager::GetStyleSetName() , "RevisionControl.Icon.ConnectedBadge") )
74   Иначе
77     Вызывает Section.AddMenuEntry( "SourceControlSubMenu", LOCTEXT("SourceControlSubMenuLabel", "Revision Control"), LOCTEXT("SourceControlSubMenuDisabledToolTip", "Disabled because one or more selected items are not external packages."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Icon"), FUIAction( FExecuteAction(), FCanExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::CanExecuteSCC ) ) )
89   Возвращает true
92 Возвращает false
```

<a id="sym-1085598"></a>

## FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevert

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 95 · function

```
bool FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevert() const
```

AST · строки 95–105

```
97 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.Revert.EnableFromSceneOutliner")))
99   Возвращает CVar->GetBool()
101 Иначе
103   Возвращает false
```

<a id="sym-1085599"></a>

## FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevertUnsaved

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 107 · function

```
bool FSceneOutlinerSCCHandler::AllowExecuteSourceControlRevertUnsaved() const
```

AST · строки 107–117

```
109 Если (IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("SourceControl.RevertUnsaved.Enable")))
111   Возвращает CVar->GetBool()
113 Иначе
115   Возвращает false
```

<a id="sym-1085600"></a>

## FSceneOutlinerSCCHandler::CanExecuteSourceControlActions

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 119 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSourceControlActions() const
```

AST · строки 119–122

```
121 Возвращает SelectedItems.Num() > 0
```

<a id="sym-1085601"></a>

## FSceneOutlinerSCCHandler::CacheCanExecuteVars

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 124 · function

```
void FSceneOutlinerSCCHandler::CacheCanExecuteVars()
```

AST · строки 124–206

```
126 Записывает в bCanExecuteSCC значение true
127 Записывает в bCanExecuteSCCCheckOut значение false
128 Записывает в bCanExecuteSCCCheckIn значение false
129 Записывает в bCanExecuteSCCRevert значение false
130 Записывает в bCanExecuteSCCHistory значение false
131 Записывает в bUsesSnapshots значение false
132 Записывает в bUsesChangelists значение false
134 Объявляет — const bool bAllowRevert = AllowExecuteSourceControlRevert();
135 Объявляет — const bool bAllowRevertUnsaved = AllowExecuteSourceControlRevertUnsaved();
137 Если ( ISourceControlModule::Get().IsEnabled() || FUncontrolledChangelistsModule::Get().IsEnabled())
139   Перебор — for (FSceneOutlinerTreeItemPtr SelectedItem : SelectedItems)
141     Объявляет — TSharedPtr<FSceneOutlinerTreeItemSCC> SourceControl = GetItemSourceControl(SelectedItem);
142     Если (SourceControl == nullptr)
144       Переходит к следующей итерации — continue;
147     Если (!SourceControl->HasValidPackage())
150       Записывает в bCanExecuteSCC значение false
156       Переходит к следующей итерации — continue;
160     Объявляет — FSourceControlStatePtr SourceControlState = SourceControl->GetSourceControlState();
161     Если (SourceControlState.IsValid())
163       Если ( SourceControlState->CanCheckout() )
165         Записывает в bCanExecuteSCCCheckOut значение true
168       Если ( SourceControlState->IsSourceControlled() && !SourceControlState->IsAdded() )
170         Записывает в bCanExecuteSCCHistory значение true
173       Если ( SourceControlState->CanCheckIn() )
175         Записывает в bCanExecuteSCCCheckIn значение true
178       Если ( bAllowRevert )
180         Если ( SourceControlState->CanRevert() )
182           Записывает в bCanExecuteSCCRevert значение true
184         Иначе
184           Если ( bAllowRevertUnsaved )
187             Если (UPackage* Package = SourceControl->GetPackage())
189               Если (Package->IsDirty())
191                 Записывает в bCanExecuteSCCRevert значение true
199   Если (ISourceControlModule::Get().GetProvider().IsAvailable())
201     Объявляет — ISourceControlProvider& Provider = ISourceControlModule::Get().GetProvider();
202     Записывает в bUsesSnapshots значение Provider.UsesSnapshots()
203     Записывает в bUsesChangelists значение Provider.UsesChangelists()
```

<a id="sym-1085602"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCC

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 208 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSCC() const
```

AST · строки 208–211

```
210 Возвращает bCanExecuteSCC
```

<a id="sym-1085603"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCCheckOut

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 213 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCCheckOut() const
```

AST · строки 213–216

```
215 Возвращает bCanExecuteSCCCheckOut
```

<a id="sym-1085604"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCCheckIn

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 218 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCCheckIn() const
```

AST · строки 218–221

```
220 Возвращает bCanExecuteSCCCheckIn && !bUsesSnapshots
```

<a id="sym-1085605"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCRevert

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 223 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCRevert() const
```

AST · строки 223–226

```
225 Возвращает bCanExecuteSCCRevert
```

<a id="sym-1085606"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCHistory

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 228 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCHistory() const
```

AST · строки 228–231

```
230 Возвращает bCanExecuteSCCHistory
```

<a id="sym-1085607"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCRefresh

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 233 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCRefresh() const
```

AST · строки 233–236

```
235 Возвращает ISourceControlModule::Get().IsEnabled()
```

<a id="sym-1085608"></a>

## FSceneOutlinerSCCHandler::CanExecuteSCCShowInChangelist

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 238 · function

```
bool FSceneOutlinerSCCHandler::CanExecuteSCCShowInChangelist() const
```

AST · строки 238–241

```
240 Возвращает bUsesChangelists
```

<a id="sym-1085609"></a>

## FSceneOutlinerSCCHandler::FillSourceControlSubMenu

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 243 · function

```
void FSceneOutlinerSCCHandler::FillSourceControlSubMenu(UToolMenu * Menu)
```

AST · строки 243–328

```
245 Объявляет — FToolMenuSection& Section = Menu->AddSection("AssetSourceControlActions", LOCTEXT("AssetSourceControlActionsMenuHeading", "Revision Control"));
247 Если ( CanExecuteSCCCheckOut() )
249   Вызывает Section.AddMenuEntry( "SCCCheckOut", LOCTEXT("SCCCheckOut", "Check Out"), LOCTEXT("SCCCheckOutTooltip", "Checks out the selected asset from revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.CheckOut"), FUIAction( FExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::ExecuteSCCCheckOut ), FCanExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::CanExecuteSCCCheckOut ) ) )
261 Если ( CanExecuteSCCCheckIn() )
263   Вызывает Section.AddMenuEntry( "SCCCheckIn", LOCTEXT("SCCCheckIn", "Check In"), LOCTEXT("SCCCheckInTooltip", "Checks in the selected asset to revision control."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Submit"), FUIAction( FExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::ExecuteSCCCheckIn ), FCanExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::CanExecuteSCCCheckIn ) ) )
275 Вызывает Section.AddMenuEntry( "SCCRefresh", LOCTEXT("SCCRefresh", "Refresh"), LOCTEXT("SCCRefreshTooltip", "Updates the revision control status of the asset."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.Refresh"), FUIAction( FExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::ExecuteSCCRefresh ), FCanExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::CanExecuteSCCRefresh ) ) )
286 Если ( CanExecuteSCCHistory() )
288   Вызывает Section.AddMenuEntry( "SCCHistory", LOCTEXT("SCCHistory", "History"), LOCTEXT("SCCHistoryTooltip", "Displays the revision control revision history of the selected asset."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.Actions.History"), FUIAction( FExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::ExecuteSCCHistory ), FCanExecuteAction::CreateSP( this, &FSceneOutlinerSCCHandler::CanExecuteSCCHistory ) ) )
300 Если (CanExecuteSCCRevert())
302   Вызывает Section.AddMenuEntry( "SCCRevert", LOCTEXT("SCCRevert", "Revert"), LOCTEXT("SCCRevertTooltip", "Reverts the item to the state it was before it was checked out."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SourceControl.Actions.Revert"), FUIAction( FExecuteAction::CreateSP(this, &FSceneOutlinerSCCHandler::ExecuteSCCRevert), FCanExecuteAction::CreateSP(this, &FSceneOutlinerSCCHandler::CanExecuteSCCRevert) ) )
314 Если (CanExecuteSCCShowInChangelist())
316   Вызывает Section.AddSeparator(NAME_None)
317   Вызывает Section.AddMenuEntry( "SCCFindInChangelist", LOCTEXT("SCCShowInChangelist", "Show in Changelist"), LOCTEXT("SCCShowInChangelistTooltip", "Show the selected assets in the Changelist window."), FSlateIcon(FRevisionControlStyleManager::GetStyleSetName(), "RevisionControl.ChangelistsTab"), FUIAction( FExecuteAction::CreateSP(this, &FSceneOutlinerSCCHandler::ExecuteSCCShowInChangelist), FCanExecuteAction::CreateSP(this, &FSceneOutlinerSCCHandler::CanExecuteSCCShowInChangelist) ) )
```

<a id="sym-1085610"></a>

## FSceneOutlinerSCCHandler::GetSelectedPackageNames

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 330 · function

```
void FSceneOutlinerSCCHandler::GetSelectedPackageNames(TArray<FString> & OutPackageNames) const
```

AST · строки 330–346

```
332 Перебор — for (FSceneOutlinerTreeItemPtr SelectedItem : SelectedItems)
334   Объявляет — const TSharedPtr<FSceneOutlinerTreeItemSCC> SourceControl = GetItemSourceControl(SelectedItem);
335   Если (SourceControl == nullptr)
337     Переходит к следующей итерации — continue;
340   Объявляет — FString PackageName = SourceControl->GetPackageName();
341   Если (!PackageName.IsEmpty())
343     Вызывает OutPackageNames.Add(PackageName)
```

<a id="sym-1085611"></a>

## FSceneOutlinerSCCHandler::GetSelectedPackages

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 348 · function

```
void FSceneOutlinerSCCHandler::GetSelectedPackages(TArray<UPackage * > & OutPackages) const
```

AST · строки 348–369

```
350 Перебор — for (FSceneOutlinerTreeItemPtr SelectedItem : SelectedItems)
352   Объявляет — const TSharedPtr<FSceneOutlinerTreeItemSCC> SourceControl = GetItemSourceControl(SelectedItem);
353   Если (SourceControl == nullptr)
355     Переходит к следующей итерации — continue;
358   Если (UPackage* Package = SourceControl->GetPackage())
360     Вызывает OutPackages.Add(Package)
361     Переходит к следующей итерации — continue;
363   Если (UPackage* Package = SourceControl->LoadPackage())
365     Вызывает OutPackages.Add(Package)
366     Переходит к следующей итерации — continue;
```

<a id="sym-1085612"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCShowInChangelist

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 371 · function

```
void FSceneOutlinerSCCHandler::ExecuteSCCShowInChangelist()
```

AST · строки 371–377

```
373 Объявляет — TArray<FString> PackageNames;
374 Вызывает GetSelectedPackageNames(PackageNames)
376 Вызывает ISourceControlWindowsModule::Get().SelectFiles(SourceControlHelpers::PackageFilenames(PackageNames))
```

<a id="sym-1085613"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCRefresh

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 379 · function

```
void FSceneOutlinerSCCHandler::ExecuteSCCRefresh()
```

AST · строки 379–388

```
381 Объявляет — TArray<FString> PackageNames;
382 Вызывает GetSelectedPackageNames(PackageNames)
384 Объявляет — TSharedPtr<FUpdateStatus, ESPMode::ThreadSafe> Operation = ISourceControlOperation::Create<FUpdateStatus>();
385 Вызывает Operation->SetForceUpdate(true)
387 Вызывает ISourceControlModule::Get().GetProvider().Execute(Operation.ToSharedRef(), SourceControlHelpers::PackageFilenames(PackageNames), EConcurrency::Asynchronous)
```

<a id="sym-1085614"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCCheckOut

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 390 · function

```
void FSceneOutlinerSCCHandler::ExecuteSCCCheckOut()
```

AST · строки 390–399

```
392 Объявляет — TArray<FString> PackagesToCheckOut;
393 Вызывает GetSelectedPackageNames(PackagesToCheckOut)
395 Если ( PackagesToCheckOut.Num() > 0 )
397   Вызывает FEditorFileUtils::CheckoutPackages(PackagesToCheckOut, nullptr, /*bErrorIfAlreadyCheckedOut=*/false)
```

<a id="sym-1085615"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCCheckIn

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 401 · function

```
void FSceneOutlinerSCCHandler::ExecuteSCCCheckIn()
```

AST · строки 401–434

```
403 Объявляет — TArray<UPackage*> Packages;
404 Вызывает GetSelectedPackages(Packages)
407 Объявляет — const FEditorFileUtils::EPromptReturnCode UserResponse = FEditorFileUtils::PromptForCheckoutAndSave( Packages, true, true );
411 Объявляет — const bool bShouldProceed = ( UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Success || UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Declined );
412 Если ( bShouldProceed )
414   Объявляет — TArray<FString> PackageNames;
415   Вызывает GetSelectedPackageNames(PackageNames)
417   Объявляет — const bool bUseSourceControlStateCache = true;
418   Объявляет — const bool bCheckinGood = FSourceControlWindows::PromptForCheckin(bUseSourceControlStateCache, PackageNames);
420   Если (!bCheckinGood)
422     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "SCC_Checkin_Failed", "Check-in failed as a result of save failure."))
425 Иначе
429   Если ( UserResponse == FEditorFileUtils::EPromptReturnCode::PR_Failure )
431     Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "SCC_Checkin_Aborted", "Check-in aborted as a result of save failure.") )
```

<a id="sym-1085616"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCRevert

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 436 · function

```
void FSceneOutlinerSCCHandler::ExecuteSCCRevert()
```

AST · строки 436–455

```
438 Объявляет — TArray<UPackage*> PackagesToSave;
439 Вызывает GetSelectedPackages(PackagesToSave)
441 Если (PackagesToSave.Num() > 0)
445   Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, /*bOnlyDirty=*/true)
448 Объявляет — TArray<FString> PackagesToRevert;
449 Вызывает GetSelectedPackageNames(PackagesToRevert)
451 Если (PackagesToRevert.Num() > 0)
453   Вызывает SourceControlHelpers::RevertAndReloadPackages(PackagesToRevert, /*bRevertAll=*/false, /*bReloadWorld=*/true)
```

<a id="sym-1085617"></a>

## FSceneOutlinerSCCHandler::ExecuteSCCHistory

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 457 · function

```
void FSceneOutlinerSCCHandler::ExecuteSCCHistory()
```

AST · строки 457–463

```
459 Объявляет — TArray<FString> PackageNames;
460 Вызывает GetSelectedPackageNames(PackageNames)
462 Вызывает FSourceControlWindows::DisplayRevisionHistory(PackageNames)
```

<a id="sym-1085618"></a>

## FSceneOutlinerSCCHandler::OnMapChanged

Source/Editor/SceneOutliner/Private/SceneOutlinerSCCHandler.cpp, строка 465 · function

```
void FSceneOutlinerSCCHandler::OnMapChanged(UWorld * InWorld,EMapChangeType MapChangedType)
```

AST · строки 465–471

```
467 Если (MapChangedType == EMapChangeType::NewMap)
469   Вызывает ItemSourceControls.Empty()
```

<a id="sym-1085619"></a>

## FSharedSceneOutlinerData::UseDefaultColumns

Source/Editor/SceneOutliner/Private/SceneOutlinerSharedData.cpp, строка 9 · function

```
void FSharedSceneOutlinerData::UseDefaultColumns()
```

AST · строки 9–18

```
11 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
14 Перебор — for (auto& DefaultColumn : SceneOutlinerModule.DefaultColumnMap)
16   Вызывает ColumnMap.Add(DefaultColumn.Key, DefaultColumn.Value)
```

<a id="sym-1085620"></a>

## FSortBasicTest::RunTest

Source/Editor/SceneOutliner/Private/SceneOutlinerSortingTests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FSortBasicTest,"System.Editor.Scene Outliner.SortBasic",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FSortBasicTest::RunTest(const FString & Parameters)
```

AST · строки 11–59

```
13 Объявляет — TArray<SceneOutliner::FNumericStringWrapper> Muddled;
15 Вызывает Muddled.Emplace(TEXT("String 23"))
16 Вызывает Muddled.Emplace(TEXT("String 230"))
17 Вызывает Muddled.Emplace(TEXT("String 110"))
18 Вызывает Muddled.Emplace(TEXT("100"))
19 Вызывает Muddled.Emplace(TEXT("001"))
20 Вызывает Muddled.Emplace(TEXT("1"))
21 Вызывает Muddled.Emplace(TEXT("String 1"))
22 Вызывает Muddled.Emplace(TEXT("String 10"))
23 Вызывает Muddled.Emplace(TEXT("a 1 b"))
24 Вызывает Muddled.Emplace(TEXT("a 20 c"))
25 Вызывает Muddled.Emplace(TEXT("a 001 b 6"))
26 Вызывает Muddled.Emplace(TEXT("a 001 b 5"))
27 Вызывает Muddled.Emplace(TEXT("a 10 b"))
28 Вызывает Muddled.Emplace(TEXT("abc 123"))
29 Вызывает Muddled.Emplace(TEXT("xyz 456"))
32 Объявляет — TArray<SceneOutliner::FNumericStringWrapper> Sorted;
34 Вызывает Sorted.Emplace(TEXT("1"))
35 Вызывает Sorted.Emplace(TEXT("001"))
36 Вызывает Sorted.Emplace(TEXT("100"))
38 Вызывает Sorted.Emplace(TEXT("a 1 b"))
39 Вызывает Sorted.Emplace(TEXT("a 001 b 5"))
40 Вызывает Sorted.Emplace(TEXT("a 001 b 6"))
41 Вызывает Sorted.Emplace(TEXT("a 10 b"))
42 Вызывает Sorted.Emplace(TEXT("a 20 c"))
44 Вызывает Sorted.Emplace(TEXT("abc 123"))
46 Вызывает Sorted.Emplace(TEXT("String 1"))
47 Вызывает Sorted.Emplace(TEXT("String 10"))
48 Вызывает Sorted.Emplace(TEXT("String 23"))
49 Вызывает Sorted.Emplace(TEXT("String 110"))
50 Вызывает Sorted.Emplace(TEXT("String 230"))
52 Вызывает Sorted.Emplace(TEXT("xyz 456"))
54 Вызывает Muddled.Sort([](const SceneOutliner::FNumericStringWrapper& A, const SceneOutliner::FNumericStringWrapper& B){ return A < B; })
58 Возвращает Sorted == Muddled
```

<a id="sym-1085621"></a>

## FSortBasicTest::RunTest::__anon233e75fe0102

Source/Editor/SceneOutliner/Private/SceneOutlinerSortingTests.cpp, строка 54 · function

```
FSortBasicTest::RunTest::__anon233e75fe0102(const SceneOutliner::FNumericStringWrapper& A, const SceneOutliner::FNumericStringWrapper& B)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — []
55 Возвращает A < B
```

<a id="sym-1085622"></a>

## FSceneOutlinerSourceControlColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerSourceControlColumn.cpp, строка 19 · function

```
FName FSceneOutlinerSourceControlColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает GetID()
```

<a id="sym-1085623"></a>

## FSceneOutlinerSourceControlColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerSourceControlColumn.cpp, строка 24 · function

```
SHeaderRow::FColumn::FArguments FSceneOutlinerSourceControlColumn::ConstructHeaderRowColumn()
```

AST · строки 24–42

```
26 Объявляет — TSharedRef<SLayeredImage> HeaderRowIcon = SNew(SLayeredImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon"));
30 Вызывает HeaderRowIcon->AddLayer(TAttribute<const FSlateBrush*>::CreateSP(this, &FSceneOutlinerSourceControlColumn::GetHeaderIconBadge))
32 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(GetDisplayName()) [ HeaderRowIcon ]
```

<a id="sym-1085624"></a>

## FSceneOutlinerSourceControlColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerSourceControlColumn.cpp, строка 44 · function

```
const TSharedRef<SWidget> FSceneOutlinerSourceControlColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 44–60

```
46 Объявляет — TSharedPtr<FSceneOutlinerTreeItemSCC> SourceControl = WeakSceneOutliner.Pin()->GetItemSourceControl(TreeItem);
47 Если (SourceControl.IsValid() && SourceControl->HasValidPackage())
49   Объявляет — TSharedRef<SSourceControlWidget> Widget = SNew(SSourceControlWidget, SourceControl);
51   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Widget ]
59 Возвращает SNullWidget::NullWidget
```

<a id="sym-1085625"></a>

## FSceneOutlinerSourceControlColumn::GetHeaderIconBadge

Source/Editor/SceneOutliner/Private/SceneOutlinerSourceControlColumn.cpp, строка 62 · function

```
const FSlateBrush * FSceneOutlinerSourceControlColumn::GetHeaderIconBadge() const
```

AST · строки 62–72

```
64 Если (ISourceControlModule::Get().IsEnabled())
66   Возвращает FRevisionControlStyleManager::Get().GetBrush("RevisionControl.Icon.ConnectedBadge")
68 Иначе
70   Возвращает nullptr
```

<a id="sym-1085626"></a>

## FSceneOutlinerCommonLabelData::GetForegroundColor

Source/Editor/SceneOutliner/Private/SceneOutlinerStandaloneTypes.cpp, строка 20 · function

```
TOptional<FLinearColor> FSceneOutlinerCommonLabelData::GetForegroundColor(TWeakPtr<ISceneOutliner> WeakSceneOutliner,const ISceneOutlinerTreeItem & TreeItem)
```

AST · строки 20–78

```
22 Если (!TreeItem.IsValid())
24   Возвращает DarkColor
28 Если (FSlateApplication::Get().IsDragDropping())
30   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = FSlateApplication::Get().GetDragDroppingContent();
32   Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(*DragDropOp);
34   Если (const TSharedPtr<ISceneOutliner> Outliner = WeakSceneOutliner.Pin())
36     Если (Outliner->GetMode()->ParseDragDrop(DraggedObjects, *DragDropOp) && !Outliner->GetMode()->ValidateDrop(TreeItem, DraggedObjects).IsValid())
38       Возвращает DarkColor
41   Иначе
43     Возвращает DarkColor
47 Если (!TreeItem.CanInteract())
49   Возвращает DarkColor
52 Если (const FActorTreeItem* ActorTreeItem = TreeItem.CastTo<FActorTreeItem>())
54   Объявляет — AActor* Actor = ActorTreeItem->Actor.Get();
56   Если (!Actor)
59     Возвращает FLinearColor(0.2f, 0.2f, 0.25f)
62   Объявляет — UWorld* OwningWorld = Actor->GetWorld();
63   Если (!OwningWorld)
66     Возвращает FLinearColor(0.2f, 0.2f, 0.25f)
69   Объявляет — const bool bRepresentingPIEWorld = Actor->GetWorld()->IsPlayInEditor();
70   Если (bRepresentingPIEWorld && !ActorTreeItem->bExistsInCurrentWorldAndPIE)
73     Возвращает FLinearColor(0.9f, 0.8f, 0.4f)
77 Возвращает TOptional<FLinearColor>()
```

<a id="sym-1085627"></a>

## FSceneOutlinerCommonLabelData::GetForegroundColor

Source/Editor/SceneOutliner/Private/SceneOutlinerStandaloneTypes.cpp, строка 80 · function

```
TOptional<FLinearColor> FSceneOutlinerCommonLabelData::GetForegroundColor(const ISceneOutlinerTreeItem & TreeItem) const
```

Возвращает результат GetForegroundColor с аргументами WeakSceneOutliner, TreeItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает GetForegroundColor(WeakSceneOutliner, TreeItem)
```

<a id="sym-1085628"></a>

## FSceneOutlinerCommonLabelData::CanExecuteRenameRequest

Source/Editor/SceneOutliner/Private/SceneOutlinerStandaloneTypes.cpp, строка 85 · function

```
bool FSceneOutlinerCommonLabelData::CanExecuteRenameRequest(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 85–92

```
87 Если (const ISceneOutliner* SceneOutliner = WeakSceneOutliner.Pin().Get())
89   Возвращает SceneOutliner->CanExecuteRenameRequest(Item)
91 Возвращает false
```

<a id="sym-1085629"></a>

## FTextInfoColumn::CreateTextInfoColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 13 · function

```
TSharedRef<ISceneOutlinerColumn> FTextInfoColumn::CreateTextInfoColumn(ISceneOutliner & Outliner,const FName InColumnName,const FGetTextForItem InGetTextForItem,const FText InColumnToolTip)
```

AST · строки 13–16

```
15 Возвращает TSharedRef<ISceneOutlinerColumn>(MakeShareable(new FTextInfoColumn(Outliner, InColumnName, InGetTextForItem, InColumnToolTip)))
```

<a id="sym-1085630"></a>

## FTextInfoColumn::FTextInfoColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 18 · function

```
FTextInfoColumn::FTextInfoColumn(ISceneOutliner & Outliner,const FName InColumnName,const FGetTextForItem & InGetTextForItem,const FText InColumnToolTip)
```

AST · строки 18–25

```
18 Инициализирует — : ColumnName(InColumnName), ColumnToolTip(InColumnToolTip), SceneOutlinerWeak(StaticCastSharedRef<ISceneOutliner>(Outliner.AsShared())), GetTextForItem(InGetTextForItem)
23 Пустое тело функции.
```

<a id="sym-1085631"></a>

## FTextInfoColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 27 · function

```
FName FTextInfoColumn::GetColumnID()
```

AST · строки 27–30

```
29 Возвращает ColumnName
```

<a id="sym-1085632"></a>

## FTextInfoColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 32 · function

```
SHeaderRow::FColumn::FArguments FTextInfoColumn::ConstructHeaderRowColumn()
```

AST · строки 32–38

```
34 Возвращает SHeaderRow::Column(ColumnName) .DefaultTooltip(!ColumnToolTip.IsEmptyOrWhitespace() ? ColumnToolTip : TAttribute<FText>()) .FillWidth(2) .HeaderComboVisibility(EHeaderComboVisibility::OnHover)
```

<a id="sym-1085633"></a>

## FTextInfoColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 40 · function

```
const TSharedRef<SWidget> FTextInfoColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 40–61

```
42 Объявляет — auto SceneOutliner = SceneOutlinerWeak.Pin();
43 Вызывает check(SceneOutliner.IsValid())
45 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
47 Объявляет — TSharedRef<STextBlock> MainText = SNew(STextBlock) .Text(this, &FTextInfoColumn::GetInfoForItem, TWeakPtr<ISceneOutlinerTreeItem>(TreeItem)) .HighlightText(SceneOutliner->GetFilterHighlightText()) .ColorAndOpacity(FSlateColor::UseSubduedForeground());
52 Операция — HorizontalBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(8, 0, 0, 0) [ MainText ]
60 Возвращает HorizontalBox
```

<a id="sym-1085634"></a>

## FTextInfoColumn::PopulateSearchStrings

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 63 · function

```
void FTextInfoColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

AST · строки 63–70

```
65 Объявляет — FString String = GetTextForItem.Execute(Item);
66 Если (String.Len())
68   Вызывает OutSearchStrings.Add(MoveTemp(String))
```

<a id="sym-1085635"></a>

## FTextInfoColumn::SupportsSorting

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 72 · function

```
bool FTextInfoColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–75

```
74 Возвращает true
```

<a id="sym-1085636"></a>

## FTextInfoColumn::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 77 · function

```
void FTextInfoColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 77–82

```
79 Вызывает FSceneOutlinerSortHelper<FString>() .Primary([this](const ISceneOutlinerTreeItem& Item) { return GetTextForItem.Execute(Item); }, SortMode) .Sort(RootItems)
```

<a id="sym-1085637"></a>

## FTextInfoColumn::SortItems::__anon4f7727040102

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 80 · function

```
FTextInfoColumn::SortItems::__anon4f7727040102(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [this]
80 Возвращает GetTextForItem.Execute(Item)
```

<a id="sym-1085638"></a>

## FTextInfoColumn::GetInfoForItem

Source/Editor/SceneOutliner/Private/SceneOutlinerTextInfoColumn.cpp, строка 84 · function

```
FText FTextInfoColumn::GetInfoForItem(TWeakPtr<ISceneOutlinerTreeItem> TreeItem) const
```

AST · строки 84–88

```
86 Объявляет — auto Item = TreeItem.Pin();
87 Возвращает Item.IsValid() ? FText::FromString(GetTextForItem.Execute(*Item)) : FText::GetEmpty()
```

<a id="sym-1085639"></a>

## FSceneOutlinerTreeItemSCC::FSceneOutlinerTreeItemSCC

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 17 · function

```
FSceneOutlinerTreeItemSCC::FSceneOutlinerTreeItemSCC(FSceneOutlinerTreeItemPtr InTreeItemPtr)
```

Выполняет присваивание TreeItemPtr из InTreeItemPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в TreeItemPtr значение InTreeItemPtr
```

<a id="sym-1085640"></a>

## FSceneOutlinerTreeItemSCC::~FSceneOutlinerTreeItemSCC

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 22 · function

```
FSceneOutlinerTreeItemSCC::~FSceneOutlinerTreeItemSCC()
```

AST · строки 22–31

```
24 Если (FUncontrolledChangelistsModule::IsAvailable())
26   Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistModule = FUncontrolledChangelistsModule::Get();
27   Вызывает UncontrolledChangelistModule.OnUncontrolledChangelistModuleChanged.Remove(UncontrolledChangelistChangedHandle)
30 Вызывает DisconnectSourceControl()
```

<a id="sym-1085641"></a>

## FSceneOutlinerTreeItemSCC::Initialize

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 33 · function

```
void FSceneOutlinerTreeItemSCC::Initialize()
```

AST · строки 33–80

```
35 Если (TreeItemPtr.IsValid())
37   Записывает в ExternalPackageName значение TreeItemPtr->GetPackageName()
38   Записывает в ExternalPackageFileName значение !ExternalPackageName.IsEmpty() ? USourceControlHelpers::PackageFilename(ExternalPackageName) : FString()
40   Если (FActorTreeItem* ActorItem = TreeItemPtr->CastTo<FActorTreeItem>())
42     Если (AActor* Actor = ActorItem->Actor.Get())
44       Записывает в ActorPackingModeChangedDelegateHandle значение Actor->OnPackagingModeChanged.AddLambda([this](AActor* InActor, bool bExternal) { if (bExternal) { ExternalPackageName = InActor->GetExternalPackage()->GetName(); ExternalPackageFileName = USourceControlHelpers::PackageFilename(ExternalPackageName); ConnectSourceControl(); } else { ExternalPackageName = FString(); ExternalPackageFileName = FString(); DisconnectSourceControl(); } })
62   Если (!ExternalPackageFileName.IsEmpty())
64     Вызывает ConnectSourceControl()
68 Объявляет — FUncontrolledChangelistsModule& UncontrolledChangelistModule = FUncontrolledChangelistsModule::Get();
70 Записывает в UncontrolledChangelistChangedHandle значение UncontrolledChangelistModule.OnUncontrolledChangelistModuleChanged.AddLambda([this, WeakThis = AsWeak()]() { if (WeakThis.IsValid()) { HandleUncontrolledChangelistsStateChanged(); } })
79 Вызывает HandleUncontrolledChangelistsStateChanged()
```

<a id="sym-1085642"></a>

## FSceneOutlinerTreeItemSCC::Initialize::__anon5f43415d0102

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 45 · function

```
FSceneOutlinerTreeItemSCC::Initialize::__anon5f43415d0102(AActor* InActor, bool bExternal)
```

Лямбда AST · строки 45–58

```
44 Захват лямбды — [this]
46 Если (bExternal)
48   Записывает в ExternalPackageName значение InActor->GetExternalPackage()->GetName()
49   Записывает в ExternalPackageFileName значение USourceControlHelpers::PackageFilename(ExternalPackageName)
50   Вызывает ConnectSourceControl()
52 Иначе
54   Записывает в ExternalPackageName значение FString()
55   Записывает в ExternalPackageFileName значение FString()
56   Вызывает DisconnectSourceControl()
```

<a id="sym-1085643"></a>

## FSceneOutlinerTreeItemSCC::Initialize::__anon5f43415d0202

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 71 · function

```
FSceneOutlinerTreeItemSCC::Initialize::__anon5f43415d0202()
```

Лямбда AST · строки 71–76

```
70 Захват лямбды — [this, WeakThis = AsWeak()]
72 Если (WeakThis.IsValid())
74   Вызывает HandleUncontrolledChangelistsStateChanged()
```

<a id="sym-1085644"></a>

## FSceneOutlinerTreeItemSCC::GetSourceControlState

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 82 · function

```
FSourceControlStatePtr FSceneOutlinerTreeItemSCC::GetSourceControlState()
```

AST · строки 82–85

```
84 Возвращает ISourceControlModule::Get().GetProvider().GetState(ExternalPackageFileName, EStateCacheUsage::Use)
```

<a id="sym-1085645"></a>

## FSceneOutlinerTreeItemSCC::RefreshSourceControlState

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 87 · function

```
FSourceControlStatePtr FSceneOutlinerTreeItemSCC::RefreshSourceControlState()
```

AST · строки 87–90

```
89 Возвращает ISourceControlModule::Get().GetProvider().GetState(ExternalPackageFileName, EStateCacheUsage::ForceUpdate)
```

<a id="sym-1085646"></a>

## FSceneOutlinerTreeItemSCC::GetPackage

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 92 · function

```
UPackage * FSceneOutlinerTreeItemSCC::GetPackage() const
```

Возвращает результат FindPackage с аргументами nullptr, *ExternalPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает FindPackage(nullptr, *ExternalPackageName)
```

<a id="sym-1085647"></a>

## FSceneOutlinerTreeItemSCC::LoadPackage

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 97 · function

```
UPackage * FSceneOutlinerTreeItemSCC::LoadPackage() const
```

Возвращает результат UPackageTools::LoadPackage с аргументами ExternalPackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает UPackageTools::LoadPackage(ExternalPackageName)
```

<a id="sym-1085648"></a>

## FSceneOutlinerTreeItemSCC::ConnectSourceControl

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 102 · function

```
void FSceneOutlinerTreeItemSCC::ConnectSourceControl()
```

AST · строки 102–142

```
104 Вызывает check(!ExternalPackageFileName.IsEmpty())
106 Объявляет — ISourceControlModule& SCCModule = ISourceControlModule::Get();
108 Записывает в SourceControlProviderChangedDelegateHandle значение SCCModule.RegisterProviderChanged(FSourceControlProviderChanged::FDelegate::CreateLambda([this, WeakThis = AsWeak()](ISourceControlProvider& OldProvider, ISourceControlProvider& NewProvider) { if (WeakThis.IsValid()) { HandleSourceControlProviderChanged(OldProvider, NewProvider); } }))
116 Записывает в SourceControlStateChangedDelegateHandle значение SCCModule.GetProvider().RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateLambda([this, WeakThis = AsWeak()]() { if (WeakThis.IsValid()) { HandleSourceControlStateChanged(EStateCacheUsage::Use); } }))
125 Объявляет — FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(ExternalPackageFileName, EStateCacheUsage::Use);
126 Если (SourceControlState.IsValid() && !SourceControlState->IsUnknown())
128   Вызывает BroadcastNewState(SourceControlState)
130 Иначе
130   Если (UPackage* Package = GetPackage())
133     Если (Package->GetHasBeenEndLoaded())
135       Вызывает SCCModule.QueueStatusUpdate(ExternalPackageFileName)
138   Иначе
140     Вызывает SCCModule.QueueStatusUpdate(ExternalPackageFileName)
```

<a id="sym-1085649"></a>

## FSceneOutlinerTreeItemSCC::ConnectSourceControl::__anon5f43415d0302

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 109 · function

```
FSceneOutlinerTreeItemSCC::ConnectSourceControl::__anon5f43415d0302(ISourceControlProvider& OldProvider, ISourceControlProvider& NewProvider)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [this, WeakThis = AsWeak()]
110 Если (WeakThis.IsValid())
112   Вызывает HandleSourceControlProviderChanged(OldProvider, NewProvider)
```

<a id="sym-1085650"></a>

## FSceneOutlinerTreeItemSCC::ConnectSourceControl::__anon5f43415d0402

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 117 · function

```
FSceneOutlinerTreeItemSCC::ConnectSourceControl::__anon5f43415d0402()
```

Лямбда AST · строки 117–122

```
116 Захват лямбды — [this, WeakThis = AsWeak()]
118 Если (WeakThis.IsValid())
120   Вызывает HandleSourceControlStateChanged(EStateCacheUsage::Use)
```

<a id="sym-1085651"></a>

## FSceneOutlinerTreeItemSCC::DisconnectSourceControl

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 144 · function

```
void FSceneOutlinerTreeItemSCC::DisconnectSourceControl()
```

AST · строки 144–158

```
146 Если (TreeItemPtr.IsValid())
148   Если (FActorTreeItem* ActorItem = TreeItemPtr->CastTo<FActorTreeItem>())
150     Если (AActor* Actor = ActorItem->Actor.Get())
152       Вызывает Actor->OnPackagingModeChanged.Remove(ActorPackingModeChangedDelegateHandle)
156 Вызывает ISourceControlModule::Get().GetProvider().UnregisterSourceControlStateChanged_Handle(SourceControlStateChangedDelegateHandle)
157 Вызывает ISourceControlModule::Get().UnregisterProviderChanged(SourceControlProviderChangedDelegateHandle)
```

<a id="sym-1085652"></a>

## FSceneOutlinerTreeItemSCC::HandleSourceControlStateChanged

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 160 · function

```
void FSceneOutlinerTreeItemSCC::HandleSourceControlStateChanged(EStateCacheUsage::Type CacheUsage)
```

AST · строки 160–169

```
162 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSceneOutlinerTreeItemSCC::HandleSourceControlStateChanged)
164 Объявляет — FSourceControlStatePtr SourceControlState = ISourceControlModule::Get().GetProvider().GetState(ExternalPackageFileName, CacheUsage);
165 Если (SourceControlState.IsValid())
167   Вызывает BroadcastNewState(SourceControlState)
```

<a id="sym-1085653"></a>

## FSceneOutlinerTreeItemSCC::HandleSourceControlProviderChanged

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 171 · function

```
void FSceneOutlinerTreeItemSCC::HandleSourceControlProviderChanged(ISourceControlProvider & OldProvider,ISourceControlProvider & NewProvider)
```

AST · строки 171–194

```
173 Вызывает OldProvider.UnregisterSourceControlStateChanged_Handle(SourceControlStateChangedDelegateHandle)
178 Если (IsEngineExitRequested())
180   Завершает вызов без значения
183 Записывает в SourceControlStateChangedDelegateHandle значение NewProvider.RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateLambda([this, WeakThis = AsWeak()]() { if (WeakThis.IsValid()) { HandleSourceControlStateChanged(EStateCacheUsage::Use); } }))
191 Вызывает BroadcastNewState(nullptr)
193 Вызывает ISourceControlModule::Get().QueueStatusUpdate(ExternalPackageFileName)
```

<a id="sym-1085654"></a>

## FSceneOutlinerTreeItemSCC::HandleSourceControlProviderChanged::__anon5f43415d0502

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 184 · function

```
FSceneOutlinerTreeItemSCC::HandleSourceControlProviderChanged::__anon5f43415d0502()
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [this, WeakThis = AsWeak()]
185 Если (WeakThis.IsValid())
187   Вызывает HandleSourceControlStateChanged(EStateCacheUsage::Use)
```

<a id="sym-1085655"></a>

## FSceneOutlinerTreeItemSCC::BroadcastNewState

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 196 · function

```
void FSceneOutlinerTreeItemSCC::BroadcastNewState(FSourceControlStatePtr SourceControlState)
```

Передаёт управление OnSourceControlStateChanged.ExecuteIfBound с аргументами SourceControlState. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает OnSourceControlStateChanged.ExecuteIfBound(SourceControlState)
```

<a id="sym-1085656"></a>

## FSceneOutlinerTreeItemSCC::HandleUncontrolledChangelistsStateChanged

Source/Editor/SceneOutliner/Private/SceneOutlinerTreeItemSCC.cpp, строка 201 · function

```
void FSceneOutlinerTreeItemSCC::HandleUncontrolledChangelistsStateChanged()
```

AST · строки 201–223

```
203 Объявляет — TSharedPtr<FUncontrolledChangelistState> PrevUncontrolledChangelistState = UncontrolledChangelistState;
205 Записывает в UncontrolledChangelistState значение nullptr
207 Объявляет — TArray<FUncontrolledChangelistStateRef> UncontrolledChangelistStates = FUncontrolledChangelistsModule::Get().GetChangelistStates();
209 Перебор — for (const TSharedRef<FUncontrolledChangelistState>& UncontrolledChangelistStateRef : UncontrolledChangelistStates)
211   Если (UncontrolledChangelistStateRef->ContainsFilename(ExternalPackageFileName))
213     Записывает в UncontrolledChangelistState значение UncontrolledChangelistStateRef
214     Выходит из ближайшего цикла или switch — break;
219 Если (UncontrolledChangelistState != PrevUncontrolledChangelistState)
221   Вызывает OnUncontrolledChangelistsStateChanged.ExecuteIfBound(UncontrolledChangelistState)
```

<a id="sym-1085657"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 18 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 18–18

```
18 Возвращает true
```

<a id="sym-1085658"></a>

## SUnsavedActorWidget::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 24 · function

```
SUnsavedActorWidget::SLATE_BEGIN_ARGS(SUnsavedActorWidget)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1085659"></a>

## SUnsavedActorWidget::~SUnsavedActorWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 27 · prototype

```
SLATE_END_ARGS () SUnsavedActorWidget::~SUnsavedActorWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-1085660"></a>

## SUnsavedActorWidget::Construct

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 30 · prototype

```
void SUnsavedActorWidget::Construct(const FArguments & InArgs,TWeakPtr<ISceneOutlinerTreeItem> InWeakTreeItem)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085666)

Комментарий исходника

```
Construct this widget
```

<a id="sym-1085661"></a>

## SUnsavedActorWidget::IsUnsaved

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 32 · prototype

```
bool SUnsavedActorWidget::IsUnsaved() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085670)

<a id="sym-1085662"></a>

## SUnsavedActorWidget::OnUnsavedAssetAdded

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 34 · prototype

```
void SUnsavedActorWidget::OnUnsavedAssetAdded(const FString & FileAbsPathname)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085671)

<a id="sym-1085663"></a>

## SUnsavedActorWidget::OnUnsavedAssetRemoved

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 35 · prototype

```
void SUnsavedActorWidget::OnUnsavedAssetRemoved(const FString & FileAbsPathname)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085672)

<a id="sym-1085664"></a>

## SUnsavedActorWidget::UpdateImage

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 38 · prototype

```
void SUnsavedActorWidget::UpdateImage()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085673)

<a id="sym-1085665"></a>

## SUnsavedActorWidget::UpdateExternalPackageFilename

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 39 · prototype

```
void SUnsavedActorWidget::UpdateExternalPackageFilename()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085669)

<a id="sym-1085666"></a>

## SUnsavedActorWidget::Construct

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 52 · function

```
void SUnsavedActorWidget::Construct(const FArguments & InArgs,TWeakPtr<ISceneOutlinerTreeItem> InWeakTreeItem)
```

AST · строки 52–77

```
54 Записывает в WeakTreeItem значение InWeakTreeItem
56 Вызывает SImage::Construct( SImage::FArguments() .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FStyleDefaults::GetNoBrush()))
61 Вызывает UpdateExternalPackageFilename()
64 Если (FActorTreeItem* ActorItem = WeakTreeItem.Pin()->CastTo<FActorTreeItem>())
66   Если (AActor* Actor = ActorItem->Actor.Get())
68     Записывает в OnPackagingModeChangedHandle значение Actor->OnPackagingModeChanged.AddLambda([WeakThis = AsWeak()](AActor* InActor, bool bExternal) { if (TSharedPtr<SUnsavedActorWidget> This = StaticCastSharedPtr<SUnsavedActorWidget>(WeakThis.Pin())) { This->UpdateExternalPackageFilename(); } })
```

<a id="sym-1085667"></a>

## SUnsavedActorWidget::Construct::__anonb6fe25090102

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 69 · function

```
SUnsavedActorWidget::Construct::__anonb6fe25090102(AActor* InActor, bool bExternal)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — [WeakThis = AsWeak()]
70 Если (TSharedPtr<SUnsavedActorWidget> This = StaticCastSharedPtr<SUnsavedActorWidget>(WeakThis.Pin()))
72   Вызывает This->UpdateExternalPackageFilename()
```

<a id="sym-1085668"></a>

## SUnsavedActorWidget::~SUnsavedActorWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 79 · function

```
SUnsavedActorWidget::~SUnsavedActorWidget()
```

AST · строки 79–94

```
81 Если (FActorTreeItem* ActorItem = WeakTreeItem.IsValid() ? WeakTreeItem.Pin()->CastTo<FActorTreeItem>() : nullptr)
83   Если (AActor* Actor = ActorItem->Actor.Get())
85     Вызывает Actor->OnPackagingModeChanged.Remove(OnPackagingModeChangedHandle)
89 Если (FUnsavedAssetsTrackerModule* UnsavedAssetsTrackerModule = FModuleManager::GetModulePtr<FUnsavedAssetsTrackerModule>("UnsavedAssetsTracker"))
91   Вызывает UnsavedAssetsTrackerModule->OnUnsavedAssetAdded.Remove(OnUnsavedAssetAddedHandle)
92   Вызывает UnsavedAssetsTrackerModule->OnUnsavedAssetRemoved.Remove(OnUnsavedAssetRemovedHandle)
```

<a id="sym-1085669"></a>

## SUnsavedActorWidget::UpdateExternalPackageFilename

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 96 · function

```
void SUnsavedActorWidget::UpdateExternalPackageFilename()
```

AST · строки 96–124

```
98 Объявляет — const bool bWasExternal = !ExternalPackageFilename.IsEmpty();
100 Объявляет — const FString ExternalPackageName = WeakTreeItem.IsValid() ? WeakTreeItem.Pin()->GetPackageName() : FString();
101 Записывает в ExternalPackageFilename значение !ExternalPackageName.IsEmpty() ? USourceControlHelpers::PackageFilename(ExternalPackageName) : FString()
103 Объявляет — FUnsavedAssetsTrackerModule& UnsavedAssetsTrackerModule = FUnsavedAssetsTrackerModule::Get();
106 Если (bWasExternal && ExternalPackageFilename.IsEmpty())
108   Вызывает UnsavedAssetsTrackerModule.OnUnsavedAssetAdded.Remove(OnUnsavedAssetAddedHandle)
109   Вызывает OnUnsavedAssetAddedHandle.Reset()
111   Вызывает UnsavedAssetsTrackerModule.OnUnsavedAssetRemoved.Remove(OnUnsavedAssetRemovedHandle)
112   Вызывает OnUnsavedAssetRemovedHandle.Reset()
114 Иначе
114   Если (!bWasExternal && !ExternalPackageFilename.IsEmpty())
116     Записывает в OnUnsavedAssetAddedHandle значение UnsavedAssetsTrackerModule.OnUnsavedAssetAdded.AddSP(this, &SUnsavedActorWidget::OnUnsavedAssetAdded)
117     Записывает в OnUnsavedAssetRemovedHandle значение UnsavedAssetsTrackerModule.OnUnsavedAssetRemoved.AddSP(this, &SUnsavedActorWidget::OnUnsavedAssetRemoved)
120 Записывает в bIsUnsaved значение UnsavedAssetsTrackerModule.IsAssetUnsaved(ExternalPackageFilename)
121 Записывает в bIsSavable значение !ExternalPackageFilename.IsEmpty()
123 Вызывает UpdateImage()
```

<a id="sym-1085670"></a>

## SUnsavedActorWidget::IsUnsaved

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 126 · function

```
bool SUnsavedActorWidget::IsUnsaved() const
```

AST · строки 126–129

```
128 Возвращает bIsUnsaved
```

<a id="sym-1085671"></a>

## SUnsavedActorWidget::OnUnsavedAssetAdded

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 131 · function

```
void SUnsavedActorWidget::OnUnsavedAssetAdded(const FString & FileAbsPathname)
```

AST с фрагментами · строки 131–141

```
133 Если (FileAbsPathname == ExternalPackageFilename)
136   Вызывает check(!bIsUnsaved)
137   Записывает в bIsUnsaved значение true
139   Вызывает UpdateImage()
```

<a id="sym-1085672"></a>

## SUnsavedActorWidget::OnUnsavedAssetRemoved

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 143 · function

```
void SUnsavedActorWidget::OnUnsavedAssetRemoved(const FString & FileAbsPathname)
```

AST с фрагментами · строки 143–153

```
145 Если (FileAbsPathname == ExternalPackageFilename)
148   Вызывает check(bIsUnsaved)
149   Записывает в bIsUnsaved значение false
151   Вызывает UpdateImage()
```

<a id="sym-1085673"></a>

## SUnsavedActorWidget::UpdateImage

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 155 · function

```
void SUnsavedActorWidget::UpdateImage()
```

AST · строки 155–169

```
157 Если (bIsUnsaved)
159   Вызывает SetImage(FAppStyle::GetBrush("Icons.DirtyBadge"))
161 Иначе
161   Если (bIsSavable)
163     Вызывает SetImage(FAppStyle::GetBrush("Icons.SaveableBadge"))
165   Иначе
167     Вызывает SetImage(nullptr)
```

<a id="sym-1085674"></a>

## FSceneOutlinerActorUnsavedColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 172 · function

```
FName FSceneOutlinerActorUnsavedColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает GetID()
```

<a id="sym-1085675"></a>

## FSceneOutlinerActorUnsavedColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 177 · function

```
SHeaderRow::FColumn::FArguments FSceneOutlinerActorUnsavedColumn::ConstructHeaderRowColumn()
```

AST · строки 177–191

```
179 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(GetDisplayName()) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.DirtyBadge")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-1085676"></a>

## FSceneOutlinerActorUnsavedColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 193 · function

```
const TSharedRef<SWidget> FSceneOutlinerActorUnsavedColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 193–203

```
195 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SUnsavedActorWidget, TreeItem.ToWeakPtr()) ]
```

<a id="sym-1085677"></a>

## FSceneOutlinerActorUnsavedColumn::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 205 · function

```
void FSceneOutlinerActorUnsavedColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 205–221

```
207 Объявляет — FUnsavedAssetsTrackerModule& UnsavedAssetsTrackerModule = FUnsavedAssetsTrackerModule::Get();
208 Вызывает FSceneOutlinerSortHelper<bool, SceneOutliner::FNumericStringWrapper>() /** Sort by unsaved first */ .Primary([UnsavedAssetsTrackerModule](const ISceneOutlinerTreeItem& Item) { if (const FString PackageName = Item.GetPackageName(); !PackageName.IsEmpty()) { return !UnsavedAssetsTrackerModule.IsAssetUnsaved(USourceControlHelpers::PackageFilename(PackageName)); } return true; }, SortMode) /** Then by type */ .Secondary([this](const ISceneOutlinerTreeItem& Item){ return SceneOutliner::FNumericStringWrapper(Item.GetDisplayString()); }, SortMode) .Sort(RootItems)
```

<a id="sym-1085678"></a>

## FSceneOutlinerActorUnsavedColumn::SortItems::__anonb6fe25090202

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 211 · function

```
FSceneOutlinerActorUnsavedColumn::SortItems::__anonb6fe25090202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 211–217

```
210 Захват лямбды — [UnsavedAssetsTrackerModule]
212 Если (const FString PackageName = Item.GetPackageName(); !PackageName.IsEmpty())
214   Возвращает !UnsavedAssetsTrackerModule.IsAssetUnsaved(USourceControlHelpers::PackageFilename(PackageName))
216 Возвращает true
```

<a id="sym-1085679"></a>

## FSceneOutlinerActorUnsavedColumn::SortItems::__anonb6fe25090302

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.cpp, строка 219 · function

```
FSceneOutlinerActorUnsavedColumn::SortItems::__anonb6fe25090302(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [this]
219 Возвращает SceneOutliner::FNumericStringWrapper(Item.GetDisplayString())
```

<a id="sym-1085680"></a>

## FSceneOutlinerActorUnsavedColumn::FSceneOutlinerActorUnsavedColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 18 · function

```
FSceneOutlinerActorUnsavedColumn::FSceneOutlinerActorUnsavedColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 18–18

```
18 Инициализирует — : WeakOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
18 Пустое тело функции.
```

<a id="sym-1085681"></a>

## FSceneOutlinerActorUnsavedColumn::~FSceneOutlinerActorUnsavedColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 19 · prototype

```
FSceneOutlinerActorUnsavedColumn::~FSceneOutlinerActorUnsavedColumn()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1085682"></a>

## FSceneOutlinerActorUnsavedColumn::GetID

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 21 · function

```
FName FSceneOutlinerActorUnsavedColumn::GetID()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::Unsaved без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает FSceneOutlinerBuiltInColumnTypes::Unsaved()
```

<a id="sym-1085683"></a>

## FSceneOutlinerActorUnsavedColumn::GetDisplayName

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 22 · function

```
FText FSceneOutlinerActorUnsavedColumn::GetDisplayName()
```

Возвращает результат FSceneOutlinerBuiltInColumnTypes::Unsaved_Localized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FSceneOutlinerBuiltInColumnTypes::Unsaved_Localized()
```

<a id="sym-1085684"></a>

## FSceneOutlinerActorUnsavedColumn::GetColumnID

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 26 · prototype

```
FName FSceneOutlinerActorUnsavedColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085674)

Комментарий исходника

```

Begin ISceneOutlinerColumn Implementation
```

<a id="sym-1085685"></a>

## FSceneOutlinerActorUnsavedColumn::ConstructHeaderRowColumn

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 27 · prototype

```
SHeaderRow::FColumn::FArguments FSceneOutlinerActorUnsavedColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085675)

<a id="sym-1085686"></a>

## FSceneOutlinerActorUnsavedColumn::ConstructRowWidget

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 28 · prototype

```
const TSharedRef<SWidget> FSceneOutlinerActorUnsavedColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085676)

<a id="sym-1085687"></a>

## FSceneOutlinerActorUnsavedColumn::SupportsSorting

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 29 · function

```
bool FSceneOutlinerActorUnsavedColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1085688"></a>

## FSceneOutlinerActorUnsavedColumn::SortItems

Source/Editor/SceneOutliner/Private/SceneOutlinerUnsavedColumn.h, строка 30 · prototype

```
void FSceneOutlinerActorUnsavedColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085677)

<a id="sym-1085689"></a>

## SceneOutliner::GetWorldDescription

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 26 · function

```
FText SceneOutliner::GetWorldDescription(UWorld * World)
```

AST · строки 26–74

```
28 Объявляет — FText Description;
29 Если (World)
31   Объявляет — FText PostFix;
32   Объявляет — const FWorldContext* WorldContext = nullptr;
33   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
35     Если (Context.World() == World)
37       Записывает в WorldContext значение &Context
38       Выходит из ближайшего цикла или switch — break;
42   Если (World->WorldType == EWorldType::PIE)
44     Выбор ветви — switch (World->GetNetMode())
46       Ветка NM_Client
47         Если (WorldContext)
49           Записывает в PostFix значение FText::Format(LOCTEXT("ClientPostfixFormat", "(Client {0})"), FText::AsNumber(WorldContext->PIEInstance - 1))
51         Иначе
53           Записывает в PostFix значение LOCTEXT("ClientPostfix", "(Client)")
55         Выходит из ближайшего цикла или switch — break;
56       Ветка NM_DedicatedServer
57       Ветка NM_ListenServer
58         Записывает в PostFix значение LOCTEXT("ServerPostfix", "(Server)")
59         Выходит из ближайшего цикла или switch — break;
60       Ветка NM_Standalone
61         Записывает в PostFix значение LOCTEXT("PlayInEditorPostfix", "(Play In Editor)")
62         Выходит из ближайшего цикла или switch — break;
65   Иначе
65     Если (World->WorldType == EWorldType::Editor)
67       Записывает в PostFix значение LOCTEXT("EditorPostfix", "(Editor)")
70   Записывает в Description значение FText::Format(LOCTEXT("WorldFormat", "{0} {1}"), FText::FromString(World->GetFName().GetPlainNameString()), PostFix)
73 Возвращает Description
```

<a id="sym-1085690"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 83 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–83

```
83 Возвращает true
```

<a id="sym-1085691"></a>

## SWorldTreeLabel::SLATE_BEGIN_ARGS

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 88 · function

```
SWorldTreeLabel::SLATE_BEGIN_ARGS(SWorldTreeLabel)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1085692"></a>

## SWorldTreeLabel::SLATE_END_ARGS

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 89 · function

```
SWorldTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 89–135

```
93 Записывает в TreeItemPtr значение StaticCastSharedRef<FWorldTreeItem>(WorldItem.AsShared())
94 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
96 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(UWorld::StaticClass())) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("WorldIcon_Tooltip", "World")) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SWorldTreeLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SWorldTreeLabel::GetForegroundColorInternal) .OnDoubleClicked(this, &SWorldTreeLabel::HandleDoubleClick) .ToolTip(IDocumentation::Get()->CreateToolTip( TAttribute<FText>(this, &SWorldTreeLabel::GetTooltipText), nullptr, TEXT("Shared/LevelEditor/SceneOutliner"), TEXT("WorldSettingsLabel") )) ] ]
134 Вызывает SetForegroundColor(TAttribute<FSlateColor>::CreateRaw(this, &SWorldTreeLabel::GetForegroundColorInternal))
```

<a id="sym-1085693"></a>

## SWorldTreeLabel::GetDisplayText

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 140 · function

```
FText SWorldTreeLabel::GetDisplayText() const
```

AST · строки 140–144

```
142 Объявляет — auto Item = TreeItemPtr.Pin();
143 Возвращает Item.IsValid() ? FText::FromString(Item->GetDisplayString()) : FText()
```

<a id="sym-1085694"></a>

## SWorldTreeLabel::GetTooltipText

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 146 · function

```
FText SWorldTreeLabel::GetTooltipText() const
```

AST · строки 146–158

```
148 Объявляет — auto Item = TreeItemPtr.Pin();
149 Объявляет — FText PersistentLevelDisplayName = Item.IsValid() ? FText::FromString(Item->GetWorldName()) : FText();
150 Если (Item.IsValid() && Item->CanInteract())
152   Возвращает FText::Format(LOCTEXT("WorldLabel_Tooltip", "The {0} level. Double-click to edit World Settings."), PersistentLevelDisplayName)
154 Иначе
156   Возвращает FText::Format(LOCTEXT("WorldLabel_TooltipNonInteractive", "The {0} level."), PersistentLevelDisplayName)
```

<a id="sym-1085695"></a>

## SWorldTreeLabel::GetForegroundColorInternal

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 164 · function

```
FSlateColor SWorldTreeLabel::GetForegroundColorInternal() const
```

AST · строки 164–172

```
166 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItemPtr.Pin()))
168   Возвращает BaseColor.GetValue()
171 Возвращает FSlateColor::UseForeground()
```

<a id="sym-1085696"></a>

## SWorldTreeLabel::HandleDoubleClick

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 174 · function

```
FReply SWorldTreeLabel::HandleDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & PointerEvent) const
```

AST · строки 174–182

```
176 Объявляет — auto Item = TreeItemPtr.Pin();
177 Если (Item.IsValid() && Item->CanInteract())
179   Вызывает Item->OpenWorldSettings()
181 Возвращает FReply::Handled()
```

<a id="sym-1085697"></a>

## FWorldTreeItem::FWorldTreeItem

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 185 · function

```
FWorldTreeItem::FWorldTreeItem(UWorld * InWorld)
```

AST · строки 185–190

```
186 Инициализирует — : ISceneOutlinerTreeItem(Type) , World(InWorld) , ID(InWorld)
189 Пустое тело функции.
```

<a id="sym-1085698"></a>

## FWorldTreeItem::FWorldTreeItem

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 192 · function

```
FWorldTreeItem::FWorldTreeItem(TWeakObjectPtr<UWorld> InWorld)
```

AST · строки 192–197

```
193 Инициализирует — : ISceneOutlinerTreeItem(Type) , World(InWorld) , ID(InWorld.Get())
196 Пустое тело функции.
```

<a id="sym-1085699"></a>

## FWorldTreeItem::GetID

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 199 · function

```
FSceneOutlinerTreeItemID FWorldTreeItem::GetID() const
```

AST · строки 199–202

```
201 Возвращает ID
```

<a id="sym-1085700"></a>

## FWorldTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 204 · function

```
FString FWorldTreeItem::GetDisplayString() const
```

AST · строки 204–211

```
206 Если (UWorld* WorldPtr = World.Get())
208   Возвращает SceneOutliner::GetWorldDescription(WorldPtr).ToString()
210 Возвращает FString()
```

<a id="sym-1085701"></a>

## FWorldTreeItem::GetWorldName

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 213 · function

```
FString FWorldTreeItem::GetWorldName() const
```

AST · строки 213–220

```
215 Если (UWorld* WorldPtr = World.Get())
217   Возвращает World->GetFName().GetPlainNameString()
219 Возвращает FString()
```

<a id="sym-1085702"></a>

## FWorldTreeItem::CanInteract

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 222 · function

```
bool FWorldTreeItem::CanInteract() const
```

AST · строки 222–229

```
224 Если (UWorld* WorldPtr = World.Get())
226   Возвращает Flags.bInteractive && WorldPtr->WorldType == EWorldType::Editor
228 Возвращает Flags.bInteractive
```

<a id="sym-1085703"></a>

## FWorldTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 231 · function

```
void FWorldTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

AST · строки 231–260

```
233 Объявляет — auto SharedOutliner = StaticCastSharedRef<SSceneOutliner>(Outliner.AsShared());
234 Объявляет — UWorld* WorldPtr = World.Get();
236 Если (WorldPtr)
239   Перебор — for (TPair<FName, FContextMenuProviderFunc> ContextMenuProvider : ContextMenuProviders)
241     Вызывает ContextMenuProvider.Value(WorldPtr, Menu)
245 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
248 Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(Section, Outliner)
250 Объявляет — const FSlateIcon FindInContentBrowserIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser");
251 Вызывает Section.AddMenuEntry("BrowseToWorld", LOCTEXT("BrowseToWorld", "Browse to Asset"), FText(), FindInContentBrowserIcon, FUIAction(FExecuteAction::CreateSP(this, &FWorldTreeItem::BrowseToAsset), FCanExecuteAction::CreateSP(this, &FWorldTreeItem::CanBrowseToAsset)))
254 Объявляет — const FSlateIcon WorldSettingsIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.WorldProperties.Tab");
255 Вызывает Section.AddMenuEntry("OpenWorldSettings", LOCTEXT("OpenWorldSettings", "World Settings"), FText(), WorldSettingsIcon, FExecuteAction::CreateSP(this, &FWorldTreeItem::OpenWorldSettings))
258 Объявляет — ULevel* Level = WorldPtr ? WorldPtr->PersistentLevel.Get() : nullptr;
259 Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCleanupFolders(Section, Level)
```

<a id="sym-1085704"></a>

## FWorldTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 262 · function

```
TSharedRef<SWidget> FWorldTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SWorldTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает SNew(SWorldTreeLabel, *this, Outliner, InRow)
```

<a id="sym-1085705"></a>

## FWorldTreeItem::OpenWorldSettings

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 267 · function

```
void FWorldTreeItem::OpenWorldSettings() const
```

AST · строки 267–271

```
269 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( TEXT("LevelEditor") );
270 Вызывает LevelEditorModule.GetLevelEditorTabManager()->TryInvokeTab(FName("WorldSettingsTab"))
```

<a id="sym-1085706"></a>

## FWorldTreeItem::BrowseToAsset

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 273 · function

```
void FWorldTreeItem::BrowseToAsset() const
```

AST · строки 273–279

```
275 Если (CanBrowseToAsset())
277   Вызывает GEditor->SyncBrowserToObject(World.Get())
```

<a id="sym-1085707"></a>

## FWorldTreeItem::CanBrowseToAsset

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 281 · function

```
bool FWorldTreeItem::CanBrowseToAsset() const
```

AST · строки 281–289

```
283 Если (UWorld* WorldPtr = World.Get())
285   Возвращает !WorldPtr->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor | PKG_NewlyCreated)
288 Возвращает false
```

<a id="sym-1085708"></a>

## FWorldTreeItem::RegisterContextMenuProvider

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 291 · function

```
void FWorldTreeItem::RegisterContextMenuProvider(FName InProviderName,const FContextMenuProviderFunc & InProviderFunc)
```

AST · строки 291–295

```
293 Вызывает check(!ContextMenuProviders.Contains(InProviderName))
294 Вызывает ContextMenuProviders.Add(InProviderName, InProviderFunc)
```

<a id="sym-1085709"></a>

## FWorldTreeItem::UnregisterContextMenuProvider

Source/Editor/SceneOutliner/Private/WorldTreeItem.cpp, строка 297 · function

```
void FWorldTreeItem::UnregisterContextMenuProvider(FName InProviderName)
```

AST · строки 297–300

```
299 Вызывает verify(ContextMenuProviders.Remove(InProviderName))
```

<a id="sym-1085710"></a>

## IActorBaseTreeItem::IActorBaseTreeItem

Source/Editor/SceneOutliner/Public/ActorBaseTreeItem.h, строка 17 · function

```
IActorBaseTreeItem::IActorBaseTreeItem(FSceneOutlinerTreeItemType InType)
```

AST · строки 17–17

```
17 Инициализирует — : ISceneOutlinerTreeItem(InType)
17 Пустое тело функции.
```

<a id="sym-1085711"></a>

## IActorBaseTreeItem::GetGuid

Source/Editor/SceneOutliner/Public/ActorBaseTreeItem.h, строка 22 · prototype

```
const FGuid & IActorBaseTreeItem::GetGuid() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1085712"></a>

## FActorBrowsingMode::FActorBrowsingMode

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 15 · prototype

```
FActorBrowsingMode::FActorBrowsingMode(SSceneOutliner * InSceneOutliner,TWeakObjectPtr<UWorld> InSpecifiedWorldToDisplay=nullptr)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084803)

<a id="sym-1085713"></a>

## FActorBrowsingMode::~FActorBrowsingMode

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 16 · prototype

```
FActorBrowsingMode::~FActorBrowsingMode()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084814)

<a id="sym-1085714"></a>

## FActorBrowsingMode::Rebuild

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 19 · prototype

```
void FActorBrowsingMode::Rebuild()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084815)

Комментарий исходника

```
Begin ISceneOutlinerMode Interface
```

<a id="sym-1085715"></a>

## FActorBrowsingMode::CreateFolderPickerMode

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 20 · prototype

```
FCreateSceneOutlinerMode FActorBrowsingMode::CreateFolderPickerMode(const FFolder::FRootObject & InRootObject=FFolder::GetInvalidRootObject ()) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084903)

<a id="sym-1085716"></a>

## FActorBrowsingMode::InitializeViewMenuExtender

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 21 · prototype

```
void FActorBrowsingMode::InitializeViewMenuExtender(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084825)

<a id="sym-1085717"></a>

## FActorBrowsingMode::CreateContextMenu

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 22 · prototype

```
TSharedPtr<SWidget> FActorBrowsingMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084853)

<a id="sym-1085718"></a>

## FActorBrowsingMode::OnItemAdded

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 23 · prototype

```
void FActorBrowsingMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084854)

<a id="sym-1085719"></a>

## FActorBrowsingMode::OnItemRemoved

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 24 · prototype

```
void FActorBrowsingMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084855)

<a id="sym-1085720"></a>

## FActorBrowsingMode::OnItemSelectionChanged

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 25 · prototype

```
void FActorBrowsingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084860)

<a id="sym-1085721"></a>

## FActorBrowsingMode::OnItemDoubleClick

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 26 · prototype

```
void FActorBrowsingMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084861)

<a id="sym-1085722"></a>

## FActorBrowsingMode::OnFilterTextCommited

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 27 · prototype

```
void FActorBrowsingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084869)

<a id="sym-1085723"></a>

## FActorBrowsingMode::OnItemPassesFilters

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 28 · prototype

```
void FActorBrowsingMode::OnItemPassesFilters(const ISceneOutlinerTreeItem & Item)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084870)

<a id="sym-1085724"></a>

## FActorBrowsingMode::OnKeyDown

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 29 · prototype

```
FReply FActorBrowsingMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084871)

<a id="sym-1085725"></a>

## FActorBrowsingMode::OnDuplicateSelected

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 30 · prototype

```
void FActorBrowsingMode::OnDuplicateSelected()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084906)

<a id="sym-1085726"></a>

## FActorBrowsingMode::HasCustomFolderDoubleClick

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 31 · prototype

```
bool FActorBrowsingMode::HasCustomFolderDoubleClick() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084862)

<a id="sym-1085727"></a>

## FActorBrowsingMode::CanRenameItem

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 32 · prototype

```
bool FActorBrowsingMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084874)

<a id="sym-1085728"></a>

## FActorBrowsingMode::GetStatusText

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 33 · prototype

```
FText FActorBrowsingMode::GetStatusText() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084816)

<a id="sym-1085729"></a>

## FActorBrowsingMode::GetStatusTextColor

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 34 · prototype

```
FSlateColor FActorBrowsingMode::GetStatusTextColor() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084817)

<a id="sym-1085730"></a>

## FActorBrowsingMode::GetSelectionMode

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 35 · function

```
ESelectionMode::Type FActorBrowsingMode::GetSelectionMode() const
```

AST · строки 35–35

```
35 Возвращает ESelectionMode::Multi
```

<a id="sym-1085731"></a>

## FActorBrowsingMode::SupportsKeyboardFocus

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 36 · function

```
bool FActorBrowsingMode::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1085732"></a>

## FActorBrowsingMode::ShouldShowFolders

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 37 · function

```
bool FActorBrowsingMode::ShouldShowFolders() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-1085733"></a>

## FActorBrowsingMode::SupportsCreateNewFolder

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 38 · function

```
bool FActorBrowsingMode::SupportsCreateNewFolder() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1085734"></a>

## FActorBrowsingMode::ShowStatusBar

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 39 · function

```
bool FActorBrowsingMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1085735"></a>

## FActorBrowsingMode::ShowViewButton

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 40 · function

```
bool FActorBrowsingMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1085736"></a>

## FActorBrowsingMode::ShowFilterOptions

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 41 · function

```
bool FActorBrowsingMode::ShowFilterOptions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-1085737"></a>

## FActorBrowsingMode::CanDelete

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 42 · prototype

```
bool FActorBrowsingMode::CanDelete() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084872)

<a id="sym-1085738"></a>

## FActorBrowsingMode::CanRename

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 43 · prototype

```
bool FActorBrowsingMode::CanRename() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084873)

<a id="sym-1085739"></a>

## FActorBrowsingMode::CanCut

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 44 · prototype

```
bool FActorBrowsingMode::CanCut() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084875)

<a id="sym-1085740"></a>

## FActorBrowsingMode::CanCopy

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 45 · prototype

```
bool FActorBrowsingMode::CanCopy() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084876)

<a id="sym-1085741"></a>

## FActorBrowsingMode::CanPaste

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 46 · prototype

```
bool FActorBrowsingMode::CanPaste() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084877)

<a id="sym-1085742"></a>

## FActorBrowsingMode::CanSupportDragAndDrop

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 47 · function

```
bool FActorBrowsingMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1085743"></a>

## FActorBrowsingMode::HasErrors

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 48 · prototype

```
bool FActorBrowsingMode::HasErrors() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084878)

<a id="sym-1085744"></a>

## FActorBrowsingMode::GetErrorsText

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 49 · prototype

```
FText FActorBrowsingMode::GetErrorsText() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084879)

<a id="sym-1085745"></a>

## FActorBrowsingMode::RepairErrors

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 50 · prototype

```
void FActorBrowsingMode::RepairErrors() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084880)

<a id="sym-1085746"></a>

## FActorBrowsingMode::BindCommands

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 51 · prototype

```
void FActorBrowsingMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084881)

<a id="sym-1085747"></a>

## FActorBrowsingMode::CreateNewFolder

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 52 · prototype

```
FFolder FActorBrowsingMode::CreateNewFolder()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084888)

<a id="sym-1085748"></a>

## FActorBrowsingMode::GetFolder

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 53 · prototype

```
FFolder FActorBrowsingMode::GetFolder(const FFolder & ParentPath,const FName & LeafName)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084889)

<a id="sym-1085749"></a>

## FActorBrowsingMode::CreateFolder

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 54 · prototype

```
bool FActorBrowsingMode::CreateFolder(const FFolder & NewFolder)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084890)

<a id="sym-1085750"></a>

## FActorBrowsingMode::ReparentItemToFolder

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 55 · prototype

```
bool FActorBrowsingMode::ReparentItemToFolder(const FFolder & FolderPath,const FSceneOutlinerTreeItemPtr & Item)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084891)

<a id="sym-1085751"></a>

## FActorBrowsingMode::SelectFoldersDescendants

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 56 · prototype

```
void FActorBrowsingMode::SelectFoldersDescendants(const TArray<FFolderTreeItem * > & FolderItems,bool bSelectImmediateChildrenOnly)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084897)

<a id="sym-1085752"></a>

## FActorBrowsingMode::PinItems

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 57 · prototype

```
void FActorBrowsingMode::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084899)

<a id="sym-1085753"></a>

## FActorBrowsingMode::UnpinItems

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 58 · prototype

```
void FActorBrowsingMode::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084901)

<a id="sym-1085754"></a>

## FActorBrowsingMode::CanPinItems

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 59 · prototype

```
bool FActorBrowsingMode::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084898)

<a id="sym-1085755"></a>

## FActorBrowsingMode::CanUnpinItems

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 60 · prototype

```
bool FActorBrowsingMode::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084900)

<a id="sym-1085756"></a>

## FActorBrowsingMode::SynchronizeSelection

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 61 · prototype

```
void FActorBrowsingMode::SynchronizeSelection()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084902)

<a id="sym-1085757"></a>

## FActorBrowsingMode::OnComponentsUpdated

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 68 · prototype

```
void FActorBrowsingMode::OnComponentsUpdated()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084856)

Комментарий исходника

```
Called by the engine when a component is updated
```

<a id="sym-1085758"></a>

## FActorBrowsingMode::OnLevelActorDeleted

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 70 · prototype

```
void FActorBrowsingMode::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084857)

Комментарий исходника

```
Called by the engine when an actor is deleted
```

<a id="sym-1085759"></a>

## FActorBrowsingMode::OnSelectUnloadedActors

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 73 · prototype

```
void FActorBrowsingMode::OnSelectUnloadedActors(const TArray<FGuid> & ActorGuids)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084858)

Комментарий исходника

```
Called by the editor to allow selection of unloaded actors
```

<a id="sym-1085760"></a>

## FActorBrowsingMode::OnActorDescRemoved

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 77 · function

```
void FActorBrowsingMode::OnActorDescRemoved(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1085761"></a>

## FActorBrowsingMode::OnActorDescInstanceRemoved

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 80 · prototype

```
void FActorBrowsingMode::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084859)

Комментарий исходника

```
Called when an actor desc instance is removed
```

<a id="sym-1085762"></a>

## FActorBrowsingMode::OnEditCutActorsBegin

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 83 · prototype

```
void FActorBrowsingMode::OnEditCutActorsBegin()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084907)

Комментарий исходника

```
Called by engine when edit cut actors begins
```

<a id="sym-1085763"></a>

## FActorBrowsingMode::OnEditCutActorsEnd

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 86 · prototype

```
void FActorBrowsingMode::OnEditCutActorsEnd()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084908)

Комментарий исходника

```
Called by engine when edit cut actors ends
```

<a id="sym-1085764"></a>

## FActorBrowsingMode::OnEditCopyActorsBegin

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 89 · prototype

```
void FActorBrowsingMode::OnEditCopyActorsBegin()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084909)

Комментарий исходника

```
Called by engine when edit copy actors begins
```

<a id="sym-1085765"></a>

## FActorBrowsingMode::OnEditCopyActorsEnd

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 92 · prototype

```
void FActorBrowsingMode::OnEditCopyActorsEnd()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084910)

Комментарий исходника

```
Called by engine when edit copy actors ends
```

<a id="sym-1085766"></a>

## FActorBrowsingMode::OnEditPasteActorsBegin

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 95 · prototype

```
void FActorBrowsingMode::OnEditPasteActorsBegin()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084911)

Комментарий исходника

```
Called by engine when edit paste actors begins
```

<a id="sym-1085767"></a>

## FActorBrowsingMode::OnEditPasteActorsEnd

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 98 · prototype

```
void FActorBrowsingMode::OnEditPasteActorsEnd()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084912)

Комментарий исходника

```
Called by engine when edit paste actors ends
```

<a id="sym-1085768"></a>

## FActorBrowsingMode::OnDuplicateActorsBegin

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 101 · prototype

```
void FActorBrowsingMode::OnDuplicateActorsBegin()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084913)

Комментарий исходника

```
Called by engine when edit duplicate actors begins
```

<a id="sym-1085769"></a>

## FActorBrowsingMode::OnDuplicateActorsEnd

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 104 · prototype

```
void FActorBrowsingMode::OnDuplicateActorsEnd()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084914)

Комментарий исходника

```
Called by engine when edit duplicate actors ends
```

<a id="sym-1085770"></a>

## FActorBrowsingMode::OnDeleteActorsBegin

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 107 · prototype

```
void FActorBrowsingMode::OnDeleteActorsBegin()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084915)

Комментарий исходника

```
Called by engine when edit delete actors begins
```

<a id="sym-1085771"></a>

## FActorBrowsingMode::OnDeleteActorsEnd

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 110 · prototype

```
void FActorBrowsingMode::OnDeleteActorsEnd()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084916)

Комментарий исходника

```
Called by engine when edit delete actors ends
```

<a id="sym-1085772"></a>

## FActorBrowsingMode::CompareItemWithClassName

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 113 · prototype

```
bool FActorBrowsingMode::CompareItemWithClassName(SceneOutliner::FilterBarType InItem,const TSet<FTopLevelAssetPath> &) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084920)

Комментарий исходника

```
Function called by the Outliner Filter Bar to compare an item with Type Filters
```

<a id="sym-1085773"></a>

## FActorBrowsingMode::CanExecuteRename

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 116 · prototype

```
bool FActorBrowsingMode::CanExecuteRename()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084886)

Комментарий исходника

```
Check whether the Rename can be executed
```

<a id="sym-1085774"></a>

## FActorBrowsingMode::BuildContextMenu

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 119 · prototype

```
TSharedPtr<SWidget> FActorBrowsingMode::BuildContextMenu()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084851)

Комментарий исходника

```
Build and up the context menu
```

<a id="sym-1085775"></a>

## FActorBrowsingMode::RegisterContextMenu

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 121 · prototype

```
void FActorBrowsingMode::RegisterContextMenu()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084843)

Комментарий исходника

```
Register the context menu with the engine
```

<a id="sym-1085776"></a>

## FActorBrowsingMode::FillDefaultContextBaseMenu

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 122 · prototype

```
void FActorBrowsingMode::FillDefaultContextBaseMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084844)

<a id="sym-1085777"></a>

## FActorBrowsingMode::CanPasteFoldersOnlyFromClipboard

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 123 · prototype

```
bool FActorBrowsingMode::CanPasteFoldersOnlyFromClipboard() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084882)

<a id="sym-1085778"></a>

## FActorBrowsingMode::OnExecuteDelete

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 126 · prototype

```
void FActorBrowsingMode::OnExecuteDelete()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084883)

Комментарий исходника

```
Delete the current selection
```

<a id="sym-1085779"></a>

## FActorBrowsingMode::OnExecuteRefresh

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 129 · prototype

```
void FActorBrowsingMode::OnExecuteRefresh()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084884)

Комментарий исходника

```
Refresh the Outliner
```

<a id="sym-1085780"></a>

## FActorBrowsingMode::OnExecuteRename

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 132 · prototype

```
void FActorBrowsingMode::OnExecuteRename()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084885)

Комментарий исходника

```
Rename the selected Item (Only work with 1 selected Item)
```

<a id="sym-1085781"></a>

## FActorBrowsingMode::SynchronizeSelectedActorDescs

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 134 · prototype

```
void FActorBrowsingMode::SynchronizeSelectedActorDescs()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084887)

<a id="sym-1085782"></a>

## FActorBrowsingMode::OnActorEditorContextSubsystemChanged

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 136 · prototype

```
void FActorBrowsingMode::OnActorEditorContextSubsystemChanged()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084818)

<a id="sym-1085783"></a>

## FActorBrowsingMode::CreateShowOnlySelectedActorsFilter

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 139 · prototype

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateShowOnlySelectedActorsFilter()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084829)

Комментарий исходника

```
Filter factories
```

<a id="sym-1085784"></a>

## FActorBrowsingMode::CreateIsInCurrentLevelFilter

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 140 · prototype

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateIsInCurrentLevelFilter()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084831)

<a id="sym-1085785"></a>

## FActorBrowsingMode::CreateIsInCurrentDataLayersFilter

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 141 · prototype

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateIsInCurrentDataLayersFilter()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084833)

<a id="sym-1085786"></a>

## FActorBrowsingMode::CreateHideComponentsFilter

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 142 · prototype

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateHideComponentsFilter()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084837)

<a id="sym-1085787"></a>

## FActorBrowsingMode::CreateHideUnloadedActorsFilter

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 143 · prototype

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateHideUnloadedActorsFilter()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084839)

<a id="sym-1085788"></a>

## FActorBrowsingMode::CreateHideEmptyFoldersFilter

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 144 · prototype

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateHideEmptyFoldersFilter()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084841)

<a id="sym-1085789"></a>

## FActorBrowsingMode::CreateIsInCurrentContentBundleFilter

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 145 · prototype

```
TSharedRef<FSceneOutlinerFilter> FActorBrowsingMode::CreateIsInCurrentContentBundleFilter()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084835)

<a id="sym-1085790"></a>

## FActorBrowsingMode::OnToggleAlwaysFrameSelection

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 148 · prototype

```
void FActorBrowsingMode::OnToggleAlwaysFrameSelection()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084819)

Комментарий исходника

```
Functions to expose selection framing to the UI
```

<a id="sym-1085791"></a>

## FActorBrowsingMode::ShouldAlwaysFrameSelection

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 149 · prototype

```
bool FActorBrowsingMode::ShouldAlwaysFrameSelection() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084820)

<a id="sym-1085792"></a>

## FActorBrowsingMode::OnToggleHideTemporaryActors

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 151 · prototype

```
void FActorBrowsingMode::OnToggleHideTemporaryActors()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084821)

<a id="sym-1085793"></a>

## FActorBrowsingMode::ShouldHideTemporaryActors

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 152 · prototype

```
bool FActorBrowsingMode::ShouldHideTemporaryActors() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084822)

<a id="sym-1085794"></a>

## FActorBrowsingMode::OnToggleHideLevelInstanceHierarchy

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 154 · prototype

```
void FActorBrowsingMode::OnToggleHideLevelInstanceHierarchy()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084823)

<a id="sym-1085795"></a>

## FActorBrowsingMode::ShouldHideLevelInstanceHierarchy

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 155 · prototype

```
bool FActorBrowsingMode::ShouldHideLevelInstanceHierarchy() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084824)

<a id="sym-1085796"></a>

## FActorBrowsingMode::OnToggleFolderDoubleClickMarkCurrentFolder

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 157 · prototype

```
void FActorBrowsingMode::OnToggleFolderDoubleClickMarkCurrentFolder()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084863)

<a id="sym-1085797"></a>

## FActorBrowsingMode::DoesFolderDoubleClickMarkCurrentFolder

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 158 · prototype

```
bool FActorBrowsingMode::DoesFolderDoubleClickMarkCurrentFolder() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084864)

<a id="sym-1085798"></a>

## FActorBrowsingMode::OnToggleShouldUpdateContentWhileInPIEFocused

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 160 · prototype

```
void FActorBrowsingMode::OnToggleShouldUpdateContentWhileInPIEFocused()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084865)

<a id="sym-1085799"></a>

## FActorBrowsingMode::ShouldUpdateContentWhileInPIEFocused

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 161 · prototype

```
bool FActorBrowsingMode::ShouldUpdateContentWhileInPIEFocused() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084866)

<a id="sym-1085800"></a>

## FActorBrowsingMode::OnToggleCollapseOutlinerTreeOnNewSelection

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 163 · prototype

```
void FActorBrowsingMode::OnToggleCollapseOutlinerTreeOnNewSelection()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084867)

<a id="sym-1085801"></a>

## FActorBrowsingMode::CollapseOutlinerTreeOnNewSelection

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 164 · prototype

```
bool FActorBrowsingMode::CollapseOutlinerTreeOnNewSelection() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084868)

<a id="sym-1085802"></a>

## FActorBrowsingMode::GetMutableConfig

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 171 · prototype

```
struct:FActorBrowsingModeConfig * FActorBrowsingMode::GetMutableConfig()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084917)

Комментарий исходника

```
Get a mutable version of the ActorBrowser config for setting values.
@returns		The config for this ActorBrowser.
@note		If OutlinerIdentifier is not set for this outliner, it is not possible to store settings.
```

<a id="sym-1085803"></a>

## FActorBrowsingMode::GetConstConfig

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 178 · prototype

```
const FActorBrowsingModeConfig * FActorBrowsingMode::GetConstConfig() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084918)

Комментарий исходника

```
Get a const version of the ActorBrowser config for getting values.
@returns		The config for this ActorBrowser.
@note		If OutlinerIdentifier is not set for this outliner, it is not possible to store settings.
```

<a id="sym-1085804"></a>

## FActorBrowsingMode::SaveConfig

Source/Editor/SceneOutliner/Public/ActorBrowsingMode.h, строка 181 · prototype

```
void FActorBrowsingMode::SaveConfig()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084919)

Комментарий исходника

```
Save the config for this ActorBrowser
```

<a id="sym-1085805"></a>

## FActorDescTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 22 · prototype

```
FActorDescTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1085806"></a>

## FActorDescTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 23 · prototype

```
FActorDescTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1085807"></a>

## FActorDescTreeItem::Filter

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 25 · function

```
bool FActorDescTreeItem::Filter(FFilterPredicate Pred) const
```

Возвращает результат Pred.Execute с аргументами *ActorDescHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Pred.Execute(*ActorDescHandle)
```

<a id="sym-1085808"></a>

## FActorDescTreeItem::GetInteractiveState

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 30 · function

```
bool FActorDescTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

Возвращает результат Pred.Execute с аргументами *ActorDescHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Pred.Execute(*ActorDescHandle)
```

<a id="sym-1085809"></a>

## FActorDescTreeItem::ComputeTreeItemID

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 41 · prototype

```
UE_API FSceneOutlinerTreeItemID FActorDescTreeItem::ComputeTreeItemID(FGuid InActorGuid,UActorDescContainerInstance * InContainer)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084944)

<a id="sym-1085810"></a>

## FActorDescTreeItem::ShouldDisplayInOutliner

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 43 · prototype

```
UE_API bool FActorDescTreeItem::ShouldDisplayInOutliner(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084945)

<a id="sym-1085811"></a>

## FActorDescTreeItem::ShouldDisplayInOutliner

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 46 · function

```
bool FActorDescTreeItem::ShouldDisplayInOutliner(const FWorldPartitionActorDesc * ActorDesc)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1085812"></a>

## FActorDescTreeItem::FActorDescTreeItem

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 52 · prototype

```
UE_API FActorDescTreeItem::FActorDescTreeItem(const FGuid & InActorGuid,UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084942)

Комментарий исходника

```
Construct this item from an actor desc
```

<a id="sym-1085813"></a>

## FActorDescTreeItem::FActorDescTreeItem

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 55 · prototype

```
UE_API FActorDescTreeItem::FActorDescTreeItem(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084943)

Комментарий исходника

```
Construct this item from an actor desc instance
```

<a id="sym-1085814"></a>

## FActorDescTreeItem::FActorDescTreeItem

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 58 · function

```
FActorDescTreeItem::FActorDescTreeItem(const FGuid & InActorGuid,class UActorDescContainer * InContainer)
```

AST · строки 58–58

```
58 Инициализирует — : IActorBaseTreeItem(Type)
58 Пустое тело функции.
```

<a id="sym-1085815"></a>

## FActorDescTreeItem::IsValid

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 61 · function

```
bool FActorDescTreeItem::IsValid() const
```

AST · строки 61–61

```
61 Возвращает *ActorDescHandle != nullptr
```

<a id="sym-1085816"></a>

## FActorDescTreeItem::GetID

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 62 · prototype

```
UE_API FSceneOutlinerTreeItemID FActorDescTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084946)

<a id="sym-1085817"></a>

## FActorDescTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 63 · prototype

```
UE_API FString FActorDescTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084947)

<a id="sym-1085818"></a>

## FActorDescTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 64 · prototype

```
UE_API bool FActorDescTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084948)

<a id="sym-1085819"></a>

## FActorDescTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 65 · prototype

```
UE_API TSharedRef<SWidget> FActorDescTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084949)

<a id="sym-1085820"></a>

## FActorDescTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 66 · prototype

```
UE_API void FActorDescTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084952)

<a id="sym-1085821"></a>

## FActorDescTreeItem::HasVisibilityInfo

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 67 · function

```
bool FActorDescTreeItem::HasVisibilityInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-1085822"></a>

## FActorDescTreeItem::GetVisibility

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 68 · prototype

```
UE_API bool FActorDescTreeItem::GetVisibility() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084953)

<a id="sym-1085823"></a>

## FActorDescTreeItem::ShouldShowPinnedState

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 69 · prototype

```
UE_API bool FActorDescTreeItem::ShouldShowPinnedState() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084954)

<a id="sym-1085824"></a>

## FActorDescTreeItem::ShouldShowVisibilityState

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 70 · function

```
bool FActorDescTreeItem::ShouldShowVisibilityState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-1085825"></a>

## FActorDescTreeItem::HasPinnedStateInfo

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 71 · function

```
bool FActorDescTreeItem::HasPinnedStateInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1085826"></a>

## FActorDescTreeItem::GetPinnedState

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 72 · prototype

```
UE_API bool FActorDescTreeItem::GetPinnedState() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084955)

<a id="sym-1085827"></a>

## FActorDescTreeItem::GetPackageName

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 73 · prototype

```
UE_API FString FActorDescTreeItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084956)

<a id="sym-1085828"></a>

## FActorDescTreeItem::GetGuid

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 77 · function

```
const FGuid & FActorDescTreeItem::GetGuid() const
```

Границы Ctags · строки 77–77

```
77 Возвращает ActorGuid
```

<a id="sym-1085829"></a>

## FActorDescTreeItem::GetExternalDataLayerAsset

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 80 · prototype

```
UE_API UExternalDataLayerAsset * FActorDescTreeItem::GetExternalDataLayerAsset() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084957)

<a id="sym-1085830"></a>

## FActorDescTreeItem::FocusActorBounds

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 82 · prototype

```
UE_API void FActorDescTreeItem::FocusActorBounds() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084950)

<a id="sym-1085831"></a>

## FActorDescTreeItem::CopyActorFilePathtoClipboard

Source/Editor/SceneOutliner/Public/ActorDescTreeItem.h, строка 90 · prototype

```
UE_API void FActorDescTreeItem::CopyActorFilePathtoClipboard() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084951)

<a id="sym-1085832"></a>

## FActorFolderHierarchy::FActorFolderHierarchy

Source/Editor/SceneOutliner/Public/ActorFolderHierarchy.h, строка 11 · prototype

```
FActorFolderHierarchy::FActorFolderHierarchy(ISceneOutlinerMode * InMode,const TWeakObjectPtr<UWorld> & World,const FFolder::FRootObject & InRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1085.md#sym-1084958)

<a id="sym-1085833"></a>

## FActorFolderHierarchy::~FActorFolderHierarchy

Source/Editor/SceneOutliner/Public/ActorFolderHierarchy.h, строка 12 · prototype

```
FActorFolderHierarchy::~FActorFolderHierarchy()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1085834"></a>

## FActorFolderHierarchy::CreateItems

Source/Editor/SceneOutliner/Public/ActorFolderHierarchy.h, строка 16 · prototype

```
void FActorFolderHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084962)

Комментарий исходника

```
Begin ISceneOutlinerHierarchy Implementation
```

<a id="sym-1085835"></a>

## FActorFolderHierarchy::CreateChildren

Source/Editor/SceneOutliner/Public/ActorFolderHierarchy.h, строка 17 · prototype

```
void FActorFolderHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084963)

<a id="sym-1085836"></a>

## FActorFolderHierarchy::FindOrCreateParentItem

Source/Editor/SceneOutliner/Public/ActorFolderHierarchy.h, строка 18 · prototype

```
FSceneOutlinerTreeItemPtr FActorFolderHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084959)

<a id="sym-1085837"></a>

## FActorFolderHierarchy::CreateWorldChildren

Source/Editor/SceneOutliner/Public/ActorFolderHierarchy.h, строка 22 · prototype

```
void FActorFolderHierarchy::CreateWorldChildren(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084960)

Комментарий исходника

```
Adds all the direct and indirect children of a world to OutItems
```

<a id="sym-1085838"></a>

## FActorFolderPickingMode::FActorFolderPickingMode

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 12 · prototype

```
UE_API FActorFolderPickingMode::FActorFolderPickingMode(SSceneOutliner * InSceneOutliner,FOnSceneOutlinerItemPicked InOnItemPicked,TWeakObjectPtr<UWorld> InSpecifiedWorldToDisplay=nullptr,const FFolder::FRootObject & InRootObject=FFolder::GetInvalidRootObject ())
```

[Разбор связанной реализации](symbols-1085.md#sym-1084966)

<a id="sym-1085839"></a>

## FActorFolderPickingMode::~FActorFolderPickingMode

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 13 · prototype

```
FActorFolderPickingMode::~FActorFolderPickingMode()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1085840"></a>

## FActorFolderPickingMode::OnFilterTextCommited

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 16 · prototype

```
UE_API void FActorFolderPickingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084969)

Комментарий исходника

```
Begin ISceneOutlinerMode Implementation
```

<a id="sym-1085841"></a>

## FActorFolderPickingMode::OnItemSelectionChanged

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 17 · prototype

```
UE_API void FActorFolderPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084968)

<a id="sym-1085842"></a>

## FActorFolderPickingMode::CreateViewContent

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 18 · prototype

```
UE_API void FActorFolderPickingMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084970)

<a id="sym-1085843"></a>

## FActorFolderPickingMode::ShowViewButton

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 19 · function

```
bool FActorFolderPickingMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1085844"></a>

## FActorFolderPickingMode::ShouldShowFolders

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 20 · function

```
bool FActorFolderPickingMode::ShouldShowFolders() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-1085845"></a>

## FActorFolderPickingMode::CreateHierarchy

Source/Editor/SceneOutliner/Public/ActorFolderPickingMode.h, строка 22 · prototype

```
UE_API TUniquePtr<ISceneOutlinerHierarchy> FActorFolderPickingMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084967)

<a id="sym-1085846"></a>

## FActorFolderTreeItem::FActorFolderTreeItem

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 16 · prototype

```
UE_API FActorFolderTreeItem::FActorFolderTreeItem(const FFolder & InFolder,const TWeakObjectPtr<UWorld> & InWorld)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084984)

<a id="sym-1085847"></a>

## FActorFolderTreeItem::IsValid

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 22 · function

```
bool FActorFolderTreeItem::IsValid() const
```

Возвращает результат World.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает World.IsValid()
```

<a id="sym-1085848"></a>

## FActorFolderTreeItem::OnExpansionChanged

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 23 · prototype

```
UE_API void FActorFolderTreeItem::OnExpansionChanged()
```

[Разбор связанной реализации](symbols-1085.md#sym-1084985)

<a id="sym-1085849"></a>

## FActorFolderTreeItem::Delete

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 24 · prototype

```
UE_API void FActorFolderTreeItem::Delete(const FFolder & InNewParentFolder)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084986)

<a id="sym-1085850"></a>

## FActorFolderTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 25 · prototype

```
UE_API bool FActorFolderTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084996)

<a id="sym-1085851"></a>

## FActorFolderTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 26 · prototype

```
UE_API TSharedRef<SWidget> FActorFolderTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084990)

<a id="sym-1085852"></a>

## FActorFolderTreeItem::ShouldShowPinnedState

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 27 · function

```
bool FActorFolderTreeItem::ShouldShowPinnedState() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-1085853"></a>

## FActorFolderTreeItem::ShouldShowVisibilityState

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 28 · prototype

```
UE_API bool FActorFolderTreeItem::ShouldShowVisibilityState() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084992)

<a id="sym-1085854"></a>

## FActorFolderTreeItem::ShouldRemoveOnceLastChildRemoved

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 29 · prototype

```
UE_API bool FActorFolderTreeItem::ShouldRemoveOnceLastChildRemoved() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084993)

<a id="sym-1085855"></a>

## FActorFolderTreeItem::GetFolder

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 30 · prototype

```
UE_API FFolder FActorFolderTreeItem::GetFolder() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084994)

<a id="sym-1085856"></a>

## FActorFolderTreeItem::GetPackageName

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 31 · prototype

```
UE_API FString FActorFolderTreeItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084995)

<a id="sym-1085857"></a>

## FActorFolderTreeItem::MoveTo

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 35 · prototype

```
UE_API void FActorFolderTreeItem::MoveTo(const FFolder & InNewParentFolder)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084987)

Комментарий исходника

```
Begin FFolderTreeItem Implementation
```

<a id="sym-1085858"></a>

## FActorFolderTreeItem::SetPath

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 36 · prototype

```
UE_API void FActorFolderTreeItem::SetPath(const FName & InNewPath)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084988)

<a id="sym-1085859"></a>

## FActorFolderTreeItem::CanChangeChildrenPinnedState

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 38 · prototype

```
UE_API bool FActorFolderTreeItem::CanChangeChildrenPinnedState() const
```

[Разбор связанной реализации](symbols-1085.md#sym-1084991)

<a id="sym-1085860"></a>

## FActorFolderTreeItem::GetActorFolder

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 39 · function

```
const UActorFolder * FActorFolderTreeItem::GetActorFolder() const
```

Возвращает результат ActorFolder.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ActorFolder.Get()
```

<a id="sym-1085861"></a>

## FActorFolderTreeItem::CreateSubFolder

Source/Editor/SceneOutliner/Public/ActorFolderTreeItem.h, строка 41 · prototype

```
UE_API void FActorFolderTreeItem::CreateSubFolder(TWeakPtr<SSceneOutliner> WeakOutliner)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084989)

<a id="sym-1085862"></a>

## FActorHierarchy::~FActorHierarchy

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 17 · prototype

```
FActorHierarchy::~FActorHierarchy()
```

[Разбор связанной реализации](symbols-1085.md#sym-1085000)

<a id="sym-1085863"></a>

## FActorHierarchy::Create

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 19 · prototype

```
TUniquePtr<FActorHierarchy> FActorHierarchy::Create(ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084997)

<a id="sym-1085864"></a>

## FActorHierarchy::CreateItems

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 22 · prototype

```
void FActorHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085016)

Комментарий исходника

```
Create a linearization of all applicable items in the hierarchy
```

<a id="sym-1085865"></a>

## FActorHierarchy::CreateChildren

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 24 · prototype

```
void FActorHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085017)

Комментарий исходника

```
Create a linearization of all direct and indirect children of a given item in the hierarchy
```

<a id="sym-1085866"></a>

## FActorHierarchy::FindOrCreateParentItem

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 26 · prototype

```
FSceneOutlinerTreeItemPtr FActorHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085001)

Комментарий исходника

```
Forcibly create a parent item for a given tree item
```

<a id="sym-1085867"></a>

## FActorHierarchy::SetShowingComponents

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 28 · function

```
void FActorHierarchy::SetShowingComponents(bool bInShowingComponents)
```

Выполняет присваивание bShowingComponents из bInShowingComponents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в bShowingComponents значение bInShowingComponents
```

<a id="sym-1085868"></a>

## FActorHierarchy::SetShowingOnlyActorWithValidComponents

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 29 · function

```
void FActorHierarchy::SetShowingOnlyActorWithValidComponents(bool bInShowingOnlyActorWithValidComponents)
```

Выполняет присваивание bShowingOnlyActorWithValidComponents из bInShowingOnlyActorWithValidComponents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в bShowingOnlyActorWithValidComponents значение bInShowingOnlyActorWithValidComponents
```

<a id="sym-1085869"></a>

## FActorHierarchy::SetShowingLevelInstances

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 30 · function

```
void FActorHierarchy::SetShowingLevelInstances(bool bInShowingLevelInstances)
```

Выполняет присваивание bShowingLevelInstances из bInShowingLevelInstances. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bShowingLevelInstances значение bInShowingLevelInstances
```

<a id="sym-1085870"></a>

## FActorHierarchy::SetShowingUnloadedActors

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 31 · function

```
void FActorHierarchy::SetShowingUnloadedActors(bool bInShowingUnloadedActors)
```

Выполняет присваивание bShowingUnloadedActors из bInShowingUnloadedActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bShowingUnloadedActors значение bInShowingUnloadedActors
```

<a id="sym-1085871"></a>

## FActorHierarchy::SetShowingEmptyFolders

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 32 · function

```
void FActorHierarchy::SetShowingEmptyFolders(bool bInShowingEmptyFolders)
```

Выполняет присваивание bShowingEmptyFolders из bInShowingEmptyFolders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bShowingEmptyFolders значение bInShowingEmptyFolders
```

<a id="sym-1085872"></a>

## FActorHierarchy::SetSearchComponentsByActorName

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 33 · function

```
void FActorHierarchy::SetSearchComponentsByActorName(bool bInSearchComponentsByActorName)
```

Выполняет присваивание bSearchComponentsByActorName из bInSearchComponentsByActorName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bSearchComponentsByActorName значение bInSearchComponentsByActorName
```

<a id="sym-1085873"></a>

## FActorHierarchy::IsShowingUnloadedActors

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 36 · prototype

```
bool FActorHierarchy::IsShowingUnloadedActors() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085003)

<a id="sym-1085874"></a>

## FActorHierarchy::CreateWorldChildren

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 38 · prototype

```
void FActorHierarchy::CreateWorldChildren(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085015)

Комментарий исходника

```
Adds all the direct and indirect children of a world to OutItems
```

<a id="sym-1085875"></a>

## FActorHierarchy::OnWorldPartitionCreated

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 42 · prototype

```
void FActorHierarchy::OnWorldPartitionCreated(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085022)

Комментарий исходника

```
Update the hierarchy when actor or world changing events occur
```

<a id="sym-1085876"></a>

## FActorHierarchy::CreateComponentItems

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 45 · prototype

```
void FActorHierarchy::CreateComponentItems(const AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085002)

Комментарий исходника

```
Create all component items for an actor if we are showing components and place them in OutItems
```

<a id="sym-1085877"></a>

## FActorHierarchy::OnLevelActorAdded

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 47 · prototype

```
void FActorHierarchy::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085023)

<a id="sym-1085878"></a>

## FActorHierarchy::OnLevelActorDeleted

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 48 · prototype

```
void FActorHierarchy::OnLevelActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085024)

<a id="sym-1085879"></a>

## FActorHierarchy::OnLevelActorAttached

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 50 · prototype

```
void FActorHierarchy::OnLevelActorAttached(AActor * InActor,const AActor * InParent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085025)

<a id="sym-1085880"></a>

## FActorHierarchy::OnLevelActorDetached

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 51 · prototype

```
void FActorHierarchy::OnLevelActorDetached(AActor * InActor,const AActor * InParent)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085026)

<a id="sym-1085881"></a>

## FActorHierarchy::OnLevelActorFolderChanged

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 53 · prototype

```
void FActorHierarchy::OnLevelActorFolderChanged(const AActor * InActor,FName OldPath)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085045)

<a id="sym-1085882"></a>

## FActorHierarchy::OnLoadedActorAdded

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 55 · prototype

```
void FActorHierarchy::OnLoadedActorAdded(AActor & InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085029)

<a id="sym-1085883"></a>

## FActorHierarchy::OnLoadedActorRemoved

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 56 · prototype

```
void FActorHierarchy::OnLoadedActorRemoved(AActor & InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085030)

<a id="sym-1085884"></a>

## FActorHierarchy::OnActorDescInstanceAdded

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 58 · prototype

```
void FActorHierarchy::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085031)

<a id="sym-1085885"></a>

## FActorHierarchy::OnActorDescInstanceRemoved

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 59 · prototype

```
void FActorHierarchy::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085032)

<a id="sym-1085886"></a>

## FActorHierarchy::OnActorDescAdded

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 62 · function

```
void FActorHierarchy::OnActorDescAdded(FWorldPartitionActorDesc * ActorDesc)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1085887"></a>

## FActorHierarchy::OnActorDescRemoved

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 65 · function

```
void FActorHierarchy::OnActorDescRemoved(FWorldPartitionActorDesc * ActorDesc)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1085888"></a>

## FActorHierarchy::OnComponentsUpdated

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 67 · prototype

```
void FActorHierarchy::OnComponentsUpdated()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085035)

<a id="sym-1085889"></a>

## FActorHierarchy::OnLevelActorListChanged

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 69 · prototype

```
void FActorHierarchy::OnLevelActorListChanged()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085036)

<a id="sym-1085890"></a>

## FActorHierarchy::OnActorFolderAdded

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 71 · prototype

```
void FActorHierarchy::OnActorFolderAdded(UActorFolder * InActorFolder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085038)

<a id="sym-1085891"></a>

## FActorHierarchy::OnActorFoldersUpdatedEvent

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 72 · prototype

```
void FActorHierarchy::OnActorFoldersUpdatedEvent(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085037)

<a id="sym-1085892"></a>

## FActorHierarchy::OnLevelAdded

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 74 · prototype

```
void FActorHierarchy::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085039)

<a id="sym-1085893"></a>

## FActorHierarchy::OnLevelRemoved

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 75 · prototype

```
void FActorHierarchy::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085041)

<a id="sym-1085894"></a>

## FActorHierarchy::OnWorldPartitionInitialized

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 77 · prototype

```
void FActorHierarchy::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085033)

<a id="sym-1085895"></a>

## FActorHierarchy::OnWorldPartitionUninitialized

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 78 · prototype

```
void FActorHierarchy::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085034)

<a id="sym-1085896"></a>

## FActorHierarchy::OnBroadcastFolderCreate

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 81 · prototype

```
void FActorHierarchy::OnBroadcastFolderCreate(UWorld & InWorld,const FFolder & InNewFolder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085042)

Комментарий исходника

```
Called when a folder is to be created
```

<a id="sym-1085897"></a>

## FActorHierarchy::OnBroadcastFolderMove

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 84 · prototype

```
void FActorHierarchy::OnBroadcastFolderMove(UWorld & InWorld,const FFolder & InOldFolder,const FFolder & InNewFolder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085043)

Комментарий исходника

```
Called when a folder is to be moved
```

<a id="sym-1085898"></a>

## FActorHierarchy::OnBroadcastFolderDelete

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 87 · prototype

```
void FActorHierarchy::OnBroadcastFolderDelete(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085044)

Комментарий исходника

```
Called when a folder is to be deleted
```

<a id="sym-1085899"></a>

## FActorHierarchy::RemoveActorDesc

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 90 · prototype

```
void FActorHierarchy::RemoveActorDesc(AActor & InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085027)

Комментарий исходника

```
Remove the unloaded actor item for the given actor
```

<a id="sym-1085900"></a>

## FActorHierarchy::AddActorDesc

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 93 · prototype

```
void FActorHierarchy::AddActorDesc(AActor & InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085028)

Комментарий исходника

```
Add the unloaded actor item for the given actor
```

<a id="sym-1085901"></a>

## FActorHierarchy::RemoveLevelActorFolders

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 96 · prototype

```
void FActorHierarchy::RemoveLevelActorFolders(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085040)

Комментарий исходника

```
Remove all Actor Folders belonging to this level
```

<a id="sym-1085902"></a>

## FActorHierarchy::CreateFolderItems

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 99 · prototype

```
void FActorHierarchy::CreateFolderItems(UWorld * InWorld,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085004)

Комментарий исходника

```
Create items for Actor Folders
```

<a id="sym-1085903"></a>

## FActorHierarchy::CreateUnloadedItems

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 102 · prototype

```
void FActorHierarchy::CreateUnloadedItems(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085011)

Комментарий исходника

```
Create items for unloaded actors
```

<a id="sym-1085904"></a>

## FActorHierarchy::InsertActorItemAndCreateComponents

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 105 · prototype

```
void FActorHierarchy::InsertActorItemAndCreateComponents(AActor * InActor,FSceneOutlinerTreeItemPtr ActorItem,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085010)

Комментарий исходника

```
Insert the given item at the right position in the tree, and optionally create and insert components if needed
```

<a id="sym-1085905"></a>

## FActorHierarchy::CheckLevelInstanceEditing

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 108 · prototype

```
bool FActorHierarchy::CheckLevelInstanceEditing(UWorld * World,AActor * Actor) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085009)

Комментарий исходника

```
Check if the actor we are creating an item for is in the current level instance, if we are currently editing one
```

<a id="sym-1085906"></a>

## FActorHierarchy::CreateItemForActor

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 111 · prototype

```
FSceneOutlinerTreeItemPtr FActorHierarchy::CreateItemForActor(AActor * InActor,bool bForce=false) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085006)

Комментарий исходника

```
Create a SceneOutlinerTreeItem for the given actor
```

<a id="sym-1085907"></a>

## FActorHierarchy::CreateItemForActorDescInstance

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 114 · prototype

```
FSceneOutlinerTreeItemPtr FActorHierarchy::CreateItemForActorDescInstance(const FWorldPartitionActorDescInstance * InActorDescInstance,bool bForce=false) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085007)

Комментарий исходника

```
Create a SceneOutlinerTreeItem for the given actor descriptor instance
```

<a id="sym-1085908"></a>

## FActorHierarchy::CreateItemForFolder

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 116 · prototype

```
FSceneOutlinerTreeItemPtr FActorHierarchy::CreateItemForFolder(const FFolder & InFolder,const TWeakObjectPtr<UWorld> & InWorld,bool bForce=false) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085008)

<a id="sym-1085909"></a>

## FActorHierarchy::FullRefreshEvent

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 120 · prototype

```
void FActorHierarchy::FullRefreshEvent()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085021)

Комментарий исходника

```
Send a an event indicating a full refresh of the hierarchy is required
```

<a id="sym-1085910"></a>

## FActorHierarchy::Create_Internal

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 133 · prototype

```
void FActorHierarchy::Create_Internal(FActorHierarchy * Hierarchy,const TWeakObjectPtr<UWorld> & World)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084998)

<a id="sym-1085911"></a>

## FActorHierarchy::FActorHierarchy

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 135 · prototype

```
FActorHierarchy::FActorHierarchy(ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & Worlds)
```

[Разбор связанной реализации](symbols-1085.md#sym-1084999)

<a id="sym-1085912"></a>

## FActorHierarchy::FActorHierarchy

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 137 · prototype

```
FActorHierarchy::FActorHierarchy(const FActorHierarchy &)
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1085913"></a>

## FActorHierarchy::operator =

Source/Editor/SceneOutliner/Public/ActorHierarchy.h, строка 138 · prototype

```
FActorHierarchy & FActorHierarchy::operator =(const FActorHierarchy &)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1085914"></a>

## SceneOutliner::FWeakActorSelector::operator ()

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 15 · prototype

```
UE_API bool SceneOutliner::FWeakActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085047)

<a id="sym-1085915"></a>

## SceneOutliner::FActorSelector::operator ()

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 21 · prototype

```
UE_API bool SceneOutliner::FActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,AActor * & ActorPtrOut) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085048)

<a id="sym-1085916"></a>

## SceneOutliner::FActorDescSelector::operator ()

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 26 · function

```
bool SceneOutliner::FActorDescSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FWorldPartitionActorDesc * & ActorDescPtrOut) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1085917"></a>

## SceneOutliner::FActorHandleSelector::operator ()

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 32 · prototype

```
UE_API bool SceneOutliner::FActorHandleSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FWorldPartitionHandle & ActorHandleOut) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085049)

<a id="sym-1085918"></a>

## FActorModeParams::FActorModeParams

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 38 · function

```
FActorModeParams::FActorModeParams()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1085919"></a>

## FActorModeParams::FActorModeParams

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 40 · function

```
FActorModeParams::FActorModeParams(SSceneOutliner * InSceneOutliner,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay=nullptr,bool bInHideComponents=true,bool bInHideLevelInstanceHierarchy=true,bool bInHideUnloadedActors=true,bool bInHideEmptyFolders=true,bool bInCanInteractWithSelectableActorsOnly=true,bool binSearchComponentsByActorName=false)
```

AST · строки 40–51

```
43 Инициализирует — : SpecifiedWorldToDisplay(InSpecifiedWorldToDisplay) , SceneOutliner(InSceneOutliner) , bHideComponents(bInHideComponents) , bHideLevelInstanceHierarchy(bInHideLevelInstanceHierarchy) , bHideUnloadedActors(bInHideUnloadedActors) , bHideEmptyFolders(bInHideEmptyFolders) , bCanInteractWithSelectableActorsOnly(bInCanInteractWithSelectableActorsOnly) , bSearchComponentsByActorName(binSearchComponentsByActorName)
51 Пустое тело функции.
```

<a id="sym-1085920"></a>

## FActorMode::FActorMode

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 73 · prototype

```
UE_API FActorMode::FActorMode(const FActorModeParams & Params)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085050)

<a id="sym-1085921"></a>

## FActorMode::~FActorMode

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 74 · prototype

```
UE_API FActorMode::~FActorMode()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085056)

<a id="sym-1085922"></a>

## FActorMode::Rebuild

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 76 · prototype

```
UE_API void FActorMode::Rebuild()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085058)

<a id="sym-1085923"></a>

## FActorMode::BuildWorldPickerMenu

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 78 · prototype

```
UE_API void FActorMode::BuildWorldPickerMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085060)

<a id="sym-1085924"></a>

## FActorMode::SynchronizeSelection

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 80 · function

```
void FActorMode::SynchronizeSelection()
```

Передаёт управление SynchronizeActorSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает SynchronizeActorSelection()
```

<a id="sym-1085925"></a>

## FActorMode::OnFilterTextChanged

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 82 · prototype

```
UE_API void FActorMode::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085072)

<a id="sym-1085926"></a>

## FActorMode::GetTypeSortPriority

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 84 · prototype

```
UE_API int32 FActorMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085074)

<a id="sym-1085927"></a>

## FActorMode::IsActorDisplayable

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 86 · prototype

```
UE_API bool FActorMode::IsActorDisplayable(const SSceneOutliner * SceneOutliner,const AActor * Actor,bool bShowLevelInstanceContent=false)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085068)

<a id="sym-1085928"></a>

## FActorMode::IsActorLevelDisplayable

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 87 · prototype

```
UE_API bool FActorMode::IsActorLevelDisplayable(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085071)

<a id="sym-1085929"></a>

## FActorMode::GetRootObject

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 89 · prototype

```
UE_API FFolder::FRootObject FActorMode::GetRootObject() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085066)

<a id="sym-1085930"></a>

## FActorMode::GetPasteTargetRootObject

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 90 · prototype

```
UE_API FFolder::FRootObject FActorMode::GetPasteTargetRootObject() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085067)

<a id="sym-1085931"></a>

## FActorMode::CanInteract

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 92 · prototype

```
UE_API bool FActorMode::CanInteract(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085069)

<a id="sym-1085932"></a>

## FActorMode::CanPopulate

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 93 · prototype

```
UE_API bool FActorMode::CanPopulate() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085070)

<a id="sym-1085933"></a>

## FActorMode::CreateDragDropOperation

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 95 · prototype

```
UE_API TSharedPtr<FDragDropOperation> FActorMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085076)

<a id="sym-1085934"></a>

## FActorMode::ParseDragDrop

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 96 · prototype

```
UE_API bool FActorMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085077)

<a id="sym-1085935"></a>

## FActorMode::ValidateDrop

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 97 · prototype

```
UE_API FSceneOutlinerDragValidationInfo FActorMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085075)

<a id="sym-1085936"></a>

## FActorMode::OnDrop

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 98 · prototype

```
UE_API void FActorMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085078)

<a id="sym-1085937"></a>

## FActorMode::OnSelectWorld

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 103 · prototype

```
UE_API void FActorMode::OnSelectWorld(TWeakObjectPtr<UWorld> World)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085061)

Комментарий исходника

```
Called when the user selects a world in the world picker menu
```

<a id="sym-1085938"></a>

## FActorMode::ChooseRepresentingWorld

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 107 · prototype

```
UE_API void FActorMode::ChooseRepresentingWorld()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085059)

<a id="sym-1085939"></a>

## FActorMode::IsWorldChecked

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 108 · prototype

```
UE_API bool FActorMode::IsWorldChecked(TWeakObjectPtr<UWorld> World) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085062)

<a id="sym-1085940"></a>

## FActorMode::GetFolderNamesFromPayload

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 109 · prototype

```
UE_API bool FActorMode::GetFolderNamesFromPayload(const FSceneOutlinerDragDropPayload & InPayload,TArray<FName> & OutFolders,FFolder::FRootObject & OutCommonRootObject) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085086)

<a id="sym-1085941"></a>

## FActorMode::SynchronizeActorSelection

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 112 · prototype

```
UE_API void FActorMode::SynchronizeActorSelection()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085063)

<a id="sym-1085942"></a>

## FActorMode::IsActorDisplayable

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 113 · prototype

```
UE_API bool FActorMode::IsActorDisplayable(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085065)

<a id="sym-1085943"></a>

## FActorMode::SetAsMostRecentOutliner

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 116 · prototype

```
UE_API void FActorMode::SetAsMostRecentOutliner() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085073)

Комментарий исходника

```
Set the Scene Outliner attached to this mode as the most recently used outliner in the Level Editor
```

<a id="sym-1085944"></a>

## FActorMode::CreateHierarchy

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 118 · prototype

```
UE_API TUniquePtr<ISceneOutlinerHierarchy> FActorMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085057)

<a id="sym-1085945"></a>

## FActorMode::OnActorsAttached

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 121 · function

```
void FActorMode::OnActorsAttached(AActor * ParentActor,TArray<TWeakObjectPtr<AActor>> ChildActors) const
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-1085946"></a>

## FActorMode::GetWorldDefaultRootFolder

Source/Editor/SceneOutliner/Public/ActorMode.h, строка 123 · prototype

```
UE_API FFolder FActorMode::GetWorldDefaultRootFolder() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085087)

<a id="sym-1085947"></a>

## FActorModeInteractive::FActorModeInteractive

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 10 · prototype

```
FActorModeInteractive::FActorModeInteractive(const FActorModeParams & Params)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085088)

<a id="sym-1085948"></a>

## FActorModeInteractive::~FActorModeInteractive

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 11 · prototype

```
FActorModeInteractive::~FActorModeInteractive()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085089)

<a id="sym-1085949"></a>

## FActorModeInteractive::IsInteractive

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 13 · function

```
bool FActorModeInteractive::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 13–13

```
13 Возвращает true
```

<a id="sym-1085950"></a>

## FActorModeInteractive::OnMapChange

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 17 · prototype

```
void FActorModeInteractive::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085090)

<a id="sym-1085951"></a>

## FActorModeInteractive::OnNewCurrentLevel

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 18 · prototype

```
void FActorModeInteractive::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085091)

<a id="sym-1085952"></a>

## FActorModeInteractive::OnActorLabelChanged

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 20 · prototype

```
void FActorModeInteractive::OnActorLabelChanged(AActor * ChangedActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085095)

<a id="sym-1085953"></a>

## FActorModeInteractive::OnLevelSelectionChanged

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 22 · prototype

```
void FActorModeInteractive::OnLevelSelectionChanged(UObject * Obj)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085092)

<a id="sym-1085954"></a>

## FActorModeInteractive::OnObjectsReplaced

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 23 · prototype

```
void FActorModeInteractive::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085096)

<a id="sym-1085955"></a>

## FActorModeInteractive::OnLevelActorRequestsRename

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 24 · prototype

```
void FActorModeInteractive::OnLevelActorRequestsRename(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085093)

<a id="sym-1085956"></a>

## FActorModeInteractive::OnPostLoadMapWithWorld

Source/Editor/SceneOutliner/Public/ActorModeInteractive.h, строка 25 · prototype

```
void FActorModeInteractive::OnPostLoadMapWithWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085094)

<a id="sym-1085957"></a>

## FActorPickingMode::FActorPickingMode

Source/Editor/SceneOutliner/Public/ActorPickingMode.h, строка 12 · prototype

```
UE_API FActorPickingMode::FActorPickingMode(const FActorModeParams & Params,FOnSceneOutlinerItemPicked OnItemPickedDelegate)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085097)

<a id="sym-1085958"></a>

## FActorPickingMode::~FActorPickingMode

Source/Editor/SceneOutliner/Public/ActorPickingMode.h, строка 14 · prototype

```
FActorPickingMode::~FActorPickingMode()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1085959"></a>

## FActorPickingMode::OnItemSelectionChanged

Source/Editor/SceneOutliner/Public/ActorPickingMode.h, строка 16 · prototype

```
UE_API void FActorPickingMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085098)

<a id="sym-1085960"></a>

## FActorPickingMode::OnFilterTextCommited

Source/Editor/SceneOutliner/Public/ActorPickingMode.h, строка 19 · prototype

```
UE_API void FActorPickingMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085099)

Комментарий исходника

```
Allow the user to commit their selection by pressing enter if it is valid
```

<a id="sym-1085961"></a>

## FActorPickingMode::CreateViewContent

Source/Editor/SceneOutliner/Public/ActorPickingMode.h, строка 21 · prototype

```
UE_API void FActorPickingMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085100)

<a id="sym-1085962"></a>

## FActorPickingMode::SynchronizeSelection

Source/Editor/SceneOutliner/Public/ActorPickingMode.h, строка 24 · function

```
void FActorPickingMode::SynchronizeSelection()
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1085963"></a>

## FActorPickingMode::ShowViewButton

Source/Editor/SceneOutliner/Public/ActorPickingMode.h, строка 26 · function

```
bool FActorPickingMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1085964"></a>

## FActorTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 16 · prototype

```
FActorTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const AActor *)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1085965"></a>

## FActorTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 17 · prototype

```
FActorTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const AActor *)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1085966"></a>

## FActorTreeItem::Filter

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 19 · function

```
bool FActorTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 19–22

```
21 Возвращает Pred.Execute(Actor.Get())
```

<a id="sym-1085967"></a>

## FActorTreeItem::GetInteractiveState

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 24 · function

```
bool FActorTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 24–27

```
26 Возвращает Pred.Execute(Actor.Get())
```

<a id="sym-1085968"></a>

## FActorTreeItem::FActorTreeItem

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 39 · prototype

```
UE_API FActorTreeItem::FActorTreeItem(AActor * InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085115)

Комментарий исходника

```
Construct this item from an actor
```

<a id="sym-1085969"></a>

## FActorTreeItem::IsValid

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 42 · function

```
bool FActorTreeItem::IsValid() const
```

Возвращает результат Actor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Actor.IsValid()
```

<a id="sym-1085970"></a>

## FActorTreeItem::GetID

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 43 · prototype

```
UE_API FSceneOutlinerTreeItemID FActorTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085117)

<a id="sym-1085971"></a>

## FActorTreeItem::GetRootObject

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 44 · prototype

```
UE_API FFolder::FRootObject FActorTreeItem::GetRootObject() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085118)

<a id="sym-1085972"></a>

## FActorTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 45 · prototype

```
UE_API FString FActorTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085119)

<a id="sym-1085973"></a>

## FActorTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 46 · prototype

```
UE_API bool FActorTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085120)

<a id="sym-1085974"></a>

## FActorTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 47 · prototype

```
UE_API TSharedRef<SWidget> FActorTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085121)

<a id="sym-1085975"></a>

## FActorTreeItem::OnVisibilityChanged

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 48 · prototype

```
UE_API void FActorTreeItem::OnVisibilityChanged(const bool bNewVisibility)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085124)

<a id="sym-1085976"></a>

## FActorTreeItem::HasVisibilityInfo

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 49 · function

```
bool FActorTreeItem::HasVisibilityInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1085977"></a>

## FActorTreeItem::GetVisibility

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 50 · prototype

```
UE_API bool FActorTreeItem::GetVisibility() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085125)

<a id="sym-1085978"></a>

## FActorTreeItem::ShouldShowPinnedState

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 51 · prototype

```
UE_API bool FActorTreeItem::ShouldShowPinnedState() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085122)

<a id="sym-1085979"></a>

## FActorTreeItem::ShouldShowVisibilityState

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 52 · prototype

```
UE_API bool FActorTreeItem::ShouldShowVisibilityState() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085123)

<a id="sym-1085980"></a>

## FActorTreeItem::HasPinnedStateInfo

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 53 · function

```
bool FActorTreeItem::HasPinnedStateInfo() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-1085981"></a>

## FActorTreeItem::GetPinnedState

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 54 · prototype

```
UE_API bool FActorTreeItem::GetPinnedState() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085126)

<a id="sym-1085982"></a>

## FActorTreeItem::OnLabelChanged

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 55 · prototype

```
UE_API void FActorTreeItem::OnLabelChanged()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085127)

<a id="sym-1085983"></a>

## FActorTreeItem::GenerateContextMenu

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 56 · prototype

```
UE_API void FActorTreeItem::GenerateContextMenu(UToolMenu * Menu,SSceneOutliner & Outliner)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085128)

<a id="sym-1085984"></a>

## FActorTreeItem::GetPackageName

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 57 · prototype

```
UE_API FString FActorTreeItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085129)

<a id="sym-1085985"></a>

## FActorTreeItem::GetGuid

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 61 · prototype

```
UE_API const FGuid & FActorTreeItem::GetGuid() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085130)

Комментарий исходника

```
Begin IActorBaseTreeItem Implementation
```

<a id="sym-1085986"></a>

## FActorTreeItem::FActorTreeItem

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 69 · prototype

```
UE_API FActorTreeItem::FActorTreeItem(FSceneOutlinerTreeItemType TypeIn,AActor * InActor)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085116)

Комментарий исходника

```
For use by derived classes, as it allows for passing down their own type.
```

<a id="sym-1085987"></a>

## FActorTreeItem::UpdateDisplayString

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 71 · prototype

```
UE_API void FActorTreeItem::UpdateDisplayString()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085131)

<a id="sym-1085988"></a>

## FActorTreeItem::UpdateDisplayStringInternal

Source/Editor/SceneOutliner/Public/ActorTreeItem.h, строка 77 · prototype

```
UE_API void FActorTreeItem::UpdateDisplayStringInternal()
```

[Разбор связанной реализации](symbols-1086.md#sym-1085132)

<a id="sym-1085989"></a>

## UE::Editor::Outliner::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/Columns/SceneOutlinerColumns.h, строка 33 · prototype

```
UE::Editor::Outliner::DECLARE_DELEGATE_RetVal_OneParam(UE::Editor::DataStorage::RowHandle,FGetRowHandleFromOutlinerItem,const ISceneOutlinerTreeItem &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (UE::Editor::DataStorage::RowHandle,FGetRowHandleFromOutlinerItem,const ISceneOutlinerTreeItem &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1085990"></a>

## FComponentTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 17 · prototype

```
FComponentTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilterPredicate,const UActorComponent *)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilterPredicate,const UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1085991"></a>

## FComponentTreeItem::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 18 · prototype

```
FComponentTreeItem::DECLARE_DELEGATE_RetVal_OneParam(bool,FInteractivePredicate,const UActorComponent *)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInteractivePredicate,const UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1085992"></a>

## FComponentTreeItem::Filter

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 20 · function

```
bool FComponentTreeItem::Filter(FFilterPredicate Pred) const
```

AST · строки 20–23

```
22 Возвращает Pred.Execute(Component.Get())
```

<a id="sym-1085993"></a>

## FComponentTreeItem::GetInteractiveState

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 25 · function

```
bool FComponentTreeItem::GetInteractiveState(FInteractivePredicate Pred) const
```

AST · строки 25–28

```
27 Возвращает Pred.Execute(Component.Get())
```

<a id="sym-1085994"></a>

## FComponentTreeItem::FComponentTreeItem

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 40 · prototype

```
UE_API FComponentTreeItem::FComponentTreeItem(UActorComponent * InComponent,bool bInSearchComponentsByActorName=false)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085143)

Комментарий исходника

```
Construct this item from an Component
```

<a id="sym-1085995"></a>

## FComponentTreeItem::GetSearchComponentByActorName

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 42 · prototype

```
UE_API bool FComponentTreeItem::GetSearchComponentByActorName() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085148)

<a id="sym-1085996"></a>

## FComponentTreeItem::IsValid

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 45 · function

```
bool FComponentTreeItem::IsValid() const
```

Возвращает результат Component.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает Component.IsValid()
```

<a id="sym-1085997"></a>

## FComponentTreeItem::GetID

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 46 · prototype

```
UE_API FSceneOutlinerTreeItemID FComponentTreeItem::GetID() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085144)

<a id="sym-1085998"></a>

## FComponentTreeItem::GetDisplayString

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 47 · prototype

```
UE_API FString FComponentTreeItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085145)

<a id="sym-1085999"></a>

## FComponentTreeItem::CanInteract

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 48 · prototype

```
UE_API bool FComponentTreeItem::CanInteract() const
```

[Разбор связанной реализации](symbols-1086.md#sym-1085146)

<a id="sym-1086000"></a>

## FComponentTreeItem::GenerateLabelWidget

Source/Editor/SceneOutliner/Public/ComponentTreeItem.h, строка 49 · prototype

```
UE_API TSharedRef<SWidget> FComponentTreeItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-1086.md#sym-1085147)

